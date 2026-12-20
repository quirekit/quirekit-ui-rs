// Everything here is an addition: the pages read without it.
const { root, lang, index, copied, refused } = document.body.dataset;
const page = document.documentElement;
const find = (query, from = document) => from.querySelector(query);
const all = (query, from = document) => [...from.querySelectorAll(query)];

// Appearance. The other editions on this host keep their choice of colors in the same entry.
const STORE = "quirekit-design-theme";
const night = matchMedia("(prefers-color-scheme: dark)");
const isDark = () => (page.dataset.theme ? page.dataset.theme === "dark" : night.matches);
let frame;
const passTheme = () => frame?.contentWindow.postMessage({ quirekit: "theme", dark: isDark() }, "*");
const stored = () => {
  try { return JSON.parse(localStorage.getItem(STORE)) ?? {}; } catch { return {}; }
};
const appearance = find("#appearance");
const showMode = () => {
  const mode = page.dataset.theme ?? "system";
  appearance.previousElementSibling.dataset.mode = mode;
  for (const item of appearance.children) item.setAttribute("aria-checked", String(item.dataset.mode === mode));
};
const setMode = (mode) => {
  if (mode === "light" || mode === "dark") page.dataset.theme = mode;
  else delete page.dataset.theme;
  showMode();
  passTheme();
};
appearance.addEventListener("click", ({ target }) => {
  const { mode } = target.dataset;
  if (!mode) return;
  // Private windows may refuse to store it.
  try { localStorage.setItem(STORE, JSON.stringify({ primary: "cobalt", neutral: "precision", ...stored(), mode })); } catch {}
  setMode(mode);
});
addEventListener("storage", ({ key }) => { if (key === STORE) setMode(stored().mode); });
night.addEventListener("change", passTheme);
showMode();

// Menus. Without this script their triggers are links.
for (const trigger of all("[data-menu]")) {
  const menu = trigger.nextElementSibling;
  const items = all("a, button", menu);
  const open = (shown) => {
    menu.hidden = !shown;
    trigger.setAttribute("aria-expanded", String(shown));
  };
  trigger.hidden = false;
  trigger.setAttribute("aria-haspopup", "menu");
  if (trigger.tagName === "A") trigger.role = "button";
  items.forEach((item) => { item.tabIndex = -1; });
  open(false);
  trigger.addEventListener("click", (event) => {
    if (event.metaKey || event.ctrlKey) return;
    event.preventDefault();
    open(menu.hidden);
    if (!menu.hidden) (items.find((item) => item.ariaChecked === "true") ?? items[0]).focus();
  });
  trigger.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowDown" && !(event.key === " " && trigger.tagName === "A")) return;
    event.preventDefault();
    trigger.click();
  });
  menu.addEventListener("keydown", (event) => {
    const at = items.indexOf(document.activeElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[event.key];
    if (to !== undefined) {
      event.preventDefault();
      items.at(to % items.length).focus();
    } else if (event.key === "Escape") {
      open(false);
      trigger.focus();
    } else if (event.key === "Tab") open(false);
  });
  menu.addEventListener("click", () => {
    open(false);
    trigger.focus();
  });
  addEventListener("pointerdown", ({ target }) => { if (!trigger.parentElement.contains(target)) open(false); });
  // A press inside the examples only shows here as a lost focus.
  addEventListener("blur", () => open(false));
}

// Copying
const copy = async (text, place) => {
  let done = true;
  try { await navigator.clipboard.writeText(await text); } catch { done = false; }
  const note = document.createElement("span");
  note.role = "status";
  find("[role=status]", place)?.remove();
  place.prepend(note);
  note.textContent = done ? copied : refused;
  setTimeout(() => note.remove(), 1500);
};
for (const button of all(".copy")) {
  button.hidden = false;
  button.addEventListener("click", () => copy(find("code", button.closest(".code")).textContent, button));
}
for (const button of all("[data-copy]")) {
  const trigger = button.closest(".pop").firstElementChild;
  // Fetched when the menu opens, because a browser only lets a page write right after a press.
  let text;
  trigger.addEventListener("click", () => {
    text ??= fetch(button.dataset.copy).then((response) => {
      if (!response.ok) throw new Error(response.status);
      return response.text();
    });
    text.catch(() => { text = undefined; });
  });
  button.addEventListener("click", () => copy(text, trigger));
}

