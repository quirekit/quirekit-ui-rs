#!/usr/bin/env python3
"""Write the documentation site: plain HTML pages that read without JavaScript.

Usage: build.py DATA OUT --site https://example.com [--readme FOLDER]
DATA comes from `cargo run -p quirekit-gallery --features test-support --example guide-data`.
The home page, the first steps, themes and languages are sections of the two READMEs.
Needs Python only. Stops when a text is missing or a link leads nowhere.
"""
import argparse
import json
import re
import shutil
import struct
import sys
from html import escape
from html.parser import HTMLParser
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
# Height of one running example and of several. Fixed, so that nothing moves when they arrive.
STAGE = (420, 520)

WORDS = {
    "zh": {
        "code": "zh-CN", "other": "English", "skip": "跳到正文", "components": "组件",
        "start": "快速开始", "theme": "主题", "languages": "多语言",
        "search": "搜索组件", "nothing": "没有匹配的组件", "dark": "切换深浅色",
        "all": "全部组件", "all_about": "按用途查找 QuireKit UI 的组件，每个组件都有示例、代码、参数和键盘说明。",
        "here": "本页内容", "examples": "示例", "try": "动手试试", "alone": "在单独的页面打开",
        "waiting": "正在载入可操作的示例…",
        "broken": "可操作的示例没能载入。浏览器需要支持 WebAssembly 和 WebGL。说明和代码都在下面。",
        "off": "打开 JavaScript 后可以在这里操作示例。说明和代码都在下面。",
        "parameters": "参数", "call": "调用方式", "name": "名称", "type": "类型", "default": "默认值", "help": "说明",
        "callbacks": "回调类型列出事件或新值。使用 cx.listener 时，参数依次是视图、事件或新值、window 和 cx。",
        "interaction": "键盘与交互", "usage": "使用场景", "keyboard": "键盘操作", "pointer": "鼠标与触控",
        "sizes": "尺寸与点击范围", "key": "按键", "does": "作用", "before": "上一个", "after": "下一个",
        "copy": "复制", "copied": "已复制", "refused": "没能复制",
        "about_start": "在 GPUI 应用里使用 QuireKit UI：引用方式、一个完整的例子和支持的平台。",
        "about_theme": "QuireKit UI 的浅色和深色主题，以及怎样切换。",
        "about_languages": "切换组件自带文字的语言，或改写其中的某一条。",
        "browse": "浏览组件",
    },
    "en": {
        "code": "en", "other": "中文", "skip": "Skip to the content", "components": "Components",
        "start": "Getting started", "theme": "Themes", "languages": "Languages",
        "search": "Search components", "nothing": "No matching component", "dark": "Switch between light and dark",
        "all": "All components", "all_about": "Find QuireKit UI components by purpose. Each has examples, code, parameters and keyboard notes.",
        "here": "On this page", "examples": "Examples", "try": "Try it", "alone": "Open on its own page",
        "waiting": "Loading the working examples…",
        "broken": "The working examples could not be loaded. They need a browser with WebAssembly and WebGL. The notes and the code are below.",
        "off": "Turn on JavaScript to try the examples here. The notes and the code are below.",
        "parameters": "Parameters", "call": "How to call it", "name": "Name", "type": "Type", "default": "Default", "help": "Description",
        "callbacks": "Callback types show the event or the new value. With cx.listener, the arguments are the view, the event or new value, window and cx.",
        "interaction": "Keyboard and interaction", "usage": "When to use it", "keyboard": "Keyboard", "pointer": "Mouse and touch",
        "sizes": "Sizes and targets", "key": "Key", "does": "Action", "before": "Previous", "after": "Next",
        "copy": "Copy", "copied": "Copied", "refused": "Couldn't copy",
        "about_start": "Use QuireKit UI in a GPUI application: how to depend on it, a complete example and the platforms.",
        "about_theme": "The light and dark themes of QuireKit UI, and how to change between them.",
        "about_languages": "Change the language of the text that components write, or reword any of it.",
        "browse": "Browse components",
    },
}
# Sections of the READMEs, in the order of the pages that show them.
README = {
    "zh": ("README.zh-CN.md", {"what": "能做什么", "start": "开始使用", "platforms": "平台", "theme": "主题", "languages": "界面语言"}),
    "en": ("README.md", {"what": "What is in it", "start": "Getting started", "platforms": "Platforms", "theme": "Themes", "languages": "Languages"}),
}


def slug(name):
    """ToolButton -> tool-button"""
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "-", name).lower()).strip("-")


