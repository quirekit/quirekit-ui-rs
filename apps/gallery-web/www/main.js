// Options in the address: ?lang=en or ?lang=zh, and ?sample for the title sample.
import init, { start } from "./gallery.js";

const asked = new URLSearchParams(location.search);
const english = !(asked.get("lang") ?? navigator.language).toLowerCase().startsWith("zh");
const status = document.getElementById("status");
document.documentElement.lang = english ? "en" : "zh-CN";
status.textContent = english ? "Loading the components…" : "正在载入组件…";

const bytes = async (name) => {
  const response = await fetch(name);
  if (!response.ok) throw new Error(`${name}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
};

try {
  const fonts = ["NotoSansSC-Regular", "NotoSansSC-Medium", "NotoSansSC-SemiBold", "DejaVuSansMono"];
  const [loaded] = await Promise.all([Promise.all(fonts.map((name) => bytes(`fonts/${name}.ttf`))), init()]);
  // The canvas arrives once the graphics are ready.
  new MutationObserver((_, watch) => {
    if (!document.querySelector("canvas")) return;
    watch.disconnect();
    requestAnimationFrame(() => status.remove());
  }).observe(document.body, { childList: true });
  start(loaded, !asked.has("sample"), english);
} catch (error) {
  console.error(error);
  status.textContent = english ? "The gallery could not be loaded. Please reload the page." : "组件目录没能载入，请刷新页面。";
}
