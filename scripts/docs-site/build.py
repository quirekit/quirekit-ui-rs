#!/usr/bin/env python3
"""Write the documentation site: plain HTML and Markdown pages that read without JavaScript.

Usage: build.py DATA OUT --site https://example.com [--gallery FOLDER] [--source URL] [--readme FOLDER]
DATA comes from `cargo run -p quirekit-chat-gallery --example guide-data`.
OUT gets gpui/ in Chinese, en/gpui/ in English and _headers. Both languages share the files of gpui/.
Needs Python only. Stops when a text is missing, a link leads nowhere or a page and its Markdown differ.
"""
import argparse
import hashlib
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
ICONS = ROOT / "crates/quirekit-ui/assets/icons"
# The site that this one is a part of. Its header leads to the other editions.
FAMILY = "https://design.quirekit.com"
PREFIX = {"zh": "/gpui/", "en": "/en/gpui/"}
CODE = {"zh": "zh-CN", "en": "en"}
# Height of one running example and of several. Fixed, so that nothing moves when they arrive.
STAGE = (420, 520)
# Cloudflare refuses larger files.
LARGEST = 25 * 1024 * 1024

# Components in the order and under the names of the other editions. One that is
# not listed comes last in the group that its place in the gallery suggests.
GROUPS = [
    ("基础元素", "Essentials", "Button ToolButton ToggleButton Icon Kbd FileIcon Logo"),
    ("布局与容器", "Layout", "Split ScrollArea"),
    ("表单与输入", "Forms and inputs",
     "Form Field Fieldset Input NumberInput Stepper TagsInput Editable Checkbox RadioGroup Switch ToggleGroup Segmented Slider "
     "Select Combobox ListBox Rating Cascader TreeSelect ChoicePicker PresetPicker PresetGallery SymbolPicker GridPicker "
     "EmojiPicker DatePicker PinInput ColorPicker ColorField Swatches IconChoices DropZone SelectionHandles SelectionGesture"),
    ("导航", "Navigation", "Breadcrumb Tabs Steps Pagination"),
    ("内容展示", "Data display",
     "Avatar Badge Tag Card Collapsible Table Tree ResultList Descriptions Timeline Statistic Attachments Carousel DiffViewer Comment"),
    ("图片与预览", "Images and previews", "Image ImagePreview"),
    ("提示与反馈", "Feedback", "Alert Toast Tooltip Skeleton Empty Spinner Progress"),
    ("弹窗与面板", "Dialogs and panels", "Dialog Drawer Popover HoverCard Confirm Inspector FloatingPanel"),
    ("菜单与操作", "Menus and actions", "Menu ContextMenu ActionSheet CommandPalette Toolbar EditBar SplitButton ToolSplit BlockHandle"),
    ("AI 对话", "AI chat", "MessageList Message Composer MessageActions Confirmation Process ChatControls Prose"),
]
SUGGESTED = {
    "Actions": "Essentials", "Forms & choices": "Forms and inputs", "Overlays": "Dialogs and panels",
    "Display": "Data display", "Feedback": "Feedback", "Data & navigation": "Data display",
    "Comments & revisions": "Data display", "Editor tools": "Menus and actions", "Icons & brand": "Essentials",
    "Conversation": "AI chat", "Read": "AI chat",
}
# Addresses that the other editions give to the same component.
SLUGS = {
    "Split": "splitter", "NumberInput": "input-number", "DropZone": "file-upload", "ListBox": "listbox",
    "Tree": "tree-view", "Empty": "empty-state", "Confirm": "popconfirm", "GridPicker": "table-size-picker",
}