def named(page, lang):
    """The label of a component, unless it only repeats the name."""
    label = page["label"][lang]
    return "" if slug(label) == slug(page["name"]) else label


# Text

RUST = re.compile(
    r"(?P<comment>//[^\n]*)|(?P<string>\"(?:\\.|[^\"\\])*\")"
    r"|(?P<keyword>\b(?:as|async|await|const|else|enum|false|fn|for|if|impl|in|let|match|move|mut|pub|return|self|Self|static|struct|true|use|while)\b)"
    r"|(?P<kind>\b[A-Z]\w*)|(?P<number>\b\d[\w.]*\b)"
)


def rust(code):
    parts, at = [], 0
    for found in RUST.finditer(code):
        parts += [escape(code[at:found.start()]), f'<span class="{found.lastgroup}">{escape(found[0])}</span>']
        at = found.end()
    return "".join(parts) + escape(code[at:])


def block(code, language="rust"):
    body = rust(code) if language == "rust" else escape(code)
    return f'<div class="code"><pre tabindex="0"><code>{body}</code></pre></div>'


def inline(text):
    """Code, links and bold text of Markdown. A link into the repository keeps its text only."""
    def link(found):
        label, address = found[1], found[2]
        return f'<a href="{address}">{label}</a>' if "://" in address else label

    pieces = re.split(r"(`[^`]+`)", text)
    for at, piece in enumerate(pieces):
        if piece.startswith("`"):
            pieces[at] = f"<code>{escape(piece[1:-1])}</code>"
        else:
            pieces[at] = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", escape(piece, quote=False))
    return re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, "".join(pieces))


def prose(text):
    """Plain text of the component data, where line breaks count."""
    return escape(text).replace("\n", "<br>")


def picture(source, base, images):
    """Both versions of a picture, because the theme of the site may differ from that of the system."""
    parts = []
    for theme, address in (("dark", re.search(r'srcset="([^"]+)"', source)[1]), ("light", re.search(r'src="([^"]+)"', source)[1])):
        name = Path(address).name
        width, height = struct.unpack(">II", (images / name).read_bytes()[16:24])
        alt = re.search(r'alt="([^"]+)"', source)[1]
        parts.append(f'<img class="for-{theme}" src="{base}images/{name}" width="{width}" height="{height}" alt="{alt}" loading="lazy">')
    return f'<p class="picture">{"".join(parts)}</p>'


def markdown(text, base, images):
    """The part of Markdown that the READMEs use."""
    out = []
    for part in re.findall(r"```.*?\n```|<picture>.*?</picture>|(?:(?!\n\n|```|<picture>).)+", text, re.S):
        part = part.strip()
        lines = part.splitlines()
        if not part:
            continue
        if part.startswith("```"):
            out.append(block("\n".join(lines[1:-1]), lines[0][3:]))
        elif part.startswith("<picture>"):
            out.append(picture(part, base, images))
        elif part.startswith("- "):
            out.append("<ul>" + "".join(f"<li>{inline(line[2:])}</li>" for line in lines) + "</ul>")
        elif part.startswith("|"):
            rows = [[inline(cell.strip()) for cell in line.strip("|").split("|")] for line in lines]
            out.append(table(rows[0], rows[2:]))
        elif re.match(r"[#<>]|\d+\. ", part):
            sys.exit(f"README: no rule for {lines[0]!r}")
        else:
            out.append(f"<p>{inline(' '.join(lines))}</p>")
    return "\n".join(out)


def sections(text):
    """The introduction under None, then every second-level heading."""
    parts = re.split(r"^## (.+)\n", text, flags=re.M)
    found = dict(zip(parts[1::2], parts[2::2]))
    # Without the title and the links between the languages.
    found[None] = parts[0].split("\n\n", 2)[2]
    return found


def table(head, rows):
    cells = "".join(f'<th scope="col">{cell}</th>' for cell in head)
    body = "".join("<tr>" + "".join(f"<td>{cell}</td>" for cell in row) + "</tr>" for row in rows)
    return f'<div class="table" tabindex="0"><table><thead><tr>{cells}</tr></thead><tbody>{body}</tbody></table></div>'


# Pages