// Working examples. They load when they come into view, one frame to a page.
const stage = find(".stage");
if (stage) {
  const text = find("p", stage);
  const { component, title, waiting, broken } = stage.dataset;
  text.textContent = waiting;
  const fail = () => {
    text.textContent = broken;
    frame?.remove();
    frame = undefined;
  };
  const load = () => {
    if (typeof WebAssembly !== "object") return fail();
    let answered = false;
    frame = document.createElement("iframe");
    frame.title = title;
    // Tab cannot leave a canvas, so it passes by. The examples take the keyboard after a press.
    frame.tabIndex = -1;
    frame.allow = "clipboard-write; clipboard-read";
    frame.src = `${root}gallery/?embed&component=${component}&lang=${lang}&theme=${isDark() ? "dark" : "light"}`;
    addEventListener("message", ({ source, data }) => {
      if (!frame || source !== frame.contentWindow) return;
      answered = true;
      if (data?.quirekit === "ready") {
        stage.classList.add("ready");
        // It may have changed while the frame loaded.
        passTheme();
      } else if (data?.quirekit === "failed") {
        fail();
      } else if (data?.quirekit === "scroll" && Number.isFinite(data.by)) {
        scrollBy({ top: data.by, behavior: "instant" });
      }
    });
    // The program says "loading" before it downloads several megabytes. Silence means that it never ran.
    frame.addEventListener("load", () => setTimeout(() => answered || fail(), 5000));
    stage.append(frame);
  };
  new IntersectionObserver((entries, watch) => {
    if (!entries.some((entry) => entry.isIntersecting)) return;
    watch.disconnect();
    load();
  }).observe(stage);
}

// Dialogs
const dialog = (trigger, box) => {
  trigger.hidden = false;
  trigger.addEventListener("click", () => box.showModal());
  find("[data-close]", box).addEventListener("click", () => box.close());
  box.addEventListener("click", ({ target }) => { if (target === box) box.close(); });
};
const finder = find("#finder");
const drawer = find("#drawer");
dialog(find("#find"), finder);
dialog(find("#more"), drawer);
matchMedia("(min-width: 768px)").addEventListener("change", () => drawer.open && drawer.close());