WORDS = {
    "zh": {
        "skip": "跳到正文", "site": "站点导航", "components": "组件", "browse": "浏览组件", "close": "关闭",
        "gpui": "GPUI 组件", "vue": "Vue 组件", "react": "React 组件", "showcase": "页面样板",
        "start_group": "开始使用", "guides": "开发指南", "source": "GitHub 仓库",
        "find": "查找组件", "find_hint": "输入组件名称或用途", "language": "语言",
        "appearance": "外观", "system": "跟随系统", "light": "浅色", "dark": "深色",
        "actions": "页面操作", "copy_page": "复制 Markdown", "open_page": "打开 Markdown", "page_index": "本页 llms.txt", "index": "全站 llms.txt",
        "about": "为编辑器和文档软件选择合适的组件。每页都有可操作的示例、代码、参数和键盘说明。",
        "catalog": "组件目录", "count": "{} 个组件，按名称或用途查找。", "filter": "搜索组件或用途…",
        "nothing": "没有匹配的组件", "nothing_hint": "试试其他名称或用途。",
        "here": "本页内容", "preview": "预览", "alone": "在单独的页面打开",
        "waiting": "正在载入可操作的示例…",
        "broken": "可操作的示例没能载入。浏览器需要支持 WebAssembly 和 WebGL。说明和代码都在下面。",
        "off": "打开 JavaScript 后可以在这里操作示例。说明和代码都在下面。",
        "name": "名称", "type": "类型", "default": "默认值", "help": "说明",
        "callbacks": "回调类型列出事件或新值。使用 `cx.listener` 时，参数依次是视图、事件或新值、`window` 和 `cx`。",
        "usage": "使用场景", "keyboard": "键盘操作", "pointer": "鼠标与触控",
        "sizes": "尺寸与点击范围", "key": "按键", "does": "作用", "before": "上一篇", "after": "下一篇",
        "copy": "复制代码", "copied": "已复制", "refused": "没能复制",
        "start": "开始使用", "about_start": "在 GPUI 应用里引用 QuireKit UI，并打开第一个窗口。",
        "theme": "主题", "about_theme": "QuireKit UI 的浅色和深色主题，以及怎样切换。",
        "languages": "界面语言", "about_languages": "切换组件自带文字的语言，或改写其中的某一条。",
        "for_ai": "编码助手可以先读[使用 AI 开发界面](site:components/ai-guide/)，里面有写代码前需要知道的约定。",
        "all_pages": "按名称或用途查找全部组件。",
        "other_index": "本文件的英文版。",
        "whole": "全部页面的正文。",
    },
    "en": {
        "skip": "Skip to the content", "site": "Site navigation", "components": "Components", "browse": "Browse components", "close": "Close",
        "gpui": "GPUI", "vue": "Vue", "react": "React", "showcase": "Showcase",
        "start_group": "Getting started", "guides": "Guides", "source": "GitHub repository",
        "find": "Find a component", "find_hint": "Enter a component name or purpose", "language": "Language",
        "appearance": "Appearance", "system": "System", "light": "Light", "dark": "Dark",
        "actions": "Page actions", "copy_page": "Copy Markdown", "open_page": "Open Markdown", "page_index": "This page’s llms.txt", "index": "Site llms.txt",
        "about": "Choose components for editors and document software. Each page has working examples, code, parameters and keyboard notes.",
        "catalog": "Component catalog", "count": "{} components. Search by name or purpose.", "filter": "Search components or purposes…",
        "nothing": "No matching components", "nothing_hint": "Try another name or purpose.",
        "here": "On this page", "preview": "Preview", "alone": "Open on its own page",
        "waiting": "Loading the working examples…",
        "broken": "The working examples could not be loaded. They need a browser with WebAssembly and WebGL. The notes and the code are below.",
        "off": "Turn on JavaScript to try the examples here. The notes and the code are below.",
        "name": "Name", "type": "Type", "default": "Default", "help": "Description",
        "callbacks": "Callback types show the event or the new value. With `cx.listener`, the arguments are the view, the event or new value, `window` and `cx`.",
        "usage": "When to use it", "keyboard": "Keyboard", "pointer": "Mouse and touch",
        "sizes": "Sizes and targets", "key": "Key", "does": "Action", "before": "Previous", "after": "Next",
        "copy": "Copy code", "copied": "Copied", "refused": "Couldn’t copy",
        "start": "Getting started", "about_start": "Add QuireKit UI to a GPUI application and open the first window.",
        "theme": "Themes", "about_theme": "The light and dark themes of QuireKit UI, and how to change between them.",
        "languages": "Languages", "about_languages": "Change the language of the text that components write, or reword any of it.",
        "for_ai": "Coding assistants can start with [Build interfaces with AI](site:components/ai-guide/), which lists what to know before writing code.",
        "all_pages": "Find every component by name or purpose.",
        "other_index": "This file in Chinese.",
        "whole": "The text of every page.",
    },
}
# Sections of the READMEs that the guides show.
README = {
    "zh": ("README.zh-CN.md", {"what": "能做什么", "start": "开始使用", "platforms": "平台", "theme": "主题", "languages": "界面语言"}),
    "en": ("README.md", {"what": "What is in it", "start": "Getting started", "platforms": "Platforms", "theme": "Themes", "languages": "Languages"}),
}


def slug(name):
    """ToolButton -> tool-button"""
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "-", name).lower()).strip("-")


def named(page, lang):
    """What a component is called in Chinese, beside its name in the code."""
    label = page["label"][lang]
    return "" if lang == "en" or label == page["name"] else label


def arrange(data):
    """The components by group: title in both languages, then the pages."""
    pages, places = {}, {}
    for group in data["groups"]:
        for page in group["pages"]:
            pages[page["name"]], places[page["name"]] = page, SUGGESTED.get(group["title"]["en"], "Essentials")
    listed = {name for _, _, names in GROUPS for name in names.split()}
    groups = []
    for zh, en, names in GROUPS:
        found = [pages[name] for name in names.split() if name in pages]
        found += [page for name, page in pages.items() if name not in listed and places[name] == en]
        groups += [({"zh": zh, "en": en}, found)] if found else []
    return groups


# Text. A page is a list of blocks, written once as HTML and once as Markdown:
#   ("heading", level, anchor, text)  ("text", markdown)  ("plain", text)  ("list", [markdown])
#   ("code", language, code)  ("table", head, rows)  ("picture", {theme: (file, alt)})  ("html", html)
# A cell of a table is Markdown, or ("code" | "kbd" | "plain", text).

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


