/** The theme switch in every page's nav: sun the light palette (`:root.light`, index.css), moon the dark one. Kept
 *  in localStorage, which each page's first script reads before the first paint. */
export function wireThemeToggle(): void {
  const toggle = document.getElementById("themeToggle");
  if (!toggle) return;
  const root = document.documentElement;
  toggle.setAttribute("aria-checked", String(root.classList.contains("light")));
  toggle.addEventListener("click", () => {
    const light = root.classList.toggle("light");
    toggle.setAttribute("aria-checked", String(light));
    try {
      localStorage.setItem("wuwa.theme", light ? "light" : "dark");
    } catch {
      // no storage: the switch holds for this page only
    }
  });
}
