// Cards side by side where the window has room for them (app.css, .flow): each card takes the next free place, under the
// shortest column, so cards of different heights leave no holes between them. A page's text, tabs and notices keep the
// whole width. The order stays the page's own, so the keyboard and a screen reader go through it as before.
(() => {
  const GAP = 16;
  const NARROWEST = 440;   // a card narrower than this is hard to read
  const PAGES = ".page-wide .dps-panel, [data-perf-menu], [data-page-body='sanctum'] .tab-body";
  const shown = (el) => el.getClientRects().length > 0;
  let asked = 0;
  const sizes = new ResizeObserver(() => soon());
  const seen = new WeakSet();
  const watch = (el) => { if (!seen.has(el)) { seen.add(el); sizes.observe(el); } };

  function lay(panel) {
    watch(panel);
    const wide = panel.clientWidth;
    if (!wide) return;   // on a page that isn't open: laid out when it is
    const cards = [...panel.children].filter((el) => el.matches(".group") && shown(el));
    const columns = Math.min(3, cards.length, Math.floor((wide + GAP) / (NARROWEST + GAP)));
    const flows = columns > 1;
    panel.classList.toggle("flow", flows);
    panel.style.setProperty("--columns", String(Math.max(1, columns)));
    // a card with full-width parts right before and after it has no neighbour: it takes the whole width too
    const row = [...panel.children].filter(shown);
    row.forEach((el, i) => { if (el.matches(".group")) el.classList.toggle("alone", !row[i - 1]?.matches(".group") && !row[i + 1]?.matches(".group")); });
    // one card alone: its switches go two by two instead, so no line of text runs across the whole window
    for (const card of panel.children) {
      if (card.matches(".group")) card.classList.toggle("split", !flows && cards.length === 1 && wide >= 2 * NARROWEST + GAP && card.querySelectorAll(":scope > .toggle").length > 2);
    }
    for (const el of panel.children) {
      watch(el);
      if (!flows) { el.style.gridRowEnd = ""; continue; }
      if (!shown(el)) continue;
      const style = getComputedStyle(el);
      const high = el.getBoundingClientRect().height + parseFloat(style.marginTop) + parseFloat(style.marginBottom);
      const span = `span ${Math.max(1, Math.ceil(high))}`;
      if (el.style.gridRowEnd !== span) el.style.gridRowEnd = span;
    }
  }
  function layAll() { asked = 0; for (const panel of document.querySelectorAll(PAGES)) lay(panel); }
  function soon() { if (!asked) asked = requestAnimationFrame(layAll); }
  // pages that are filled in later (Sanctum Helper's tabs, a plug-in's settings) or shown and hidden
  new MutationObserver(soon).observe(document.querySelector("main"), { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "hidden"] });
  soon();
})();