def parse(text):
    """The part of Markdown that the READMEs and the guide use, as blocks."""
    out = []
    for part in re.findall(r"```.*?\n```|<picture>.*?</picture>|(?:(?!\n\n|```|<picture>).)+", text, re.S):
        part = part.strip()
        lines = part.splitlines()
        if not part:
            continue
        if part.startswith("```"):
            out.append(("code", lines[0][3:], "\n".join(lines[1:-1])))
        elif part.startswith("<picture>"):
            alt = re.search(r'alt="([^"]+)"', part)[1]
            files = {"dark": re.search(r'srcset="([^"]+)"', part)[1], "light": re.search(r'src="([^"]+)"', part)[1]}
            out.append(("picture", {theme: (Path(file).name, alt) for theme, file in files.items()}))
        elif part.startswith("- "):
            out.append(("list", [line[2:] for line in lines]))
        elif part.startswith("|"):
            rows = [[cell.strip() for cell in line.strip("|").split("|")] for line in lines]
            out.append(("table", rows[0], rows[2:]))
        elif found := re.fullmatch(r"#{2,3} (.+)", part):
            out.append(("heading", 2, None, found[1]))
        elif re.match(r"[#<>]|\d+\. ", part):
            sys.exit(f"Markdown: no rule for {lines[0]!r}")
        else:
            out.append(("text", " ".join(lines)))
    return out


def sections(text):
    """The introduction under None, then every second-level heading."""
    parts = re.split(r"^## (.+)\n", text, flags=re.M)
    found = dict(zip(parts[1::2], parts[2::2]))
    # Without the title and the links between the languages.
    found[None] = parts[0].split("\n\n", 2)[2]
    return found


def icon(name, size=16):
    """Artwork of the library, drawn into the page."""
    text = (ICONS / f"{name}.svg").read_text().strip()
    return text.replace("<svg ", f'<svg width="{size}" height="{size}" aria-hidden="true" ', 1).replace(' xmlns="http://www.w3.org/2000/svg"', "")


# Pages

class Page:
    """`path` is the address below the language, such as components/button/."""
    def __init__(self, path, title, about, blocks, component=None, wide=False):
        self.path, self.title, self.about, self.blocks = path, title, about, blocks
        self.component, self.wide = component, wide

    def raw(self):
        return f"raw/{self.path.rstrip('/')}.md"


