// The sidebar in the player's own order (General Settings › Themes › Sidebar; owner, 29 Dec 2026: "drag and drop
// positioning of each app tab"). Saved as app.nav_order, a list of page names; empty: aLogs' own order. A plug-in that is
// off or gone keeps its place in the list, and an entry the list doesn't know yet (a new plug-in, a new page) comes right
// after the entry it follows in aLogs' own order.
// When the window is too low for all entries, those from the first plug-in to the last scroll and the ones above and below
// them stay; with no room for two plug-ins between them, all entries scroll. The foot with the update, what aLogs is doing
// and the account always shows (owner, 30 Dec 2026: "the bottom section should always be shown and we should be able to
// scroll plug-ins", without a scroll bar).
(() => {
  const nav = document.querySelector(".nav");
  const list = document.querySelector("[data-nav-order]");
  const reset = document.querySelector("[data-nav-order-reset]");
  const { t } = window.alogsI18n;
  const foot = nav.querySelector(".nav-foot"), brand = nav.querySelector(".brand"), frame = nav.querySelector("[data-nav-scroll]");
  const parts = ["top", "plugins", "bottom"].map((part) => nav.querySelector(`[data-nav-part="${part}"]`));
  const plugins = parts[1];   // the part that scrolls
  const entries = () => [...nav.querySelectorAll("button[data-page]")];
  const entry = (page) => entries().find((b) => b.dataset.page === page);
  const usual = entries().map((b) => b.dataset.page);   // aLogs' own order: index.html's, plug-ins just above AniiLogs
  let saved = [];
  let save = () => {}, moved = () => {};
  let drag = null;

  function whole() {
    const order = [...saved];
    usual.forEach((page, i) => {
      if (!order.includes(page)) order.splice(i ? order.indexOf(usual[i - 1]) + 1 : 0, 0, page);
    });
    return order;
  }
  // how high the plug-ins can be while these entries stay in sight
  function room(stay) {
    if (!nav.clientHeight) return Infinity;   // (minimized)
    const px = (el, what) => parseFloat(getComputedStyle(el)[what]) || 0, gap = px(nav, "rowGap");
    const rest = px(nav, "paddingTop") + brand.offsetHeight + px(brand, "marginBottom") + foot.offsetHeight + px(nav, "paddingBottom") + 4 * gap;
    return nav.clientHeight - rest - stay.reduce((sum, b) => sum + (b.offsetHeight && b.offsetHeight + gap), 0);
  }
  // the entries above the first plug-in shown, those that scroll, and those below the last one; with no room for two
  // plug-ins between them, all of them scroll
  const LEAST = 108;
  function split(want) {
    const plugin = want.map((b) => !b.hidden && Boolean(b.querySelector("[data-nav-switch], [data-nav-light]")));
    const first = plugin.indexOf(true), last = plugin.lastIndexOf(true);
    if (first < 0 || room(want.filter((b, i) => i < first || i > last)) < LEAST) return [[], want, []];
    return [want.slice(0, first), want.slice(first, last + 1), want.slice(last + 1)];
  }
  function lay(order) {
    const now = entries();
    const known = order.map((page) => now.find((b) => b.dataset.page === page)).filter(Boolean);
    const want = [...known, ...now.filter((b) => !known.includes(b))];
    const laid = split(want);
    if (laid.some((part, i) => part.length !== parts[i].children.length || part.some((b, k) => b !== parts[i].children[k]))) {
      const focused = document.activeElement, at = plugins.scrollTop;
      laid.forEach((part, i) => parts[i].replaceChildren(...part));
      plugins.scrollTop = at;
      if (nav.contains(focused)) focused.focus({ preventScroll: true });
      if (want.some((b, i) => b !== now[i])) moved();
    }
    more();
  }

  // more above, more below: the faded edges and their arrows (app.css)
  function more() {
    const below = plugins.scrollHeight - plugins.clientHeight - plugins.scrollTop;
    const ways = [plugins.scrollTop > 1 && "up", below > 1 && "down"].filter(Boolean).join(" ");
    if (frame.dataset.more !== ways) frame.dataset.more = ways;
  }
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  let goal = null, arrived;   // where the plug-ins are moving to: a second push goes on from there
  function roll(by) {
    goal = Math.max(0, Math.min(plugins.scrollHeight - plugins.clientHeight, (goal ?? plugins.scrollTop) + by));
    plugins.scrollTo({ top: goal, behavior: calm.matches ? "instant" : "smooth" });
    clearTimeout(arrived);
    arrived = setTimeout(() => { goal = null; }, 500);
  }
  plugins.addEventListener("scroll", more, { passive: true });
  // An arrow goes on by one screenful. Used up to the end it stays until the mouse leaves it: gone at once, the next click
  // would open the plug-in under it.
  for (const b of nav.querySelectorAll("[data-nav-more]")) {
    let held;
    const release = () => b.classList.remove("is-held");
    b.addEventListener("mousedown", (event) => event.preventDefault());   // (the keyboard's place stays where it was)
    b.addEventListener("click", (event) => {
      clearTimeout(held);
      b.classList.add("is-held");
      if (event.pointerType !== "mouse") held = setTimeout(release, 1000);   // (a finger has left it by now)
      roll((b.dataset.navMore === "up" ? -1 : 1) * Math.max(54, plugins.clientHeight - 116));
    });
    b.addEventListener("pointerleave", (event) => { if (event.pointerType === "mouse") release(); });
  }
  // the wheel anywhere on the sidebar turns them, as it did when all of it scrolled
  let clicked = null;   // the entry clicked last, until the player turns the list
  nav.addEventListener("wheel", (event) => {
    if (event.ctrlKey) return;
    clicked = null;
    if (plugins.contains(event.target)) { goal = null; return; }   // (that part turns by itself)
    roll(event.deltaY * (event.deltaMode === 1 ? 33 : event.deltaMode === 2 ? plugins.clientHeight : 1));
  }, { passive: true });
  // the entry of the page just opened (here, or from a tile on the Dashboard) shows whole
  function bring(b) {
    if (!b || !plugins.contains(b)) return;
    goal = null;
    b.scrollIntoView({ block: "nearest", behavior: calm.matches ? "instant" : "smooth" });
  }
  nav.addEventListener("click", (event) => bring(event.target.closest("button[data-page]")));
  // ... and the second half of a double click doesn't hit what has moved under the mouse meanwhile
  plugins.addEventListener("click", (event) => {
    const b = event.target.closest("button[data-page]");
    if (event.detail > 1 && clicked && b !== clicked) event.stopPropagation();
    else clicked = b;
  }, true);
  // plug-ins' own names, without the version line under them
  const nameOf = (b) => ((b.querySelector("span") || b).firstChild?.data || "").trim();

  const rows = () => [...list.children];
  function row(page, name) {
    const node = document.createElement("div");
    node.className = "nav-order-row";
    node.dataset.navRow = page;
    node.setAttribute("role", "listitem");
    const grip = Object.assign(document.createElement("span"), { className: "nav-order-grip" });
    grip.setAttribute("aria-hidden", "true");
    node.append(grip, Object.assign(document.createElement("span"), { className: "nav-order-name", textContent: name }));
    for (const [step, sign, label] of [[-1, "↑", t("themes.sidebar.up", { name })], [1, "↓", t("themes.sidebar.down", { name })]]) {
      const b = Object.assign(document.createElement("button"), { type: "button", textContent: sign, title: label });
      b.setAttribute("aria-label", label);
      b.dataset.step = step;
      b.addEventListener("click", () => {
        const all = rows(), to = all[all.indexOf(node) + step];
        if (!to) return;
        if (step < 0) to.before(node); else to.after(node);
        ends();
        (b.disabled ? node.querySelector("button:not(:disabled)") : b)?.focus();
        keep(node);
      });
      node.append(b);
    }
    node.addEventListener("pointerdown", (event) => { if (event.button === 0 && !event.target.closest("button")) start(node, event); });
    return node;
  }
  // the first can't go up, the last can't go down
  function ends() {
    rows().forEach((node, i, all) => {
      node.querySelector('[data-step="-1"]').disabled = !i;
      node.querySelector('[data-step="1"]').disabled = i === all.length - 1;
    });
    reset.disabled = !saved.length;
  }
  // The whole order with this row's entry where the row is now. Only that one moves: the entries that aren't shown (a
  // plug-in that is off) stay where they were.
  function fromRows(node) {
    const order = whole(), shown = rows().map((x) => x.dataset.navRow);
    if (order.filter((page) => shown.includes(page)).join() === shown.join()) return order;
    const page = node.dataset.navRow, at = shown.indexOf(page);
    order.splice(order.indexOf(page), 1);
    order.splice(at ? order.indexOf(shown[at - 1]) + 1 : order.indexOf(shown[1]), 0, page);
    return order;
  }
  function keep(node) {
    const order = fromRows(node);
    if (order.join() === whole().join()) return;
    saved = order;
    lay(saved);
    bring(entry(node.dataset.navRow));
    ends();
    save(saved);
  }

  // The row follows the mouse; the others step aside. Only the others are moved in the page: a row taken out of it, even
  // for a moment, would lose the mouse.
  function start(node, event) {
    if (drag) return;
    drag = { node, id: event.pointerId, grab: event.clientY - node.getBoundingClientRect().top, y: event.clientY };
    node.setPointerCapture(event.pointerId);
    node.classList.add("is-dragged");
    event.preventDefault();
  }
  function follow() {
    const { node, grab, y } = drag;
    node.style.transform = "";
    const height = node.offsetHeight;
    for (;;) {
      const top = y - grab;
      const before = node.previousElementSibling, after = node.nextElementSibling;
      const middle = (x) => { const r = x.getBoundingClientRect(); return r.top + r.height / 2; };
      if (before && top < middle(before)) node.after(before);
      else if (after && top + height > middle(after)) node.before(after);
      else break;
    }
    const box = list.getBoundingClientRect();
    const top = Math.max(box.top, Math.min(box.bottom - height, y - grab));
    node.style.transform = `translateY(${top - node.getBoundingClientRect().top}px)`;
    const order = fromRows(node);
    if (order.join() === drag.order) return;
    drag.order = order.join();
    lay(order);
    bring(entry(node.dataset.navRow));
  }
  function end(dropped) {
    const { node } = drag;
    drag = null;
    node.classList.remove("is-dragged");
    node.style.transform = "";
    if (dropped) { ends(); keep(node); }
    lay(whole());   // (also what came meanwhile)
    show();
  }
  list.addEventListener("pointermove", (event) => { if (drag?.id === event.pointerId) { drag.y = event.clientY; follow(); } });
  list.addEventListener("pointerup", (event) => { if (drag?.id === event.pointerId) end(true); });
  for (const lost of ["pointercancel", "lostpointercapture"]) list.addEventListener(lost, (event) => { if (drag?.id === event.pointerId) end(false); });
  document.addEventListener("scroll", () => { if (drag) follow(); }, true);
  document.addEventListener("keydown", (event) => { if (drag && event.key === "Escape") { event.preventDefault(); end(false); } }, true);

  function show() {
    if (drag) return;
    const now = entries().filter((b) => !b.hidden).map((b) => [b.dataset.page, nameOf(b)]);
    if (now.join("\n") !== rows().map((node) => [node.dataset.navRow, node.querySelector(".nav-order-name").textContent]).join("\n")) {
      const on = list.contains(document.activeElement) ? document.activeElement : null;
      const page = on?.closest("[data-nav-row]").dataset.navRow;
      list.replaceChildren(...now.map(([p, name]) => row(p, name)));
      ends();
      if (on) rows().find((node) => node.dataset.navRow === page)?.querySelector(`[data-step="${on.dataset.step}"]`).focus();
    }
    ends();
  }
  function look() {
    for (const b of entries()) {   // a plug-in's entry, added since
      if (!usual.includes(b.dataset.page)) usual.splice(usual.indexOf("site"), 0, b.dataset.page);
    }
    if (!drag) lay(whole());
    show();
  }
  reset.addEventListener("click", () => { saved = []; look(); save(saved); });
  // entries that come, go or get another name (a plug-in, an update, the Beta Menu), and a foot that grows
  new MutationObserver(look).observe(nav, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["hidden"] });
  const sizes = new ResizeObserver(() => { if (!drag) lay(whole()); });
  sizes.observe(nav);
  sizes.observe(foot);

  // app.js: the settings' order whenever they are read; how to save one; what else follows the sidebar's order
  window.alogsNavOrder = {
    fill(order) {
      if (drag) return;
      saved = Array.isArray(order) ? [...new Set(order.filter((page) => typeof page === "string"))] : [];
      look();
    },
    bind(on) { ({ save, moved } = on); },
  };
})();
