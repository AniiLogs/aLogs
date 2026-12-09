// The updating window (main.rs --update-splash): shows which build is going in and follows the steps main.rs sends
// ("update-step": installing, starting, failed). Nothing to click; it closes itself.
// (after the window's text is in: i18n.js)
window.alogsI18n.ready.then(() => {
  const { t } = window.alogsI18n;
  const to = new URLSearchParams(location.search).get("to");
  if (to) document.querySelector("[data-to]").textContent = t("updater.updating.to", { version: to });
  const step = document.querySelector("[data-step]");
  // the installer gives no progress, so the bars cycle until it's done, then fill
  const loader = window.AlogsLoader?.create(document.querySelector("[data-loader]")).loop();
  const steps = {
    installing: t("updater.step.updating.installing"),
    starting: t("updater.step.starting"),
    failed: t("updater.step.updating.failed"),
  };
  window.__TAURI__?.event?.listen("update-step", (event) => {
    step.textContent = steps[event.payload] || steps.installing;
    document.body.classList.toggle("failed", event.payload === "failed");
    document.body.classList.toggle("done", event.payload === "starting");
    if (event.payload === "starting") loader?.set({ done: 1 });
    else if (event.payload === "failed") loader?.set({ section: 0, total: 0, active: false });
  });
});
