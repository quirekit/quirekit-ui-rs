// Everything here is an addition: the pages read without it.
const { root, home, lang, copy, copied, refused, nothing } = document.body.dataset;
const page = document.documentElement;

// Theme
const night = matchMedia("(prefers-color-scheme: dark)");
const isDark = () => (page.dataset.theme ? page.dataset.theme === "dark" : night.matches);
let frame;
const passTheme = () => frame?.contentWindow.postMessage({ quirekit: "theme", dark: isDark() }, "*");
const appearance = document.querySelector(".appearance");
appearance.hidden = false;
appearance.addEventListener("click", () => {
  page.dataset.theme = isDark() ? "light" : "dark";
  // Private windows may refuse to store it.
  try { localStorage.setItem("theme", page.dataset.theme); } catch {}
  passTheme();
});
night.addEventListener("change", passTheme);

// Code
for (const block of document.querySelectorAll(".code")) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = copy;
  button.setAttribute("aria-live", "polite");
  let wait;
  button.addEventListener("click", async () => {
    let done = true;
    try { await navigator.clipboard.writeText(block.querySelector("code").textContent); } catch { done = false; }
    button.textContent = done ? copied : refused;
    clearTimeout(wait);
    wait = setTimeout(() => { button.textContent = copy; }, 1500);
  });
  block.append(button);
}

// Working examples. They load when they come into view, one frame to a page.
const stage = document.querySelector(".stage");
if (stage) {
  const text = stage.querySelector("p");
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
    const theme = isDark() ? "dark" : "light";
    frame.src = `${root}gallery/index.html?embed&component=${component}&lang=${lang}&theme=${theme}`;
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
    frame.addEventListener("load", () => setTimeout(() => answered || fail(), 1000));
    stage.append(frame);
  };
  new IntersectionObserver((entries, watch) => {
    if (!entries.some((entry) => entry.isIntersecting)) return;
    watch.disconnect();
    load();
  }).observe(stage);
}

// Search, over the names and summaries in both languages
const search = document.querySelector(".search");
const input = search.querySelector("input");
const list = search.querySelector("ul");
search.hidden = false;
let index;
let at = 0;
const fold = (text) => text.toLowerCase().replace(/[\s-]+/g, "");
const rank = (entry, query, words) => {
  const name = fold(entry.name);
  const labels = [entry.label.zh, entry.label.en].map(fold);
  if (name === query || labels.includes(query)) return 0;
  if (name.startsWith(query) || labels.some((it) => it.startsWith(query))) return 1;
  if (name.includes(query) || labels.some((it) => it.includes(query))) return 2;
  const all = [entry.name, entry.label.zh, entry.label.en, entry.summary.zh, entry.summary.en].join(" ").toLowerCase();
  return words.every((word) => all.includes(word)) ? 3 : 9;
};
const close = () => {
  list.hidden = true;
  input.setAttribute("aria-expanded", "false");
  input.removeAttribute("aria-activedescendant");
};
const mark = (next) => {
  const items = [...list.querySelectorAll("[role=option]")];
  if (!items.length) return input.removeAttribute("aria-activedescendant");
  at = (next + items.length) % items.length;
  items.forEach((item, i) => item.setAttribute("aria-selected", String(i === at)));
  items[at].scrollIntoView({ block: "nearest" });
  input.setAttribute("aria-activedescendant", items[at].id);
};
const show = async () => {
  index ??= fetch(`${root}search.json`).then((response) => response.json());
  let entries;
  try { entries = await index; } catch { index = undefined; return; }
  const words = input.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
  if (!words.length) return close();
  const query = fold(input.value);
  const found = entries
    .map((entry) => [rank(entry, query, words), entry])
    .filter(([order]) => order < 9)
    .sort(([a], [b]) => a - b)
    .slice(0, 20);
  list.replaceChildren(...found.map(([, entry], i) => {
    const item = document.createElement("li");
    item.id = `found-${i}`;
    item.role = "option";
    const link = document.createElement("a");
    link.href = home + entry.path;
    link.tabIndex = -1;
    const label = document.createElement("span");
    label.textContent = fold(entry.label[lang]) === fold(entry.name) ? "" : entry.label[lang];
    const summary = document.createElement("small");
    summary.textContent = entry.summary[lang];
    link.append(entry.name, label, summary);
    item.append(link);
    return item;
  }));
  if (!found.length) {
    const item = document.createElement("li");
    item.className = "nothing";
    item.textContent = nothing;
    list.append(item);
  }
  list.hidden = false;
  input.setAttribute("aria-expanded", "true");
  mark(0);
};
input.addEventListener("input", show);
input.addEventListener("focus", show);
input.addEventListener("keydown", (event) => {
  if (event.isComposing) return;
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    mark(at + (event.key === "ArrowDown" ? 1 : -1));
  } else if (event.key === "Enter" && !list.hidden) {
    list.querySelector("[aria-selected=true] a")?.click();
  } else if (event.key === "Escape") {
    close();
  }
});
search.addEventListener("focusout", (event) => { if (!search.contains(event.relatedTarget)) close(); });
// A press on a result must not take the focus, which would close the list first.
list.addEventListener("mousedown", (event) => event.preventDefault());
addEventListener("keydown", (event) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
    event.preventDefault();
    input.focus();
    input.select();
  }
});

// Where the reader is
const directory = document.querySelector(".directory");
const current = directory?.querySelector("[aria-current]");
if (current) directory.scrollTop = current.offsetTop - directory.clientHeight / 2;
const links = new Map([...document.querySelectorAll(".here a")].map((link) => [link.hash.slice(1), link]));
if (links.size) {
  const headings = [...links.keys()].map((id) => document.getElementById(id));
  const follow = () => {
    const passed = headings.filter((it) => it.getBoundingClientRect().top < 120).at(-1) ?? headings[0];
    for (const [id, link] of links) {
      if (id === passed.id) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    }
  };
  addEventListener("scroll", follow, { passive: true });
  follow();
}