// Search, over the names and summaries in both languages
const input = find("input", finder);
const list = find("#found");
const nothing = find(".nothing", finder);
let groups;
let at = 0;
const fold = (text) => text.toLowerCase().replace(/[\s-]+/g, "");
const read = async () => {
  const response = await fetch(index);
  if (!response.ok) throw new Error(response.status);
  const both = await response.json();
  const other = both[lang === "zh" ? "en" : "zh"];
  return both[lang].map(([title, pages], g) => [title, pages.map(([name, label, about, address], p) => {
    const [, otherLabel, otherAbout] = other[g][1][p];
    return { name, label, about, address, names: [name, label, otherLabel].filter(Boolean).map(fold), words: [name, label, about, otherLabel, otherAbout].join(" ").toLowerCase() };
  })]);
};
const rank = (entry, query, words) => {
  if (entry.names.includes(query)) return 0;
  if (entry.names.some((it) => it.startsWith(query))) return 1;
  if (entry.names.some((it) => it.includes(query))) return 2;
  return words.every((word) => entry.words.includes(word)) ? 3 : 9;
};
const mark = (next) => {
  const items = all("a", list);
  if (!items.length) return input.removeAttribute("aria-activedescendant");
  at = (next + items.length) % items.length;
  items.forEach((item, i) => item.setAttribute("aria-selected", String(i === at)));
  items[at].scrollIntoView({ block: "nearest" });
  input.setAttribute("aria-activedescendant", items[at].id);
};
const make = (tag, text) => Object.assign(document.createElement(tag), { textContent: text });
const option = (entry, i) => {
  const link = make("a", "");
  link.id = `found-${i}`;
  link.role = "option";
  link.href = entry.address;
  link.tabIndex = -1;
  link.append(make("strong", entry.name), make("span", lang === "zh" && entry.label !== entry.name ? entry.label : ""), make("small", entry.about));
  return link;
};
const show = async () => {
  groups ??= read();
  let known;
  try { known = await groups; } catch { groups = undefined; return; }
  const words = input.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const query = fold(input.value);
  if (words.length) {
    const found = known.flatMap(([, pages]) => pages).map((entry) => [rank(entry, query, words), entry]).filter(([order]) => order < 9).sort(([a], [b]) => a - b);
    list.replaceChildren(...found.map(([, entry], i) => option(entry, i)));
  } else {
    let count = 0;
    list.replaceChildren(...known.flatMap(([title, pages]) => [make("p", title), ...pages.map((entry) => option(entry, count++))]));
  }
  list.hidden = !list.children.length;
  nothing.hidden = !list.hidden;
  list.scrollTop = 0;
  mark(0);
};
input.addEventListener("input", show);
find("#find").addEventListener("click", () => {
  input.value = "";
  input.focus();
  show();
});
input.addEventListener("keydown", (event) => {
  if (event.isComposing) return;
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    mark(at + (event.key === "ArrowDown" ? 1 : -1));
  } else if (event.key === "Enter") {
    event.preventDefault();
    find("[aria-selected=true]", list)?.click();
  }
});
addEventListener("keydown", (event) => {
  if (event.isComposing || event.altKey || event.target.closest?.("input, textarea, select, [contenteditable]")) return;
  const slash = event.key === "/" && !event.metaKey && !event.ctrlKey;
  const letter = event.key.toLowerCase() === "k" && (event.metaKey || event.ctrlKey);
  if ((!slash && !letter) || find("dialog[open]")) return;
  event.preventDefault();
  find("#find").click();
});

// The list of components
const filter = find(".finder input");
if (filter) {
  filter.parentElement.hidden = false;
  const sections = all(".group");
  const narrow = () => {
    const words = filter.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
    let left = 0;
    for (const section of sections) {
      const items = all("li", section);
      for (const item of items) item.hidden = !words.every((word) => item.dataset.words.includes(word));
      const shown = items.filter((item) => !item.hidden).length;
      find("h3 span", section).textContent = shown;
      section.hidden = !shown;
      left += shown;
    }
    find("article > .nothing").hidden = left > 0;
  };
  filter.addEventListener("input", narrow);
  // The browser may bring back what was typed.
  narrow();
}

// The directory, as a list to choose from on narrow screens
const directory = find(".directory");
const current = find("[aria-current]", directory);
const quick = find(".quick");
const select = document.createElement("select");
const choice = (link) => new Option(link.textContent, link.href, link === current, link === current);
for (const part of directory.children) {
  if (part.tagName === "UL") select.append(...all("a", part).map(choice));
  if (part.tagName !== "DETAILS") continue;
  const group = document.createElement("optgroup");
  group.label = find("summary", part).textContent;
  group.append(...all("a", part).map(choice));
  select.append(group);
}
const label = document.createElement("label");
select.setAttribute("aria-label", quick.textContent);
label.append(select);
quick.replaceChildren(make("span", quick.textContent), label);
select.addEventListener("change", () => { location.href = select.value; });
addEventListener("pageshow", () => { select.value = current?.href; });

// Where the reader is
if (current) directory.scrollTop = current.offsetTop - directory.clientHeight / 2;
const links = new Map(all(".here a").map((link) => [decodeURIComponent(link.hash.slice(1)), link]));
if (links.size) {
  const headings = [...links.keys()].map((id) => document.getElementById(id));
  const follow = () => {
    const atEnd = innerHeight + scrollY >= page.scrollHeight - 2;
    const passed = (atEnd && scrollY > 0 ? headings : headings.filter((it) => it.getBoundingClientRect().top < 120)).at(-1) ?? headings[0];
    for (const [id, link] of links) {
      if (id === passed.id) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    }
  };
  addEventListener("scroll", follow, { passive: true });
  follow();
}
