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
    } catch {}
  });
}
