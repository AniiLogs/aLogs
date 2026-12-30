// The Run History page (docs/run-history.md): the player's own local record of attempts and clears, as a logbook.
// It talks to history.rs only and to nothing outside this PC (aLogs fetches the boss pictures, boss_pictures.rs, and the
// player's own runs from their account, history_site.rs), and no other page reads what it shows
// (alogs-meter's tests/history_apart.rs holds both). Names come from the screen: they are only ever text.
// What counts, the totals and the best times are worked out in crates/alogs-history; this only draws them.
window.alogsI18n.ready.then(() => {
  const { invoke, convertFileSrc } = window.__TAURI__.core;
  const { t, tn, lang } = window.alogsI18n;
  const root = document.querySelector("[data-history]");
  const page = root.closest("[data-page-body]");
  const STEP = 40;       // rows drawn at first and with each "Show more"
  const LOOK_MS = 2000;  // how often the open page looks whether the meter wrote something

  let uid = null;        // the character picked here; null: the one being played
  let filter = {};       // kind, boss, result, time ("week", "month")
  let view = null;       // history_view's answer
  let options = false;   // the options are open instead of the list
  let space = null;      // how much room it all takes, for the options (history_space)
  let open = "";         // the run opened in place
  let rows = STEP;
  let shownUid = null;   // the character of the last list
  let known = new Set(); // the runs seen so far: one that comes while the page is there is "New"
  let fresh = true;      // the next answer's runs were all there before
  let seenAt = 0;        // when that last was so (s): a run begun before it is never "New"
  let failed = false;    // the last answer was an error: the next look asks again
  const faces = new Map(); // a boss picture's name -> its file here, or null: there is none
  let dressing = false, offline = 0; // one is being fetched; until when none is asked for (ms)
  let asked = 0;         // the newest question to the app: an older one's answer is dropped

  const el = (tag, props = {}, ...children) => {
    const node = document.createElement(tag);
    for (const [key, value] of Object.entries(props)) {
      if (key === "class") node.className = value;
      else if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
      else if (key in node) node[key] = value;
      else node.setAttribute(key, value);
    }
    node.append(...children.flat().filter((c) => c !== null && c !== undefined && c !== ""));
    return node;
  };
  const button = (text, onclick, props = {}) => el("button", { type: "button", onclick, ...props }, text);
  const toast = (text, bad) => window.alogsToast(text, bad);

  // ---------------------------------------------------------------- words and numbers
  const RESULT = { cleared: ["✓", t("history.result.cleared")], not_cleared: ["✕", t("history.result.not_cleared")],
    unknown: ["?", t("history.result.unknown")], open: ["❚❚", t("history.result.open")] };
  const WHY = { time: t("history.why.time"), leader: t("history.why.leader"), early: t("history.why.early"), left: t("history.why.left"),
    lost: t("history.why.lost"), settled: t("history.why.settled"), given_up: t("history.why.given_up"),
    not_watching: t("history.why.not_watching"), no_result: t("history.why.no_result"), unclear: t("history.why.unclear") };
  const WHAT = { interlink: t("history.set.interlink"), holo_sim: t("history.set.holo_sim"), pathfinder: t("history.set.pathfinder") };
  const KIND = { interlink: t("history.kind.interlink"), holo_sim: t("history.kind.holo_sim"), pathfinder: t("history.kind.pathfinder") };
  const intl = (make) => { try { return make(lang); } catch { return make("en"); } };
  const clock = intl((l) => new Intl.DateTimeFormat(l, { hour: "2-digit", minute: "2-digit" }));
  const dayMonth = intl((l) => new Intl.DateTimeFormat(l, { day: "numeric", month: "short" }));
  const dayYear = intl((l) => new Intl.DateTimeFormat(l, { day: "numeric", month: "short", year: "numeric" }));
  const weekday = intl((l) => new Intl.DateTimeFormat(l, { weekday: "long" }));
  const relative = intl((l) => new Intl.RelativeTimeFormat(l, { numeric: "auto" }));
  const thousands = intl((l) => new Intl.NumberFormat(l, { minimumFractionDigits: 1, maximumFractionDigits: 1 }));
  const percent = intl((l) => new Intl.NumberFormat(l, { style: "percent", maximumFractionDigits: 0 }));
  const first = (text) => text.charAt(0).toLocaleUpperCase(lang) + text.slice(1);
  const date = (at) => new Date(at * 1000);
  const shortDay = (d) => (d.getFullYear() === new Date().getFullYear() ? dayMonth : dayYear).format(d);
  const time = (s) => {
    if (!(s > 0)) return "–";
    const whole = Math.round(s), h = Math.floor(whole / 3600), m = Math.floor(whole / 60) % 60;
    return `${h ? `${h}:${String(m).padStart(2, "0")}` : m}:${String(whole % 60).padStart(2, "0")}`;
  };
  const dps = (n) => (n > 0 ? (n < 1000 ? String(n) : `${thousands.format(n / 1000)}k`) : "–");
  const count = intl((l) => new Intl.NumberFormat(l));
  const size = (bytes) => (bytes >= 1048576 ? `${thousands.format(bytes / 1048576)} MB` : bytes ? `${count.format(Math.max(1, Math.round(bytes / 1024)))} KB` : t("history.size.none"));
  const resultOf = (r) => r.result || "open";
  const nameOf = (r) => r.name || t("history.row.no_name");
  const kindName = (id) => KIND[id] || view.kinds.find((k) => k.id === id)?.name || id;
  // how much of the boss was left: a boss that wasn't cleared never shows 0% (nor a cleared one anything)
  const left = (r) => (typeof r.left === "number" && r.result !== "cleared" ? Math.max(1, Math.round(r.left * 100)) : null);
  const reason = (r) => (r.level && r.result !== "cleared" ? t("history.row.on_level", r.level) : WHY[r.why] || "");
  // Interlink is open from Wednesday 20:00 to Monday 08:00 UTC
  const WEEK_MS = 7 * 864e5;
  const WEDNESDAY = Date.UTC(1970, 0, 7, 20);
  const weekStart = (ms) => ms - ((((ms - WEDNESDAY) % WEEK_MS) + WEEK_MS) % WEEK_MS);
  const weekName = (at) => {
    const from = weekStart(at * 1000);
    return t("history.row.week", { dates: dayMonth.formatRange(new Date(from), new Date(from + 4.5 * 864e5)) });
  };
  const characterName = (c) => c?.name || (c ? `UID ${c.uid}` : "");
  const shownName = () => characterName(view.characters.find((c) => c.uid === view.uid));

  // ---------------------------------------------------------------- the record
  function since(what) {
    const now = new Date();
    if (what === "week") return weekStart(now.getTime()) / 1000;
    if (what === "month") return new Date(now.getFullYear(), now.getMonth(), 1).getTime() / 1000;
    return null;
  }
  async function load() {
    const mine = ++asked;
    let got;
    try {
      got = await invoke("history_view", { uid, limit: rows, filter: { kind: filter.kind || null, boss: filter.boss || null, result: filter.result || null, since: since(filter.time) } });
    } catch (error) {
      if (mine !== asked) return;
      failed = true;
      root.replaceChildren(head(t("history.title")), el("p", { class: "note-warn" }, t("history.failed", { error: String(error) })));
      return;
    }
    if (mine !== asked) return;
    failed = false;
    const other = got.uid && got.uid !== shownUid; // (none: a folder that is gone names nobody)
    shownUid = got.uid || shownUid;
    const partial = view && (!view.there || view.error); // (its folder was gone: what comes back with it isn't new)
    if (view && view.site.sign_ins !== got.site.sign_ins) askAnew();
    view = got;
    // a filter whose choice went away (its last run deleted, its kind switched off) doesn't hold the list empty
    const kindGone = filter.kind && !view.kinds.some((k) => k.id === filter.kind && k.on);
    if (other) fresh = true; // (also for the second look, right below)
    if (kindGone || (filter.boss && !view.page.bosses.includes(filter.boss))) {
      if (kindGone) filter.kind = "";
      filter.boss = "";
      return load();
    }
    if (fresh) { known = new Set(view.page.rows.map((r) => r.id)); seenAt = Date.now() / 1000; }
    else if (partial) for (const r of view.page.rows) if (r.at < seenAt) known.add(r.id);
    fresh = false;
    drawnAt = Date.now();
    if (view.site.now.busy) void follow();
    for (const [name, file] of Object.entries(view.faces)) if (file && faces.get(name) !== null) faces.set(name, file);
    if (listOpen()) due = true;
    else draw();
    void dress();
    void askSite();
  }
  // The pictures the list has only a letter for, one after the other, each once: aLogs keeps them. Nothing is asked for
  // while the page isn't there to be seen, and after an error (no internet) not for five minutes.
  async function dress() {
    if (dressing) return;
    dressing = true;
    try {
      for (;;) {
        const name = view && isOpen() && !document.hidden && Date.now() >= offline && Object.keys(view.faces).find((n) => !faces.has(n));
        if (!name) break;
        faces.set(name, await invoke("history_boss_picture", { name }));
        for (const badge of root.querySelectorAll(".rh-badge")) if (badge.dataset.face === name) showFace(badge);
      }
    } catch { offline = Date.now() + 5 * 60000; } finally { dressing = false; }
  }
  function showFace(badge) {
    const name = badge.dataset.face, file = faces.get(name), letter = badge.textContent;
    if (!file) return;
    // (a file that can't be shown: the letter again)
    const picture = el("img", { alt: "", onerror: () => { faces.set(name, null); badge.classList.toggle("has-face", false); badge.replaceChildren(letter); } });
    picture.src = convertFileSrc(file);
    badge.classList.add("has-face");
    badge.replaceChildren(picture);
  }
  // after a change of the filters: everything it now shows was there before
  const change = (what) => { Object.assign(filter, what); rows = STEP; open = ""; fresh = true; void load(); };
  const isOpen = () => page.classList.contains("is-active");
  // drawn anew under them, a filter's open list would close and a question lose what it is about
  const listOpen = () => { if (root.contains(document.activeElement) && document.activeElement.type === "date") return true; try { return Boolean(root.querySelector("select:open")); } catch { return false; } }; // (an older WebView2 doesn't know :open)
  const busy = () => Boolean(document.querySelector(".rh-ask")) || listOpen();
  let looking = false, drawnAt = 0;
  setInterval(async () => {
    if (!isOpen() || document.hidden || looking || busy()) return;
    offer();
    if (due) draw();
    // (pictures of earlier runs come by the hundred: not a new drawing for each)
    if (coming?.busy && coming.of && Date.now() - drawnAt < 10000) return;
    looking = true;
    try { if (failed || !view || (await invoke("history_stamp", { uid })) !== view.stamp) await load(); else void dress(); } catch { /* the next look */ } finally { looking = false; }
  }, LOOK_MS);

  // ---------------------------------------------------------------- questions
  // `yes`: [its text, what it does, "plain" for one that deletes nothing]; without it the box only shows something.
  // `other`: a second way, `no`: what the button that does nothing says. `unasked`: it comes by itself.
  function ask(title, body, yes, { other = null, no = null, closed = null, unasked = false } = {}) {
    const from = document.activeElement;
    const close = () => {
      box.remove();
      closed?.();
      const back = from?.isConnected ? from : [...root.querySelectorAll("[data-rh]")].find((x) => x.dataset.rh === from?.dataset.rh);
      back?.focus({ preventScroll: true });
    };
    const stay = button(no || t(yes ? "history.keep" : "history.close"), close);
    const does = ([text, act, plain, props = {}]) => button(text, () => { close(); void act(); }, { ...props, class: plain ? "primary" : "rh-danger" });
    const box = el("div", { class: "modal rh-ask", tabIndex: -1, onclick: (e) => { if (e.target === box && !unasked) close(); }, onkeydown: (e) => { if (e.key === "Escape") close(); } },
      el("section", { class: "modal-card", role: "dialog", "aria-modal": "true", "aria-label": title }, el("h1", {}, title), ...[body].flat(),
        el("div", { class: "row end" }, stay, other ? button(other[0], () => { close(); void other[1](); }) : null, yes ? does(yes) : null)));
    document.body.append(box);
    // (one that comes by itself mustn't be answered by a click or a key that was meant for the page)
    (unasked ? box : stay).focus();
  }
  async function remove(command, args, done) {
    try { await invoke(command, args); toast(done); } catch (error) { toast(t("history.delete.failed", { error: String(error) }), true); }
    open = "";
    askAnew();
    await load();
  }
  const when = (r) => `${shortDay(date(r.at))}, ${clock.format(date(r.at))}`;
  const siteStays = () => el("p", {}, t("history.delete.site"));
  // What a question is about is settled when it opens: another character may be playing by the time it is answered.
  function askDelete(r) {
    const about = { uid: view.uid, id: r.id };
    ask(t("history.delete.title"), [el("p", {}, t("history.delete.what", { name: nameOf(r), when: when(r) })), siteStays()], [t("history.delete.yes"), () => remove("history_delete", about, t("history.delete.done"))]);
  }
  function askWipe(one) {
    const about = { uid: one ? view.uid : null }, name = shownName();
    ask(one ? t("history.wipe.character.title", { name }) : t("history.wipe.all.title"), [el("p", {}, one ? t("history.wipe.character.what", { name }) : t("history.wipe.all.what")), siteStays()],
      [t("history.wipe.yes"), () => remove("history_delete_all", about, t("history.wipe.done"))]);
  }
  const showPicture = (r, file, what) => ask(`${what ? `${what}: ` : ""}${nameOf(r)}, ${when(r)}`, el("img", { class: "rh-picture", src: convertFileSrc(file), alt: "" }));
  const openSite = (r) => invoke("history_open_site", { uid: r ? view.uid : null, id: r ? r.id : null }).catch((e) => toast(String(e), true));
  async function exportCsv() {
    if (!view.uid || !view.shown) return toast(t("history.export.none"));
    try {
      const done = await invoke("history_export", { uid: view.uid });
      if (done) toast(tn("history.export.done", done.runs, { file: done.file }));
    } catch (error) { toast(t("history.export.failed", { error: String(error) }), true); }
  }

  // ---------------------------------------------------------------- the runs of the player's AniiLogs account
  let theirs = null, askedAt = 0;   // what the site has and this PC lacks (history_site_look), and when it was asked
  let whole = null;                 // the same of all runs, while only some are chosen
  const ALL = { kind: "all", from: "", to: "" };
  let range = ALL, looks = 0, reckoning = false; // the time chosen, never saved; a look at what is missing in it goes on
  let got = ALL;                    // what is being got
  let coming = null;                // how far getting them is (history_site_at), null: nothing was got
  let following = false, sheet = null, stopping = false, starting = false, answered = false;
  let due = false;                  // the site has answered while something was open: draw it once that is closed
  const someKind = () => view.kinds.some((k) => k.read && k.on);
  const siteReady = () => view.site.who === "ok" && view.on && view.there && !view.paused && someKind();
  // in the background, once the page is there: nothing waits for the site
  async function askSite() {
    const wait = theirs?.state === "ok" ? 10 * 60000 : options ? 30000 : 5 * 60000;
    if (!view || !siteReady() || coming?.busy || Date.now() - askedAt < wait) return;
    if ((view.site.asked || answered) && !options && view.runs) return; // (nothing here would show it)
    askedAt = Date.now();
    if (!(await look(false))) return; // (another time was chosen meanwhile)
    showRange(); // (for a question the player has opened meanwhile)
    if (options || !view.runs) busy() ? due = true : draw(); // (both say what there is to get)
    offer();
  }
  // `kept`: from what the site said already, it isn't asked again
  async function look(kept) {
    const mine = ++looks, about = range;
    reckoning = true;
    const said = await invoke("history_site_look", { range: about, kept }).catch(() => ({ state: "away" }));
    if (mine !== looks) return false;
    reckoning = false;
    theirs = said;
    if (about.kind === "all") whole = said;
    return true;
  }
  // something was switched, deleted or moved: other things are missing now
  const askAnew = () => { theirs = whole = null; askedAt = 0; };
  function chooseAll() {
    if (range.kind === "all") return;
    looks++; // (an answer about the other time that is still on its way doesn't count)
    reckoning = false;
    range = ALL;
    theirs = whole;
    if (!whole) askedAt = 0;
  }
  // why the time chosen is none, or ""
  const noRange = () => (range.kind !== "dates" ? "" : range.from === "?" || range.to === "?" || (!range.from && !range.to) ? t("history.range.pick") : range.from && range.to && range.from > range.to ? t("history.range.turned") : "");
  // (while the site can't be reached it is there to try again)
  const canGet = () => !coming?.busy && !reckoning && !noRange() && (theirs?.state === "away" || (theirs?.state === "ok" && (range.kind === "all" || theirs.runs + theirs.pictures > 0)));
  // Which runs to get: one row of buttons, and two days to pick. The page around it isn't drawn anew for a choice.
  function chooser() {
    if (range.from === "?" || range.to === "?") range = { ...range, from: "", to: "" }; // (its fields are empty now)
    const box = el("div", { class: "rh-range" });
    const names = [["all", t("history.range.all"), {}], ["season", t("history.range.season", { n: view.site.season }), {}], ["days30", t("history.range.days", { n: 30 }), { n: 30 }], ["days7", t("history.range.days", { n: 7 }), { n: 7 }], ["dates", t("history.range.dates"), {}]];
    const now = () => (range.kind === "days" ? `days${range.n}` : range.kind);
    const choose = async (to) => {
      range = to;
      const none = Boolean(noRange());
      if (none) looks++;
      reckoning = !none; // (the numbers there are belong to the time of before)
      showRange();
      if (!none && (await look(true))) showRange();
    };
    const buttons = names.map(([id, name, more]) => el("button", { type: "button", "aria-pressed": String(now() === id), "data-rh": `range-${id}`, onclick: () => { if (now() !== id) { void choose({ ...ALL, ...more, kind: id.replace(/\d+$/, "") }); mark(); } } }, name));
    // (A day that isn't one, 31 February or half typed, has no value either, and an empty field tells nobody when it is
    // typed into. It mustn't pass for "no day", which is open to that side.)
    const take = () => {
      if (range.kind !== "dates") return;
      const to = { ...range };
      for (const i of box.querySelectorAll(".rh-dates input")) to[i.name] = i.validity.badInput ? "?" : i.value;
      if (to.from !== range.from || to.to !== range.to) void choose(to);
    };
    const day = (key) => {
      const input = el("input", { type: "date", name: key, "data-rh": `range-${key}`, onchange: take, onkeyup: take, onblur: take });
      input.value = range[key].replace("?", "");
      return el("label", {}, t(`history.range.${key}`), input);
    };
    const mark = () => {
      buttons.forEach((b, i) => b.setAttribute("aria-pressed", String(now() === names[i][0])));
      box.querySelector(".rh-dates")?.remove();
      if (range.kind === "dates") box.append(el("div", { class: "rh-dates" }, day("from"), day("to")));
    };
    box.append(el("div", { class: "tabs", role: "group", "aria-label": t("history.range.label") }, buttons));
    mark();
    return box;
  }
  function showRange() {
    for (const node of document.querySelectorAll('[data-site="line"]')) node.textContent = missingLine();
    for (const node of document.querySelectorAll('[data-site="get"]')) node.disabled = !canGet();
  }
  function missingLine() {
    if (noRange()) return noRange();
    if (reckoning && theirs) return "…";
    if (theirs?.state !== "ok") return theirs ? t(`history.site.${theirs.state === "refused" ? "refused" : "away"}`) : t("history.site.asking");
    const all = range.kind === "all", some = theirs.runs || theirs.pictures;
    return [all ? tn("history.site.has", theirs.all) : "", theirs.runs ? tn("history.site.missing", theirs.runs) : "", theirs.pictures ? tn("history.site.pictures", theirs.pictures) : "",
      !all && !theirs.there ? t("history.range.none") : "", theirs.old ? keptFor() : "", theirs.also ? t(`history.site.${theirs.also}`) : theirs.there && !theirs.old && !some ? allHere(range) : ""].filter(Boolean).join(" ");
  }
  const covered = () => [...document.querySelectorAll(".modal")].some((m) => m.checkVisibility());
  // the question that comes by itself, once: whatever the answer, it isn't asked again
  function offer() {
    if (!view || range.kind !== "all" || view.site.asked || answered || !siteReady() || theirs?.state !== "ok" || !(theirs.runs || theirs.pictures) || coming?.busy || !isOpen() || document.hidden || covered() || busy()) return;
    askForThem(true);
  }
  const answer = () => { if (view.site.asked || answered) return; answered = true; void invoke("history_site_asked").catch(() => {}); };
  function askForThem(unasked) {
    chooseAll();
    let chosen = range;
    const closed = () => {
      chosen = range;
      chooseAll();
      answer();
      if (options || !view.runs) draw(); // (the page under it shows the numbers too: of all runs again)
      if (!theirs) void askSite();
    };
    ask(t("history.site.ask"), [chooser(), el("p", { "data-site": "line", role: "status" }, missingLine()), el("p", { class: "hint" }, t("history.site.note"))], [t("history.site.get"), () => getTheirs(chosen), true, { "data-site": "get" }],
      { no: t("history.site.not_now"), closed, unasked });
  }
  async function getTheirs(of) {
    if (starting || sheet) return; // (clicked twice)
    starting = true;
    answer();
    got = of;
    try { await invoke("history_site_get", { range: of }); } catch (error) { return toast(String(error), true); } finally { starting = false; }
    stopping = false;
    coming = { busy: true, done: 0, of: 0, runs: 0, pictures: 0, how: "" };
    const hide = button(t("history.site.hide"), () => { sheet?.remove(); sheet = null; draw(); focusOn("site-stop"); });
    sheet = el("div", { class: "modal rh-ask", tabIndex: -1, onkeydown: (e) => { if (e.key === "Escape") hide.click(); } }, el("section", { class: "modal-card", role: "dialog", "aria-modal": "true", "aria-label": t("history.site.getting") },
      el("h1", {}, t("history.site.getting")), ...progress(), el("p", { class: "hint" }, t("history.site.getting.note")), el("div", { class: "row end" }, stopButton(), hide)));
    document.body.append(sheet);
    hide.focus();
    void follow();
  }
  const focusOn = (...names) => names.map((n) => root.querySelector(`[data-rh="${n}"]`)).find((b) => b && !b.disabled)?.focus({ preventScroll: true });
  const stopButton = () => button(t("history.move.stop"), () => { stopping = true; tell(); void invoke("history_site_stop"); }, { "data-rh": "site-stop", disabled: stopping });
  const progress = () => [el("p", { "data-coming": "text" }, comingText()), el("progress", { class: "rh-progress", "data-coming": "bar", max: 1, value: share() })];
  const share = () => (coming.of ? coming.done / coming.of : 0);
  const comingText = () => [coming.runs ? tn("history.site.added.runs", coming.runs) : "", coming.of ? t("history.site.progress", { n: count.format(coming.done), of: count.format(coming.of) }) : coming.runs ? "" : t("history.site.asking")].filter(Boolean).join(" ");
  // the numbers alone, wherever they are shown: the list isn't drawn anew for them
  function tell() {
    for (const node of document.querySelectorAll("[data-coming]")) if (node.dataset.coming === "bar") node.value = share(); else node.textContent = comingText();
    for (const node of document.querySelectorAll('[data-rh="site-stop"]')) node.disabled = stopping;
  }
  // until it is over, also while another page is open
  async function follow() {
    if (following) return;
    following = true;
    for (;;) {
      const at = await invoke("history_site_at").catch(() => null);
      if (at) {
        const first = !coming?.busy && at.busy, runs = at.runs !== coming?.runs;
        coming = at;
        tell();
        if (!at.busy) break;
        if ((first || runs) && isOpen() && !listOpen()) void load(); // (the runs show at once)
      }
      await new Promise((r) => setTimeout(r, 500));
    }
    following = stopping = false;
    const held = sheet?.contains(document.activeElement);
    sheet?.remove();
    sheet = null;
    const added = [coming.runs ? tn("history.site.added.runs", coming.runs) : "", coming.pictures ? tn("history.site.added.pictures", coming.pictures) : ""].filter(Boolean).join(" ");
    const said = { stopped: t("history.site.stopped"), away: t("history.site.lost"), refused: t("history.site.refused"), folder: t("history.folder.away.only", { folder: view.folder }) };
    const end = coming.how === "done" ? (added ? "" : coming.of ? tn("history.site.added.pictures", 0) : allHere(got)) : said[coming.how] || t("history.site.failed");
    const unseen = coming.runs && !view.show_earlier ? `${t("history.set.earlier")}: ${t("history.set.earlier.hidden")}` : "";
    if (coming.how) toast([added, end, unseen].filter(Boolean).join(" "), !["done", "stopped"].includes(coming.how));
    askAnew();
    await load();
    if (options) await weigh();
    if (held) focusOn("site-get", "back", "options");
  }
  const comingNotice = () => (coming?.busy && !sheet ? el("div", { class: "rh-notice", role: "status" }, el("div", { class: "rh-coming" }, ...progress()), el("div", { class: "row" }, stopButton())) : null);
  const getButton = () => button(t("history.site.get"), () => getTheirs(range), { "data-rh": "site-get", "data-site": "get", disabled: !canGet() }); // (with nothing missing "All of them" still fills what earlier runs lack)
  // in the options: what there is to get, or why there is nothing
  function siteBox() {
    const who = view.site.who;
    const text = who !== "ok" ? t({ signed_out: "history.site.signed_out", no_character: "accounts.none" }[who] || "history.site.not_chosen") : !view.on ? t("history.set.keep.off") : !someKind() ? t("history.all_off.what") : view.paused ? t("history.paused.notice") : coming?.busy ? t("history.site.getting") : !view.there ? t("history.folder.away.only", { folder: view.folder })
      : theirs && !["ok", "refused", "away"].includes(theirs.state) ? "" : missingLine();
    const ready = siteReady(), choice = ready && ["ok", "away"].includes(theirs?.state) && !coming?.busy;
    return el("div", { class: "rh-folder" }, el("strong", {}, t("history.site.mine")), choice ? chooser() : null, el("div", {}, el("small", { role: "status", ...(ready && !coming?.busy ? { "data-site": "line" } : {}) }, text)), ready ? el("div", { class: "row" }, getButton()) : null);
  }

  // ---------------------------------------------------------------- the list
  const head = (title, right = [], back = null) => el("header", { class: "page-head" }, el("div", { class: "rh-title" }, back, el("h1", {}, title)), el("div", { class: "row" }, right));
  const nothing = (title, what, action) => el("div", { class: "rh-none" }, el("h3", {}, title), el("p", {}, what), action);
  const go = (to) => { options = to; chooseAll(); draw(); if (to) { void weigh(); void askSite(); } root.closest("main").scrollTop = 0; };
  const mark = (r) => el("span", { class: `rh-result is-${resultOf(r)}` }, el("i", { "aria-hidden": "true" }, RESULT[resultOf(r)]?.[0] || "?"), RESULT[resultOf(r)]?.[1] || r.result);
  function select(name, label, choices, now, onchange, disabled = false) {
    const box = el("select", { disabled, class: "rh-select", "data-rh": name, "aria-label": label, onchange: () => onchange(box.value) },
      choices.map(([value, text]) => el("option", { value }, text)));
    box.value = now || "";
    return box;
  }
  function filters() {
    return el("div", { class: "rh-filters" },
      select("boss", t("history.filter.boss"), [["", t("history.filter.boss_all")], ...view.page.bosses.map((b) => [b, b])], filter.boss, (boss) => change({ boss })),
      select("result", t("history.filter.result"), [["", t("history.filter.result_all")], ...Object.entries(RESULT).map(([id, r]) => [id, r[1]])], filter.result, (result) => change({ result })),
      select("time", t("history.filter.time"), [["", t("history.filter.time_all")], ["week", t("history.filter.week")], ["month", t("history.filter.month")]], filter.time, (v) => change({ time: v })),
      view.characters.length ? select("character", t("history.filter.character"), view.characters.map((c) => [c.uid, t("history.filter.character_is", { name: characterName(c) })]), view.uid,
        (v) => { uid = v; change({ boss: "" }); }) : null);
  }
  function totals() {
    const { totals: n, earlier } = view.page;
    const card = (title, value, extra) => el("div", { class: "card" }, el("h2", {}, title), el("p", {}, value), extra);
    const more = (count) => (count ? el("small", {}, t("history.total.earlier", { n: count })) : null);
    const part = (count, name) => { const i = el("i", { class: name }); i.style.flexGrow = count; return i; };
    return el("div", { class: "rh-totals" },
      card(t("history.total.attempts"), String(n.attempts), more(earlier.attempts)),
      card(t("history.total.clears"), String(n.cleared), more(earlier.cleared)),
      card(t("history.total.share"), n.share === null ? "–" : percent.format(n.share > 0 && n.share < 1 ? Math.min(0.99, Math.max(0.01, n.share)) : n.share), el("div", { class: "rh-bar" }, part(n.cleared, "is-cleared"), part(n.not_cleared, "is-not_cleared"))),
      card(t("history.total.open"), String(n.unknown + n.open), more(earlier.unknown + earlier.open)));
  }
  function detail(r) {
    const interlink = r.kind === "interlink";
    const seen = (m) => ["dps", "break", "taken", "heal"].some((k) => typeof m[k] === "number");
    const people = [...r.party, ...(r.cards || [])], read = people.some(seen);
    const picture = (file, name, what, none) => (file
      ? el("button", { type: "button", class: "rh-shot", "aria-label": name, title: name, "data-rh": what, onclick: () => showPicture(r, file, interlink ? name : "") }, el("img", { src: convertFileSrc(file), alt: "", loading: "lazy", onerror: (e) => e.target.closest(".rh-shot")?.replaceWith(el("div", { class: "rh-shot" }, none)) }))
      : el("div", { class: "rh-shot" }, none));
    const shots = el("div", { class: "rh-shots" }, picture(r.picture, t("history.detail.picture"), "shot", t("history.detail.no_picture")),
      interlink ? picture(r.battle_picture, t("history.detail.battle"), "shot2", read ? t("history.detail.battle_no_picture") : t("history.detail.battle_not_seen")) : null);
    const number = (n) => el("span", { class: "rh-num" }, typeof n === "number" ? count.format(n) : "–");
    const row = (m) => el("div", {}, el("span", {}, m.me ? t("history.detail.you", { name: m.name || shownName() }) : m.name || t("history.row.no_name"), m.aniimo ? el("small", {}, m.aniimo) : null),
      el("span", { class: "rh-high" }, typeof m.value === "number" ? count.format(m.value) : "–", m.stat ? el("small", {}, m.stat) : null),
      ...(seen(m) ? [m.dps, m.break, m.taken, m.heal].map(number) : [el("span", { class: "rh-unseen" }, t("history.detail.not_seen"))]));
    const note = (key) => el("p", { class: "hint" }, t(key));
    const team = people.length
      ? [el("div", {}, ...["history.detail.team", "history.detail.highlight"].map((k) => el("span", {}, t(k))), ...["history.detail.dps", "history.detail.break", "history.detail.taken", "history.detail.heal"].map((k) => el("span", { class: "rh-num" }, t(k)))),
        ...people.map(row), r.mates_left_out ? note("history.detail.alone") : null, interlink && !read ? note("history.detail.battle_note") : null]
      : r.team.length ? [el("div", { class: "is-one" }, t("history.detail.own")), ...r.team.map((name) => el("div", { class: "is-one" }, name))] : [note("history.detail.no_team")];
    const facts = [r.level ? t("history.detail.level", r.level) : r.result === "cleared" && r.stars ? t("history.detail.rating", { n: r.stars }) : left(r) ? t("history.detail.left", { n: left(r) }) : "",
      WHY[r.why] || "", r.start_not_seen && !r.earlier ? t("history.detail.start_not_seen") : ""].filter(Boolean).join(" · ");
    return el("div", { class: "rh-detail" }, shots, el("div", { class: "rh-team" }, team.filter(Boolean)),
      el("div", { class: "rh-actions" }, el("span", {}, facts), r.sent ? button(`${t("history.site.run")} ↗`, () => openSite(r), { "data-rh": "site" }) : null, button(t("history.detail.delete"), () => askDelete(r), { "data-rh": "delete" })));
  }
  function badge(r) {
    const node = el("span", { class: `rh-badge is-${r.kind}`, "aria-hidden": "true" }, nameOf(r).replace(/^(Young )?(Alpha|Omega) /, "").charAt(0));
    if (r.face) { node.dataset.face = r.face; showFace(node); }
    return node;
  }
  function line(r) {
    const now = open === r.id;
    const flip = () => { open = now ? "" : r.id; known.add(r.id); draw(); };
    const last = r.level ? t("history.row.level", { n: r.level.n }) : r.result === "cleared" ? (r.stars ? `${r.stars} ★` : "") : left(r) ? t("history.row.left", { n: left(r) }) : "";
    const node = el("div", { class: `rh-line${now ? " is-open" : ""}`, role: "button", tabIndex: 0, "aria-expanded": String(now), "data-rh": `run-${r.id}`,
      onclick: flip, onkeydown: (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); flip(); } } },
    el("span", { class: "rh-at" }, clock.format(date(r.at))),
    badge(r),
    el("div", {}, el("strong", {}, nameOf(r), r.best ? el("span", { class: "rh-best" }, `★ ${t("history.row.best")}`) : null, r.sent ? el("button", { type: "button", class: "rh-sent", title: t("history.site.sent"), "aria-label": t("history.site.sent"), "data-rh": `site-${r.id}`,
        onclick: (e) => { e.stopPropagation(); void openSite(r); }, onkeydown: (e) => e.stopPropagation() }, "↗") : null, known.has(r.id) || r.earlier ? null : el("span", { class: "rh-new" }, t("history.row.new"))),
      el("small", {}, [kindName(r.kind), r.kind === "interlink" ? weekName(r.at) : r.difficulty, r.earlier ? t("history.row.earlier") : ""].filter(Boolean).join(" · "))),
    el("div", {}, mark(r), reason(r) ? el("small", {}, reason(r)) : null),
    el("span", { class: "rh-num" }, time(r.time_s)), el("span", { class: "rh-num" }, dps(r.team_dps)), el("span", { class: "rh-num is-faint" }, last),
    el("span", { class: "is-faint", "aria-hidden": "true" }, now ? "▾" : "▸"));
    return now ? [node, detail(r)] : [node];
  }
  function dayHead(day, runs) {
    const today = new Date();
    const ago = Math.round((new Date(today.getFullYear(), today.getMonth(), today.getDate()) - day) / 864e5);
    const name = ago === 0 || ago === 1 ? relative.format(-ago, "day") : weekday.format(day);
    return el("div", { class: "rh-day" }, el("span", {}, `${first(name)}, ${shortDay(day)}`),
      el("span", {}, `${tn("history.day.runs", runs.length)}, ${tn("history.day.clears", runs.filter((r) => r.result === "cleared").length)}`));
  }
  function list() {
    const all = view.page.rows, days = new Map();
    for (const r of all) {
      const d = date(r.at), day = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
      if (days.has(day)) days.get(day).push(r); else days.set(day, [r]);
    }
    const out = [el("div", { class: "rh-line rh-columns" }, ...["", "", "", t("history.column.result")].map((x) => el("span", {}, x)),
      ...[t("history.column.time"), t("history.column.dps"), t("history.column.rating")].map((x) => el("span", { class: "rh-num" }, x)), el("span"))];
    let room = rows;
    for (const [day, runs] of days) {
      if (room <= 0) break;
      out.push(dayHead(new Date(day), runs), el("div", { class: "rh-list" }, runs.slice(0, room).flatMap(line)));
      room -= runs.length;
    }
    const more = all.length - rows;
    if (more > 0) out.push(button(t("history.more", { n: Math.min(STEP, more), left: more }), () => { rows += STEP; void load(); }, { class: "rh-more", "data-rh": "more" }));
    return out;
  }
  // what is different from usual, in one line each: nothing new is kept, or the folder can't be reached
  const notice = (text, ...buttons) => el("div", { class: "rh-notice", role: "status" }, el("span", {}, text), buttons.length ? el("div", { class: "row" }, buttons) : null);
  // (new runs wait only when some are kept)
  const awayNotice = () => (view.there ? null : notice(t(view.on && !view.paused && view.kinds.some((k) => k.on && k.read) ? "history.folder.away" : "history.folder.away.only", { folder: view.folder })));
  // after a move: what couldn't be proven or taken away is still in the old folder
  const copyNotices = () => view.copies.map((c) => notice(t(c.missing ? "history.copy.missing" : "history.copy.left", { folder: c.folder }), button(t("history.set.folder"), () => leftCopy(c.folder, true), { "data-rh": "copy" }), button(t("history.close"), () => leftCopy(c.folder, false), { "data-rh": "copy-close" })));
  async function leftCopy(folder, open) {
    try { await invoke("history_copy", { folder, open }); } catch (error) { toast(String(error), true); }
    fresh = true;
    await load();
  }
  const failedNotice = () => (view.error ? notice(t("history.failed", { error: view.error })) : null);
  const offNotice = () => (view.on ? null : notice(t(view.there ? "history.off.notice" : "history.set.keep.off"), button(t("history.set.keep"), () => flip(null, true), { "data-rh": "keep" }), button(`${t("history.site.own")} ↗`, () => openSite(null), { "data-rh": "own" })));
  // (switched off by the player's own switch, that line says enough)
  const pausedNotice = () => (view.on && view.paused ? notice(t("history.paused.notice")) : null);
  function logbook() {
    const kinds = view.kinds.filter((k) => k.on);
    const bar = head(t("history.title"), [button(t("history.export"), exportCsv, { "data-rh": "export" }), button(t("history.options"), () => go(true), { "data-rh": "options" })]);
    if (!kinds.length) return [bar, offNotice(), awayNotice(), ...copyNotices(), failedNotice(), nothing(t("history.all_off.title"), t("history.all_off.what"), button(t("history.all_off.button"), () => go(true)))];
    const tabs = el("div", { class: "tabs", role: "tablist", "aria-label": t("history.title") }, [{ id: "", name: t("history.kind.all") }, ...kinds].map((k) =>
      el("button", { type: "button", role: "tab", "aria-selected": String((filter.kind || "") === k.id), "data-rh": `kind-${k.id}`, onclick: () => change({ kind: k.id, boss: "" }) }, k.id ? kindName(k.id) : k.name)));
    const filtered = filter.boss || filter.result || filter.time || filter.kind;
    const body = view.page.rows.length ? list()
      : filter.kind && !kinds.find((k) => k.id === filter.kind).read ? [nothing(t("history.not_read.title"), t("history.not_read.what"))]
      : filtered && view.runs ? [nothing(t("history.no_match.title"), t("history.no_match.what"), button(t("history.no_match.button"), () => change({ kind: "", boss: "", result: "", time: "" }), { "data-rh": "clear" }))]
      : !view.there || !view.on || view.paused || view.error ? [] // (the notice says why)
      : [nothing(t("history.empty.title"), t("history.empty.what"), el("div", { class: "row" }, button(t("history.empty.button"), () => go(true)), theirs?.state === "ok" && theirs.runs ? button(t("history.site.mine"), () => askForThem(false), { "data-rh": "site-get" }) : null))];
    return [bar, offNotice(), pausedNotice(), awayNotice(), comingNotice(), ...copyNotices(), failedNotice(), tabs, view.there || view.runs ? totals() : null, filters(), view.newer ? el("p", { class: "hint" }, tn("history.newer", view.newer)) : null, ...body];
  }

  // ---------------------------------------------------------------- options
  async function flip(what, on) {
    let done = true;
    try { await invoke("history_switch", { what, on }); } catch (error) { done = false; toast(String(error), true); }
    fresh = true;
    askAnew();
    await load();
    return done;
  }
  let weighed = 0;
  async function weigh() {
    const mine = ++weighed;
    let now = null;
    try { now = await invoke("history_space"); } catch {}
    if (mine !== weighed) return; // (a later look counts)
    space = now;
    if (options) busy() ? due = true : draw();
  }
  const PART = { result_picture: [t("history.part.result_picture"), t("history.part.result_picture.what")], battle_picture: [t("history.part.battle_picture"), t("history.part.battle_picture.what")],
    mates: [t("history.part.mates"), t("history.part.mates.what")] };
  // off for new runs at once; what is kept already goes only when the player says so
  async function flipPart(id, on) {
    if (!(await flip(id, on)) || on) return;
    await weigh();
    const used = space?.parts[id];
    if (!used) return;
    ask(t("history.part.off.title", { part: PART[id][0] }), el("p", {}, t("history.part.off.what", { size: size(used) })), [t("history.part.remove"), async () => { await remove("history_delete_part", { part: id }, t("history.part.removed")); await weigh(); }], { no: t("history.part.keep") });
  }

  // how long runs are kept: "Always", or days
  const keptFor = () => `${t("history.set.old")}: ${days.format(view.keep_days)}`;
  const allHere = (of) => t(of.kind === "all" ? "history.site.all_here" : "history.range.here");
  const DAYS = [7, 14, 30, 60, 90, 180, 365];
  const days = intl((l) => new Intl.NumberFormat(l, { style: "unit", unit: "day", unitDisplay: "long" }));
  let choosing = 0;
  async function keepFor(n) {
    const mine = ++choosing; // (the latest choice counts: a slow folder takes a while to answer)
    const set = async (told) => {
      let more = 0;
      try { more = await invoke("history_keep_days", { days: n, told }); } catch (error) { toast(String(error), true); }
      if (more) return sure(more); // (more than the question said: asked anew)
      open = "";
      askAnew();
      await load();
      await weigh();
    };
    // (it is about every character, also those the page doesn't show now)
    const sure = (old) => ask(t("history.set.old.ask", { days: days.format(n) }), [el("p", {}, old ? t("history.set.old.ask.what", { n: count.format(old) }) : t("history.set.old.what")),
      view.characters.length > 1 ? el("p", {}, t("history.filter.character_is", { name: view.characters.map(characterName).join(", ") })) : null, old ? siteStays() : null],
    old ? [t("history.wipe.yes"), () => set(old)] : [days.format(n), () => set(0), true], { no: t("history.cancel") });
    draw(); // (the list shows what is chosen, not what is asked about)
    if (!n) return set(0);
    let old;
    try { old = await invoke("history_older", { days: n }); } catch (error) { if (mine === choosing) toast(String(error), true); return; }
    if (mine !== choosing) return;
    if (!old && view.keep_days && n >= view.keep_days) return set(0); // (kept for longer, and nothing goes: nothing to ask)
    sure(old);
  }

  // another folder: Windows' own window, then whether the runs go along
  // (`own`: back to aLogs' own, which no window needs to be open for)
  async function changeFolder(own) {
    let to;
    try { to = await invoke("history_pick_folder", { own }); } catch (error) { return toast(String(error), true); }
    if (!to) return;
    if (to.same) return toast(t("history.folder.same"));
    if (to.inside) return toast(t("history.move.inside"), true);
    const go = (take) => move(to.dir, take), no = t("history.cancel");
    const folder = el("p", { class: "rh-path" }, to.dir);
    const joins = to.holds ? el("p", {}, tn("history.move.joins", to.holds)) : null;
    if (!to.there) return ask(t("history.folder.pick"), [folder, to.dir === to.from ? null : el("p", {}, t("history.move.away", { folder: to.from })), joins], [t("history.move.use"), () => go(false), true], { no });
    if (!to.runs) return go(true);
    ask(t("history.move.title"), [folder, el("p", {}, tn("history.move.what", to.runs)), to.shared ? el("p", {}, t("history.move.shared.what")) : null, joins], [t("history.move.yes"), () => go(true), true], { no, other: [t("history.move.leave"), () => go(false)] });
  }
  async function move(dir, take) {
    const kept = view.keep_days;
    const step = el("p", {}, t("history.move.copying", { n: 0, of: "…" })), bar = el("progress", { class: "rh-progress", max: 1, value: 0 });
    const stop = button(t("history.move.stop"), () => { stop.disabled = true; void invoke("history_move_stop"); });
    const box = el("div", { class: "modal rh-ask" }, el("section", { class: "modal-card", role: "dialog", "aria-modal": "true", "aria-label": t("history.move.moving") }, el("h1", {}, t("history.move.moving")), step, bar,
      el("p", { class: "hint" }, t("history.move.note")), el("div", { class: "row end" }, stop)));
    if (take) { document.body.append(box); stop.focus(); }
    const looks = setInterval(async () => {
      const at = await invoke("history_moving").catch(() => null);
      if (!at) return;
      const copying = at.step === "copy";
      step.textContent = copying ? t("history.move.copying", { n: count.format(at.done), of: at.of ? count.format(at.of) : "…" }) : t("history.move.removing");
      bar.value = copying ? (at.of ? at.done / at.of : 0) : 1;
      if (!copying) stop.disabled = true;
    }, 250);
    let said, bad = false;
    try {
      const how = await invoke("history_move", { dir, take });
      said = t(how === "stopped" ? "history.move.stopped" : how === "left" ? "history.move.left" : how === "shared" ? "history.move.shared" : take ? "history.move.done" : "history.move.only");
    } catch (error) { [said, bad] = [String(error), true]; }
    toast(said, bad);
    clearInterval(looks);
    box.remove();
    fresh = true;
    askAnew();
    await load();
    // (the new folder held runs that nobody asked about)
    if (kept && !view.keep_days) toast(`${said} ${t("history.set.old")}: ${t("history.set.old.always")}`, bad);
    await weigh();
  }
  const toggle = (name, title, text, on, onchange) => el("label", { class: "toggle" }, el("input", { type: "checkbox", checked: on, "data-rh": `set-${name}`, onchange: (e) => onchange(e.target.checked) }), el("span"),
    el("div", {}, el("strong", {}, title), el("small", {}, text)));
  function settings() {
    const name = shownName(), group = (title, ...body) => el("div", { class: "group" }, el("h2", {}, title), ...body);
    const with_ = (text, bytes) => (space && view.there ? `${text} · ${size(bytes || 0)}` : text); // (gone, its numbers aren't known)
    return [
      head(t("history.options.title"), [], button(`‹ ${t("history.back")}`, () => go(false), { "data-rh": "back" })), pausedNotice(), awayNotice(), comingNotice(), ...copyNotices(), failedNotice(),
      group(t("history.set.place"), toggle("keep", t("history.set.keep"), t(view.on ? "history.set.keep.on" : "history.set.keep.off"), view.on, (on) => flip(null, on)),
        el("div", { class: "rh-folder" }, el("div", {}, el("strong", {}, view.folder), el("small", {}, !space || !view.there ? " " : space.runs ? tn("history.folder.runs", space.runs, { size: size(space.all) }) : t("history.folder.none"))),
          el("div", { class: "row" }, button(t("history.set.folder"), () => invoke("history_open_folder").catch((e) => toast(String(e), true)), { "data-rh": "folder" }), button(t("history.folder.change"), () => changeFolder(false), { "data-rh": "change" }),
          view.chosen ? button(t("history.folder.own"), () => changeFolder(true), { "data-rh": "own-folder" }) : null))),
      group(t("history.set.record"), el("h3", {}, t("history.set.kinds")),
        ...view.kinds.map((k) => toggle(k.id, kindName(k.id), k.on || !k.runs || !view.there ? (k.read ? with_(WHAT[k.id] || "", space?.kinds[k.id]) : WHAT[k.id]) : with_(t("history.set.hidden", { n: k.runs }), space?.kinds[k.id]), k.on, (on) => flip(k.id, on))),
        el("h3", {}, t("history.set.parts")), ...view.parts.map((p) => toggle(p.id, PART[p.id]?.[0] || p.id, with_(PART[p.id]?.[1] || "", space?.parts[p.id]), p.on, (on) => flipPart(p.id, on))),
        el("p", { class: "hint" }, with_(t("history.set.own"), space?.own))),
      group(t("history.set.earlier"), !view.there || view.error ? null : view.earlier_runs ? el("p", {}, tn("history.set.earlier.what", view.earlier_runs), view.from_site ? ` ${tn("history.set.earlier.site", view.from_site)}` : "") : null,
        siteBox(),
        toggle("earlier", t("history.set.earlier.show"), view.show_earlier ? t("history.set.earlier.shown") : t("history.set.earlier.hidden"), view.show_earlier, (on) => flip("earlier", on))),
      group(t("history.set.delete"), el("p", {}, t("history.set.delete.what")),
        el("div", { class: "rh-folder" }, el("div", {}, el("strong", {}, t("history.set.old")), el("small", {}, t(view.shared ? "history.set.old.shared" : "history.set.old.what"))),
          el("div", { class: "row" }, select("keep-days", t("history.set.old"), [["", t("history.set.old.always")], ...[...new Set([...DAYS, view.keep_days])].filter(Boolean).sort((a, b) => a - b).map((n) => [String(n), days.format(n)])], view.keep_days ? String(view.keep_days) : "", (v) => keepFor(Number(v)), view.shared && !view.keep_days))),
        el("div", { class: "row" }, view.uid ? button(t("history.wipe.character", { name }), () => askWipe(true), { disabled: !view.runs || !view.there, "data-rh": "wipe-one" }) : null, button(t("history.wipe.all"), () => askWipe(false), { disabled: !view.characters.length || !view.there, "data-rh": "wipe-all" }))),
    ];
  }

  // ---------------------------------------------------------------- drawing
  function draw() {
    if (!view) return;
    due = false;
    const main = root.closest("main"), top = main.scrollTop;
    const focused = root.contains(document.activeElement) ? document.activeElement.dataset.rh : null;
    root.replaceChildren(...(options ? settings() : logbook()).filter(Boolean));
    main.scrollTop = top;
    if (focused) [...root.querySelectorAll("[data-rh]")].find((x) => x.dataset.rh === focused)?.focus({ preventScroll: true });
  }
  // opened from the left menu: the list, with what came since as "New"
  document.querySelector('[data-page="history"]').addEventListener("click", () => { options = false; chooseAll(); void load(); });
});
