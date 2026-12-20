// Options in the address:
//   ?lang=en or ?lang=zh    the language, otherwise that of the browser
//   ?theme=dark or light    otherwise that of the system
//   ?component=Button       opens the page of a component
//   ?embed                  only its examples, for a frame in another document
//   ?sample                 the title sample in place of the components
//
// A frame tells the document around it { quirekit: "loading" } at once, then "ready" or "failed",
// and { quirekit: "scroll", by }, and follows { quirekit: "theme", dark }.
const asked = new URLSearchParams(location.search);
const english = !(asked.get("lang") ?? navigator.language).toLowerCase().startsWith("zh");
const embed = asked.has("embed");
const theme = asked.get("theme");
const status = document.getElementById("status");
document.documentElement.lang = english ? "en" : "zh-CN";
if (theme) document.documentElement.style.colorScheme = theme;
if (!embed) status.textContent = english ? "Loading the components…" : "正在载入组件…";

const tell = (message) => {
  if (parent !== window) parent.postMessage(message, "*");
};
tell({ quirekit: "loading" });
globalThis.scrollOuterPage = (by) => tell({ quirekit: "scroll", by });

// A frame leaves the keyboard to the document around it until it is pressed.
if (embed) {
  const { focus } = HTMLElement.prototype;
  HTMLElement.prototype.focus = () => {};
  addEventListener("pointerdown", () => { HTMLElement.prototype.focus = focus; }, { capture: true, once: true });

  // The frame moves under a finger that scrolls the document around it, so measure on the screen.
  const touches = new Map();
  const steady = (event) => {
    if (event.pointerType !== "touch") return;
    if (event.type === "pointerdown") touches.set(event.pointerId, { screen: event.screenY, inside: event.offsetY });
    const start = touches.get(event.pointerId);
    if (!start) return;
    const value = start.inside + event.screenY - start.screen;
    Object.defineProperties(event, { offsetY: { value }, clientY: { value } });
    if (event.type === "pointerup" || event.type === "pointercancel") touches.delete(event.pointerId);
  };
  for (const name of ["pointerdown", "pointermove", "pointerup", "pointercancel"]) addEventListener(name, steady, { capture: true });
}

const fail = (error) => {
  if (error) console.error(error);
  if (!status.isConnected) return;
  status.textContent = english ? "The components could not be loaded. Please reload the page." : "组件没能载入，请刷新页面。";
  tell({ quirekit: "failed" });
};
// A browser without WebGPU and WebGL fails after the program has started.
addEventListener("error", (event) => fail(event.error));
addEventListener("unhandledrejection", (event) => fail(event.reason));

const bytes = async (name) => {
  const response = await fetch(name);
  if (!response.ok) throw new Error(`${name}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
};

try {
  const fonts = ["fonts/NotoSansSC-Regular.ttf", "fonts/NotoSansSC-Medium.ttf", "fonts/NotoSansSC-SemiBold.ttf", "fonts/DejaVuSansMono.ttf"];
  const { default: init, start, appearance } = await import("./gallery.js");
  const [loaded] = await Promise.all([Promise.all(fonts.map(bytes)), init()]);
  // The canvas arrives once the graphics are ready.
  new MutationObserver((_, watch) => {
    if (!document.querySelector("canvas")) return;
    watch.disconnect();
    requestAnimationFrame(() => {
      status.remove();
      tell({ quirekit: "ready" });
    });
  }).observe(document.body, { childList: true });
  addEventListener("message", ({ source, data }) => {
    if (source === parent && data?.quirekit === "theme") appearance(data.dark === true);
  });
  const dark = theme ? theme === "dark" : undefined;
  start(loaded, !asked.has("sample"), english, dark, asked.get("component") ?? undefined, embed);
} catch (error) {
  fail(error);
}
