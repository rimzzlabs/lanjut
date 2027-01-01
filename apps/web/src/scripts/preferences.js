// Runs inline in <head>, before the first paint, so the static HTML shows the
// saved preferences instead of the defaults. Keep it small and dependency free.
// The storage keys match next-themes, library-memory.ts, and the sidebar,
// motion, library view, and Developer mode stores.
(() => {
  const root = document.documentElement;

  const read = (key) => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  };

  // The state that zustand's persist saved, or an empty one.
  const readState = (key) => {
    try {
      return JSON.parse(read(key)).state ?? {};
    } catch {
      return {};
    }
  };

  // Theme: a stored choice wins, otherwise follow the system.
  const theme = read("theme") ?? "system";
  const systemDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const dark = theme === "dark" || (theme === "system" && systemDark);
  root.classList.remove("light", "dark");
  root.classList.add(dark ? "dark" : "light");
  root.style.colorScheme = dark ? "dark" : "light";

  // Sidebar: the store starts from this attribute, and globals.css takes the
  // widths of the icon rail from it.
  const collapsed = read("lanjut:sidebar-state") === "collapsed";
  root.dataset.sidebar = collapsed ? "collapsed" : "expanded";

  // A static shell holds the sidebar expanded. The icon rail is CSS on two
  // attributes of the sidebar, so a saved collapsed state sets them as the
  // parser adds the sidebar, before the first paint.
  if (collapsed) {
    const expanded =
      '[data-static-shell] [data-slot="sidebar"][data-state="expanded"]';
    const observer = new MutationObserver(() => {
      for (const sidebar of document.querySelectorAll(expanded)) {
        sidebar.dataset.state = "collapsed";
        sidebar.dataset.collapsible = "icon";
      }
    });
    observer.observe(root, { childList: true, subtree: true });
    document.addEventListener("DOMContentLoaded", () => observer.disconnect());
  }

  // Sidebar width: the clamp of the sidebar wrapper reads it from <html>.
  const width = Number.parseFloat(read("lanjut:sidebar-width") ?? "");
  if (width > 0) root.style.setProperty("--sidebar-pick", `${width}px`);

  // Library: globals.css opens it on the loading state that fits, 0 for empty.
  const recent = read("lanjut:recent-rows") ?? "";
  if (/^[0-6]$/.test(recent)) root.dataset.recent = recent;

  // Library view: the static shell holds the grid and the list, and globals.css
  // shows the grid without this mark.
  if (readState("lanjut:library-view").view === "list") {
    root.dataset.libraryView = "list";
  }

  // Developer mode: the static shell holds the Form/Code switch, and globals.css
  // hides it without this mark.
  if (readState("lanjut:developer-mode").enabled === true) {
    root.dataset.developerMode = "";
  }

  // One file answers /workspace, /workspace/<id>, and the cover letters under
  // it. It holds a static shell for each, and globals.css shows the one for this
  // address. /workspace/<id>/letter leads to a letter, so it shows that shell.
  const address =
    /\/workspace(\/[^/]+)?(\/letter)?(\/[^/]+)?\/?$/.exec(
      window.location.pathname,
    ) ?? [];
  const views = ["library", "editor", "letter", "letter"];
  root.dataset.workspace = views[address.slice(1).filter(Boolean).length];

  // The template page opens on the gallery, and on a preview once a preset is
  // in the address. globals.css shows the static shell for that view.
  if (new URLSearchParams(window.location.search).has("template")) {
    root.dataset.templateOpen = "";
  }

  // Motion: "system" follows prefers-reduced-motion.
  const motionQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
  const applyMotion = () => {
    const { setting } = readState("lanjut:motion");
    const reduce =
      setting === "off" || (setting !== "on" && motionQuery.matches);
    root.dataset.motion = reduce ? "reduce" : "full";
  };
  applyMotion();
  motionQuery.addEventListener("change", applyMotion);
})();
