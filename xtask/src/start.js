(() => {
  const page = document.documentElement;
  // Storage can be blocked, which throws.
  const attempt = (use) => {
    try {
      return use();
    } catch {
      return null;
    }
  };
  const kept = (key) => attempt(() => localStorage.getItem(key));
  const lang = kept("statlab.lang");
  if (lang === "es" || (lang !== "en" && navigator.language.toLowerCase().startsWith("es"))) page.lang = "es";
  const preferences = attempt(() => JSON.parse(kept("statlab.preferences")));
  // The theme and text size chosen, as `bars.rs` sets them once it runs.
  const { theme, textSize } = preferences ?? {};
  if ([115, 130].includes(textSize)) page.style.zoom = `${textSize}%`;
  if (theme === "dark" || theme === "light") {
    page.style.colorScheme = theme;
    for (const sheet of document.styleSheets) {
      try {
        for (const rule of sheet.cssRules) {
          if (!rule.media?.mediaText.includes("prefers-color-scheme: dark")) continue;
          rule.statlabDark = true;
          rule.media.mediaText = theme === "dark" ? "all" : "not all";
        }
      } catch {}
    }
  }
  const opening = new URLSearchParams(location.search).has("open");
  if (opening || preferences?.welcome === false || !window.HTMLDialogElement) page.classList.add("no-welcome");

  const ready = new Promise((done) => {
    if (document.readyState === "loading") addEventListener("DOMContentLoaded", done, { once: true });
    else done();
  });
  // The module's file is fetched at once, and starts when `after` allows.
  const load = async (glue, wasm, after, again) => {
    const file = fetch(wasm);
    file.catch(() => {});
    const { default: init } = await import(again ? `${glue}?again=${again}` : glue);
    await after;
    await init({ module_or_path: file });
  };
  const first = opening ? ready : load("FIRST_GLUE", "FIRST_WASM", ready).catch((error) => console.warn(error));
  const failed = () => {
    if (window.statlabFirst) window.statlabFirst.failed?.();
    else document.getElementById("start-failure").hidden = false;
  };
  // The interface that stops on a bug of its own before it is drawn says nothing itself.
  addEventListener("error", (event) => {
    if (event.error instanceof WebAssembly.RuntimeError && page.dataset.statlab !== "ready") failed();
  });
  const whole = async (again) => {
    // Where the app is saved for use offline nothing waits for the network; else the first screen goes first.
    if (!navigator.serviceWorker?.controller) await first;
    try {
      await load("INTERFACE_GLUE", "INTERFACE_WASM", first, again);
      document.getElementById("start-failure").hidden = true;
      attempt(() => sessionStorage.removeItem("statlab.reloaded"));
    } catch (error) {
      console.warn(error);
      failed();
      // A newer StatLab may have replaced this page's files: the page asks for its own again, once.
      const stale = again === 3 && navigator.onLine && attempt(() => !sessionStorage.getItem("statlab.reloaded"));
      if (stale && attempt(() => (sessionStorage.setItem("statlab.reloaded", "1"), true))) return location.reload();
      const retry = () => {
        clearTimeout(timer);
        removeEventListener("online", retry);
        whole(again + 1);
      };
      const timer = setTimeout(retry, 5000);
      addEventListener("online", retry);
    }
  };
  whole(0);
})();
