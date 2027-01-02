// The page My Collections: what aLogs read from the game for the Team Builder and the player's own checklist, what is still
// missing and how to add it, each kind in a tab. Everything comes from my_aniimo.rs in one answer; this only draws it. The names in it come
// from the screen: they are only ever text.
window.alogsI18n.ready.then(() => {
  const { invoke, convertFileSrc } = window.__TAURI__.core;
  const { t, lang } = window.alogsI18n;
  const root = document.querySelector("[data-my-aniimo]");
  const page = root.closest("[data-page-body]");
  const FEW = 6;         // rows of a list before "Show all"
  const BUILT_CP = 1700; // more than any Aniimo has at level 60 with nothing put into it (alogs-meter: aniimo_page.rs)
  const LOOK_MS = 2000;  // how often the open page looks whether something changed
  const LOGS = [["300001", t("mine.log.breezy_plains")], ["300301", t("mine.log.whisperwake_isles")], ["1000", t("mine.log.season_1")], ["1001", t("mine.log.season_2")]];
  const STATS = [t("mine.stat.hp"), t("mine.stat.atk"), t("mine.stat.pdef"), t("mine.stat.regen"), t("mine.stat.mdef"), t("mine.stat.break")]; // (the game's order)
  const PROBLEM = { species: t("mine.problem.species"), other_uid: t("mine.problem.other_uid"), unreadable: t("mine.problem.unreadable"), unknown_aniilog: t("mine.problem.unknown_aniilog") };

  const WALK = { moved: t("mine.types.stopped.moved"), away: t("mine.types.stopped.away"), not_there: t("mine.types.stopped.not_there"), lost: t("mine.types.stopped.lost"), window: t("mine.types.stopped.window"), no_game: t("mine.walk.no_game"), cancelled: "" };

  const JOURNAL = [["writings", t("mine.journal.writings")], ["landscapes", t("mine.journal.landscapes")], ["curio", t("mine.journal.curio")]]; // (the game's order)
  // the game's other lists for the checklist, with their parts (the game's order)
  const LISTS = [
    { id: "home", name: t("mine.list.home"), what: t("mine.list.home.what"), start: t("mine.list.home.start"), update: t("mine.list.home.update"), waiting: t("mine.list.home.waiting"), lost: t("mine.list.home.lost"),
      parts: [["resources", t("mine.list.home.resources")], ["building", t("mine.list.home.building")], ["mutants", t("mine.list.home.mutants")], ["furniture", t("mine.list.home.furniture")]] },
    { id: "badges", name: t("mine.list.badges"), what: t("mine.list.badges.what"), start: t("mine.list.badges.start"), update: t("mine.list.badges.update"), lost: t("mine.list.badges.lost"),
      parts: [["twining", t("mine.list.badges.twining")], ["victory", t("mine.list.badges.victory")], ["discovery", t("mine.list.badges.discovery")], ["splendor", t("mine.list.badges.splendor")], ["keepsakes", t("mine.list.badges.keepsakes")]] },
    { id: "profile", name: t("mine.list.profile"), what: t("mine.list.profile.what"), start: t("mine.list.profile.start"), update: t("mine.list.profile.update"), lost: t("mine.list.profile.lost"),
      parts: [["avatars", t("mine.list.profile.avatars")], ["frames", t("mine.list.profile.frames")], ["titles", t("mine.list.profile.titles")], ["cards", t("mine.list.profile.cards")]] },
    { id: "case", name: t("mine.list.case"), tab: t("mine.tab.case"), what: t("mine.list.case.what"), start: t("mine.list.case.start"), update: t("mine.list.case.update"), lost: t("mine.list.case.lost"),
      parts: [1, 2].map((n) => [`s${n}`, t("mine.list.case.season", { n })]) },
    { id: "wardrobe", name: t("mine.list.wardrobe"), what: t("mine.list.wardrobe.what"), start: t("mine.list.wardrobe.start"), update: t("mine.list.wardrobe.update"), lost: t("mine.list.wardrobe.lost"),
      parts: [["clothing", t("mine.list.wardrobe.clothing")], ["accessories", t("mine.list.wardrobe.accessories")], ["hair", t("mine.list.wardrobe.hair")], ["effects", t("mine.list.wardrobe.effects")]] },
  ];

  // two parts, each with its own tabs: the player's Aniimo, and everything they collect
  const PARTS = [["aniimo", t("mine.part.aniimo"), ["parties", "aniilog", "sim"]], ["collect", t("mine.part.collect"), ["journal", ...LISTS.map(({ id }) => id)]]];
  const TABS = { parties: t("mine.parties"), aniilog: t("mine.tab.aniilog"), sim: t("mine.tab.sim"), journal: t("mine.tab.journal"), ...Object.fromEntries(LISTS.map(({ id, name, tab }) => [id, tab ?? name])) };

  let view = null;                             // my_aniimo_view's answer
  let tab = PARTS[0][2][0];                    // the open one
  const last = {};                             // the one that was open last in each part
  const partOf = (id) => PARTS.find(([, , tabs]) => tabs.includes(id));
  let failed = false, asked = 0, looking = false;
  const all = new Set();                       // the lists shown whole
  let open = "";                               // the build opened in place

  const el = (tag, props = {}, ...children) => {
    const node = document.createElement(tag);
    for (const [key, value] of Object.entries(props)) {
      if (key === "class") node.className = value;
      else if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
      else if (key in node) node[key] = value;
      else node.setAttribute(key, value);
    }
    node.append(...children.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== ""));
    return node;
  };
  const button = (text, onclick, props = {}) => el("button", { type: "button", onclick, ...props }, text);
  const toast = (text, bad) => window.alogsToast(text, bad);
  const intl = (make) => { try { return make(lang); } catch { return make("en"); } };
  const count = intl((l) => new Intl.NumberFormat(l));
  const day = intl((l) => new Intl.DateTimeFormat(l, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" }));
  const relative = intl((l) => new Intl.RelativeTimeFormat(l, { numeric: "auto" }));
  const number = (n) => typeof n === "number" && Number.isFinite(n);
  const ago = (at) => {
    const s = Math.max(0, Date.now() / 1000 - at);
    return s < 3600 ? relative.format(-Math.floor(s / 60), "minute") : s < 86400 ? relative.format(-Math.floor(s / 3600), "hour") : relative.format(-Math.floor(s / 86400), "day");
  };

  // ---------------------------------------------------------------- the answer
  async function load() {
    const mine = ++asked;
    let got;
    try { got = await invoke("my_aniimo_view"); } catch (error) {
      if (mine !== asked) return;
      failed = true;
      root.replaceChildren(head(), el("p", { class: "note-warn" }, t("mine.failed", { error: String(error) })));
      return;
    }
    if (mine !== asked) return;
    failed = false;
    if (view?.uid !== got.uid) { all.clear(); open = ""; }
    view = got;
    draw();
  }
  const isOpen = () => page.classList.contains("is-active");
  setInterval(async () => {
    if (!isOpen() || document.hidden || looking) return;
    for (const node of root.querySelectorAll("[data-ago]")) node.textContent = sentText(Number(node.dataset.ago));
    looking = true;
    try { if (failed || !view || (await invoke("my_aniimo_stamp")) !== view.stamp) await load(); } catch { /* the next look */ } finally { looking = false; }
  }, LOOK_MS);

  // ---------------------------------------------------------------- the switches
  let writing = Promise.resolve(); // one after the other: the last click is what stays
  function flip(what, input) {
    const on = input.checked;
    writing = writing.then(async () => {
      try { await invoke("my_aniimo_switch", { what, on }); } catch (error) { toast(t("mine.failed", { error: String(error) }), true); }
      await load(); // (the switch shows what the settings say, also when they couldn't be written)
    });
  }
  const toggle = (what, title, text) => el("label", { class: "toggle" }, el("input", { type: "checkbox", checked: view[what], "data-mya": what, onchange: (e) => flip(what, e.target) }), el("span"),
    el("div", {}, el("strong", {}, title), el("small", {}, text)));

  // Why nothing is sent, with a button to the place where that is changed; its text is the way there.
  const go = (to, tab, setting) => {
    document.querySelector(`.nav [data-page="${to}"]`).click();
    document.querySelector(`[data-page-body="${to}"] [data-tab="${tab}"]`).click();
    if (setting) document.querySelector(`[data-page-body="${to}"] [data-k="${setting}"]`)?.focus();
  };
  const sending = (setting) => [`${t("nav.leaderboards")} > ${t("lb.tabs.sending")}`, () => go("leaderboards", "sending", setting)];
  const BLOCK = {
    nobody: [t("mine.block.nobody")],
    dev: [t("mine.block.dev")],
    account: [t("mine.block.account"), [`${t("nav.general")} > ${t("general.tabs.account")}`, () => go("general", "account")]],
    sending: [t("mine.block.switch", { name: t("lb.sending.submit.title") }), sending("leaderboard.submit")],
    link: [t("mine.block.switch", { name: t("lb.sending.link_character.title") }), sending("leaderboard.link_character")],
  };
  function blocked() {
    const [text, way] = BLOCK[view.block] || [];
    if (!text || !(view.team_import || view.aniilog_ticks || view.journal_ticks || view.list_ticks)) return null;
    return el("div", { class: "mya-notice", role: "status" }, el("span", {}, text), way ? el("div", { class: "row" }, button(way[0], way[1], { "data-mya": "way" })) : null);
  }

  // ---------------------------------------------------------------- the parts
  const head = () => el("header", { class: "page-head" }, el("h1", {}, t("nav.my_aniimo")));
  const how = (title, ...lines) => el("div", { class: "mya-how" }, el("strong", {}, title), ...lines.map((line) => el("p", {}, line)));
  const face = (name) => {
    const file = view.heads[name], box = el("span", { class: "mya-face" });
    const none = () => box.replaceChildren();
    if (file) { const img = el("img", { alt: "", onerror: none }); img.src = convertFileSrc(file); box.append(img); }
    return box;
  };
  // ✓ and words, never the colour alone
  const mark = (text, known, title, not = "– ") => el("span", { class: `mya-mark${known ? " is-known" : ""}`, title: title || "" }, `${known ? "✓ " : not}${text}`);
  // a list that never gets long: its first rows, the rest on "Show all"
  function rows(id, title, items, none, row, first = FEW) {
    const cut = items.length > (first < FEW ? first : FEW + 1); // (never a button for one row more)
    const shown = all.has(id) || !cut ? items : items.slice(0, first);
    return el("section", { class: "mya-part" }, el("h3", {}, title, items.length ? el("span", { class: "mya-count" }, count.format(items.length)) : null),
      items.length ? el("div", { class: "mya-list" }, shown.map(row)) : el("p", { class: "hint" }, none),
      cut ? button(all.has(id) ? t("mine.less") : t("mine.all", { n: count.format(items.length) }), () => { all.has(id) ? all.delete(id) : all.add(id); draw(); }, { class: "link", "data-mya": `all-${id}`, "aria-expanded": String(all.has(id)) }) : null);
  }

  function party(p) {
    const there = p.places.filter((x) => !x.empty), whole = there.filter((x) => x.read).length;
    return el("div", { class: "mya-row mya-party" }, el("strong", {}, p.name || t("mine.party.no_name")),
      el("span", { class: "mya-faces" }, p.places.map((x) => {
        const box = face(x.name || "");
        box.title = x.name || (x.empty ? t("mine.party.empty") : t("mine.party.unsure"));
        if (x.empty) box.classList.add("is-empty");
        else if (!x.name) box.append("?");
        else if (!view.heads[x.name]) box.append(x.name.slice(0, 1));
        return box;
      })),
      mark(t("mine.party.builds", { n: whole, of: there.length }), whole === there.length, whole === there.length ? "" : t("mine.party.missing"), ""));
  }

  const word = (label, value) => `${label}: ${value}`;
  function details(b) {
    const out = [];
    if (Array.isArray(b.star) && number(b.star[0])) out.push(word(t("mine.star"), `★ ${b.star[0]}${b.star[1] > 0 ? ` +${b.star[1]}` : ""}`));
    if (typeof b.personality === "string" && b.personality) out.push(word(t("mine.personality"), b.personality));
    return out;
  }
  // skills and held item by the game's pictures of them, as on its page: Q, E, the Ultimate, the item in its quality's ring
  function gear(b) {
    if (!Array.isArray(b.skills)) return null;
    const sign = (x, more = "") => {
      const file = x?.picture && view.pictures?.[x.picture], box = el("span", { class: `mya-sign${more}`, title: x?.enhanced ? t("mine.enhanced") : x?.picture ? "" : t("mine.unsure") });
      if (file) { const img = el("img", { alt: "" }); img.src = convertFileSrc(file); box.append(img); } else box.append(x?.picture ? "✓" : "?");
      return box;
    };
    const item = b.item || {}, told = item.picture && number(item.level);
    return el("div", { class: "mya-gear" },
      el("span", {}, t("mine.skills"), (b.skills || []).map((x) => sign(x, x.enhanced ? " is-enhanced" : ""))), el("span", {}, t("mine.ultimate"), sign(b.ultimate)),
      el("span", {}, t("mine.item"), item.none ? el("b", {}, t("mine.item.none")) : [sign(item, ` is-item${[3, 4, 5].includes(item.quality) ? ` q${item.quality}` : ""}`), told ? el("b", {}, `+${item.level}`) : null]));
  }
  // the six stats and potentials, side by side as on the game's page
  function six(b) {
    const row = (name, list) => (Array.isArray(list) && list.length === 6 ? el("tr", {}, el("th", { scope: "row" }, name), list.map((n) => el("td", {}, number(n) ? count.format(n) : "?"))) : null);
    const rows = [row(t("mine.stats"), b.stats), row(t("mine.potential"), b.potential)].filter(Boolean);
    return rows.length ? el("table", { class: "mya-six" }, el("tr", {}, el("td"), STATS.map((name) => el("th", { scope: "col" }, name))), rows) : null;
  }
  const SIGNS = { m: "♂", f: "♀" };
  function build(b, i) {
    const id = `${b.aniimo}|${b.at}|${i}`, more = [details(b).map((text) => el("span", {}, text)), six(b), gear(b)].flat().filter(Boolean);
    const line = [face(b.aniimo), el("span", { class: "mya-name" }, el("strong", {}, b.aniimo, SIGNS[b.gender] ? el("span", { class: `mya-${b.gender}` }, ` ${SIGNS[b.gender]}`) : null)),
      el("span", { class: "mya-num" }, number(b.level) ? t("mine.level", { n: b.level }) : ""), el("span", { class: "mya-num" }, number(b.cp) ? t("mine.cp", { n: count.format(b.cp) }) : ""),
      el("span", { class: "mya-marks" }, mark(t("mine.stats"), b.stats_known, b.stats_known ? "" : t("mine.stats.missing")),
        mark(t("mine.skills"), b.skills_known, b.skills_known ? "" : t("mine.skills.missing")))];
    if (!more.length) return el("div", { class: "mya-row mya-build" }, line);
    const shown = open === id;
    return [el("button", { type: "button", class: "mya-row mya-build", "aria-expanded": String(shown), "data-mya": `build-${id}`, onclick: () => { open = shown ? "" : id; draw(); } }, line),
      shown ? el("div", { class: "mya-more" }, more) : null];
  }

  const sentText = (at) => t("mine.sent", { ago: ago(at) });
  function teams() {
    const read = view.parties.length || view.builds.length;
    const said = [read ? t("mine.read", { parties: count.format(view.parties.length), builds: count.format(view.builds.length) }) : t("mine.none")];
    if (!view.team_import) said.push(t("mine.off"));
    const line = el("p", { class: "mya-status" }, said.join(" "));
    if (view.sent) line.append(" ", el("span", { "data-ago": view.sent }, sentText(view.sent)));
    if (view.team_import && read && view.waits) line.append(" ", view.sent ? t("mine.waits.new") : t("mine.waits"));
    const used = view.builds.filter((b) => b.party), others = view.builds.filter((b) => !b.party);
    // Of the ones in no party only those that are built up; the others were only looked at. A player with none built up yet sees them.
    const isBuilt = (b) => b.cp > BUILT_CP, built = others.filter(isBuilt);
    const first = view.builds.some(isBuilt) ? Math.min(built.length, FEW) : FEW;
    // one button: with something read already, on this PC or another one of the player's, it only looks for what changed
    const tour = walk("parties", view.tour, view.team_import, t(read ? "mine.tour.update" : "mine.tour.start"), "mine.tour.running", !!read);
    return el("div", { class: "group" }, el("h2", {}, t("mine.teams.title")), toggle("team_import", t("mine.teams.switch"), t("mine.teams.switch.desc")), line,
      el("div", { class: "mya-clear" }, el("p", { class: "hint" }, t(read ? "mine.tour.update.what" : "mine.tour.what")), tour.button),
      tour.text ? el("p", { class: "mya-status", role: "status" }, tour.text) : null,
      rows("parties", t("mine.parties"), view.parties, t("mine.parties.none"), party),
      // (one note under the list, wherever in it something may be missing)
      how(view.parties.some((p) => p.gap) ? t("mine.party.gap") : t("mine.how.parties"), t("mine.how.parties.way"), t("mine.names")),
      rows("builds", t("mine.builds"), used, t("mine.builds.none"), build),
      how(t("mine.how.builds"), t("mine.how.builds.way")),
      others.length ? rows("others", t("mine.others"), [...built, ...others.filter((b) => !isBuilt(b))], "", build, first) : null,
      how(t("mine.how.storage"), t("mine.how.storage.way")));
  }

  function aniilogs() {
    let hidden = false; // the game shows fewer Sparkling than there are, or no type of theirs
    const row = ([id, name]) => {
      const a = view.aniilogs[id];
      if (!a || typeof a !== "object") return el("div", { class: "mya-row mya-log is-none" }, el("strong", {}, name), el("span", {}, t("mine.log.none")));
      const total = Array.isArray(a.totals) && number(a.totals[1]) ? a.totals[1] : null;
      const fewer = total !== null && number(a.sparkling) && a.sparkling < total;
      hidden ||= fewer || a.untold > 0;
      return el("div", { class: "mya-row mya-log" }, el("span", { class: "mya-name" }, el("strong", {}, name), number(a.at) ? el("small", {}, day.format(new Date(a.at * 1000))) : null),
        el("span", {}, number(a.caught) && number(a.places) ? t("mine.log.caught", { n: count.format(a.caught), of: count.format(a.places) }) : "", a.unsure > 0 ? el("small", {}, t("mine.log.unsure", { n: count.format(a.unsure) })) : null),
        el("span", { class: fewer ? "is-fewer" : "" }, number(a.sparkling) ? (total === null ? t("mine.log.sparkling", { n: count.format(a.sparkling) }) : t("mine.log.sparkling.of", { n: count.format(a.sparkling), of: count.format(total) })) : "",
          a.dazzling > 0 ? el("small", {}, t("mine.log.dazzling", { n: count.format(a.dazzling) })) : null, a.shadow > 0 ? el("small", {}, t("mine.log.shadow", { n: count.format(a.shadow) })) : null),
        el("span", {}, number(a.ticks) ? t("mine.log.ticks", { n: count.format(a.ticks) }) : "", a.ticks > 0 && !a.sent ? el("small", {}, t("mine.waits")) : null));
    };
    const list = el("div", { class: "mya-list" }, LOGS.map(row));
    const problem = view.last?.problem ? PROBLEM[view.last.problem] || PROBLEM.unreadable : null;
    const when = problem && number(view.last.at) ? `${day.format(new Date(view.last.at * 1000))}: ` : "";
    return el("div", { class: "group" }, el("h2", {}, t("mine.log.title")), toggle("aniilog_ticks", t("mine.log.switch"), t("mine.log.switch.desc")),
      view.aniilog_ticks ? null : el("p", { class: "mya-status" }, t("mine.off")), types(), el("h3", { class: "mya-h3" }, t("mine.log.pictures")),
      problem ? el("p", { class: "note-warn", role: "status" }, when + problem) : null, list,
      hidden ? el("p", { class: "hint" }, t("mine.log.sparkling.why")) : null,
      how(t("mine.how.log"), t("mine.how.log.way")));
  }

  // the meter goes through the game's pages by itself: the button that asks for it or takes it back, and how it stands.
  // `what`: the tab it belongs to, or one of the lists; `update`: only what changed
  function walk(what, state, switched, start, running, update = false) {
    const isOn = (w) => w?.state === "waiting" || w?.state === "running";
    const on = isOn(state), parties = what === "parties", journal = what === "journal", list = LISTS.find(({ id }) => id === what);
    // there is only one at a time, and another tab's isn't seen here
    const other = [["all", view.all, t("mine.all.start")], ["parties", view.tour, TABS.parties], ["aniilog", view.types.walk, TABS.aniilog], ["journal", view.journal.walk, TABS.journal], ...LISTS.map(({ id }) => [id, view.lists[id]?.walk, TABS[id]])]
      .find(([id, w]) => id !== what && isOn(w));
    // (the Journal and the lists work in every window)
    const why = list ? { ...WALK, lost: list.lost, data: t("mine.list.data"), window: null } : journal ? { ...WALK, lost: t("mine.journal.lost"), window: null } : WALK;
    const text = !on && other ? t("mine.walk.other", { name: other[2] })
      : state?.state === "running" ? t(running, { n: count.format(state.past ?? state.n ?? 0) }) : state?.state === "waiting" ? list?.waiting ?? t("mine.types.waiting")
      : state?.state === "stopped" ? why[state.why] ?? t("mine.types.stopped") : "";
    const ask = async () => {
      try { await invoke("my_aniimo_walk", { uid: view.uid, on: !on, parties, update, journal, list: list?.id ?? null }); } catch (error) { toast(t("mine.failed", { error: String(error) }), true); }
      await load();
    };
    // never without the game: there is nothing to go through, and the mouse would be taken for it
    const may = view.game && !other && !view.block && switched && !!view.uid;
    // (a click on a party puts it in use: stopped halfway, that is another one than before)
    const now = parties && !on && state?.home === false ? t("mine.tour.other") : "";
    return { on, text: [text, now].filter(Boolean).join(" ") || (view.game || view.block || !switched ? "" : t("mine.walk.no_game")),
      button: button(on ? t("mine.cancel") : start, ask, { "data-mya": `walk-${what}`, disabled: !on && !may }) };
  }

  // everything one after the other. Its button and how it stands are there on every tab, and stay when the page is drawn again
  const everything = button(t("mine.all.start"), async () => {
    try { await invoke("my_aniimo_walk", { uid: view.uid, on: !everything.isOn, all: true }); } catch (error) { toast(t("mine.failed", { error: String(error) }), true); }
    await load();
  }, { class: "mya-all", title: t("mine.all.what"), disabled: true, "data-mya": "walk-all" });
  const stands = el("p", { class: "mya-status mya-stands", role: "status", hidden: true });
  function drawAll() {
    const a = view.all, isOn = (w) => w?.state === "waiting" || w?.state === "running";
    const one = [view.tour, view.types.walk, view.journal.walk, ...LISTS.map(({ id }) => view.lists[id]?.walk)].some(isOn);
    const switched = view.team_import || view.aniilog_ticks || view.journal_ticks || view.list_ticks;
    everything.isOn = isOn(a);
    everything.textContent = everything.isOn ? t("mine.cancel") : t(view.stored ? "mine.all.update" : "mine.all.start");
    everything.disabled = !everything.isOn && !(view.game && !one && !view.block && switched && !!view.uid);
    const left = (a?.left || []).map(([id]) => TABS[id]).filter(Boolean);
    // (the one that waits for the player says where to go)
    const waits = a?.state === "waiting" ? t("mine.types.waiting") : a?.now === "home" && view.lists.home?.walk?.state === "waiting" ? t("mine.list.home.waiting") : "";
    const text = a?.state === "running" ? [t("mine.all.running", { n: a.n, of: a.of, name: TABS[a.now] ?? "" }), waits].filter(Boolean).join(" · ") : a?.state === "waiting" ? waits
      : a?.state === "done" ? `${t("mine.all.done")} ${number(a.at) ? t("mine.journal.read", { when: day.format(new Date(a.at * 1000)) }) : ""}` : a?.state === "stopped" ? WALK[a.why] ?? t("mine.types.stopped") : "";
    stands.textContent = [text.trim(), left.length && !everything.isOn ? t("mine.all.left", { names: left.join(", ") }) : ""].filter(Boolean).join(" ");
    stands.hidden = !stands.textContent;
  }

  // the Sparkling types, out of the game's Aniilogs
  function types() {
    const s = view.types, { on, text, button: start } = walk("aniilog", s.walk, view.aniilog_ticks, t("mine.types.start"), "mine.types.running");
    const read = !s.forms ? t("mine.types.none") : t("mine.types.read", { n: count.format(s.forms), types: count.format(s.types) });
    const ticks = s.waits ? t("mine.waits") : number(s.ticks) ? `${t("mine.log.ticks", { n: count.format(s.ticks) })}.` : "";
    return el("section", { class: "mya-part mya-types" }, el("h3", {}, t("mine.types")),
      el("div", { class: "mya-clear" }, el("p", { class: "hint" }, t("mine.types.what")), start),
      el("p", { class: "mya-status", role: "status" }, [text, ...(on ? [] : [read, ticks])].filter(Boolean).join(" ")),
      how(t("mine.how.types"), t("mine.how.types.way")));
  }

  // one part of a list of the game's: how much of it the player has, as a number and a bar
  function part(name, p) {
    if (!p) return el("div", { class: "mya-row mya-journal" }, el("strong", {}, name), el("span", { class: "mya-num" }, t("mine.none")));
    const bar = el("span"), of = number(p.of) && p.of > 0;
    bar.style.width = `${of ? Math.min(100, (p.have / p.of) * 100) : 0}%`;
    return el("div", { class: "mya-row mya-journal" }, el("strong", {}, name),
      el("span", {}, of ? t("mine.journal.of", { n: count.format(p.have), of: count.format(p.of) }) : count.format(p.have), p.unsure > 0 ? el("small", {}, t("mine.log.unsure", { n: count.format(p.unsure) })) : null),
      of ? el("div", { class: "update-progress", "aria-hidden": "true" }, bar) : null);
  }
  // when it was read, and what came of it
  const readAt = (read, j) => [!read ? t("mine.none") : number(j.at) ? t("mine.journal.read", { when: day.format(new Date(j.at * 1000)) }) : "", j.waits ? t("mine.waits") : number(j.ticks) ? `${t("mine.log.ticks", { n: count.format(j.ticks) })}.` : ""];

  // the pages of the game's Journey Journal, by its own three parts
  function journal() {
    const j = view.journal, { on, text, button: start } = walk("journal", j.walk, view.journal_ticks, t("mine.journal.start"), "mine.journal.running");
    const read = JOURNAL.some(([id]) => j.parts[id]);
    return el("div", { class: "group" }, el("h2", {}, t("mine.journal.title")), toggle("journal_ticks", t("mine.journal.switch"), t("mine.log.switch.desc")),
      view.journal_ticks ? null : el("p", { class: "mya-status" }, t("mine.off")),
      el("div", { class: "mya-clear" }, el("p", { class: "hint" }, t("mine.journal.what")), start),
      el("p", { class: "mya-status", role: "status" }, [text, ...(on ? [] : readAt(read, j))].filter(Boolean).join(" ")),
      read ? el("div", { class: "mya-list" }, JOURNAL.map(([id, name]) => part(name, j.parts[id]))) : null);
  }

  // (the two whose news the game announces, and aLogs reads that)
  const NOTICES = { home: "mine.list.home.notice", badges: "mine.list.badges.notice" };

  // one of the game's other lists for the checklist, on a tab of its own. They have one switch for all of them
  const together = intl((l) => new Intl.ListFormat(l, { type: "conjunction" })).format(LISTS.map(({ id }) => TABS[id]));
  function list({ id, name, what, start, update, parts }) {
    const l = view.lists[id] || { parts: {} }, read = parts.some(([p]) => l.parts[p]);
    const { on, text, button: go } = walk(id, l.walk, view.list_ticks, read ? update : start, "mine.list.running");
    return el("div", { class: "group" }, el("h2", {}, name), toggle("list_ticks", t("mine.lists.switch"), `${t("mine.lists.switch.for", { names: together })} ${t("mine.log.switch.desc")}`),
      view.list_ticks ? null : el("p", { class: "mya-status" }, t("mine.off")),
      el("div", { class: "mya-clear" }, el("p", { class: "hint" }, what), go),
      NOTICES[id] ? el("p", { class: "hint" }, t(NOTICES[id])) : null,
      // (while this list is being tested: what its runs leave for a report)
      id === "case" && view.diagnostic ? el("p", { class: "hint" }, t("mine.list.case.diagnostic")) : null,
      el("p", { class: "mya-status", role: "status" }, [text, ...(on ? [] : readAt(read, l))].filter(Boolean).join(" ")),
      read ? el("div", { class: "mya-list" }, parts.map(([p, called]) => part(called, l.parts[p]))) : null);
  }

  function sim() {
    const s = view.sim;
    if (!s) return null; // (the game's file is there and can't be read: nothing to say about it)
    const text = !s.teams ? t("mine.sim.none") : `${t("mine.sim.teams", { n: count.format(s.teams) })} ${s.unnamed ? t("mine.sim.unnamed", { n: count.format(s.unnamed) }) : t("mine.sim.all")}`;
    return el("div", { class: "group" }, el("h2", {}, t("mine.sim.title")), el("p", { class: "mya-status" }, text),
      s.unnamed ? el("div", { class: "mya-levels" }, s.levels.map((l) => el("span", { class: "mya-mark" }, `${l.name} ${number(l.level) ? t("mine.level", { n: l.level }) : ""}: ${l.unnamed}`))) : null,
      s.unnamed ? how(t("mine.how.sim"), t("mine.how.sim.way")) : null);
  }

  // ---------------------------------------------------------------- forgetting
  // what it does stands beside the button: its name alone doesn't tell
  const clearing = () => el("div", { class: "group" }, el("h2", {}, t("mine.forget")),
    el("div", { class: "mya-clear" }, el("p", { class: "hint" }, t("mine.forget.what")), button(t("mine.forget.yes"), askForget, { "data-mya": "forget" })));
  function askForget() {
    const uid = view.uid, from = document.activeElement; // (another character may be playing by the time it is answered)
    const close = () => { box.remove(); from?.isConnected && from.focus({ preventScroll: true }); };
    const stay = button(t("mine.cancel"), close);
    const yes = button(t("mine.forget.yes"), async () => {
      close();
      try { await invoke("my_aniimo_forget", { uid }); toast(t("mine.forget.done")); } catch (error) { toast(t("mine.failed", { error: String(error) }), true); }
      await load();
    }, { class: "mya-danger" });
    const box = el("div", { class: "modal mya-ask", onclick: (e) => { if (e.target === box) close(); }, onkeydown: (e) => { if (e.key === "Escape") close(); } },
      el("section", { class: "modal-card", role: "dialog", "aria-modal": "true", "aria-label": t("mine.forget") }, el("h1", {}, t("mine.forget")), el("p", {}, t("mine.forget.what")), el("div", { class: "row end" }, stay, yes)));
    document.body.append(box);
    stay.focus();
  }

  // ---------------------------------------------------------------- drawing
  // The title and the tabs stay as they are, only what is under them is drawn again.
  const PANELS = { parties: teams, aniilog: aniilogs, journal, sim, ...Object.fromEntries(LISTS.map((l) => [l.id, () => list(l)])) };
  const body = el("div", { role: "tabpanel" });
  const parts = el("div", { class: "mya-parts", role: "tablist", "aria-label": t("nav.my_aniimo") },
    PARTS.map(([id, name, its]) => button(name, () => choose(last[id] ?? its[0]), { role: "tab", "data-part": id })));
  const tabs = el("div", { class: "tabs", role: "tablist" });
  const bar = el("div", { class: "mya-bar" }, el("div", { class: "mya-top" }, parts, everything), tabs, stands);
  const frame = [head(), el("p", { class: "lead" }, t("mine.lead")), bar, body];
  function markTab() {
    const [part, name, its] = partOf(tab);
    last[part] = tab;
    for (const b of parts.children) b.setAttribute("aria-selected", String(b.dataset.part === part));
    if (tabs.dataset.of !== part) {
      tabs.dataset.of = part;
      tabs.setAttribute("aria-label", name);
      tabs.replaceChildren(...its.map((id) => button(TABS[id], () => choose(id), { role: "tab", "data-tab": id })));
    }
    for (const b of tabs.children) b.setAttribute("aria-selected", String(b.dataset.tab === tab));
    body.setAttribute("aria-label", TABS[tab]);
  }
  function choose(id) {
    if (id === tab) return;
    tab = id;
    markTab();
    if (!view || failed) return;
    // scrolled down in the one before: this one is seen from its start, the tabs stay where they are
    const main = root.closest("main"), start = main.scrollTop + body.getBoundingClientRect().top - bar.getBoundingClientRect().bottom;
    const top = Math.min(main.scrollTop, Math.max(0, start));
    draw();
    main.scrollTop = top;
  }
  function draw() {
    const main = root.closest("main"), top = main.scrollTop;
    const focused = body.contains(document.activeElement) ? document.activeElement.dataset.mya : null;
    if (!body.isConnected) root.replaceChildren(...frame);
    drawAll();
    body.replaceChildren(...[blocked(), PANELS[tab](), view.stored ? clearing() : null].filter(Boolean));
    main.scrollTop = top;
    if (focused) [...body.querySelectorAll("[data-mya]")].find((x) => x.dataset.mya === focused)?.focus({ preventScroll: true });
  }
  markTab();
  root.replaceChildren(...frame); // (there before the first answer: another page can lead straight to a tab)
  document.querySelector('.nav [data-page="my-aniimo"]').addEventListener("click", () => void load());
});