class Site:
    def __init__(self, data, out, address, readme, gallery=None, source=None):
        self.out, self.address = out, address.rstrip("/")
        self.source = source.rstrip("/") if source else None
        self.images, self.gallery = readme / "docs/images", gallery
        self.groups = arrange(data)
        self.parts = [page for _, pages in self.groups for page in pages]
        self.readme = {}
        for lang, (name, titles) in README.items():
            found = sections((readme / name).read_text())
            self.readme[lang] = {None: found[None]} | {key: found[title] for key, title in titles.items()}
        self.pages = {lang: self.compose(lang) for lang in WORDS}

    # Contents

    def compose(self, lang):
        """Every page of one language: those of the first group, the guides, then the components."""
        words, text = WORDS[lang], self.readme[lang]
        titles, (lead, *more) = README[lang][1], parse(text[None])
        start = [
            lead, ("text", words["for_ai"]), *parse(text["start"]),
            ("heading", 2, None, titles["what"]), *more, *parse(text["what"]),
            ("heading", 2, None, titles["platforms"]), *parse(text["platforms"]),
        ]
        title, about, *rest = re.split(r"\n\n", (HERE / f"ai-guide.{lang}.md").read_text(), maxsplit=2)
        self.rules = getattr(self, "rules", {}) | {lang: next(block for block in parse(rest[0]) if block[0] == "list")}
        first = [
            Page("components/", words["components"], words["about"], self.overview(lang), wide=True),
            Page("components/getting-started/", words["start"], words["about_start"], start),
        ]
        guides = [
            Page("components/ai-guide/", title.removeprefix("# "), about, parse(rest[0])),
            Page("components/theme/", words["theme"], words["about_theme"], parse(text["theme"])),
            Page("components/languages/", words["languages"], words["about_languages"], parse(text["languages"])),
        ]
        groups = [(words["start_group"], first), (words["guides"], guides)]
        groups += [(title[lang], [self.component(lang, page) for page in pages]) for title, pages in self.groups]
        for _, pages in groups:
            for page in pages:
                anchored(page.blocks, page.component)
        return groups

    def slug(self, page):
        return SLUGS.get(page["name"], slug(page["name"]))

    def overview(self, lang):
        words, blocks = WORDS[lang], []
        html = [
            f'<div class="finder"><div><h2 id="catalog">{words["catalog"]}</h2><p>{words["count"].format(len(self.parts))}</p></div>'
            f'<label class="field" hidden><input type="search" placeholder="{words["filter"]}" aria-label="{words["filter"]}" autocomplete="off" spellcheck="false"></label></div>'
        ]
        for title, pages in self.groups:
            items = "".join(
                f'<li data-words="{escape(" ".join([page["name"], *page["label"].values(), *page["summary"].values()]).lower())}">'
                f'<a href="{PREFIX[lang]}components/{self.slug(page)}/"><div><strong>{page["name"]}</strong><span>{escape(named(page, lang))}</span><i aria-hidden="true">↗</i></div>'
                f'<p>{plain(page["summary"][lang])}</p></a></li>'
                for page in pages
            )
            html.append(f'<section class="group"><h3 id="{slug(title["en"])}">{title[lang]} <span>{len(pages)}</span></h3><ul>{items}</ul></section>')
        html.append(f'<p class="nothing" role="status" hidden><strong>{words["nothing"]}</strong>{words["nothing_hint"]}</p>')
        blocks.append(("html", "".join(html)))
        for title, pages in self.groups:
            blocks.append(("raw", f"## {title[lang]}"))
            blocks.append(("raw", "\n".join(f'- [{page["name"]}]({self.url(lang, "components/" + self.slug(page) + "/")}): {flat(page["summary"][lang])}' for page in pages)))
        return blocks

    def component(self, lang, page):
        words, name = WORDS[lang], page["name"]
        both = f"{name} {named(page, lang)}".strip()
        blocks = [("html", f"""<section class="try" aria-label="{words["preview"]}">
<div class="bar"><span class="tab">{words["preview"]}</span><a href="{PREFIX["zh"]}gallery/?component={name}&amp;lang={lang}">{words["alone"]}{icon("external-link", 14)}</a></div>
<div class="stage" style="--height:{STAGE[len(page["examples"]) > 1]}px" data-component="{name}" data-title="{escape(both)}" data-waiting="{words["waiting"]}" data-broken="{words["broken"]}"><p>{words["off"]}</p></div>
</section>""")]
        for example in page["examples"]:
            blocks += [
                ("heading", 2, "example-" + slug(example["title"]["en"]), example["title"][lang]),
                ("plain", example["tip"][lang]),
                ("code", "rust", example["code"][lang]),
            ]
        keys = [[("kbd", key[lang]), ("plain", does[lang])] for key, does in page["keyboard"]]
        parameters = [
            [("code", row["name"]), ("code", row["type"][lang]), ("plain", row["default"][lang]), ("plain", row["help"][lang])]
            for row in page["parameters"]
        ]
        blocks += [
            ("heading", 2, "usage", words["usage"]), ("plain", page["usage"][lang]),
            ("heading", 2, "keyboard", words["keyboard"]), ("table", [words["key"], words["does"]], keys),
            ("heading", 2, "pointer", words["pointer"]), ("plain", page["pointer"][lang]),
            ("heading", 2, "sizes", words["sizes"]), ("plain", page["sizes"][lang]),
            ("heading", 2, "api", "API"), ("code", "rust", page["signature"][lang]),
            ("table", [words[key] for key in ("name", "type", "default", "help")], parameters),
            ("text", words["callbacks"]),
        ]
        return Page(f"components/{self.slug(page)}/", name, flat(page["summary"][lang]), blocks, page)

    # Addresses

    def url(self, lang, path, markdown=True):
        """The whole address, for files that are read away from the site. Pages lead to their Markdown."""
        if markdown and path.endswith("/"):
            path = f"raw/{path.rstrip('/')}.md"
        return f"{self.address}{PREFIX[lang]}{path}"

    def inline(self, text, lang):
        """Code, links and bold text of Markdown as HTML."""
        def link(found):
            label, address = found[1], found[2]
            if address.startswith("site:"):
                address = PREFIX[lang] + address[5:]
            elif "://" not in address:
                if not self.source:
                    return label
                address = f"{self.source}/blob/main/{address}"
            return f'<a href="{address}">{label}</a>'

        pieces = re.split(r"(`[^`]+`)", re.sub(r"<(https?://[^>]+)>", r"[\1](\1)", text))
        held = []
        for at, piece in enumerate(pieces):
            if piece.startswith("`"):
                held.append(f"<code>{escape(piece[1:-1])}</code>")
                pieces[at] = f"\0{len(held) - 1}\0"
            else:
                pieces[at] = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", escape(piece, quote=False))
        html = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, "".join(pieces))
        return re.sub(r"\0(\d+)\0", lambda found: held[int(found[1])], html)

    def standalone(self, text, lang):
        """Markdown whose links work from anywhere."""
        def link(found):
            label, address = found[1], found[2]
            if address.startswith("site:"):
                address = self.url(lang, address[5:])
            elif "://" not in address:
                if not self.source:
                    return label
                address = f"{self.source}/blob/main/{address}"
            return f"[{label}]({address})"

        return re.sub(r"\[((?:`[^`]*`|[^\]`])+)\]\(([^)]+)\)", link, text)

    # Both forms of a page

    def html(self, blocks, lang):
        words, out = WORDS[lang], []
        for kind, *rest in blocks:
            if kind == "heading":
                out.append(f'<h{rest[0]} id="{rest[1]}">{escape(rest[2])}</h{rest[0]}>')
            elif kind == "text":
                out.append(f"<p>{self.inline(rest[0], lang)}</p>")
            elif kind == "plain":
                out.append(f"<p>{plain(rest[0])}</p>")
            elif kind == "list":
                out.append("<ul>" + "".join(f"<li>{self.inline(item, lang)}</li>" for item in rest[0]) + "</ul>")
            elif kind == "code":
                body = rust(rest[1]) if rest[0] == "rust" else escape(rest[1])
                out.append(
                    f'<div class="code"><div class="bar"><span>{rest[0]}</span><button type="button" class="copy" aria-label="{words["copy"]}" title="{words["copy"]}" hidden>{icon("copy")}</button></div>'
                    f'<pre tabindex="0"><code>{body}</code></pre></div>'
                )
            elif kind == "table":
                def cell(value):
                    if isinstance(value, str):
                        return self.inline(value, lang)
                    return plain(value[1]) if value[0] == "plain" else f"<{value[0]}>{escape(value[1])}</{value[0]}>"
                head = "".join(f'<th scope="col">{cell(value)}</th>' for value in rest[0])
                rows = "".join("<tr>" + "".join(f"<td>{cell(value)}</td>" for value in row) + "</tr>" for row in rest[1])
                out.append(f'<div class="table" tabindex="0"><table><thead><tr>{head}</tr></thead><tbody>{rows}</tbody></table></div>')
            elif kind == "picture":
                pictures = ""
                for theme, (file, alt) in rest[0].items():
                    width, height = struct.unpack(">II", (self.images / file).read_bytes()[16:24])
                    pictures += f'<img class="for-{theme}" src="{self.asset(self.images / file)}" width="{width}" height="{height}" alt="{escape(alt)}" loading="lazy">'
                out.append(f'<p class="picture">{pictures}</p>')
            elif kind == "html":
                out.append(rest[0])
        return "\n".join(out)

    def markdown(self, page, lang):
        out = [f"# {page.title}{' ' + named(page.component, lang) if page.component and named(page.component, lang) else ''} · QuireKit GPUI", page.about]
        for kind, *rest in page.blocks:
            if kind == "heading":
                out.append(f"{'#' * rest[0]} {rest[2]}")
            elif kind == "text":
                out.append(self.standalone(rest[0], lang))
            elif kind in ("plain", "raw"):
                out.append(rest[0])
            elif kind == "list":
                out.append("\n".join(f"- {self.standalone(item, lang)}" for item in rest[0]))
            elif kind == "code":
                out.append(f"```{rest[0]}\n{rest[1]}\n```")
            elif kind == "table":
                def cell(value):
                    if isinstance(value, str):
                        return self.standalone(value, lang)
                    text = flat(value[1]).replace("|", "\\|")
                    return text if value[0] == "plain" else f"`{text}`"
                rows = [rest[0], ["---"] * len(rest[0]), *rest[1]]
                out.append("\n".join("| " + " | ".join(cell(value) for value in row) + " |" for row in rows))
        return "\n\n".join(out) + "\n"

    # Files

    def write(self, path, text):
        path = self.out / path.lstrip("/")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text if isinstance(text, bytes) else text.encode())

    def asset(self, source, content=None, folder="assets"):
        """Writes a shared file under a name that changes with its content, and returns the address."""
        content = source.read_bytes() if content is None else content
        name = f"{source.stem}-{hashlib.sha256(content).hexdigest()[:10]}{source.suffix}"
        address = f'{PREFIX["zh"]}{folder}/{name}'
        if not (self.out / address[1:]).is_file():
            self.write(address, content)
        return address

    def shared(self):
        font = self.asset(HERE / "fonts/jetbrains-mono.woff2")
        self.asset(HERE / "fonts/jetbrains-mono-OFL.txt")
        css = (HERE / "site.css").read_text()
        self.css = self.asset(HERE / "site.css", swap(css, {"fonts/jetbrains-mono.woff2": font}).encode())
        self.js = self.asset(HERE / "site.js")
        self.favicon = self.asset(HERE / "favicon.svg")
        index = {
            lang: [[title, [[page.title, page.component["label"][lang] if page.component else "", page.about, PREFIX[lang] + page.path] for page in pages]] for title, pages in self.pages[lang]]
            for lang in WORDS
        }
        self.index = self.asset(Path("search.json"), json.dumps(index, ensure_ascii=False, separators=(",", ":")).encode())

    def running(self):
        """The gallery for the examples. The names inside its files follow those of the files."""
        def keep(name, names=None):
            content = (self.gallery / name).read_bytes()
            if names:
                content = swap(content.decode(), names).encode()
            return self.asset(self.gallery / name, content, "gallery/assets").rsplit("/", 1)[1]

        program = keep("gallery_bg.wasm")
        script = keep("gallery.js", {"gallery_bg.wasm": program})
        fonts = {f"fonts/{font.name}": f"assets/{keep(f'fonts/{font.name}')}" for font in sorted((self.gallery / "fonts").glob("*.ttf"))}
        main = keep("main.js", {"./gallery.js": f"./{script}"} | fonts)
        page = swap((self.gallery / "index.html").read_text(), {"gallery_bg.wasm": f"assets/{program}", "main.js": f"assets/{main}", "icon.svg": f"assets/{keep('icon.svg')}"})
        self.write(f'{PREFIX["zh"]}gallery/index.html', page)

    def shell(self, page, lang, near):
        """The whole document around the blocks of a page."""
        words = WORDS[lang]
        other = "en" if lang == "zh" else "zh"
        home, full = PREFIX[lang], PREFIX[lang] + page.path
        label = named(page.component, lang) if page.component else ""
        urls = {key: self.url(key, page.path, markdown=False) for key in PREFIX}
        family = FAMILY + ("/en" if lang == "en" else "")
        menu = "".join(
            f'<li><a href="{address}"{current}>{title}</a></li>'
            for address, title, current in (
                (f"{family}/design/", "Design", ""), (f"{family}/components/", words["vue"], ""), (f"{family}/react/components/", words["react"], ""),
                (f"{home}components/", words["gpui"], " aria-current=true"), (f"{FAMILY}/showcase/", words["showcase"], ""),
            )
        )
        here = [(block[2], block[3]) for block in page.blocks if block[0] == "heading"]
        contents = "".join(f'<li><a href="#{anchor}">{escape(text)}</a></li>' for anchor, text in here)
        aside = f'<aside class="here"><nav aria-label="{words["here"]}"><p>{words["here"]}</p><ul>{contents}</ul></nav></aside>' if here else ""
        around = "".join(
            f'<a class="{word}" href="{home}{it.path}"><span>{words[word]}</span><strong>{it.title}</strong></a>' if it else "<i></i>"
            for word, it in zip(("before", "after"), near)
        )
        source = f'<a class="button" href="{self.source}" aria-label="{words["source"]}" title="{words["source"]}">{GITHUB}</a>' if self.source else ""
        modes = "".join(f'<button type="button" role="menuitemradio" data-mode="{mode}">{words[mode]}</button>' for mode in ("system", "light", "dark"))
        languages = "".join(
            f'<a role="menuitemradio" aria-checked="{str(key == lang).lower()}" href="{PREFIX[key]}{page.path}" hreflang="{CODE[key]}" lang="{CODE[key]}">{title}</a>'
            for key, title in (("zh", "简体中文"), ("en", "English"))
        )
        return f"""<!doctype html>
<html lang="{CODE[lang]}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escape(f"{page.title} {label}".strip())} · QuireKit GPUI</title>
<meta name="description" content="{escape(page.about)}">
<link rel="canonical" href="{urls[lang]}">
<link rel="alternate" hreflang="zh-CN" href="{urls["zh"]}">
<link rel="alternate" hreflang="en" href="{urls["en"]}">
<link rel="alternate" hreflang="x-default" href="{urls["en"]}">
<link rel="alternate" type="text/markdown" href="{home}{page.raw()}">
<link rel="describedby" type="text/plain" href="{full}llms.txt">
<link rel="icon" href="{self.favicon}">
<link rel="stylesheet" href="{self.css}">
<script>try{{const{{mode}}=JSON.parse(localStorage.getItem("quirekit-design-theme"))??{{}};if(mode==="light"||mode==="dark")document.documentElement.dataset.theme=mode}}catch{{}}</script>
<script type="module" src="{self.js}"></script>
</head>
<body data-lang="{lang}" data-root="{PREFIX["zh"]}" data-index="{self.index}" data-copied="{words["copied"]}" data-refused="{words["refused"]}">
<a class="skip" href="#content">{words["skip"]}</a>
<header class="top">
<a class="brand" href="{home}" aria-label="QuireKit GPUI"><i></i><b>QuireKit <span>GPUI</span></b></a>
<nav class="menu" aria-label="{words["site"]}"><ul>{menu}</ul></nav>
<div class="tools">
<button class="button" type="button" id="find" aria-label="{words["find"]}" title="{words["find"]}" aria-haspopup="dialog" hidden>{icon("search")}</button>
<div class="pop"><a class="button" href="{PREFIX[other]}{page.path}" aria-label="{words["language"]}" title="{words["language"]}" data-menu>{icon("languages")}</a><div role="menu" aria-label="{words["language"]}" hidden>{languages}</div></div>
<div class="pop"><button class="button" type="button" aria-label="{words["appearance"]}" title="{words["appearance"]}" data-menu hidden>{icon("sun-moon")}{icon("sun")}{icon("moon")}</button><div role="menu" id="appearance" aria-label="{words["appearance"]}" hidden>{modes}</div></div>
{source}
<button class="button" type="button" id="more" aria-label="{words["site"]}" title="{words["site"]}" aria-haspopup="dialog" hidden>{icon("menu")}</button>
</div>
</header>
<div class="shell{" wide" if page.wide else ""}">
<nav class="directory" aria-label="{words["components"]}"><small>Component library</small><strong>{words["components"]}</strong>{self.directory(lang, page)}</nav>
<main id="content">
<p class="quick"><a href="{home}components/">{words["browse"]}</a></p>
<div class="title"><h1>{page.title}{f" <span>{escape(label)}</span>" if label else ""}</h1>
<div class="pop"><a class="text" href="{home}{page.raw()}" data-menu>{words["actions"]}{icon("chevron-down")}</a><div role="menu" aria-label="{words["actions"]}" hidden>
<button type="button" role="menuitem" data-copy="{home}{page.raw()}">{words["copy_page"]}</button><a role="menuitem" href="{home}{page.raw()}">{words["open_page"]}</a><a role="menuitem" href="{full}llms.txt">{words["page_index"]}</a><hr><a role="menuitem" href="{home}llms.txt">{words["index"]}</a></div></div></div>
<p class="summary">{escape(page.about)}</p>
<article>
{self.html(page.blocks, lang)}
</article>
<nav class="around" aria-label="{words["components"]}">{around}</nav>
</main>
{aside}
</div>
<dialog id="finder" aria-label="{words["find"]}"><div class="head"><strong>{words["find"]}</strong><button class="button" type="button" data-close aria-label="{words["close"]}">{icon("close")}</button></div><label class="field">{icon("search")}<input type="search" placeholder="{words["find_hint"]}" aria-label="{words["find"]}" role="combobox" aria-expanded="true" aria-controls="found" aria-autocomplete="list" autocomplete="off" spellcheck="false"></label><div id="found" role="listbox" aria-label="{words["components"]}"></div><p class="nothing" role="status" hidden><strong>{words["nothing"]}</strong>{words["nothing_hint"]}</p></dialog>
<dialog id="drawer" aria-label="{words["site"]}"><div class="head"><strong>{words["site"]}</strong><button class="button" type="button" data-close aria-label="{words["close"]}">{icon("close")}</button></div><ul>{menu}</ul></dialog>
</body>
</html>
"""

    def directory(self, lang, current):
        def link(page):
            return f'<li><a href="{PREFIX[lang]}{page.path}"{" aria-current=page" if page is current else ""}>{page.title}</a></li>'

        (_, first), *groups = self.pages[lang]
        out = [f'<ul>{"".join(map(link, first))}</ul>']
        for title, pages in groups:
            out.append(f'<details open{" class=open" if current in pages else ""}><summary>{title}</summary><ul>{"".join(map(link, pages))}</ul></details>')
        return "".join(out)

    def summary(self, lang):
        """llms.txt: what this is, what to know first, and where to read each page."""
        words, other = WORDS[lang], "en" if lang == "zh" else "zh"
        intro = parse(self.readme[lang][None])[0][1]
        lines = [f"# QuireKit GPUI\n\n> {intro}\n"]
        lines.append("\n".join(f"- {self.standalone(rule, lang)}" for rule in self.rules[lang][1]) + "\n")
        for title, pages in self.pages[lang]:
            lines.append(f"## {title}\n")
            for page in pages:
                label = named(page.component, lang) if page.component else ""
                about = words["all_pages"] if page.path == "components/" else page.about
                lines.append(f"- [{f'{page.title} {label}'.strip()}]({self.url(lang, page.path)}): {about}")
            lines.append("")
        lines.append("## Optional\n")
        lines.append(f'- [llms-full.txt]({self.url(lang, "llms-full.txt")}): {words["whole"]}')
        lines.append(f'- [llms.txt]({self.url(other, "llms.txt")}): {words["other_index"]}')
        return "\n".join(lines) + "\n"

    def build(self):
        self.shared()
        if self.gallery:
            self.running()
        for lang, groups in self.pages.items():
            home, pages = PREFIX[lang], [page for _, pages in groups for page in pages]
            whole = []
            for at, page in enumerate(pages):
                near = (pages[at - 1] if at else None, pages[at + 1] if at + 1 < len(pages) else None)
                html, text = self.shell(page, lang, near), self.markdown(page, lang)
                self.write(f"{home}{page.path}index.html", html)
                self.write(f"{home}{page.raw()}", text)
                for name in ("llms.txt", "llm.txt"):
                    self.write(f"{home}{page.path}{name}", text)
                if page.path == "components/getting-started/":
                    self.write(f"{home}index.html", html)
                if page.path != "components/":
                    whole.append(text)
            for name in ("llms.txt", "llm.txt"):
                self.write(home + name, self.summary(lang))
            self.write(f"{home}llms-full.txt", self.summary(lang).split("\n## ")[0] + "\n" + "\n---\n\n".join(whole))
        paths = [page.path for _, pages in self.pages["zh"] for page in pages]
        urls = "".join(
            f'<url><loc>{self.url(lang, path, markdown=False)}</loc>'
            + "".join(f'<xhtml:link rel="alternate" hreflang="{CODE[key]}" href="{self.url(key, path, markdown=False)}"/>' for key in PREFIX)
            + "</url>\n"
            for lang in PREFIX for path in paths
        )
        self.write("/gpui/sitemap.xml", f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n{urls}</urlset>\n')
        self.write("_headers", HEADERS)


GITHUB = '<svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z"/></svg>'

# Only files whose names follow their content are kept for long. Cloudflare joins
# the values of rules that overlap, so the pages rely on its default instead:
# public, max-age=0, must-revalidate.
HEADERS = """/gpui/assets/*
  Cache-Control: public, max-age=31536000, immutable
/gpui/gallery/assets/*
  Cache-Control: public, max-age=31536000, immutable
/gpui/raw/*
  Content-Type: text/markdown; charset=utf-8
/en/gpui/raw/*
  Content-Type: text/markdown; charset=utf-8
/gpui/*.txt
  Content-Type: text/plain; charset=utf-8
/en/gpui/*.txt
  Content-Type: text/plain; charset=utf-8
"""


def plain(text):
    """Plain text of the component data, where line breaks count."""
    return escape(text).replace("\n", "<br>")


def flat(text):
    return text.replace("\n", " ")


def swap(text, names):
    for old, new in names.items():
        if old not in text:
            sys.exit(f"{old} is not mentioned where its name has to change")
        text = text.replace(old, new)
    return text


def anchored(blocks, component):
    """Gives the headings of a guide an address: the text itself in any language."""
    for at, block in enumerate(blocks):
        if block[0] == "heading" and block[2] is None:
            blocks[at] = (*block[:2], re.sub(r"[^\w]+", "-", block[3].lower()).strip("-"), block[3])


# Checks

def gaps(value, at=""):
    """Where the data has no text."""
    if value is None or value == [] or (isinstance(value, str) and not value.strip()):
        return [at]
    items = value.items() if isinstance(value, dict) else enumerate(value) if isinstance(value, list) else ()
    return [gap for key, item in items for gap in gaps(item, f"{at}/{key}")]


def stale(data):
    """Names in the tables above that no component has."""
    names = {page["name"] for group in data["groups"] for page in group["pages"]}
    return ({name for _, _, listed in GROUPS for name in listed.split()} | set(SLUGS)) - names


class Read(HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.links, self.ids, self.code, self.inside = [], [], [], False
        self.feed(text)

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        self.ids += [attributes["id"]] if "id" in attributes else []
        self.links += [attributes[key] for key in ("href", "src", "data-copy", "data-index") if key in attributes]
        if tag == "pre":
            self.inside = True
            self.code.append("")

    def handle_endtag(self, tag):
        self.inside &= tag != "pre"

    def handle_data(self, data):
        if self.inside:
            self.code[-1] += data


def problems(out, address, gallery):
    """Links without a target, anchors used twice, code that differs from the Markdown, files too large to publish."""
    found = [f"{path.relative_to(out)}: {path.stat().st_size} bytes" for path in out.rglob("*") if path.is_file() and path.stat().st_size > LARGEST]
    pages = {path: Read(path.read_text()) for path in out.rglob("*.html") if path != out / "gpui/gallery/index.html"}

    def check(name, link):
        if link.startswith(address + "/"):
            link = link[len(address):]
            # The other editions, when they are on the same host.
            if not link.startswith(tuple(PREFIX.values())):
                return None
        elif "://" in link:
            return None
        address_part, _, anchor = link.partition("#")
        file = address_part.partition("?")[0]
        target = out / file.lstrip("/") if file else out / name
        if file and not file.startswith("/"):
            return f"{name}: not an address from the root: {link}"
        if file.endswith("/"):
            target /= "index.html"
        if target == out / "gpui/gallery/index.html" and not gallery:
            return None
        if not target.is_file() or (anchor and anchor not in pages[target].ids):
            return f"{name}: {link}"

    for path, page in pages.items():
        name = path.relative_to(out)
        found += [f"{name}: twice: #{it}" for it in set(page.ids) if page.ids.count(it) > 1]
        found += [check(name, link) for link in page.links]
        markdown = path.with_name("llms.txt")
        if path.parent.name != "gpui" and re.findall(r"^```\w*\n(.*?)\n```$", markdown.read_text(), re.S | re.M) != page.code:
            found.append(f"{name}: the code differs from {markdown.name}")
    for path in [*out.rglob("*.md"), *out.rglob("*.txt")]:
        if "assets" not in path.parts:
            text = re.sub(r"```.*?\n```|`[^`\n]+`", "", path.read_text(), flags=re.S)
            found += [check(path.relative_to(out), link) for link in re.findall(r"\]\(([^)\s]+)\)", text)]
    return sorted(filter(None, found))


def clear(out):
    """Removes an earlier site, and stops at anything else."""
    if out.exists():
        if other := {path.name for path in out.iterdir()} - {"gpui", "en", "_headers"}:
            sys.exit(f"{out} holds something else: {', '.join(sorted(other))}")
        shutil.rmtree(out)
    out.mkdir(parents=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("data", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--site", required=True, help="address of the host, for canonical links, the sitemap and the Markdown")
    parser.add_argument("--gallery", type=Path, help="the gallery built by scripts/web-gallery.sh, for the working examples")
    parser.add_argument("--source", help="address of the source repository; without it no page links to one")
    parser.add_argument("--readme", type=Path, default=ROOT, help="folder with the two READMEs and docs/images")
    options = parser.parse_args()
    if not re.fullmatch(r"https?://[^/]+/?", options.site):
        sys.exit("--site needs the address of a host, such as https://example.com")
    data = json.loads(options.data.read_text())
    if missing := gaps(data):
        sys.exit("Text is missing:\n" + "\n".join(missing))
    if unknown := stale(data):
        sys.exit("No component has this name: " + ", ".join(sorted(unknown)))
    out = options.out.resolve()
    clear(out)
    site = Site(data, out, options.site, options.readme, options.gallery, options.source)
    site.build()
    if found := problems(out, site.address, options.gallery):
        sys.exit("Not ready to publish:\n" + "\n".join(found))
    for path in sorted(out.rglob("llms*.txt")):
        if path.parent.name == "gpui":
            print(f"{path.relative_to(out)}: {path.stat().st_size / 1024:.0f} KB")
    print(f"{sum(1 for _ in out.rglob('index.html'))} pages in {out}")
