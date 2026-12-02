// Runs before the first paint so the window never flashes the wrong theme.
// It must stay a plain blocking script outside the bundle, and it mirrors resolveTheme()
// in src/state/theme.ts, which applies the same rule once the app is running.
(function () {
  var setting = "system";
  try {
    setting = localStorage.getItem("tinteiro.theme") || "system";
  } catch (_error) {
    // Storage can be unavailable; fall back to following the system.
  }
  var dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  var theme = setting === "light" || setting === "dark" ? setting : dark ? "dark" : "light";
  document.documentElement.dataset.theme = theme;
})();