class Site:
    def __init__(self, data, out, address, readme):
        self.out, self.address = out, address.rstrip("/")
        self.images = readme / "docs/images"
        self.groups = data["groups"]
        self.pages = [page for group in self.groups for page in group["pages"]]
        self.paths = []
        self.readme = {}
        for lang, (name, titles) in README.items():
            found = sections((readme / name).read_text())
            self.readme[lang] = {None: found[None]} | {key: found[title] for key, title in titles.items()}

    def write(self, path, text):
        path = self.out / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def page(self, lang, path, title, about, body, here=(), component=None, wide=False):
        """Writes one page. `path` is its address below the language, such as components/button/."""
        words = WORDS[lang]
        other = "en" if lang == "zh" else "zh"
        prefix = {"zh": "", "en": "en/"}
        full = prefix[lang] + path
        base = "../" * full.count("/") or "./"
        home = base + prefix[lang]
        full_title = title if title.startswith("QuireKit") else f"{title} - QuireKit UI"
        urls = {key: f"{self.address}/{prefix[key]}{path}" for key in prefix}
        top = path.split("/")[0]
        menu = "".join(
            f'<a href="{home}{to}/"{" aria-current=page" if path == to + "/" else " class=open" if top == to else ""}>{words[word]}</a>'
            for to, word in (("getting-started", "start"), ("components", "components"), ("theme", "theme"), ("languages", "languages"))
        )
        contents = "".join(f'<li class="level-{level}"><a href="#{anchor}">{escape(text)}</a></li>' for level, anchor, text in here)
        aside = f'<aside class="here"><nav aria-label="{words["here"]}"><p>{words["here"]}</p><ul>{contents}</ul></nav></aside>' if here else ""
        self.paths.append(path) if lang == "zh" else None
        self.write(full + "index.html", f"""<!doctype html>
<html lang="{words["code"]}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(full_title)}</title>
<meta name="description" content="{escape(about)}">
<link rel="canonical" href="{urls[lang]}">
<link rel="alternate" hreflang="zh-CN" href="{urls["zh"]}">
<link rel="alternate" hreflang="en" href="{urls["en"]}">
<link rel="alternate" hreflang="x-default" href="{urls["en"]}">
<link rel="icon" href="{base}icon.svg">
<link rel="stylesheet" href="{base}site.css">
<script>try{{const t=localStorage.getItem("theme");if(t)document.documentElement.dataset.theme=t}}catch{{}}</script>
<script type="module" src="{base}site.js"></script>
</head>
<body data-root="{base}" data-home="{home}" data-lang="{lang}" data-copy="{words["copy"]}" data-copied="{words["copied"]}" data-refused="{words["refused"]}" data-nothing="{words["nothing"]}">
<a class="skip" href="#content">{words["skip"]}</a>
<header>
<a class="brand" href="{home}"><img src="{base}icon.svg" width="24" height="24" alt="">QuireKit UI</a>
<nav class="menu" aria-label="QuireKit UI">{menu}</nav>
<div class="search" role="search" hidden><input type="search" placeholder="{words["search"]}" aria-label="{words["search"]}" role="combobox" aria-expanded="false" aria-controls="found" aria-autocomplete="list" autocomplete="off" spellcheck="false"><ul id="found" role="listbox" aria-label="{words["components"]}" hidden></ul></div>
<button class="appearance" type="button" aria-label="{words["dark"]}" title="{words["dark"]}" hidden><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 3a9 9 0 0 0 0 18Z" fill="currentColor"/></svg></button>
<a class="language" href="{base}{prefix[other]}{path}" hreflang="{WORDS[other]["code"]}" lang="{WORDS[other]["code"]}">{words["other"]}</a>
</header>
<div class="shell{" wide" if wide else ""}">
{"" if wide else self.directory(lang, home, component)}<main id="content">
{body}
</main>
{aside}
</div>
</body>
</html>
""")

    def directory(self, lang, home, component):
        groups = []
        for group in self.groups:
            links = "".join(
                f'<li><a href="{home}components/{slug(page["name"])}/"{" aria-current=page" if page["name"] == component else ""}>'
                f'{page["name"]}<span>{escape(named(page, lang)) if lang == "zh" else ""}</span></a></li>'
                for page in group["pages"]
            )
            groups.append(f'<p>{escape(group["title"][lang])}</p><ul>{links}</ul>')
        return f'<nav class="directory" aria-label="{WORDS[lang]["components"]}">{"".join(groups)}</nav>\n'

    def guide(self, lang, path, key, about):
        """A page made of sections of the README."""
        words, text = WORDS[lang], self.readme[lang]
        base = "../" * (path.count("/") + (lang == "en"))
        body = f'<h1>{words[key]}</h1>\n{markdown(text[key], base, self.images)}'
        here = []
        if key == "start":
            title = README[lang][1]["platforms"]
            body += f'\n<h2 id="platforms">{title}</h2>\n{markdown(text["platforms"], base, self.images)}'
            here = [(2, "platforms", title)]
        self.page(lang, path, words[key], about, f'<article class="text">{body}</article>', here)

    def home(self, lang):
        words, text = WORDS[lang], self.readme[lang]
        base = "./" if lang == "zh" else "../"
        intro = markdown(text[None], base, self.images)
        lead, rest = intro.split("\n", 1)
        about = re.sub(r"<[^>]+>", "", lead)
        groups = "".join(
            f'<section><h3>{escape(group["title"][lang])}</h3><p>'
            + "".join(f'<a href="components/{slug(page["name"])}/">{escape(page["label"][lang] if lang == "zh" else page["name"])}</a>' for page in group["pages"])
            + "</p></section>"
            for group in self.groups
        )
        self.page(lang, "", "QuireKit UI", about, f"""<article class="home">
<div class="lead"><h1>QuireKit UI</h1>
{lead}
<p class="actions"><a class="primary" href="getting-started/">{words["start"]}</a><a href="components/">{words["browse"]}</a></p></div>
{rest}
<div class="text"><h2>{README[lang][1]["what"]}</h2>
{markdown(text["what"], base, self.images)}</div>
<h2>{words["components"]}</h2>
<div class="groups">{groups}</div>
</article>""", wide=True)

    def overview(self, lang):
        words = WORDS[lang]
        groups, here = [], []
        for group in self.groups:
            title, anchor = group["title"][lang], slug(group["title"]["en"])
            here.append((2, anchor, title))
            items = "".join(
                f'<li><a href="{slug(page["name"])}/"><strong>{page["name"]}</strong> <span>{escape(named(page, lang))}</span><p>{prose(page["summary"][lang])}</p></a></li>'
                for page in group["pages"]
            )
            groups.append(f'<h2 id="{anchor}">{escape(title)}</h2><ul class="cards">{items}</ul>')
        self.page(lang, "components/", words["all"], words["all_about"], f'<h1>{words["all"]}</h1><p class="summary">{words["all_about"]}</p>{"".join(groups)}', here)

    def component(self, lang, at):
        words, page = WORDS[lang], self.pages[at]
        name, label = page["name"], named(page, lang)
        path = f"components/{slug(name)}/"
        base = "../" * (2 + (lang == "en"))
        alone = f"{base}gallery/index.html?component={name}&amp;lang={lang}"
        here, examples = [(2, "examples", words["examples"])], []
        for example in page["examples"]:
            title, anchor = example["title"][lang], "example-" + slug(example["title"]["en"])
            here.append((3, anchor, title))
            examples.append(f'<h3 id="{anchor}">{escape(title)}</h3><p>{prose(example["tip"][lang])}</p>{block(example["code"][lang])}')
        here += [(2, "parameters", words["parameters"]), (2, "interaction", words["interaction"])]
        parameters = table(
            [words[key] for key in ("name", "type", "default", "help")],
            [[f'<code class="name">{escape(row["name"])}</code>', f'<code>{escape(row["type"][lang])}</code>', prose(row["default"][lang]), prose(row["help"][lang])] for row in page["parameters"]],
        )
        keys = table([words["key"], words["does"]], [[f"<kbd>{escape(key[lang])}</kbd>", prose(does[lang])] for key, does in page["keyboard"]])
        around = ""
        for word, to in (("before", at - 1), ("after", at + 1)):
            if 0 <= to < len(self.pages):
                near = self.pages[to]
                around += f'<a class="{word}" href="../{slug(near["name"])}/"><span>{words[word]}</span>{near["name"]} {escape(near["label"][lang]) if lang == "zh" else ""}</a>'
        both = f"{name} {label}".strip()
        self.page(lang, path, both, page["summary"][lang].replace("\n", " "), f"""<h1>{name}{f" <span>{escape(label)}</span>" if label else ""}</h1>
<p class="summary">{prose(page["summary"][lang])}</p>
<h2 id="examples">{words["examples"]}</h2>
<section class="try" aria-label="{words["try"]}">
<div class="stage" style="--height:{STAGE[len(examples) > 1]}px" data-component="{name}" data-title="{escape(both)} {words["examples"]}" data-waiting="{words["waiting"]}" data-broken="{words["broken"]}"><p>{words["off"]}</p></div>
<p class="alone"><a href="{alone}">{words["alone"]}</a></p>
</section>
{"".join(examples)}
<h2 id="parameters">{words["parameters"]}</h2>
<h3>{words["call"]}</h3>
{block(page["signature"][lang])}
{parameters}
<p class="note">{words["callbacks"]}</p>
<h2 id="interaction">{words["interaction"]}</h2>
<h3>{words["usage"]}</h3><p>{prose(page["usage"][lang])}</p>
<h3>{words["keyboard"]}</h3>{keys}
<h3>{words["pointer"]}</h3><p>{prose(page["pointer"][lang])}</p>
<h3>{words["sizes"]}</h3><p>{prose(page["sizes"][lang])}</p>
<nav class="around" aria-label="{words["components"]}">{around}</nav>""", here, name)

    def build(self):
        for lang, words in WORDS.items():
            self.home(lang)
            self.guide(lang, "getting-started/", "start", words["about_start"])
            self.guide(lang, "theme/", "theme", words["about_theme"])
            self.guide(lang, "languages/", "languages", words["about_languages"])
            self.overview(lang)
            for at in range(len(self.pages)):
                self.component(lang, at)
        index = [{"name": page["name"], "path": f'components/{slug(page["name"])}/', "label": page["label"], "summary": page["summary"]} for page in self.pages]
        self.write("search.json", json.dumps(index, ensure_ascii=False, separators=(",", ":")))
        urls = "".join(
            f'<url><loc>{self.address}/{prefix}{path}</loc>'
            f'<xhtml:link rel="alternate" hreflang="zh-CN" href="{self.address}/{path}"/>'
            f'<xhtml:link rel="alternate" hreflang="en" href="{self.address}/en/{path}"/></url>\n'
            for path in self.paths
            for prefix in ("", "en/")
        )
        self.write("sitemap.xml", f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n{urls}</urlset>\n')
        self.write("robots.txt", f"User-agent: *\nAllow: /\nSitemap: {self.address}/sitemap.xml\n")
        for name in ("site.css", "site.js"):
            shutil.copyfile(HERE / name, self.out / name)
        shutil.copyfile(ROOT / "apps/gallery/assets/app-icon.svg", self.out / "icon.svg")
        (self.out / "images").mkdir(exist_ok=True)
        for image in self.images.glob("*.png"):
            shutil.copyfile(image, self.out / "images" / image.name)


# Checks

def gaps(value, at=""):
    """Where the data has no text."""
    if value is None or value == [] or (isinstance(value, str) and not value.strip()):
        return [at]
    items = value.items() if isinstance(value, dict) else enumerate(value) if isinstance(value, list) else ()
    return [gap for key, item in items for gap in gaps(item, f"{at}/{key}")]


class Links(HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.links, self.ids = [], []
        self.feed(text)

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        self.ids += [attributes["id"]] if "id" in attributes else []
        self.links += [attributes[key] for key in ("href", "src") if key in attributes]


def problems(out, address):
    """Links without a target, and anchors used twice. The gallery is built apart."""
    pages = {path.resolve(): Links(path.read_text()) for path in out.rglob("*.html") if "gallery" not in path.relative_to(out).parts}
    found = []
    for path, page in pages.items():
        name = path.relative_to(out.resolve())
        found += [f"{name}: twice: #{it}" for it in set(page.ids) if page.ids.count(it) > 1]
        for link in page.links:
            if link.startswith(address):
                target, anchor = out.resolve() / link[len(address):].lstrip("/"), ""
            elif "://" in link:
                continue
            else:
                file, _, anchor = link.partition("#")
                target = (path.parent / file.partition("?")[0]).resolve() if file else path
            if target == out.resolve() / "gallery/index.html":
                continue
            if target.is_dir():
                target /= "index.html"
            if not target.is_file() or (anchor and anchor not in pages[target].ids):
                found.append(f"{name}: {link}")
    return found


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("data", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--site", required=True, help="address of the site, for canonical links and the sitemap")
    parser.add_argument("--readme", type=Path, default=ROOT, help="folder with the two READMEs and docs/images")
    options = parser.parse_args()
    if not re.match(r"https?://[^/]+", options.site):
        sys.exit("--site needs an address such as https://example.com")
    data = json.loads(options.data.read_text())
    if missing := gaps(data):
        sys.exit("Text is missing:\n" + "\n".join(missing))
    site = Site(data, options.out, options.site, options.readme)
    site.build()
    if found := problems(options.out, site.address):
        sys.exit("Broken links:\n" + "\n".join(found))
    print(f"{2 * len(site.paths)} pages in {options.out}")
