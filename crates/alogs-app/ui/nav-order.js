// The sidebar in the player's own order (General Settings › General › Sidebar; owner, 29 Dec 2026: "drag and drop
// positioning of each app tab"). Saved as app.nav_order, a list of page names; empty: aLogs' own order. A plug-in that is
// off or gone keeps its place in the list, and an entry the list doesn't know yet (a new plug-in, a new page) comes right
// after the entry it follows in aLogs' own order.
(() => {
  const nav = document.querySelector(".nav");
  const list = document.querySelector("[data-nav-order]");
  const reset = document.querySelector("[data-nav-order-reset]");
  const { t } = window.alogsI18n;
  const entries = () => [...nav.querySelectorAll(":scope > button[data-page]")];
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
  function lay(order) {
    const now = entries();
    const want = order.map((page) => now.find((b) => b.dataset.page === page)).filter(Boolean);
    if (want.every((b, i) => b === now[i])) return;
    const focused = document.activeElement;
    const foot = nav.querySelector(".nav-foot");
    for (const b of want) foot.before(b);
    if (nav.contains(focused)) focused.focus();
    moved();
  }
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
    for (const [step, sign, label] of [[-1, "↑", t("general.sidebar.up", { name })], [1, "↓", t("general.sidebar.down", { name })]]) {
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
    lay(fromRows(node));
  }
  function end(dropped) {
    const { node } = drag;
    drag = null;
    node.classList.remove("is-dragged");
    node.style.transform = "";
    if (dropped) { ends(); keep(node); } else lay(whole());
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
  // entries that come, go or get another name (a plug-in, an update, the Beta Menu)
  new MutationObserver(look).observe(nav, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["hidden"] });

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
