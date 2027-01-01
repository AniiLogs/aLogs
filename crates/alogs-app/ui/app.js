// (after the page's text is in: i18n.js)
window.alogsI18n.ready.then(() => {
  const invoke = window.__TAURI__.core.invoke;
  const { t, tn, serverText } = window.alogsI18n;   // the text in aLogs' language (i18n.js, docs/languages.md); serverText: the server's messages
  // Same defaults as bossbar/settings.py (the meter fills in anything missing the same way).
  const DEFAULTS = {
    // language_follow_game: aLogs in the game's language; language: "auto" or a website language code (when not following
    // the game); language_account: the language last agreed with the account (docs/languages.md)
    app: { welcome_done: false, show_guide: true, start_with_windows: false, close_to_tray: true, priority: "low", auto_download: true, beta_updates: false,
      photos_auto: false, photos_auto_since: 0, load_details: false, diagnostic_mode: false, language_follow_game: true, language: "auto", language_account: "" },
    meter: { enabled: true },
    sanctum: { enabled: true },
    audio_cues: { boss_kill: true },
    game: { window_title: "Aniimo", player_log: "" },
    overlay: { show: true, dps_window: true, hp_labels: true, attack_alert: true, in_recordings: true, backdrop: 0, world_position: "map", dps_locked: true, dps_example: false, dps_reset: 0,
      rush_position: "corner", result_seconds: 10 },
    capture: { game_window_only: false, look_interval: 0.05, fight_rate: 30, gpu_priority: "normal", test_frames: false, damage_numbers: false, debug_frames: false, end_screens: false, nobar_frames: false, keep_hours: 0 },
    results: { auto_open_battle_data: true, sim_gizmos: true, sim_gate: false, hold_inputs: true, hold_seconds: 60, egg_auto_next: true },
    leaderboard: { submit: false, automation: false, api_url: "https://aniilogs-api.pages.dev/api", link_character: true, include_screenshots: true, notify_sent: true, copy_link: false },
    // every plug-in's notices over the game: where and how (each plug-in's own on/off is on its page), and the button's
    notifications: { place: "top-right", comes: "fade", goes: "fade", moves: 0.3, stays: 3.5, locked: true, button: true },
    // General Settings › Network: the ping bottom left of the game (the meter draws it, overlay.rs)
    network: { overlay_ping: true },
    // General Settings › Performance (perf.js): the main switch (off) and each option's choice
    perf: window.alogsPerf?.defaults() || { on: false },
    // the settings the player changed themselves ("capture.keep_hours", ...): a default that changes in a later version
    // only moves the ones not listed, so a choice is never overwritten
    user_set: [],
  };
  let settings = structuredClone(DEFAULTS);
  let status = {};

  const $ = (selector, root = document) => root.querySelector(selector);
  const $$ = (selector, root = document) => [...root.querySelectorAll(selector)];
  const get = (path) => path.split(".").reduce((value, key) => value?.[key], settings);
  // What this window changed since its last save: only those are written over the file as it is then, so settings
  // saved meanwhile by another page (Sanctum Helper's on/off) or the button over the game are never overwritten by
  // this window's older copy (they were: turning Sanctum Helper off didn't stick past the next save).
  const changed = new Set();
  // a setting the player changed themselves goes on the list (see DEFAULTS.user_set)
  const markUserSet = (path) => {
    const list = Array.isArray(settings.user_set) ? settings.user_set : (settings.user_set = []);
    if (!list.includes(path)) { list.push(path); changed.add("user_set"); }
  };
  const set = (path, value) => {
    const keys = path.split(".");
    const last = keys.pop();
    keys.reduce((value, key) => (value[key] ??= {}), settings)[last] = value;
    changed.add(path);
  };
  // Defaults filled in under what was saved; keys this window doesn't know (another page's) are kept as they are.
  function merge(base, extra) {
    const out = structuredClone(base);
    for (const [key, value] of Object.entries(extra || {})) {
      if (out[key] && typeof out[key] === "object" && value && typeof value === "object") out[key] = merge(out[key], value);
      else out[key] = value;
    }
    return out;
  }
  // Settings kept under an older name, moved to where they are now - on load and on every save (a save starts from the
  // file, so a choice only moved in memory would be lost). Where notices show was the leaderboards'
  // (leaderboard.notify_place, notify_motion, notify_locked) until they became every plug-in's (notifications.*), and how
  // they move was one choice (motion) until 0.1.48: now how they come in and how they go. The meter does the same
  // (settings.rs, migrate_notices).
  function migrateStored(stored) {
    window.alogsPerf?.migrate(stored);           // options that moved to General › Performance come with what was picked
    const old = stored?.leaderboard;
    for (const key of old ? ["place", "motion", "locked"] : []) {
      if (old[`notify_${key}`] === undefined) continue;
      if (!stored.notifications || typeof stored.notifications !== "object") stored.notifications = {};
      if (stored.notifications[key] === undefined) stored.notifications[key] = old[`notify_${key}`];
      delete old[`notify_${key}`];
    }
    const notes = stored?.notifications;
    if (notes && typeof notes === "object" && notes.motion !== undefined) {
      const way = notes.motion === "slide" ? "edge" : notes.motion === "drop" ? "top" : "fade";
      for (const key of ["comes", "goes"]) if (notes[key] === undefined) notes[key] = way;
      delete notes.motion;
    }
    return stored;
  }
  // One save after the other. A setting changed again while a save is under way (it takes a moment) stays on the list for
  // the next one: it was forgotten before, and the first choice came back.
  let saving = Promise.resolve();
  const saveChanges = () => (saving = saving.catch(() => {}).then(saveNow));
  async function saveNow() {
    const fresh = merge(DEFAULTS, migrateStored(await invoke("get_settings")));
    const put = (path) => {
      const keys = path.split(".");
      const last = keys.pop();
      keys.reduce((value, key) => (value[key] ??= {}), fresh)[last] = structuredClone(get(path));
    };
    const sent = new Map();
    for (const path of changed) { put(path); sent.set(path, JSON.stringify(get(path))); }
    window.alogsPerf?.apply(fresh);               // each Performance option's own setting: the choice, or its default with the main switch off
    await invoke("save_settings", { settings: fresh });
    for (const [path, value] of sent) if (JSON.stringify(get(path)) === value) changed.delete(path);
    changed.forEach(put);
    settings = fresh;
  }

  // ---------------------------------------------------------------- toast
  let toastTimer = 0;
  // A short notice in the corner. Errors stay until closed (×) so there's time to read them; others go after a few
  // seconds, longer for longer text.
  function toast(text, bad = false) {
    const node = $("[data-toast]");
    node.replaceChildren(Object.assign(document.createElement("span"), { textContent: text }));
    node.classList.toggle("bad", bad);
    clearTimeout(toastTimer);
    if (bad) {
      const close = Object.assign(document.createElement("button"), { type: "button", className: "toast-close", textContent: "×", title: t("toast.close") });
      close.setAttribute("aria-label", t("toast.close"));
      close.addEventListener("click", () => { node.hidden = true; });
      node.append(close);
      node.setAttribute("role", "alert");
    } else {
      node.removeAttribute("role");
      toastTimer = setTimeout(() => { node.hidden = true; }, Math.max(3200, text.length * 60));
    }
    node.hidden = false;
  }
  window.alogsToast = toast;   // Sanctum Helper's page uses the same notice, so errors stay until closed there too

  // ---------------------------------------------------------------- navigation
  // (a plug-in of its own adds its button later: loadPlugins binds it with this too)
  const bindPage = (button) => button.addEventListener("click", (event) => {
    // AniiLogs clicked again while it is open: its Home. The way back from a page without the site's bar (Discord's
    // sign-in, or one that didn't load). (The second click of a double-click isn't one.)
    if (button.dataset.page === "site" && button.classList.contains("is-active") && event.detail < 2) siteAsked ??= "/";
    $$("[data-page]").forEach((b) => b.classList.toggle("is-active", b === button));
    $$("[data-page-body]").forEach((page) => page.classList.toggle("is-active", page.dataset.pageBody === button.dataset.page));
    placeSite();
    // which plug-in's page is open, if any: a plug-in whose plugin.json says "runs": "page" runs only then (plugin_host.rs)
    const page = String(button.dataset.page || "");
    invoke("plugin_viewing", { id: page.startsWith("plugin-") ? page.slice("plugin-".length) : null }).catch(() => {});
  });
  $$("[data-page]").forEach(bindPage);

  // ---------------------------------------------------------------- the AniiLogs website
  // The live site in a second webview (site.rs) laid exactly over the frame, so it is always the same as aniilogs.app.
  // The tabs are the site's too: its own bar, with the bell, the language and Settings beside them, so a page added to
  // the site is here without an update of aLogs. It is hidden whenever another page is open, and follows the frame when
  // the window is resized.
  let siteAsked = null;               // the page to go to, once ("/?view=profile"); null: the one that is open, at first Home
  // Whose sign-in this window uses: the game account's being played (accounts.rs; with the game closed, the one's played
  // last). It changes by itself when another account logs in to the game.
  let account = { token: "", uid: null, playing: null, state: null, sign_in: null, sign_ins: [], characters: [] };
  const signInToken = () => account.token || "";
  let siteSignedIn = false;   // the site view got its one-time sign-in from the app's account
  async function siteHandoff() {
    const token = signInToken();
    if (!token || siteSignedIn) return null;
    try {
      const response = await fetch(`${api()}/auth/app/site-handoff`, { method: "POST", headers: { authorization: `Bearer ${token}` }, signal: AbortSignal.timeout(10000) });
      if (!response.ok) return null;
      const handoff = (await response.json()).handoff || null;
      if (signInToken() !== token) return null;   // another account since: its own handoff follows
      siteSignedIn = true;
      return handoff;
    } catch { return null; }
  }
  const siteOpen = () => $('[data-page-body="site"]').classList.contains("is-active");
  // Shows the site over its frame, or hides it. Opening the page asks twice at once (the click, and the frame's first
  // size), and the first may still wait for its sign-in: so one call at a time, and what comes meanwhile is one more after
  // it, with what holds by then. Hiding never waits.
  let sitePlacing = false, sitePlaceAgain = false;
  async function placeSite() {
    if (!siteOpen()) {
      invoke("site_view", { open: false, path: null, theme: null, uid: null, auth: null, account: null, x: 0, y: 0, w: 0, h: 0 }).catch((error) => toast(String(error), true));
      return;
    }
    if (sitePlacing) { sitePlaceAgain = true; return; }
    sitePlacing = true;
    try {
      do { sitePlaceAgain = false; await showSite(); } while (sitePlaceAgain);
    } finally { sitePlacing = false; }
  }
  async function showSite() {
    if (!siteOpen()) return;
    const auth = await siteHandoff();
    if (!siteOpen()) {                 // another page was opened meanwhile: nothing over it, and the next time a new sign-in
      if (auth) siteSignedIn = false;
      return;
    }
    const frame = $("[data-site-frame]").getBoundingClientRect();
    const theme = (() => { try { return JSON.parse(localStorage.getItem("alogs:theme:v1") || "{}").theme; } catch { return null; } })();
    const path = siteAsked;
    siteAsked = null;
    await invoke("site_view", { open: true, path, theme: theme && theme !== "custom" ? theme : null, uid: account.characters.some((c) => c.uid === status.character?.uid && (!account.sign_in || c.sign_in === account.sign_in)) ? status.character.uid : null, auth, account: account.sign_in,
      x: frame.left, y: frame.top, w: frame.width, h: frame.height }).catch((error) => toast(String(error), true));
  }
  new ResizeObserver(() => { if (siteOpen()) placeSite(); }).observe($("[data-site-frame]"));
  // the window's zoom changed with its size (scale.rs): the frame may measure the same and still be elsewhere
  void window.__TAURI__.event.listen("scaled", () => { if (siteOpen()) placeSite(); }).catch(() => {});
  // DPS Meter: its sections are tabs across the top of the page
  // Tabs across the top of a page (DPS Meter, Leaderboards, General Settings): each page switches only its own panels.
  function showTab(page, name) {
    const body = $(`[data-page-body="${page}"]`);
    $$("[data-tab]", body).forEach((tab) => tab.setAttribute("aria-selected", String(tab.dataset.tab === name)));
    $$("[data-panel]", body).forEach((panel) => panel.classList.toggle("is-active", panel.dataset.panel === name));
  }
  $$("[data-tab]").forEach((tab) => tab.addEventListener("click", () => showTab(tab.closest("[data-page-body]").dataset.pageBody, tab.dataset.tab)));

  // ---------------------------------------------------------------- network
  // General Settings › Network (network.rs): one ping to the game's message server every 3 s, only while the tab is
  // open and the window shows; the area servers' connection times come from the game's log.
  const netPings = [];
  const netOpen = () => !document.hidden && $('[data-page-body="general"]').classList.contains("is-active")
    && $('[data-page-body="general"] [data-panel="network"]').classList.contains("is-active");
  const AREA_NAMES = { line: (n) => t("network.area.line", { n }), singleworld: () => t("network.area.singleworld"),
    dungeon: (n) => t("network.area.dungeon", { n }) };
  let netBusy = false;
  async function refreshNetwork() {
    if (netBusy || !netOpen()) return;
    netBusy = true;
    try {
      const net = await invoke("network_state");
      const ping = $("[data-net-ping]"), note = $("[data-net-ping-note]");
      const now = Date.now();
      if (typeof net.ping_ms === "number") netPings.push({ t: now, ms: net.ping_ms });
      while (netPings.length && now - netPings[0].t > 60_000) netPings.shift();
      ping.textContent = typeof net.ping_ms === "number" ? t("network.ms", { ms: Math.round(net.ping_ms) }) : "–";
      note.textContent = !net.playing ? t("network.ping.start_game")
        : !net.log ? t("network.ping.no_log")
        : !net.message ? t("network.ping.waiting")
        : net.ping_error === "bad_address" ? t("network.ping.failed.bad_address")
        : net.ping_error === "refused" ? t("network.ping.failed.refused")
        : net.ping_error ? t("network.ping.failed.no_answer") : "";
      const ms = netPings.map((p) => p.ms);
      $("[data-net-stats]").textContent = ms.length > 1
        ? t("network.stats", { low: Math.round(Math.min(...ms)), avg: Math.round(ms.reduce((a, b) => a + b, 0) / ms.length),
          high: Math.round(Math.max(...ms)) }) : "";
      const m = net.message;
      $("[data-net-server]").textContent = m ? `${m.region ? `${m.region} · ` : ""}${m.host}${m.host !== m.ip ? ` (${m.ip})` : ""}` : t("network.server.unknown");
      const list = $("[data-net-areas]");
      list.replaceChildren(...(net.areas || []).map((a, i) => {
        const li = document.createElement("li");
        const name = document.createElement("span");
        const area = (AREA_NAMES[a.kind] || (() => a.server.host))(a.number);
        name.textContent = i === 0 ? t("network.area.now", { name: area }) : area;
        const where = document.createElement("small");
        where.textContent = t("network.area.where", {
          server: `${a.server.region ? `${a.server.region} · ` : ""}${a.server.host !== a.server.ip ? `${a.server.host} · ` : ""}${a.server.ip}`, at: a.server.at });
        const took = document.createElement("strong");
        took.textContent = typeof a.handshake_ms === "number" ? t("network.ms", { ms: Math.round(a.handshake_ms) }) : "–";
        li.append(name, where, took);
        return li;
      }));
      if (!list.children.length) {
        const li = document.createElement("li");
        li.textContent = t("network.areas.none");
        list.append(li);
      }
    } catch (error) {
      $("[data-net-ping-note]").textContent = String(error);
    } finally { netBusy = false; }
  }
  setInterval(refreshNetwork, 3000);
  $('[data-page-body="general"] [data-tab="network"]').addEventListener("click", () => void refreshNetwork());
  document.addEventListener("visibilitychange", () => void refreshNetwork());

  // ---------------------------------------------------------------- themes
  // The AniiLogs site's themes (public/theme-shell.js): same presets, same colours, plus Custom. Only this window's
  // look changes, never the overlay. Kept in this window's own storage, not settings.json: it's this window's
  // look only, nothing the meter needs.
  const THEME_KEY = "alogs:theme:v1";
  const THEMES = {
    default: { label: t("themes.night"), colors: { background: "#0b1215", backgroundAlt: "#10242a", surface: "#121d21", surfaceRaised: "#1a2a2f",
      border: "#315057", text: "#f4f4e9", muted: "#9bb5b2", primary: "#62d9b3", secondary: "#2d9d82", highlight: "#f4bd4f" },
      accentText: "#79e5c2", coral: "#f48972" },
    meadow: { label: t("themes.meadow"), colors: { background: "#f8f2d7", backgroundAlt: "#ccebe4", surface: "#fffaf0", surfaceRaised: "#f3edd8",
      border: "#b7d2c7", text: "#24473f", muted: "#506a62", primary: "#4fcda5", secondary: "#258c76", highlight: "#f4bd4f" },
      accentText: "#1c756b", goldText: "#8a5a00", coral: "#b84c3b", coralText: "#a33d2d" },
    emberpup: { label: t("themes.emberpup"), colors: { background: "#111218", backgroundAlt: "#2b1815", surface: "#1c1d27", surfaceRaised: "#292a36",
      border: "#4b4650", text: "#fff4e8", muted: "#bdb4b5", primary: "#ff742e", secondary: "#d9471d", highlight: "#ffc857" },
      accentText: "#ffad82", coral: "#ff742e" },
    pawney: { label: t("themes.pawney"), colors: { background: "#0e1120", backgroundAlt: "#171b3a", surface: "#171b2d", surfaceRaised: "#232844",
      border: "#444d76", text: "#f5f4ff", muted: "#aeb3cf", primary: "#7a84f7", secondary: "#4d57bc", highlight: "#ee8bd4" },
      accentText: "#adb5ff", coral: "#ee8bd4" },
  };
  const COLOR_LABELS = { background: t("themes.color.background"), backgroundAlt: t("themes.color.background_alt"),
    surface: t("themes.color.surface"), surfaceRaised: t("themes.color.surface_raised"), border: t("themes.color.border"),
    text: t("themes.color.text"), muted: t("themes.color.muted"), primary: t("themes.color.primary"),
    secondary: t("themes.color.secondary"), highlight: t("themes.color.highlight") };
  const hex = (value, fallback) => (/^#[0-9a-f]{6}$/iu.test(String(value || "")) ? String(value).toLowerCase() : fallback);
  const luminance = (color) => {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16) / 255)
      .map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const contrast = (a, b) => { const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const readable = (background) => (contrast("#08110f", background) >= contrast("#fffdf3", background) ? "#08110f" : "#fffdf3");
  const mixColor = (a, b, share) => `#${[1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * share
    + parseInt(b.slice(i, i + 2), 16) * (1 - share)).toString(16).padStart(2, "0")).join("")}`;
  function savedTheme() {
    try {
      const saved = JSON.parse(localStorage.getItem(THEME_KEY) || "{}");
      return { theme: saved.theme === "custom" || THEMES[saved.theme] ? saved.theme : "default", custom: saved.custom || {} };
    } catch {
      return { theme: "default", custom: {} };
    }
  }
  function customColors(custom) {
    return Object.fromEntries(Object.entries(THEMES.default.colors).map(([key, fallback]) => [key, hex(custom[key], fallback)]));
  }
  let pageTheme = null;          // the colours as plug-ins' pages get them
  function applyTheme(theme, custom) {
    const preset = THEMES[theme];
    const c = preset ? preset.colors : customColors(custom);
    const light = luminance(c.background) > 0.4;
    // accent as text: the preset's own readable shade; for Custom, the accent itself when it reads on the panels
    const accentText = preset ? preset.accentText : (contrast(c.primary, c.surface) >= 3 ? c.primary : c.text);
    // the highlight as text (notices, paths): the light theme's gold doesn't read on its pale panels
    const goldText = preset ? preset.goldText ?? c.highlight : (contrast(c.highlight, c.surface) >= 4.5 ? c.highlight : c.text);
    // the coral as text (.note-warn: the English OCR warning's title, an out-of-date version's): 4.5:1 on its box (8%
    // coral) over the page and the panels. Meadow's coral gave 4.08:1 (3.61 on the page's glow), and Custom's fixed
    // coral 2.27:1 on a white one; Custom takes it where it reads, else Meadow's darker one, else its own text colour
    const coral = preset ? preset.coral : "#f48972";
    const coralText = preset ? preset.coralText ?? coral : [coral, THEMES.meadow.coralText].find((shade) =>
      [c.background, c.backgroundAlt, c.surface].every((base) => contrast(shade, mixColor(coral, base, 0.08)) >= 4.5)) ?? c.text;
    const vars = { "--bg": c.background, "--bg-2": c.backgroundAlt, "--panel": c.surface, "--panel-2": c.surfaceRaised, "--line": c.border,
      "--text": c.text, "--muted": c.muted, "--accent": c.primary, "--accent-2": c.secondary, "--gold": c.highlight,
      "--coral": coral, "--coral-text": coralText, "--accent-text": accentText, "--gold-text": goldText, "--on-accent": readable(c.primary) };
    Object.entries(vars).forEach(([name, value]) => document.documentElement.style.setProperty(name, value));
    document.documentElement.style.colorScheme = light ? "light" : "dark";
    // plug-ins' own pages take the same colours (docs/plugin-makers.md): with each state they ask for, and at once on a change
    pageTheme = { scheme: light ? "light" : "dark", colors: vars };
    for (const frame of document.querySelectorAll("iframe.plugin-frame")) frame.contentWindow?.postMessage({ alogs: 1, request: null, theme: pageTheme }, "*");
  }
  function saveTheme(theme, custom, share = true) {
    try { localStorage.setItem(THEME_KEY, JSON.stringify({ theme, custom })); } catch { /* the theme still applies now */ }
    applyTheme(theme, custom);
    renderThemes();
    if (share) void shareTheme(theme, custom);           // signed in: the website follows (shared with the website, below)
  }
  function renderThemes() {
    const { theme, custom } = savedTheme();
    const box = $("[data-themes]");
    const swatch = (colors) => {
      const strip = document.createElement("span");
      strip.className = "theme-swatch";
      strip.style.background = colors.background;
      for (const key of ["surface", "primary", "highlight", "text"]) {
        const dot = document.createElement("i");
        dot.style.background = colors[key];
        strip.append(dot);
      }
      return strip;
    };
    const cards = [...Object.entries(THEMES).map(([id, preset]) => [id, preset.label, preset.colors]), ["custom", t("themes.custom"), customColors(custom)]]
      .map(([id, label, colors]) => {
        const card = document.createElement("button");
        card.type = "button";
        card.className = `theme-card${id === theme ? " is-active" : ""}`;
        card.setAttribute("aria-pressed", String(id === theme));
        card.append(swatch(colors), Object.assign(document.createElement("span"), { textContent: label }));
        card.addEventListener("click", () => saveTheme(id, id === "custom" && !Object.keys(custom).length
          ? { ...THEMES[theme]?.colors ?? customColors(custom) } : custom));   // Custom starts from the theme you had
        return card;
      });
    box.replaceChildren(...cards);
    const editor = $("[data-theme-custom]");
    editor.hidden = theme !== "custom";
    if (theme !== "custom") return;
    const colors = customColors(custom);
    editor.querySelector("[data-theme-colors]").replaceChildren(...Object.entries(COLOR_LABELS).map(([key, label]) => {
      const row = document.createElement("label");
      row.className = "theme-color";
      const input = Object.assign(document.createElement("input"), { type: "color", value: colors[key] });
      input.addEventListener("input", () => applyTheme("custom", { ...colors, [key]: input.value }));
      input.addEventListener("change", () => saveTheme("custom", { ...customColors(savedTheme().custom), [key]: input.value }));
      row.append(input, Object.assign(document.createElement("span"), { textContent: label }));
      return row;
    }));
  }
  $("[data-theme-reset]").addEventListener("click", () => saveTheme("custom", { ...THEMES.default.colors }));
  applyTheme(savedTheme().theme, savedTheme().custom);
  renderThemes();

  // ---------------------------------------------------------------- screen capture switch
  // DPS Meter › Run the DPS meter: the same switch as the button over the game (overlay_button.rs); the button's own
  // changes (a click, its right-click menu) arrive as "capture-switch" events.
  let captureOn = true;      // the switch as last shown (the sidebar's "Meter off" follows it)
  function showCaptureSwitch(info) {
    if (!info) return;
    $("[data-capture-meter]").checked = info.capture_on;   // DPS Meter › Meter › Run the DPS meter
    $('[data-nav-switch="dps"]').setAttribute("aria-checked", String(Boolean(info.capture_on)));
    captureOn = info.capture_on;
    $("[data-capture-button]").checked = info.show;
    $("[data-capture-lock]").checked = info.locked;
    $("[data-capture-always]").checked = Boolean(info.always);
    if (info.hide_ms !== undefined) $("[data-capture-hide]").value = String(info.hide_ms);
    $("[data-capture-hide]").disabled = Boolean(info.always);   // always shown: nothing to hide
    $("[data-capture-default-icon]").disabled = !info.custom_icon;
    $("[data-capture-reset]").disabled = info.in_row !== false;
    if (!capturingKey) $("[data-capture-hotkey]").textContent = info.hotkey_label || t("button.key.none");
    if (!pickingPad) showPad($("[data-capture-pad]"), info.pad_buttons, info.pad_label || t("button.key.none"));
  }
  async function captureSwitch() {
    // listening first, each on its own: a failed first read no longer leaves the page deaf to the button's changes
    try { await window.__TAURI__.event.listen("capture-switch", (event) => showCaptureSwitch(event.payload)); } catch { /* none */ }
    // the button over the game switches every plug-in: all off, or back on as they were. The meter's own switch comes
    // with "capture-switch"; Sanctum Helper's and the leaderboards' follow here
    try {
      await window.__TAURI__.event.listen("plugins-switch", (event) => {
        const on = event.payload || {};
        for (const p of pluginList) {
          if (typeof on[p.id] !== "boolean" || !String(p.switch).startsWith("/")) continue;   // the meter's: capture-switch
          // already saved by the app: kept out of this window's own changes, whose next save would write it again
          const keys = p.switch.slice(1).split("/");
          const last = keys.pop();
          keys.reduce((value, key) => (value[key] ??= {}), settings)[last] = on[p.id];
        }
        fill();
      });
    } catch { /* none */ }
    try {
      await window.__TAURI__.event.listen("sanctum-switch", (event) => {
        settings.sanctum = { ...(settings.sanctum || {}), enabled: Boolean(event.payload) };
        document.dispatchEvent(new CustomEvent("sanctum-enabled", { detail: Boolean(event.payload) }));
      });
    } catch { /* none */ }
    try {
      showCaptureSwitch(await invoke("capture_switch"));
    } catch {
      // an app without the switch
    }
  }
  const setSwitch = async (change) => showCaptureSwitch(await invoke("set_capture_switch", change));
  $("[data-capture-meter]").addEventListener("change", (event) => setSwitch({ captureOn: event.target.checked }));
  // the sidebar's switches: flipping one doesn't open its page
  async function setSanctum(on) {
    try {
      const stored = await invoke("get_settings");
      stored.sanctum = { ...(stored.sanctum || {}), enabled: on };
      await invoke("save_settings", { settings: stored });
      settings.sanctum = { ...(settings.sanctum || {}), enabled: on };
      showSanctumSwitch(on);
      document.dispatchEvent(new CustomEvent("sanctum-enabled", { detail: on }));   // its page's toggle follows
      toast(on ? t("toast.sanctum.starting") : t("toast.sanctum.stopped"));
    } catch (error) {
      toast(String(error), true);
    }
  }
  // Overlay › Placement: forget every mode's dragged spot (the meter watches overlay.dps_reset)
  $("[data-dps-reset]")?.addEventListener("click", async () => {
    try {
      const stored = await invoke("get_settings");
      stored.overlay = { ...(stored.overlay || {}), dps_reset: (Number(stored.overlay?.dps_reset) || 0) + 1 };
      await invoke("save_settings", { settings: stored });
      settings.overlay = { ...(settings.overlay || {}), dps_reset: stored.overlay.dps_reset };
      toast(t("toast.dps_reset"));
    } catch (error) {
      toast(String(error), true);
    }
  });
  const showSanctumSwitch = (on) => $('[data-nav-switch="sanctum"]').setAttribute("aria-checked", String(on !== false));
  document.addEventListener("sanctum-enabled", (event) => showSanctumSwitch(event.detail));
  const bindNavSwitch = (sw) => {
    const flip = (event) => {
      event.preventDefault(); event.stopPropagation();
      const on = sw.getAttribute("aria-checked") !== "true";
      if (sw.dataset.navSwitch === "dps") void setSwitch({ captureOn: on });
      else if (sw.dataset.navSwitch === "leaderboards") { set("leaderboard.submit", on); markUserSet("leaderboard.submit"); fill(); scheduleSave(on ? t("save.leaderboards.on") : t("save.leaderboards.off")); }
      else if (sw.dataset.navSwitch.startsWith("plugin:")) {   // a plug-in of its own: its /plugins/<id>/enabled
        const key = `plugins.${sw.dataset.navSwitch.slice(7)}.enabled`;
        set(key, on); markUserSet(key); fill(); scheduleSave();
      }
      else void setSanctum(on);
    };
    sw.addEventListener("click", flip);
    sw.addEventListener("keydown", (event) => { if (event.key === " " || event.key === "Enter") flip(event); });
  };
  $$("[data-nav-switch]").forEach(bindNavSwitch);
  $("[data-capture-button]").addEventListener("change", (event) => setSwitch({ show: event.target.checked }));
  $("[data-capture-lock]").addEventListener("change", (event) => setSwitch({ locked: event.target.checked }));
  $("[data-capture-always]").addEventListener("change", (event) => setSwitch({ always: event.target.checked }));
  $("[data-capture-hide]").addEventListener("change", (event) => setSwitch({ hideMs: Number(event.target.value) }));
  $("[data-capture-reset]").addEventListener("click", () => setSwitch({ resetPosition: true }));
  $("[data-capture-default-icon]").addEventListener("click", () => setSwitch({ defaultIcon: true }));
  $("[data-capture-choose-icon]").addEventListener("click", async () => showCaptureSwitch(await invoke("capture_choose_icon")));

  // The hotkey: the next key pressed, shown under the button the way the game labels its own keys. Keys the game
  // uses by default get a warning (they'd do both); the hotkey only works while the game is in front.
  const GAME_KEYS = new Set(["Tab", "Enter", "Escape", "Space", "ShiftLeft", "ShiftRight", "ControlLeft", "ControlRight",
    "AltLeft", "AltRight", "Backquote", "Minus", "Equal", "Backslash", "Comma", "Period", "Slash", "PageUp", "PageDown",
    "Delete", "End", "ArrowLeft", "ArrowRight", "NumpadMultiply"]);
  const gameUses = (code) => GAME_KEYS.has(code) || /^(Key[A-Z]|Digit\d|F([1-9]|1[0-2]))$/.test(code);
  const KEY_LABELS = { Insert: "Ins", Home: "Home", Pause: "Pause", ScrollLock: "ScrLk", BracketLeft: "[", BracketRight: "]",
    Semicolon: ";", Quote: "'", NumLock: "NumLk", NumpadDivide: "Num /", NumpadSubtract: "Num -", NumpadAdd: "Num +",
    NumpadEnter: "Num Ent", NumpadDecimal: "Num .", ArrowUp: "Up", ArrowDown: "Down" };
  const keyLabel = (event) => KEY_LABELS[event.code] || (event.code.startsWith("Numpad") ? `Num ${event.code.slice(6)}`
    : event.code.replace(/^Key|^Digit/, "")).slice(0, 8);
  var capturingKey = false;   // var: showCaptureSwitch above reads it
  $("[data-capture-hotkey]").addEventListener("click", (event) => {
    capturingKey = true;
    event.target.textContent = t("button.key.press");
    $("[data-capture-hotkey-note]").textContent = "";
  });
  const stopPicking = async () => {                                              // cancelled: show the key as it is
    if (!capturingKey) return;
    capturingKey = false;
    showCaptureSwitch(await invoke("capture_switch"));
  };
  window.addEventListener("blur", () => void stopPicking());
  document.addEventListener("mousedown", (event) => {
    if (!event.target.closest("[data-capture-hotkey]")) void stopPicking();      // clicked anywhere else
  });
  window.addEventListener("keydown", async (event) => {
    if (!capturingKey) return;
    event.preventDefault();
    if (["Shift", "Control", "Alt", "Meta"].includes(event.key)) return;           // a modifier alone isn't a hotkey
    if (event.code === "Escape") { await stopPicking(); return; }
    capturingKey = false;
    // with Ctrl, Alt or Shift held: a combination (RegisterHotKey's MOD_ALT 1, MOD_CONTROL 2, MOD_SHIFT 4)
    const mods = (event.altKey ? 1 : 0) | (event.ctrlKey ? 2 : 0) | (event.shiftKey ? 4 : 0);
    const label = [event.ctrlKey && "Ctrl", event.altKey && "Alt", event.shiftKey && "Shift", keyLabel(event)].filter(Boolean).join("+");
    $("[data-capture-hotkey-note]").textContent = !mods && gameUses(event.code)
      ? t("button.key.game_uses", { key: label }) : "";
    await setSwitch({ hotkey: { vk: event.keyCode, mods, label } });
  }, true);
  $("[data-capture-hotkey-clear]").addEventListener("click", () => setSwitch({ hotkey: { vk: 0, label: "" } }));

  // The controller hotkey: the buttons held together until they're let go (gamepad.rs bits; LT/RT past half way)
  const PAD_NAMES = [[0x100, "LB"], [0x200, "RB"], [0x10000, "LT"], [0x20000, "RT"], [0x400, "Xbox"], [0x20, "View"],
    [0x10, "Menu"], [0x40, "LS"], [0x80, "RS"], [0x1, "Up"], [0x2, "Down"], [0x4, "Left"], [0x8, "Right"], [0x1000, "A"],
    [0x2000, "B"], [0x4000, "X"], [0x8000, "Y"]];
  let padIcons = {};   // each button's icon from the player's Steam (pad_icons.rs), a mask; none without Steam: names
  invoke("capture_pad_icons").then(async (icons) => { padIcons = icons || {}; showCaptureSwitch(await invoke("capture_switch")); }).catch(() => {});
  function showPad(button, buttons, label) {
    const held = PAD_NAMES.filter(([bit]) => buttons & bit);
    button.removeAttribute("aria-label");
    if (!held.length || !held.every(([bit]) => padIcons[bit])) { button.textContent = label; return; }
    button.setAttribute("aria-label", label);
    button.replaceChildren(...held.map(([bit]) => {
      const icon = document.createElement("i");
      icon.className = "pad-icon";
      icon.style.maskImage = `url("${padIcons[bit]}")`;
      return icon;
    }));
  }
  const padLabel = (buttons) => PAD_NAMES.filter(([bit]) => buttons & bit).map(([, name]) => name).join("+");
  const STEAMS_PAIR = 0x100 | 0x400;
  var pickingPad = false;   // var: showCaptureSwitch above reads it
  $("[data-capture-pad]").addEventListener("click", async (event) => {
    if (pickingPad) return;
    pickingPad = true;
    const button = event.currentTarget, note = $("[data-capture-pad-note]");
    button.textContent = t("button.pad.hold"); note.textContent = "";
    let most = 0;
    const until = Date.now() + 10000;
    try {
      while (Date.now() < until) {
        const held = await invoke("capture_pad_held");
        if (held) most |= held;
        else if (most) break;                                   // let go: that's the combination
        showPad(button, most, most ? padLabel(most) : t("button.pad.hold"));
        await new Promise((resolve) => setTimeout(resolve, 40));
      }
      pickingPad = false;
      // LB and Xbox held together open Steam's menu (Steam's own shortcut on a controller): not a hotkey, nor with more
      if ((most & STEAMS_PAIR) === STEAMS_PAIR) { note.textContent = t("button.pad.steam", { buttons: "LB + Xbox" }); showCaptureSwitch(await invoke("capture_switch")); }
      else if (most) await setSwitch({ pad: { buttons: most, label: padLabel(most) } });
      else { note.textContent = t("button.pad.none_pressed"); showCaptureSwitch(await invoke("capture_switch")); }
    } catch {
      pickingPad = false;
      showCaptureSwitch(await invoke("capture_switch"));
    }
  });
  $("[data-capture-pad-clear]").addEventListener("click", () => setSwitch({ pad: { buttons: 0, label: "" } }));

  // ---------------------------------------------------------------- plug-ins
  // The one list of plug-ins (bossbar/plugins.json, the meter reads it too): which the button over the game switches
  // (General Settings, made from the list) and each one's status under its name in the sidebar.
  let pluginList = [];
  async function loadPlugins() {
    try { pluginList = (await invoke("plugins")).plugins || []; } catch { pluginList = []; }
    const anchor = $("[data-button-controls]");
    if (anchor) {
      anchor.replaceChildren();
      // every plug-in by default: in DEFAULTS too, which each save starts from (with the file)
      DEFAULTS.button = { controls: Object.fromEntries(pluginList.filter((p) => !p.full_page).map((p) => [p.id, true])) };
      settings = merge(DEFAULTS, settings);
      for (const p of pluginList.filter((x) => !x.full_page)) {   // (one with the whole page has no switch: plugins.rs)
        const label = document.createElement("label");
        label.className = "toggle";
        const input = document.createElement("input");
        input.type = "checkbox";
        input.dataset.k = `button.controls.${p.id}`;
        const strong = document.createElement("strong");
        strong.textContent = p.name;
        const small = document.createElement("small");
        small.textContent = p.about || "";
        const text = document.createElement("div");
        text.append(strong, small);
        label.append(input, document.createElement("span"), text);
        anchor.append(label);
        bindSetting(input);
      }
    }
    try { hosting = await invoke("plugin_hosting"); } catch { hosting = null; }
    for (const p of pluginList.filter((p) => p.outside)) addOwnPlugin(p);
    for (const p of pluginList) {
      const nav = $(`.nav [data-page="${navPage(p)}"] > span:first-child`);
      if (nav && !nav.querySelector("[data-plugin-status]")) {
        const line = document.createElement("small");
        line.className = "nav-status";
        line.dataset.pluginStatus = p.id;
        nav.append(line);
      }
    }
    fill();
    if (hosting) showHosting();
  }
  // the sidebar button of a plug-in: its own page's, or the one aLogs keeps for it (Sanctum Helper's)
  const navPage = (p) => (String(p.page).endsWith(".html") ? `plugin-${p.id}` : p.page);

  // ---------------------------------------------------------------- plug-ins of their own (plugin_host.rs)
  // Installed from the owner's signed list of approved plug-ins (or, with --dev-plugins, unsigned ones from
  // plugins-dev): each its own sidebar entry with a switch, its own page and General Settings tab (its .html files, in a
  // sandboxed frame), and "Update available" under its name when the list has a newer one. docs/plugin-makers.md.
  let hosting = null;
  let lights = {};   // {id: running} of the plug-ins with the whole page (plugin_lights)
  // what: which of its files this is (plugin_hosting's "pageFile" or "settingsFile"), for freshFrames
  const frameFor = (id, file, what) => {
    const frame = document.createElement("iframe");
    frame.className = "plugin-frame";
    frame.dataset.pluginId = id;
    frame.dataset.what = what;
    frame.dataset.file = file;
    frame.setAttribute("sandbox", "allow-scripts");   // no same origin: it reaches aLogs only through messages
    // convertFileSrc encodes the whole path as one piece (C%3A%5C...%5Cindex.html), so the page's own relative files
    // (style.css, alogs.js) would be looked for at the top of asset.localhost and refused: its folders become real
    // path pieces again (the asset protocol decodes and canonicalizes the path)
    frame.src = window.__TAURI__.core.convertFileSrc(file).replace(/%5C|%2F/gi, "/");
    return frame;
  };
  // A sidebar entry, a page and (if it has settings) a General Settings tab, made once per plug-in.
  function addOwnPlugin(p) {
    const page = navPage(p);
    const hostInfo = (hosting?.plugins || []).find((h) => h.id === p.id) || {};
    if (p.sidebar === false) return;   // its row in General Settings › Plug-ins is all it has (pluginTab)
    if (page === `plugin-${p.id}` && !$(`.nav [data-page="${page}"]`)) {
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.page = page;
      const name = document.createElement("span");
      name.textContent = p.name;
      // one whose page is the whole right side (plugin.json "full_page": Mirrorsea Studio): no switch, name, description
      // or edges, and a light where the switch would be (owner, 29 Dec 2026: "maybe a green orb when it's running. grey
      // orb when it's not running")
      const full = Boolean(p.full_page);
      const sw = document.createElement("span");
      if (full) {
        sw.className = "nav-light";
        sw.setAttribute("role", "img");
        sw.dataset.navLight = p.id;
      } else {
        sw.className = "nav-switch";
        sw.setAttribute("role", "switch");
        sw.tabIndex = 0;
        sw.dataset.navSwitch = `plugin:${p.id}`;
        sw.title = t("plugins.switch", { name: p.name });
      }
      button.append(name, sw);
      $('.nav [data-page="site"]').before(button);
      bindPage(button);
      if (!full) bindNavSwitch(sw);
      const section = document.createElement("section");
      section.className = full ? "page page-plugin is-full" : "page page-wide page-plugin";
      section.dataset.pageBody = page;
      const head = document.createElement("header");
      head.className = "page-head";
      const h1 = document.createElement("h1");
      h1.textContent = p.name;
      head.append(h1);
      const lead = document.createElement("p");
      lead.className = "lead";
      lead.textContent = p.about || "";
      if (!full) section.append(head, lead);
      if (hostInfo.pageFile) {
        const frame = frameFor(p.id, hostInfo.pageFile, "pageFile");
        section.append(frame);
      }
      $("main").append(section);
    }
    if (hostInfo.settingsFile && !$(`[data-page-body="general"] [data-tab="plugin-${p.id}"]`)) {
      const tab = document.createElement("button");
      tab.type = "button";
      tab.setAttribute("role", "tab");
      tab.setAttribute("aria-selected", "false");
      tab.dataset.tab = `plugin-${p.id}`;
      tab.textContent = p.name;
      $('[data-page-body="general"] .tabs').append(tab);
      tab.addEventListener("click", () => showTab("general", tab.dataset.tab));
      const panel = document.createElement("div");
      panel.className = "dps-panel";
      panel.dataset.panel = `plugin-${p.id}`;
      const frame = frameFor(p.id, hostInfo.settingsFile, "settingsFile");
      panel.append(frame);
      $('[data-page-body="general"]').append(panel);
    }
  }
  // A plug-in updated while aLogs runs: its page and settings are shown from the new version's folder, and a settings tab
  // the new version no longer has goes away (owner, 20 Dec 2026: Overworld Map's stayed until aLogs was restarted). Its
  // name and description follow too: a new version may be called something else (Overworld Map became Idyll Helper).
  function freshFrames() {
    for (const { id, name, about, builtInPage } of hosting.plugins) {
      const known = pluginList.find((x) => x.id === id);
      if (builtInPage || !known || (known.name === name && (known.about || "") === (about || ""))) continue;
      Object.assign(known, { name, about });
      const label = $(`.nav [data-page="plugin-${id}"] > span:first-child`);
      if (label) label.firstChild.data = name;   // its version line stays under it
      const sw = $(`[data-nav-switch="plugin:${id}"]`);
      if (sw) sw.title = t("plugins.switch", { name });
      const page = $(`[data-page-body="plugin-${id}"]`);
      if (page && $("h1", page)) { $("h1", page).textContent = name; $(".lead", page).textContent = about || ""; }
      const tab = $(`[data-page-body="general"] [data-tab="plugin-${id}"]`);
      if (tab) tab.textContent = name;
    }
    for (const frame of $$("iframe.plugin-frame")) {
      const { pluginId: id, what, file } = frame.dataset;
      const h = hosting.plugins.find((x) => x.id === id);
      if (!h || (h[what] || "") === file) continue;   // not loaded now: looked at again when it is
      if (h[what]) { frame.replaceWith(frameFor(id, h[what], what)); continue; }
      const panel = frame.closest(`[data-panel="plugin-${id}"]`);
      if (!panel) { frame.remove(); continue; }
      const tab = $(`[data-page-body="general"] [data-tab="plugin-${id}"]`);
      if (tab?.getAttribute("aria-selected") === "true") showTab("general", "plugins");
      tab?.remove();
      panel.remove();
    }
  }
  // A settings-only plug-in (plugin.json "sidebar": false, or aLogs' SETTINGS_ONLY: Aniimo Outings; owner, 13 Dec 2026)
  // has no sidebar entry: its row in General Settings › Plug-ins carries its switch (/plugins/<id>/enabled, the same
  // setting the sidebar's would be) and Details (pluginTab). Details lines, from what aLogs knows (plugin_hosting and
  // the plug-in's description): what it does, then on and running or not. Never the plug-in's own page, whose colours
  // aren't the theme's (owner, 13 Dec 2026: "way too big", it broke the theme).
  function pluginFacts() {
    for (const box of $$("[data-plugin-facts]")) {
      const loaded = (hosting?.plugins || []).find((x) => x.id === box.dataset.pluginFacts);
      const h = loaded || (hosting?.unloaded || []).find((x) => x.id === box.dataset.pluginFacts);
      if (!h) { box.replaceChildren(); continue; }
      // Sanctum Helper's switch is aLogs' own (/sanctum/enabled); every other one's is plugins.<id>.enabled
      const on = loaded && (h.id === "sanctum" ? get("sanctum.enabled") !== false : pluginOn(h.id));
      const state = !on ? t("plugins.state.off") : h.fullPage ? t(lights[h.id] === true ? "plugins.state.running" : "plugins.state.not_running") : h.running ? t("plugins.state.running") : t("plugins.state.waiting");
      const line = (text) => {
        const small = document.createElement("small");
        small.textContent = text;
        return small;
      };
      const part = (title, body) => {
        const strong = document.createElement("strong");
        strong.textContent = title;
        const div = document.createElement("div");
        div.append(strong, body);
        return div;
      };
      // its own words, from its plugin.json: always plain text
      const about = document.createElement("p");
      about.textContent = h.about || "";
      const features = document.createElement("ul");
      features.append(...(h.features || []).map((text) => Object.assign(document.createElement("li"), { textContent: text })));
      box.replaceChildren(...[h.about && part(t("plugins.what"), about), features.childElementCount && part(t("plugins.features"), features), line(state)].filter(Boolean));
    }
  }
  // a plug-in of its own on: its switch as saved, else on when it is on by default
  function pluginOn(id) {
    const p = pluginList.find((x) => x.id === id) || {};
    return get(`plugins.${id}.enabled`) ?? Boolean(p.default && !p.opt_in);
  }
  // What a plug-in's page asks (docs/plugin-makers.md): {type: "state"} its status and settings, {type: "command",
  // body} a command to its program, {type: "save", changes} some of its settings. Each answer carries the request's
  // `request` back. Nothing else of aLogs is reachable from the frame.
  window.addEventListener("message", async (event) => {
    // the frame it came from (found when the message comes: a frame has no window until it is in the page)
    const id = [...document.querySelectorAll("iframe.plugin-frame")].find((f) => f.contentWindow === event.source)?.dataset.pluginId;
    const data = event.data;
    if (!id || !data || typeof data !== "object") return;
    const reply = (body) => event.source.postMessage({ alogs: 1, request: data.request ?? null, ...body }, "*");
    try {
      if (data.type === "state") reply({ ok: true, state: { ...await invoke("plugin_state", { id }), theme: pageTheme } });
      else if (data.type === "command") { await invoke("plugin_command", { id, body: data.body }); reply({ ok: true }); }
      else if (data.type === "save") reply({ ok: true, settings: await invoke("plugin_save", { id, changes: data.changes }) });
      else reply({ ok: false, error: "unknown type" });
    } catch (error) {
      reply({ ok: false, error: String(error) });
    }
  });
  async function loadHosting() {
    try { hosting = await invoke("plugin_hosting"); } catch { hosting = null; }
    if (!hosting) return;
    freshFrames();
    // a plug-in installed, or one changed copy: its sidebar entry and page are made (or remade) from the list
    const own = hosting.plugins.filter((p) => !p.builtInPage);
    const missing = (p) => p.sidebar === false ? !pluginList.some((x) => x.id === p.id)
      : !$(`.nav [data-page="plugin-${p.id}"]`) || (p.settingsFile && !$(`[data-tab="plugin-${p.id}"]`));
    if (own.some(missing)) {
      try { pluginList = (await invoke("plugins")).plugins || pluginList; } catch { /* keep */ }
      for (const p of pluginList.filter((p) => p.outside)) addOwnPlugin(p);
      fill();
    }
    showHosting();
  }
  function showHosting() {
    // a plug-in that took the whole page in an update, or gave it back: its entry and page are made anew, as when the
    // language changes
    if (hosting.plugins.some((p) => { const known = pluginList.find((x) => x.id === p.id); return known?.outside && p.fullPage !== Boolean(known.full_page); })) return reloadWindow();
    const banner = $("[data-dev-banner]");
    banner.hidden = !hosting.dev;
    if (hosting.dev) {
      banner.textContent = t("plugins.dev.banner", { names: hosting.devLoaded.length ? hosting.devLoaded.join(", ") : t("plugins.dev.none", { folder: hosting.devFolder }) });
    }
    $("[data-lb-dev]").hidden = !hosting.dev;
    for (const p of hosting.plugins) {
      const nav = $(`.nav [data-page="${p.builtInPage ? p.page : `plugin-${p.id}`}"] > span:first-child`);
      if (!nav) continue;
      let line = nav.querySelector("[data-plugin-update]");
      if (!line) {
        line = document.createElement("small");
        line.className = "nav-status nav-plugin-update";
        line.dataset.pluginUpdate = p.id;
        line.setAttribute("role", "button");
        line.tabIndex = 0;
        const go = (event) => {
          if (line.dataset.state === "version") return;   // just its version: the click opens its page as usual
          event.preventDefault(); event.stopPropagation(); void updatePlugin(line.dataset.pluginUpdate);
        };
        line.addEventListener("click", go);
        line.addEventListener("keydown", (event) => { if (event.key === " " || event.key === "Enter") go(event); });
        nav.append(line);
      }
      // its installed version at a glance (owner, 11 Dec 2026), until an update or a problem takes the line's place
      const notice = pluginLine(p);
      line.textContent = notice || (p.version ? `v${p.version}` : "");
      line.title = p.error || (p.update ? t("plugins.update.title", { name: p.name, version: p.latest }) : "");
      line.dataset.state = p.busy ? "busy" : p.error ? "attention" : p.update || p.waiting ? "update" : notice ? "" : "version";
      if (line.dataset.state === "version") { line.removeAttribute("role"); line.tabIndex = -1; }
      else { line.setAttribute("role", "button"); line.tabIndex = 0; }
    }
    showLights();
    void askLights();
    pluginTab();
    pluginPresence();
  }
  // Dashboard: a tile for each plug-in of the sidebar, on or off as its switch there; a click opens its page
  const TILE = "[data-nav-switch], [data-nav-light]";   // what a plug-in's sidebar entry has
  function plugTiles() {
    $("[data-home-plugins]").replaceChildren(...$$(".nav button[data-page]").filter((row) => !row.hidden && $(TILE, row)).map((row) => {
      const p = pluginList.find((x) => navPage(x) === row.dataset.page) || {};
      const hosted = (hosting?.plugins || []).find((x) => x.id === p.id);
      const light = $(".nav-light", row);
      const on = light ? light.classList.contains("on") : $(".nav-switch", row).getAttribute("aria-checked") === "true";
      const text = (tag, className, textContent) => Object.assign(document.createElement(tag), { className, textContent });
      const tile = Object.assign(text("button", on ? "home-plugin is-on" : "home-plugin", ""), { type: "button" });
      const name = text("strong", "", p.name || row.firstElementChild.firstChild.textContent.trim());
      if (hosted?.version) name.append(text("small", "", `v${hosted.version}`));
      tile.append(name);
      if (p.about) tile.append(text("span", "home-about", p.about));
      tile.append(text("span", "home-state", light ? t(on ? "plugins.state.running" : "plugins.state.not_running") : !on ? t("plugins.state.off") : hosted && !hosted.running ? t("plugins.state.waiting") : t("plugins.state.running")));
      tile.addEventListener("click", () => row.click());
      return tile;
    }));
  }
  new MutationObserver(plugTiles).observe($(".nav"), { subtree: true, attributes: true, attributeFilter: ["aria-checked"] });
  // The light of a plug-in with the whole page: green while what it opens runs, grey otherwise (plugin_host.rs
  // plugin_lights). Asked for only while such a plug-in is there and the window can be seen.
  function showLights() {
    let changed = false;
    for (const light of $$(".nav [data-nav-light]")) {
      const on = lights[light.dataset.navLight] === true;
      const words = t(on ? "plugins.state.running" : "plugins.state.not_running");
      if (light.title === words && light.classList.contains("on") === on) continue;
      light.classList.toggle("on", on);
      light.title = words;
      light.setAttribute("aria-label", words);
      changed = true;
    }
    if (changed) { plugTiles(); pluginFacts(); }
  }
  async function askLights() {
    if (document.hidden || !$(".nav [data-nav-light]")) return;
    try { lights = (await invoke("plugin_lights")) || {}; } catch { return; }
    showLights();
  }
  setInterval(() => void askLights(), 1000);
  document.addEventListener("visibilitychange", () => void askLights());
  const pluginLine = (p) => p.busy ? t("plugins.update.updating")
    : p.error ? t("plugins.update.failed")
    : p.waiting || p.needsAlogs ? t("plugins.update.needs_alogs_short", { version: p.needsAlogs })
    : p.update ? t("plugins.update.available") : "";
  async function updatePlugin(id) {
    const p = (hosting?.plugins || []).find((x) => x.id === id) || (hosting?.available || []).find((x) => x.id === id);
    if (!p || p.busy) return;
    if (p.waiting) {   // downloaded; it waits for a newer aLogs: aLogs' own update, which restarts aLogs
      let ready = null;
      try { ready = await invoke("update_state"); } catch { /* none */ }
      if (ready) { await invoke("install_update").catch((e) => toast(String(e), true)); return; }
      toast(t("plugins.update.needs_alogs", { name: p.name, version: p.needsAlogs }), true);
      return;
    }
    if (!p.update && p.source) return;   // nothing newer
    const busy = { ...hosting };
    try {
      busy.plugins = hosting.plugins.map((x) => (x.id === id ? { ...x, busy: "downloading", error: null } : x));
      hosting = busy;
      showHosting();
      const done = await invoke("plugin_update", { id });
      if (done?.needsAlogs) toast(t("plugins.update.needs_alogs", { name: p.name, version: done.needsAlogs }), true);
      else toast(t("plugins.update.done", { name: p.name, version: done?.installed ?? "" }));
    } catch (error) {
      toast(t("plugins.update.failed_named", { name: p.name, error: String(error) }), true);
    }
    await loadHosting();
  }
  // General Settings › Plug-ins: each plug-in of its own (version, where it came from, its update), the approved ones not
  // installed (Install), the refused ones and why, and when the approved list was last read.
  const pluginItems = new Map();   // General Settings › Plug-ins' rows, by which row (pluginTab)
  function pluginTab() {
    // for everyone (owner, 11 Dec 2026: players install approved plug-ins normally): what is installed, its update, and
    // the approved ones not installed (Install). Developer mode only (10 Dec): the folder button.
    for (const el of $$("[data-plugin-dev-only]")) el.hidden = !hosting.dev;
    const rows = $("[data-plugin-rows]");
    if (!rows) return;
    // Two tabs (owner, 19 Dec 2026): Your plug-ins, a row per plug-in this aLogs has (its switch, its name with Update
    // beside it, its line under it (Git Source | Version | an update), Auto update, and Details), and Approved plug-ins, every one on
    // the approved list with Install or "Installed". Rows are kept between redraws, so an open Details (and its
    // settings page) stays open.
    const order = [];
    // key: which row; id: its switch (plugins.<id>.loaded, on unless turned off). Owner, 19 Dec 2026: off, the plug-in
    // is off completely and leaves the sidebar; it is not the sidebar's switch, nor what the button over the game
    // switches. detail: the parts of its line; repo: its GitHub repository, the line's first part. own: a settings-only
    // plug-in, whose settings page is in its Details (any other's settings are on its own page, in the sidebar: owner,
    // 23 Dec 2026, a Settings button here was redundant); off: not loaded
    const row = (key, name, detail, action, onClick, attention, id, own, off, repo) => {
      let item = pluginItems.get(key);
      if (!item) {
        item = document.createElement("div");
        item.className = "plugin-item";
        const head = document.createElement("div");
        head.className = "plugin-row";
        item.append(head);
        pluginItems.set(key, item);
      }
      order.push(item);
      const head = item.firstElementChild;
      head.replaceChildren();
      const add = (el) => head.append(el);
      const switchFor = (setting, title, checked, onChange) => {
        const label = document.createElement("label");
        label.className = "toggle plugin-load";
        label.title = title;
        const input = document.createElement("input");
        input.type = "checkbox";
        input.checked = checked;
        input.setAttribute("aria-label", title);
        input.addEventListener("change", () => { set(setting, input.checked); markUserSet(setting); onChange(input.checked); scheduleSave(); });
        label.append(input, document.createElement("span"));
        return label;
      };
      if (id) {
        const loadKey = `plugins.${id}.loaded`;
        add(switchFor(loadKey, t("plugins.switch", { name }), get(loadKey) !== false, (on) => {
          // one without a sidebar switch runs whenever it's loaded: nothing else would turn it back on
          if (on && id !== "sanctum" && (own || off)) set(`plugins.${id}.enabled`, true);
        }));
      }
      // (its settings page can't work while it isn't loaded; what it does is still there to read)
      if (off) item.querySelector(".plugin-section-body iframe")?.remove();
      const text = document.createElement("div");
      const title = document.createElement("div");
      title.className = "plugin-title";
      const strong = document.createElement("strong");
      strong.textContent = name;
      title.append(strong);
      if (action) {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "btn plugin-action";
        button.textContent = action;
        button.addEventListener("click", onClick);
        title.append(button);
      }
      const small = document.createElement("small");
      small.className = "plugin-line";
      if (attention) small.dataset.state = "attention";
      const parts = [detail].flat().filter(Boolean).map((words) => Object.assign(document.createElement("span"), { textContent: words }));
      if (/^[\w.-]+\/[\w.-]+$/.test(repo || "")) {
        const source = document.createElement("button");
        source.type = "button";
        source.className = "link";
        source.textContent = t("plugins.source");
        source.title = `https://github.com/${repo}`;
        source.addEventListener("click", () => void invoke("open_target", { target: `https://github.com/${repo}` }).catch((e) => toast(String(e), true)));
        parts.unshift(source);
      }
      small.append(...parts);
      text.append(title, small);
      add(text);
      if (id) {
        // Patch notes: a button that opens and closes under the row, the same on every plug-in (as Details is)
        const notes = document.createElement("button");
        notes.type = "button";
        notes.className = "btn plugin-expand";
        notes.textContent = t("plugins.notes");
        const open = item.querySelector(".plugin-notes");
        notes.setAttribute("aria-expanded", String(Boolean(open && !open.hidden)));
        notes.addEventListener("click", () => {
          let box = item.querySelector(".plugin-notes");
          if (!box) {
            box = document.createElement("div");
            box.className = "plugin-notes notes";
            box.hidden = true;
            item.append(box);
          }
          box.hidden = !box.hidden;
          notes.setAttribute("aria-expanded", String(!box.hidden));
          if (!box.hidden) void pluginNotes(id, box);
        });
        add(notes);
        // left open while it updates (or an update comes out): the notes follow
        if (open && !open.hidden && open.dataset.shownFor && open.dataset.shownFor !== notesFor(id)) void pluginNotes(id, open);
      }
      if (id) {
        // Details: what it does, its features, whether it runs, and a settings-only one's settings page, in aLogs' own look
        const more = document.createElement("button");
        more.type = "button";
        more.className = "btn plugin-expand";
        more.textContent = t("plugins.details");
        const open = () => item.querySelector(".plugin-section-body");
        more.setAttribute("aria-expanded", String(Boolean(open() && !open().hidden)));
        more.addEventListener("click", () => {
          let body = open();
          if (!body) {
            body = document.createElement("div");
            body.className = "plugin-section-body";
            body.hidden = true;
            const facts = document.createElement("div");
            facts.className = "plugin-facts";
            facts.dataset.pluginFacts = id;
            body.append(facts);
            item.append(body);
          }
          const settingsFile = own && !off ? (hosting?.plugins || []).find((x) => x.id === id)?.settingsFile : null;
          if (settingsFile && !body.querySelector("iframe")) body.append(frameFor(id, settingsFile, "settingsFile"));
          body.hidden = !body.hidden;
          more.setAttribute("aria-expanded", String(!body.hidden));
          pluginFacts();
        });
        add(more);
      }
    };
    // off ones stay where they were in the list (by name)
    const all = [...hosting.plugins, ...(hosting.unloaded || []).map((p) => ({ ...p, off: true }))].sort((a, b) => a.name.localeCompare(b.name));
    for (const p of all) {
      if (p.off) {
        // no badge anywhere else; here, whether a newer approved one is out
        const detail = [t("plugins.version", { version: p.version }), t("plugins.unloaded"), p.latest ? t("plugins.unloaded.update", { version: p.latest }) : ""];
        row(`on:${p.id}`, p.name, detail, null, null, false, p.id, false, true, p.repo);
        continue;
      }
      // only a developer copy says where it's from: outside developer mode every plug-in that runs is an approved one,
      // so "approved" / "came with aLogs" told players nothing (owner, 15 Dec 2026)
      const from = p.source === "dev" ? t("plugins.source.dev") : "";
      const line = pluginLine(p);
      const waits = p.autoWaiting && !p.busy && !p.error ? t("plugins.auto.waiting", { version: p.autoWaiting }) : "";
      const detail = [t("plugins.version", { version: p.version }), from, p.error || waits || line];
      row(`on:${p.id}`, p.name, detail, p.update && !p.busy ? (p.waiting ? t("plugins.update.alogs_first") : t("plugins.update.button")) : null, () => void updatePlugin(p.id), Boolean(p.error), p.id, p.sidebar === false, false, p.repo);
      // Auto update (owner, 14 Dec 2026): ticked, aLogs installs an approved update by itself between runs and restarts
      // the plug-in (plugin_host.rs auto_tick). Saved per plug-in (plugins.<id>.auto_update), off unless ticked; never on
      // a developer copy (p.auto is null then).
      if (p.auto !== null && p.auto !== undefined) {
        const key = `plugins.${p.id}.auto_update`;
        const label = document.createElement("label");
        label.className = "plugin-auto";
        label.title = t("plugins.auto.title", { name: p.name });
        const input = document.createElement("input");
        input.type = "checkbox";
        input.checked = get(key) ?? p.auto;
        input.addEventListener("change", () => { set(key, input.checked); markUserSet(key); scheduleSave(); });
        const text = document.createElement("span");
        text.textContent = t("plugins.auto");
        label.append(input, text);
        pluginItems.get(`on:${p.id}`).firstElementChild.append(label);
      }
    }
    for (const r of hosting.refused) row(`refused:${r.id}`, r.id, t("plugins.refused", { why: r.why }), null, null, true);
    // moved only when the list changed: moving a row would reload its open settings page
    const now = [...rows.children];
    if (now.length !== order.length || order.some((item, i) => now[i] !== item)) rows.replaceChildren(...order);
    approvedPlugins();
    $("[data-plugin-list-state]").textContent = hosting.listIssued
      ? t("plugins.list.issued", { date: new Date(hosting.listIssued * 1000).toLocaleString() }) + (hosting.listError ? ` · ${hosting.listError}` : "")
      : t("plugins.list.none") + (hosting.listError ? ` (${hosting.listError})` : "");
    pluginFacts();
  }
  // A plug-in's patch notes: its repository's CHANGELOG.md (plugin_host.rs plugin_notes), a "## <version>" section each.
  // Sections above the version on offer are not out yet, so they are left out. An update's notes come marked as new.
  const notesPlugin = (id) => [...(hosting?.plugins || []), ...(hosting?.unloaded || [])].find((p) => p.id === id);
  const notesFor = (id) => { const p = notesPlugin(id); return p ? `${p.version} ${p.latest || ""}` : ""; };
  async function pluginNotes(id, box) {
    const p = notesPlugin(id);
    if (!p) return;
    const shownFor = notesFor(id);
    box.dataset.shownFor = shownFor;
    const say = (key) => box.replaceChildren(Object.assign(document.createElement("p"), { className: "hint", textContent: t(key) }));
    if (!box.childElementCount) say("plugins.notes.loading");
    let text;
    try { text = await invoke("plugin_notes", { id }); } catch { text = null; }
    if (box.dataset.shownFor !== shownFor) return;           // asked again meanwhile
    if (text === null) { say("plugins.notes.failed"); return; }
    const top = p.latest && newer(p.latest, p.version) ? p.latest : p.version;
    const releases = parseChangelog(text).filter((r) => !newer(r.version, top));
    if (!releases.length) { say("plugins.notes.none"); return; }
    // the last ten, or every one the player doesn't have yet when that is more
    const shown = releases.filter((r, i) => i < 10 || newer(r.version, p.version));
    box.replaceChildren(...shown.map((r, i) => {
      const item = noteItem(r, p.version);
      item.open = i === 0;
      return item;
    }));
  }
  // Approved plug-ins: every one on the approved list, the ones not installed first, with Install; what it does is on its
  // GitHub page (the list itself only carries names and versions).
  function approvedPlugins() {
    const mine = [...hosting.plugins.filter((p) => p.source !== "dev"), ...(hosting.unloaded || []).filter((p) => p.source !== "dev")];
    const entry = (p, installed) => {
      const line = document.createElement("div");
      line.className = "plugin-row";
      const text = document.createElement("div");
      const title = document.createElement("div");
      title.className = "plugin-title";
      const strong = document.createElement("strong");
      strong.textContent = p.name;
      title.append(strong);
      if (/^[\w.-]+\/[\w.-]+$/.test(p.repo || "")) {
        const about = document.createElement("button");
        about.type = "button";
        about.className = "link";
        about.textContent = t("plugins.what");
        about.addEventListener("click", () => void invoke("open_target", { target: `https://github.com/${p.repo}` }).catch((e) => toast(String(e), true)));
        title.append(about);
      }
      const small = document.createElement("small");
      const what = (pluginList.find((x) => x.id === p.id) || {}).about;
      small.textContent = [t("plugins.version", { version: p.version }),
        installed ? what : p.busy ? t("plugins.update.updating") : p.error || (p.needsAlogs ? t("plugins.update.needs_alogs_short", { version: p.needsAlogs }) : "")].filter(Boolean).join(" · ");
      if (!installed && p.error) small.dataset.state = "attention";
      text.append(title, small);
      line.append(text);
      if (installed) {
        const done = document.createElement("span");
        done.className = "plugin-done";
        done.textContent = `✓ ${t("plugins.installed")}`;
        line.append(done);
      } else {
        const get = document.createElement("button");
        get.type = "button";
        get.className = "btn primary plugin-get";
        get.textContent = t("plugins.install");
        get.disabled = Boolean(p.busy || p.needsAlogs);
        get.addEventListener("click", () => void installPlugin(p));
        line.append(get);
      }
      return line;
    };
    $("[data-plugin-approved]").replaceChildren(...hosting.available.map((p) => entry(p, false)), ...mine.map((p) => entry(p, true)));
    $("[data-plugin-new]").textContent = hosting.available.length || "";
  }
  $$("[data-plugin-tab]").forEach((tab) => tab.addEventListener("click", () => {
    $$("[data-plugin-tab]").forEach((other) => other.setAttribute("aria-selected", String(other === tab)));
    $$("[data-plugin-view]").forEach((view) => { view.hidden = view.dataset.pluginView !== tab.dataset.pluginTab; });
  }));
  $("[data-plugin-folder]").addEventListener("click", () => void invoke("plugin_open_folder").catch((e) => toast(String(e), true)));
  // A plug-in that isn't loaded (or isn't there) shows nowhere: its sidebar entry, page and settings tab are hidden, and
  // come back when it is loaded again (plugins-changed).
  function pluginPresence() {
    const here = new Set(hosting.plugins.map((p) => p.id));
    const sanctum = $('.nav [data-page="sanctum"]');
    // (nor when this aLogs has none of its files: a row that can't do anything only raises questions)
    if (sanctum) sanctum.hidden = !here.has("sanctum") || sanctumLook.state?.installed === false;
    for (const button of $$('.nav [data-page^="plugin-"]')) button.hidden = !here.has(button.dataset.page.slice(7));
    for (const tab of $$('[data-page-body="general"] [data-tab^="plugin-"]')) tab.hidden = !here.has(tab.dataset.tab.slice(7));
    // the page open now went away: back to the Dashboard
    const open = $(".nav [data-page].is-active");
    if (open?.hidden) $('.nav [data-page="dashboard"]').click();
    plugTiles();
  }
  async function installPlugin(p) {
    try {
      hosting = { ...hosting, available: hosting.available.map((x) => (x.id === p.id ? { ...x, busy: "downloading", error: null } : x)) };
      showHosting();
      const done = await invoke("plugin_update", { id: p.id });
      if (done?.needsAlogs) toast(t("plugins.update.needs_alogs", { name: p.name, version: done.needsAlogs }), true);
      else toast(t("plugins.update.done", { name: p.name, version: done?.installed ?? "" }));
    } catch (error) {
      toast(t("plugins.update.failed_named", { name: p.name, error: String(error) }), true);
    }
    await loadHosting();
  }
  $("[data-plugin-check]").addEventListener("click", async (event) => {
    // the button itself: event.currentTarget is null once the handler has awaited, which left it greyed out for good
    const button = event.currentTarget;
    button.disabled = true;
    try { hosting = await invoke("plugin_check"); showHosting(); } catch { /* shown on the tab */ } finally { button.disabled = false; }
    await loadHosting();
  });
  void window.__TAURI__.event.listen("plugins-changed", () => void loadHosting()).catch(() => {});
  // a plug-in updated by itself (Auto update): the same words as the notice on the game
  void window.__TAURI__.event.listen("plugin-auto-updated", (event) => {
    toast(t("plugins.auto.done", { name: event.payload?.name ?? "", version: event.payload?.version ?? "" }));
  }).catch(() => {});
  // the Plug-ins tab or a plug-in's page opening checks for updates too (owner, 11 Dec 2026), at most once a minute
  // (plugin_host.rs refresh_list); the answer comes back through plugins-changed
  const checkSoon = () => void invoke("plugin_check", { forced: false }).catch(() => {});
  document.addEventListener("click", (event) => {
    const target = event.target.closest?.('[data-page-body="general"] [data-tab="plugins"], .nav [data-page="sanctum"], .nav [data-page^="plugin-"]');
    if (target) checkSoon();
  });
  // Each plug-in's state, from the meter (status.json: the DPS meter, the leaderboards) and Sanctum Helper (its own):
  // nothing shown while it's simply on or off, a short line when it needs a look ("Not signed in", "Stopped: errors").
  let sanctumLook = { at: 0, state: null };
  async function pluginStatuses() {
    if (Date.now() - sanctumLook.at > 3000) {
      sanctumLook.at = Date.now();
      const had = sanctumLook.state?.installed;
      try { sanctumLook.state = await invoke("sanctum_state"); } catch { sanctumLook.state = null; }
      if (hosting && had !== sanctumLook.state?.installed) pluginPresence();
    }
    const meter = (status && status.plugins) || {};
    const sanctumOn = settings.sanctum?.enabled !== false;
    const s = sanctumLook.state;
    const sanctum = !sanctumOn ? { state: "off" }
      : !s ? { state: "on" }
      : !s.installed ? { state: "attention", why: t("plugins.status.not_in_build") }
      : s.standaloneRunning ? { state: "attention", why: t("plugins.status.another_copy") }
      : s.starting ? { state: "waiting", why: t("plugins.status.starting") }
      : { state: "on" };
    const shown = { dps: meter.dps, leaderboards: meter.leaderboards, sanctum };
    for (const line of $$("[data-plugin-status]")) {
      const st = shown[line.dataset.pluginStatus] || {};
      const why = st.state === "failed" ? t("plugins.status.failed") : st.state === "on" || st.state === "off" ? "" : (st.why || "");
      line.textContent = why ? why.charAt(0).toUpperCase() + why.slice(1).split(":")[0] : "";
      line.title = st.why || "";
      line.dataset.state = st.state || "";
    }
  }

  // ---------------------------------------------------------------- settings form
  function fill() {
    for (const input of $$("[data-k]")) {
      const value = get(input.dataset.k);
      if (input.type === "checkbox") input.checked = Boolean(value);
      else if (input.type === "radio") input.checked = input.value === String(value);
      else input.value = value ?? "";
    }
    window.alogsNavOrder.fill(get("app.nav_order"));
    backdropPreview();
    noticeFill();
    tokenHint();
    dependents();
    fillLanguages();
  }
  // Settings that only do something with another one on: greyed out while it's off. The automation needs sending on
  // (it only collects proof for the leaderboards), and everything it does needs the automation on.
  function dependents() {
    window.alogsPerf?.sync(get);
    const sending = Boolean(get("leaderboard.submit"));
    const auto = sending && Boolean(get("leaderboard.automation"));
    $('[data-nav-switch="leaderboards"]').setAttribute("aria-checked", String(sending));
    for (const sw of $$('[data-nav-switch^="plugin:"]')) {   // plug-ins of their own: /plugins/<id>/enabled
      sw.setAttribute("aria-checked", String(pluginOn(sw.dataset.navSwitch.slice(7))));
    }
    pluginFacts();
    $('[data-k="leaderboard.automation"]').disabled = !sending;
    $('[data-guide-k="leaderboard.automation"]').disabled = !sending;   // the setup guide's copy (fill() runs on its changes)
    for (const key of ["results.auto_open_battle_data", "results.sim_gizmos", "results.sim_gate", "results.egg_auto_next",
      "results.hold_inputs", "results.hold_seconds"]) $(`[data-k="${key}"]`).disabled = !auto;
  }
  // DPS Meter › Overlay: the background slider's preview follows the slider while it moves (saved on release)
  function backdropPreview(value = get("overlay.backdrop") || 0) {
    $("[data-backdrop-value]").textContent = `${value}%`;
    const a = value / 100;     // like the overlay's card: darkest on the left, easing to 40% of that on the right
    $("[data-backdrop-card]").style.background = `linear-gradient(to right, rgba(22, 24, 34, ${a}), rgba(22, 24, 34, ${a * 0.4}))`;
  }
  $("#backdropRange").addEventListener("input", (event) => backdropPreview(Number(event.target.value)));
  // General Settings › Notifications, "How they move": the small screen plays a notice as the meter does (notice_motion.rs:
  // the same places, ways and times), on 1920 x 1080 with the notice at twice its size, or it would be too small to see.
  const NOTICE = { w: 720, h: 128, margin: 36 };
  const noticeInput = Object.fromEntries(["place", "comes", "goes", "moves", "stays"].map((key) => [key, $(`[data-k="notifications.${key}"]`)]));
  const noticeNumber = new Intl.NumberFormat(window.alogsI18n.lang, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  let noticeDragged = null;     // where the player dragged the notices to, in heights of the screen (the meter's file)
  let noticePlaying = null;
  // The settings as the meter takes them: a word it doesn't know is its default, and so is what is no number
  function noticeFill() {
    for (const [key, input] of Object.entries(noticeInput)) {
      const usual = DEFAULTS.notifications[key];
      if (input.type === "range" ? typeof get(`notifications.${key}`) !== "number" : input.selectedIndex < 0) input.value = usual;
    }
    noticeTimes();
    void noticePlace();
  }
  // The seconds beside the sliders, while they move too. With both ways "at once" there is no animation to time
  function noticeTimes() {
    for (const key of ["moves", "stays"]) {
      const text = t("notify.seconds", { n: noticeNumber.format(Number(noticeInput[key].value)) });
      $(`[data-notice-seconds="${key}"]`).textContent = text;
      noticeInput[key].setAttribute("aria-valuetext", text);
    }
    noticeInput.moves.disabled = noticeInput.comes.value === "pop" && noticeInput.goes.value === "pop";
  }
  // Puts the sample at its place on the small screen; gives back that place and the edge nearest to it
  async function noticePlace() {
    const place = noticeInput.place.value;
    if (place === "custom") noticeDragged = await invoke("notice_spot").catch(() => null);
    const within = (value, most) => Math.max(0, Math.min(value, most));
    let spot = { x: 1920 - NOTICE.w - NOTICE.margin, y: 92, edge: "right" };
    if (place === "top-center") spot = { x: (1920 - NOTICE.w) / 2, y: 150, edge: "top" };
    else if (place === "right") spot.y = 1080 * 0.42;
    else if (place === "left") spot = { x: NOTICE.margin, y: 1080 * 0.42, edge: "left" };
    else if (place === "custom" && noticeDragged) {
      // the middle of the notice at its own size (360 x 64) is the sample's middle
      const x = within(noticeDragged[0] * 1080, 1920 - 360), y = within(noticeDragged[1] * 1080, 1080 - 64);
      const edges = [[x, "left"], [1920 - 360 - x, "right"], [y, "top"], [1080 - 64 - y, "bottom"]];
      const edge = edges.reduce((a, b) => (b[0] < a[0] ? b : a))[1];
      spot = { x: within(x + 180 - NOTICE.w / 2, 1920 - NOTICE.w), y: within(y + 32 - NOTICE.h / 2, 1080 - NOTICE.h), edge };
    }
    for (const node of [$("[data-notice-place]"), $("[data-notice-card]")]) {
      node.style.left = `${spot.x / 19.2}%`;
      node.style.top = `${spot.y / 10.8}%`;
    }
    return spot;
  }
  async function noticePlay() {
    const spot = await noticePlace();
    const comes = noticeInput.comes.value, goes = noticeInput.goes.value;
    const moves = Number(noticeInput.moves.value), stays = Number(noticeInput.stays.value);
    // until just outside the screen on that side, at most its own width and the margin
    const far = (outside) => Math.max(0, Math.min(outside, NOTICE.w + NOTICE.margin));
    const from = (way) => {
      const side = way === "edge" ? spot.edge : way;
      const x = side === "left" ? -far(spot.x + NOTICE.w) : side === "right" ? far(1920 - spot.x) : 0;
      const y = side === "top" ? -far(spot.y + NOTICE.h) : side === "bottom" ? far(1080 - spot.y) : 0;
      return { opacity: 0, transform: `translate(${x / NOTICE.w * 100}%, ${y / NOTICE.h * 100}%)` };
    };
    const there = { opacity: 1, transform: "translate(0%, 0%)" };
    const goesAt = (comes === "pop" ? 0 : moves) + stays, up = goesAt + (goes === "pop" ? 0 : moves);
    // (the two curves are the meter's 1 - (1 - t)^3 on the way in, and the same backwards on the way out)
    const frames = [{ ...there, offset: (goesAt - stays) / up }, { ...there, offset: goesAt / up, easing: "cubic-bezier(0.3333, 0, 0.6667, 0)" }];
    if (comes !== "pop") frames.unshift({ ...from(comes), offset: 0, easing: "cubic-bezier(0.3333, 1, 0.6667, 1)" });
    if (goes !== "pop") frames.push({ ...from(goes), offset: 1 });
    noticePlaying?.cancel();
    noticePlaying = $("[data-notice-card]").animate(frames, up * 1000);
  }
  for (const input of Object.values(noticeInput)) {
    input.addEventListener("input", noticeTimes);
    input.addEventListener("change", () => { noticeTimes(); void noticePlay(); });
  }
  $("[data-notice-show]").addEventListener("click", () => void noticePlay());
  function tokenHint() {
    const token = signInToken();
    const hint = $("[data-token-hint]");
    void showAccount();
    hint.textContent = token ? t("account.token.saved") : get("leaderboard.submit") ? t("account.token.sign_in_hint") : "";
  }
  // ---------------------------------------------------------------- Sign in with Discord
  // Discord's page opens in the player's own browser; the API sends that browser back to the app on 127.0.0.1 with a
  // one-time code (auth.rs), which only redeems together with the secret made here (PKCE) for a desktop token.
  const api = () => String(get("leaderboard.api_url") || DEFAULTS.leaderboard.api_url).replace(/\/+$/u, "");
  const b64url = (bytes) => btoa(String.fromCharCode(...new Uint8Array(bytes))).replace(/\+/gu, "-").replace(/\//gu, "_").replace(/=+$/u, "");
  let accountShown = null;
  // the sidebar: "Sign in to sync" while signed out, your name (opens the account settings) once signed in
  // The account in the sidebar: a Discord-styled pill (avatar or Discord logo, your name, a chevron) like the site's,
  // opening a small menu above it. Signed out, the "Sign in with Discord" pill takes its place.
  function showNavAccount(name, avatar = null) {
    $("[data-nav-sign-in]").hidden = Boolean(name);
    const nav = $("[data-nav-account]");
    nav.hidden = !name;
    $("[data-nav-account-name]").textContent = name || "";
    nav.title = name ? t("account.nav.title", { name }) : "";
    const img = $("[data-nav-avatar]");
    const logo = $(".discord-logo", nav);
    const useLogo = () => { img.hidden = true; img.removeAttribute("src"); logo.style.display = ""; };
    // an avatar that fails to load (a stale hash, offline) falls back to the Discord logo, never a broken image
    img.onerror = useLogo;
    if (name && avatar) { img.hidden = false; logo.style.display = "none"; img.src = avatar; } else useLogo();
    if (!name) closeAccountMenu();
  }
  const accountMenu = $("[data-nav-account-menu]");
  function closeAccountMenu() { accountMenu.hidden = true; $("[data-nav-account]").setAttribute("aria-expanded", "false"); }
  $("[data-nav-sign-in]").addEventListener("click", (event) => signIn(event.currentTarget));
  $("[data-nav-account]").addEventListener("click", (event) => {
    event.stopPropagation();
    accountMenu.hidden = !accountMenu.hidden;
    event.currentTarget.setAttribute("aria-expanded", String(!accountMenu.hidden));
  });
  $$("[data-account-go]").forEach((item) => item.addEventListener("click", () => {
    closeAccountMenu();
    const go = item.dataset.accountGo;
    if (go === "profile") { siteAsked = "/?view=profile"; $('[data-page="site"]').click(); }
    else if (go === "account") { $('[data-page="general"]').click(); showTab("general", "account"); }
    else $("[data-sign-out]").click();
  }));
  document.addEventListener("click", (event) => { if (!event.target.closest(".nav-account-wrap")) closeAccountMenu(); });
  document.addEventListener("keydown", (event) => { if (event.key === "Escape") closeAccountMenu(); });
  async function showAccount() {
    const token = signInToken();
    const signIn = account.sign_in;
    const state = $("[data-account-state]");
    if (!state || accountShown === token) return;
    accountShown = token;
    showNavAccount(null);
    $("[data-sign-out]").hidden = !token;
    $("[data-account-sign-in]").hidden = Boolean(token);
    showBeta(false);
    if (!token) { state.textContent = t("account.state.signed_out"); return; }
    state.textContent = t("account.state.checking");
    try {
      const response = await fetch(`${api()}/auth/app/account`, { headers: { authorization: `Bearer ${token}` } });
      const body = await response.json().catch(() => ({}));
      if (accountShown !== token) return;           // another account since
      if (response.ok && body.account?.name && signIn) void invoke("account_name", { id: signIn, name: body.account.name }).catch(() => {});
      state.textContent = !response.ok ? t("account.state.revoked")
        : body.account?.name ? t("account.state.signed_in", { name: body.account.name }) : t("account.state.signed_in_unnamed");
      showNavAccount(response.ok ? body.account?.name || "Discord" : null, response.ok ? body.account?.avatarUrl || null : null);   // signed out: the sidebar offers sign-in
      // testers: the Beta Menu (the site answers beta and permissions next to account, not inside it)
      showBeta(response.ok && (body.beta ?? body.account?.beta) === true, body.permissions || body.account?.permissions || []);
    } catch {
      if (accountShown !== token) return;
      state.textContent = t("account.state.unchecked");
      showNavAccount("Discord");
    }
  }
  // Signing in starts from the sidebar (or the setup guide); the account tab shows the result and signs out.
  let signingIn = null;   // the button of a sign-in waiting for the browser: clicking it again cancels
  // `forUid`: the game account it is for (its row in the list); else the one being played, as it was when this started.
  // "": for none, only added to the list
  async function signIn(button, forUid = null) {
    const uid = forUid === "" ? null : forUid || account.playing || null;
    const state = $("[data-account-state]");
    if (signingIn) { void invoke("auth_listen_cancel"); return; }
    signingIn = button;
    const label = button.innerHTML;   // the Discord logo and text, put back after
    try {
      const verifier = b64url(crypto.getRandomValues(new Uint8Array(32)));
      const challenge = b64url(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(verifier)));
      const port = await invoke("auth_listen_start");
      // Discord's page in a window of aLogs' own (a custom API address the window won't show goes to the browser)
      const start = `${api()}/auth/discord/start?app_port=${port}&app_challenge=${challenge}`;
      let inApp = true;
      try { await invoke("auth_window_open", { url: start }); }
      catch { inApp = false; await invoke("open_target", { target: start }); }
      state.textContent = inApp ? t("account.state.finish_window") : t("account.state.finish_browser");
      button.textContent = t("account.sign_in.cancel");
      const code = await invoke("auth_listen_wait");
      const response = await fetch(`${api()}/auth/app/exchange`, {
        method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ code, verifier, device: "this PC" }) });
      const body = await response.json().catch(() => ({}));
      if (!response.ok || !body.token) throw new Error(serverText(body, t("account.sign_in.failed", { status: response.status })));
      await keepSignIn(body.token, body.account?.name || "", uid);
    } catch (error) {
      accountShown = null; void showAccount();
      const text = String(error.message || error);
      if (text !== "Sign-in cancelled.") toast(text, true);
    }
    void invoke("auth_window_close");
    button.innerHTML = label;
    signingIn = null;
  }
  async function keepSignIn(token, name, uid) {
    await invoke("account_signed_in", { token, name, uid });
    await loadAccounts();
    // with several game accounts here and none being played, only the player can say whose it is
    const placed = account.characters.some((c) => c.sign_in) || !account.characters.length;
    toast(!placed || (!uid && account.token !== token) ? t("accounts.pick_after") : name ? t("save.signed_in", { name }) : t("save.signed_in_unnamed"));
  }
  // ends sign-ins on the site too (they're gone from this PC already)
  async function endTokens(tokens) {
    await Promise.all(tokens.filter(Boolean).map((token) => fetch(`${api()}/auth/app/sign-out`, { method: "POST", headers: { authorization: `Bearer ${token}` } }).catch(() => {})));
  }
  async function changeAccounts(command, args, message = t("save.saved")) {
    try {
      const gone = await invoke(command, args);
      void endTokens(Array.isArray(gone) ? gone : [gone]);
      if (message) toast(message);
    } catch (error) {
      toast(t("accounts.failed", { error }), true);
    }
    await loadAccounts();
  }
  $("[data-sign-out]").addEventListener("click", () => {
    if (account.sign_in) void changeAccounts("account_sign_out", { id: account.sign_in }, t("save.signed_out"));
  });

  // ---------------------------------------------------------------- game accounts on this PC
  let accountsSeen = null;       // get_status' word on them: a change there is a switch (or a change made here)
  async function loadAccounts() {
    let next;
    try { next = await invoke("accounts_view"); } catch { return; }
    const was = account;
    account = next;
    if (was.token !== next.token || was.uid !== next.uid) {
      accountShown = null;
      siteSignedIn = false;      // the site view mustn't keep the last account's sign-in for the next one
      photos.selected.clear(); photos.refused.clear(); photos.uploaded = new Map();
      // the language agreed with the last person's account says nothing about this one's
      if (was.sign_in && was.sign_in !== next.sign_in) set("app.language_account", "");
      fill();
      void syncAccountPrefs();
      if (siteOpen()) void placeSite();
      if ($('[data-page-body="photos"]').classList.contains("is-active")) void loadPhotos();
    }
    renderAccounts();
  }
  const signInName = (id) => account.sign_ins.find((s) => s.id === id)?.name || t("accounts.unnamed_sign_in", { n: id });
  // a button that asks once more before it does something that can't be taken back
  function askTwice(button, label, sure, act) {
    button.textContent = label;
    button.onclick = () => {
      if (button.dataset.sure) { delete button.dataset.sure; button.textContent = label; act(); return; }
      button.dataset.sure = "1";
      button.textContent = sure;
      setTimeout(() => { delete button.dataset.sure; button.textContent = label; }, 5000);
    };
  }
  function renderAccounts() {
    const rows = $("[data-account-rows]");
    rows.replaceChildren(...account.characters.map((c) => {
      const row = Object.assign(document.createElement("div"), { className: "account-row" });
      const who = document.createElement("span");
      who.textContent = c.name ? t("character.who.named", { name: c.name, uid: c.uid }) : `UID ${c.uid}`;
      if (c.playing) who.append(" · ", Object.assign(document.createElement("strong"), { textContent: t("accounts.playing") }));
      const pick = document.createElement("select");
      pick.setAttribute("aria-label", t("accounts.choice.label", { name: c.name || c.uid }));
      const option = (value, text) => pick.append(Object.assign(document.createElement("option"), { value, textContent: text }));
      if (c.state === "not_chosen") option("", t("accounts.choice.none"));
      for (const s of account.sign_ins) option(`s${s.id}`, signInName(s.id));
      option("off", t("accounts.choice.off"));
      option("new", t("accounts.choice.new"));
      pick.value = c.state === "signed_in" ? `s${c.sign_in}` : c.state === "off" ? "off" : "";
      pick.addEventListener("change", () => {
        const to = pick.value;
        if (to === "off") void changeAccounts("account_off", { uid: c.uid });
        else if (to === "new") { renderAccounts(); void signIn($("[data-account-sign-in]"), c.uid); }
        else if (to) void changeAccounts("account_choose", { uid: c.uid, id: to.slice(1) });
      });
      const remove = Object.assign(document.createElement("button"), { type: "button", disabled: c.playing });
      if (c.playing) remove.title = t("accounts.forget.playing");
      askTwice(remove, t("accounts.remove"), t("accounts.remove.confirm"), () => void changeAccounts("account_forget", { uid: c.uid }, t("accounts.removed")));
      row.append(who, pick, remove);
      return row;
    }));
    if (!account.characters.length) rows.append(Object.assign(document.createElement("p"), { className: "hint", textContent: t("accounts.none") }));
    $("[data-sign-ins]").hidden = !account.sign_ins.length;
    $("[data-sign-in-rows]").replaceChildren(...account.sign_ins.map((s) => {
      const row = Object.assign(document.createElement("div"), { className: "account-row" });
      const out = Object.assign(document.createElement("button"), { type: "button", textContent: t("nav.account.sign_out") });
      out.addEventListener("click", () => void changeAccounts("account_sign_out", { id: s.id }, t("save.signed_out")));
      const who = Object.assign(document.createElement("span"), { textContent: signInName(s.id) });
      row.append(who);
      if (s.id === account.sign_in) who.append(" · ", Object.assign(document.createElement("strong"), { textContent: t("accounts.shown") }));
      else {
        const go = Object.assign(document.createElement("button"), { type: "button", textContent: t("accounts.switch") });
        go.addEventListener("click", () => void changeAccounts("account_switch", { id: s.id }, t("accounts.switched", { name: signInName(s.id) })));
        row.append(go);
      }
      row.append(out);
      return row;
    }));
    $("[data-account-auto]").checked = account.auto !== false;
    // the pages show somebody else than who the game account being played belongs to: say where its runs go
    const played = account.characters.find((c) => c.playing);
    const other = $("[data-account-other]");
    other.hidden = !(played && account.sign_in && played.state !== "off" && played.sign_in !== account.sign_in);
    if (!other.hidden) {
      const shown = signInName(account.sign_in);
      other.textContent = played.sign_in ? t("accounts.other.sent", { shown, owner: signInName(played.sign_in) }) : t("accounts.other.not_sent", { shown });
    }
    askTwice($("[data-sign-out-all]"), t("accounts.sign_out_all"), t("accounts.sign_out_all.confirm"),
      () => void changeAccounts("account_sign_out", { id: null }, t("accounts.signed_out_all")));
    $("[data-account-warn]").hidden = !(account.playing && account.state === "not_chosen" && account.sign_ins.length && get("leaderboard.submit"));
  }
  $("[data-account-auto]").addEventListener("change", (event) => void changeAccounts("account_auto", { on: event.currentTarget.checked }));
  $("[data-account-add]").addEventListener("click", (event) => void signIn(event.currentTarget, ""));
  $("[data-account-warn-go]").addEventListener("click", () => { $('[data-page="general"]').click(); showTab("general", "account"); });

  let saveTimer = 0;
  function scheduleSave(message = t("save.saved")) {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      try {
        await saveChanges();
        if (message) toast(message);
      } catch (error) {
        toast(t("save.failed", { error }), true);
      }
    }, 500);
  }
  // ---------------------------------------------------------------- shared with the website
  // Settings the website has too, kept with your AniiLogs account so changing one changes both: the theme and "Show my
  // online status" (also the site's Edit profile). Read when aLogs opens, after signing in and whenever this window
  // comes back to the front (you may have changed them on the site); sent when you change them here.
  async function accountPrefs(body) {
    const token = signInToken();
    if (!token) return null;
    const response = await fetch(`${api()}/account/preferences`, body
      ? { method: "POST", headers: { ...authHeaders(), "content-type": "application/json" }, body: JSON.stringify(body) }
      : { headers: authHeaders() });
    if (!response.ok) throw new Error(serverText(await response.json().catch(() => ({})), t("error.server_answered", { status: response.status })));
    const prefs = await response.json();
    return signInToken() === token ? prefs : null;   // another account since: not this one's settings
  }
  async function shareTheme(theme, custom) {
    try {
      await accountPrefs({ theme: theme === "custom" ? { id: "custom", custom: customColors(custom) } : { id: theme } });
    } catch {
      // offline: it's shared the next time it changes
    }
  }
  // General Settings › Account: who can see the profile (Public, Custom with its parts, Private) and Show my online
  // status. Usable only signed in; filled from the account, so a change on the site shows here too.
  function showPrivacy(prefs) {
    const signedIn = Boolean(signInToken());
    for (const control of $$("[data-presence-toggle], [data-profile-visibility], [data-profile-part], [data-profile-name-shown], [data-profile-runs], [data-profile-switch]")) {
      control.disabled = !signedIn;
    }
    if (prefs) {
      $("[data-presence-toggle]").checked = prefs.showPresence;
      if (prefs.visibility) {
        $("[data-profile-visibility]").value = prefs.visibility;
        $$("[data-profile-part]").forEach((part) => { part.checked = (prefs.publicParts || []).includes(part.value); });
      }
      if (prefs.nameShown) $("[data-profile-name-shown]").value = prefs.nameShown;
      if (typeof prefs.runsPublic === "boolean") $("[data-profile-runs]").value = prefs.runsPublic ? "public" : "private";
      $$("[data-profile-switch]").forEach((box) => { if (typeof prefs[box.dataset.profileSwitch] === "boolean") box.checked = prefs[box.dataset.profileSwitch]; });
    }
    $("[data-profile-parts]").hidden = $("[data-profile-visibility]").value !== "custom";
  }
  // one change at a time to the account; the answer is what the account now has (the site shows the same)
  async function saveProfileSetting(body) {
    try {
      const prefs = await accountPrefs(body);
      if (!prefs) return;
      showPrivacy(prefs);
      toast(t("save.saved"));
    } catch (error) {
      toast(t("general.account.visibility.failed", { error: error.message || error }), true);
      void syncAccountPrefs();     // back to what the account has
    }
  }
  function saveVisibility() {
    const visibility = $("[data-profile-visibility]").value;
    $("[data-profile-parts]").hidden = visibility !== "custom";
    return saveProfileSetting({ visibility, ...(visibility === "custom" ? { publicParts: $$("[data-profile-part]").filter((part) => part.checked).map((part) => part.value) } : {}) });
  }
  $("[data-profile-visibility]").addEventListener("change", () => void saveVisibility());
  $$("[data-profile-part]").forEach((part) => part.addEventListener("change", () => void saveVisibility()));
  $("[data-profile-name-shown]").addEventListener("change", (event) => void saveProfileSetting({ nameShown: event.target.value }));
  $("[data-profile-runs]").addEventListener("change", (event) => void saveProfileSetting({ runsPublic: event.target.value === "public" }));
  $$("[data-profile-switch]").forEach((box) => box.addEventListener("change", () => void saveProfileSetting({ [box.dataset.profileSwitch]: box.checked })));
  $("[data-account-sign-in]").addEventListener("click", (event) => signIn(event.currentTarget));
  async function syncAccountPrefs() {
    showPrivacy(null);
    let prefs;
    try { prefs = await accountPrefs(); } catch { return; }
    if (!prefs) return;
    showPrivacy(prefs);
    void syncLanguage(prefs.language || null);
    const { theme, custom } = savedTheme();
    const shared = prefs.theme;
    if (!shared) { void shareTheme(theme, custom); return; }       // nothing on the account yet: this window's theme
    if ((shared.id === "custom" || THEMES[shared.id])
      && (shared.id !== theme || (shared.id === "custom" && JSON.stringify(customColors(shared.custom || {})) !== JSON.stringify(customColors(custom))))) {
      saveTheme(shared.id, shared.custom || {}, false);
    }
  }
  $("[data-presence-toggle]").addEventListener("change", async (event) => {
    const box = event.target;
    try {
      const prefs = await accountPrefs({ showPresence: box.checked });
      if (prefs) box.checked = prefs.showPresence;
    } catch (error) {
      box.checked = !box.checked;
      toast(t("account.presence.failed", { error: error.message || error }), true);
    }
  });
  window.addEventListener("focus", () => void syncAccountPrefs());
  // the website's language reaches aLogs within 5 minutes even while it sits in the tray
  setInterval(() => { if (signInToken()) void syncAccountPrefs(); }, 5 * 60 * 1000);

  // ---------------------------------------------------------------- language
  // General Settings › General › Language (docs/languages.md). "Use the game's language" (app.language_follow_game,
  // on by default): the language picked in Aniimo, followed when it changes there (languages.rs looks every 5 s).
  // Off, or while the game's language can't be read: the picker's (app.language: nothing picked = English; never
  // Windows' own language) or one of the website's languages. Signed in, the picker is the account's language, the same as the website's:
  // picked here it is sent to the account; picked on the website (or on another PC) aLogs takes it at the next look
  // (when it opens, after signing in, when the window comes to the front, every 5 minutes). The game's language is
  // never sent. `app.language_account` is the language both last agreed on, which tells a change on the website from
  // one made here while offline. When the language aLogs shows changes, the app says so ("language-changed") and the
  // window reloads itself, back on the same page; the tray, meter and Sanctum Helper follow by themselves.
  function fillLanguages() {
    const select = $("[data-language-select]");
    const names = Object.fromEntries(window.alogsI18n.languages);
    const { game } = window.alogsI18n.info;
    // (nothing picked yet, "auto": English; Windows' own language is never used)
    select.replaceChildren(...window.alogsI18n.languages
      .map(([code, name]) => Object.assign(document.createElement("option"), { value: code, textContent: name })));
    select.value = names[get("app.language")] ? get("app.language") : "en";
    const following = get("app.language_follow_game") !== false && game;
    $("[data-language-hint]").textContent = [
      following ? t("general.language.hint_following", { language: names[game] || game }) : "",
      t(signInToken() ? "general.language.hint_signed_in" : "general.language.hint_signed_out"),
    ].filter(Boolean).join(" ");
  }
  function reloadWindow() {   // and back on the page that is open
    sessionStorage.setItem("alogs:page", $("[data-page].is-active")?.dataset.page || "");
    window.location.reload();
  }
  window.__TAURI__.event.listen("language-changed", reloadWindow);
  async function useLanguage(setting) {
    set("app.language", setting);
    markUserSet("app.language");
    await saveChanges();   // a new language: the app says so and the window reloads (above)
    fillLanguages();
  }
  $("[data-language-select]").addEventListener("change", async (event) => {
    const setting = event.target.value;
    // signed in: the account (and so the website) gets it too
    const code = setting;
    if (signInToken()) {
      try {
        await accountPrefs({ language: code });
        set("app.language_account", code);
      } catch {
        // offline: syncLanguage sends it at the next look
      }
    }
    try {
      await useLanguage(setting);
    } catch (error) {
      toast(t("save.failed", { error }), true);
    }
  });
  async function syncLanguage(shared) {
    const mine = get("app.language") || "auto";
    const agreed = get("app.language_account") || "";
    if (shared && shared !== agreed) {               // changed on the website (or on another PC): follow it
      set("app.language_account", shared);
      if (shared !== mine) await useLanguage(shared);
      else await saveChanges();
    } else if (mine !== "auto" && mine !== shared) { // picked here while AniiLogs couldn't be reached: send it now
      try {
        await accountPrefs({ language: mine });
        set("app.language_account", mine);
        await saveChanges();
      } catch {
        // still offline
      }
    }
  }

  // ---------------------------------------------------------------- Photos
  // The game's photos (photos.rs finds them and lets this page show them) and which are on the profile already
  // (the API). Picked ones are made into WebP here, up to 2560 px wide, and uploaded with what the game recorded.
  const photos = { list: [], folder: null, uploaded: new Map(), selected: new Set(), refused: new Set(), busy: false, loaded: false };
  const convertFileSrc = window.__TAURI__.core.convertFileSrc;
  const authHeaders = (token = signInToken()) => ({ authorization: `Bearer ${token}` });

  // on a PC with several game accounts, only the photos of the ones with this sign-in
  const ownPhoto = (p) => !p.gameUid || (account.characters.length < 2 && account.sign_ins.length < 2)
    || (account.sign_in ? account.characters.some((c) => c.uid === p.gameUid && c.sign_in === account.sign_in) : !account.uid || p.gameUid === account.uid);
  async function loadPhotos() {
    try {
      const found = await invoke("game_photos");
      photos.list = (found.photos || []).filter(ownPhoto).map((p) => (p.localTime && p.takenAt
        // a time from the file name is local time read as UTC: to real time (it was hours off away from UTC)
        ? { ...p, takenAt: p.takenAt + new Date(p.takenAt * 1000).getTimezoneOffset() * 60, localTime: false } : p));
      photos.folder = found.folder;
    } catch {
      photos.list = [];
    }
    photos.uploaded = new Map();
    if (signInToken()) {
      try {
        const response = await fetch(`${api()}/profile/photos`, { headers: authHeaders() });
        if (response.ok) for (const photo of (await response.json()).photos || []) photos.uploaded.set(photo.gamePhotoId, photo.id);
      } catch {
        // offline: everything just shows as not uploaded yet
      }
    }
    for (const id of photos.selected) if (photos.uploaded.has(id)) photos.selected.delete(id);
    photos.loaded = true;
    renderPhotos();
  }

  function renderPhotos() {
    const signedIn = Boolean(signInToken());
    const onProfile = photos.list.filter((p) => photos.uploaded.has(p.id)).length;
    $("[data-photos-state]").textContent = !photos.folder
      ? t("photos.state.no_folder")
      : !photos.list.length ? t("photos.state.none")
      : !signedIn ? tn("photos.state.signed_out", photos.list.length)
      : tn("photos.state.signed_in", photos.list.length, { on: onProfile });
    const upload = $("[data-photos-upload]");
    if (!photos.busy) upload.textContent = photos.selected.size ? tn("photos.upload.selected", photos.selected.size) : t("photos.upload.none");
    upload.disabled = photos.busy || !signedIn || !photos.selected.size;
    const grid = $("[data-photos-grid]");
    // another page open (the automatic upload checks every minute): no grid of full-size pictures held in memory;
    // opening Photos loads it again
    if (!grid.offsetParent) { grid.replaceChildren(); return; }
    grid.replaceChildren(...photos.list.map((photo) => {
      const uploadedId = photos.uploaded.get(photo.id);
      const card = document.createElement("div");
      card.className = `photo-card${uploadedId ? " is-uploaded" : ""}${photos.selected.has(photo.id) ? " is-selected" : ""}`;
      const img = document.createElement("img");
      img.loading = "lazy"; img.alt = ""; img.src = convertFileSrc(photo.file);
      const meta = document.createElement("div");
      meta.className = "photo-meta";
      const when = document.createElement("span");
      when.textContent = photo.takenAt ? new Date(photo.takenAt * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" }) : "";
      meta.append(when);
      if (uploadedId) {
        const on = document.createElement("span");
        on.className = "photo-on"; on.textContent = t("photos.card.on_profile");
        const remove = document.createElement("button");
        remove.type = "button"; remove.className = "link"; remove.textContent = t("photos.card.remove");
        remove.addEventListener("click", (event) => { event.stopPropagation(); void removePhoto(photo, uploadedId); });
        meta.append(on, remove);
      } else {
        const check = document.createElement("input");
        check.type = "checkbox"; check.className = "photo-check"; check.tabIndex = -1; check.checked = photos.selected.has(photo.id);
        card.append(check);
        card.addEventListener("click", () => {
          if (photos.busy) return;
          if (photos.selected.has(photo.id)) photos.selected.delete(photo.id); else photos.selected.add(photo.id);
          renderPhotos();
        });
      }
      card.prepend(img);
      card.append(meta);
      return card;
    }));
  }

  // A photo as WebP, at most 2560 px wide (the 4K PNGs are 6-13 MB; this is ~0.5-1.5 MB and looks the same).
  async function photoWebp(photo) {
    const bitmap = await createImageBitmap(await (await fetch(convertFileSrc(photo.file))).blob());
    const scale = Math.min(1, 2560 / bitmap.width);
    const width = Math.round(bitmap.width * scale), height = Math.round(bitmap.height * scale);
    const canvas = new OffscreenCanvas(width, height);
    canvas.getContext("2d").drawImage(bitmap, 0, 0, width, height);
    bitmap.close();
    let blob = await canvas.convertToBlob({ type: "image/webp", quality: 0.9 });
    if (blob.size > 3.8 * 1024 * 1024) blob = await canvas.convertToBlob({ type: "image/webp", quality: 0.78 });
    return { blob, width, height };
  }

  // `token`: the sign-in the upload began with, so an account switching in the game meanwhile changes nothing for it
  async function uploadPhoto(photo, token) {
    const { blob, width, height } = await photoWebp(photo);
    const form = new FormData();
    form.set("photo", blob, "photo.webp");
    form.set("meta", JSON.stringify({ gamePhotoId: photo.id, gameUid: photo.gameUid, takenAt: photo.takenAt, sceneId: photo.sceneId,
      pos: photo.pos, aniimo: photo.aniimo, width, height }));
    const response = await fetch(`${api()}/profile/photos`, { method: "POST", headers: authHeaders(token), body: form });
    const result = await response.json().catch(() => ({}));
    if (!response.ok) {
      const error = new Error(serverText(result, t("error.server_answered", { status: response.status })));
      // the site turned down this one (another account's character, taken off by staff, too large): others can still go
      error.thisPhoto = [400, 403, 409, 413].includes(response.status) && result.code !== "a_profile_holds_up_to_max_photos_delete";
      throw error;
    }
    if (signInToken() === token) photos.uploaded.set(photo.id, result.id);
  }

  async function uploadSelected() {
    const picked = photos.list.filter((p) => photos.selected.has(p.id));
    if (!picked.length || photos.busy) return;
    photos.busy = true;
    const token = signInToken();
    const button = $("[data-photos-upload]");
    let done = 0, turnedDown = null;
    try {
      for (const [i, photo] of picked.entries()) {
        button.textContent = t("photos.uploading", { done: i + 1, total: picked.length }); button.disabled = true;
        try {
          await uploadPhoto(photo, token);
          photos.selected.delete(photo.id); done += 1;
        } catch (error) {
          if (!error.thisPhoto) throw error;   // no connection, signed out, the profile is full: the rest would fail too
          turnedDown = error;                  // (it stays selected)
        }
        renderPhotos();
      }
      if (turnedDown) throw turnedDown;
      toast(tn("photos.toast.added", done));
    } catch (error) {
      const why = { error: error.message || error };
      toast(done ? t("photos.toast.upload_failed_some", why) : t("photos.toast.upload_failed", why), true);
    } finally {
      photos.busy = false;
      renderPhotos();
    }
  }

  async function removePhoto(photo, uploadedId) {
    try {
      const response = await fetch(`${api()}/profile/photos/${encodeURIComponent(uploadedId)}`, { method: "DELETE", headers: authHeaders() });
      if (!response.ok) throw new Error(serverText(await response.json().catch(() => ({})), t("error.server_answered", { status: response.status })));
      photos.uploaded.delete(photo.id);
      renderPhotos();
      toast(t("photos.toast.removed"));
    } catch (error) {
      toast(t("photos.toast.remove_failed", { error: error.message || error }), true);
    }
  }

  $("[data-photos-upload]").addEventListener("click", () => void uploadSelected());
  $("[data-photos-refresh]").addEventListener("click", () => void loadPhotos());
  $("[data-photos-select]").addEventListener("click", () => {
    for (const photo of photos.list) if (!photos.uploaded.has(photo.id)) photos.selected.add(photo.id);
    renderPhotos();
  });
  $('[data-page="photos"]').addEventListener("click", () => void loadPhotos());

  // Upload new photos automatically: photos taken since that was switched on go up on their own, a few seconds after
  // the game saves them. Every 3 s the app only checks when the game last saved a photo (no site request); once that
  // has changed and then held still for a check (the game has finished writing), the new ones are sent.
  let photoStamp = null, photoPending = false;
  async function uploadNewPhotos() {
    await loadAccounts();        // (status here stops refreshing while the window is hidden)
    const token = signInToken();
    const uid = account.playing;
    if (!uid || !token) return;
    await loadPhotos();
    if (signInToken() !== token) return;
    const since = get("app.photos_auto_since");
    // only the character you're playing (other characters or accounts on this PC have their own photos), and not one
    // the site already turned down (it blocked every photo after it, with the same error each time)
    const fresh = photos.list.filter((p) => !photos.uploaded.has(p.id) && !photos.refused.has(p.id) && p.gameUid === uid
      && (p.takenAt || 0) >= since);
    if (!fresh.length) return;
    photos.busy = true;
    let added = 0;
    try {
      for (const photo of fresh) {
        try { await uploadPhoto(photo, token); added += 1; }
        catch (error) { photos.refused.add(photo.id); toast(t("photos.toast.new_failed", { error: error.message || error }), true); }
      }
      if (added) toast(tn("photos.toast.new_added", added));
    } finally {
      photos.busy = false;
      renderPhotos();
    }
  }
  setInterval(async () => {
    if (!get("app.photos_auto")) {
      if (get("app.photos_auto_since")) { set("app.photos_auto_since", 0); scheduleSave(""); }
      photoStamp = null;
      return;
    }
    if (!signInToken() || photos.busy) return;
    if (!get("app.photos_auto_since")) { set("app.photos_auto_since", Math.floor(Date.now() / 1000)); scheduleSave(""); return; }
    let stamp;
    try { stamp = await invoke("photos_stamp"); } catch { return; }
    if (stamp !== photoStamp) {
      photoPending = true;   // (the first look too: photos taken while aLogs was closed)
      photoStamp = stamp;
      return;
    }
    if (!photoPending) return;
    photoPending = false;
    // not during a fight (photos.rs photos_wait); it
    // stays pending and this asks again in 3 s. Asked there because `status` here stops refreshing while the window is hidden
    let wait = false;
    try { wait = await invoke("photos_wait"); } catch { /* upload as always */ }
    if (wait) { photoPending = true; return; }
    await uploadNewPhotos();
  }, 3000);

  function bindSetting(input) {
    input.addEventListener("change", () => {
      let value = input.type === "checkbox" ? input.checked : input.value.trim();
      if (input.dataset.type === "number") value = Number(value);
      set(input.dataset.k, value);
      markUserSet(input.dataset.k);
      // 14 Nov: a Performance choice (perf.<id>) is the player's choice of that option's own setting too
      const perfOption = input.dataset.k.startsWith("perf.") && window.ALOGS_PERF?.options.find((o) => `perf.${o.id}` === input.dataset.k);
      if (perfOption) markUserSet(perfOption.key);
      tokenHint();
      dependents();
      scheduleSave();
    });
  }
  for (const input of $$("[data-k]")) bindSetting(input);
  // the sidebar's own order (nav-order.js); the Dashboard's plug-in tiles come in the same one
  window.alogsNavOrder.bind({ save: (order) => { set("app.nav_order", order); scheduleSave(); }, moved: plugTiles });
  // a desktop token pasted instead of signing in: for the game account being played, like a sign-in; never shown again
  $("[data-token-field]").addEventListener("change", async (event) => {
    const value = event.target.value.trim();
    if (!value) return;
    if (!value.startsWith("alb_")) { $("[data-token-hint]").textContent = t("account.token.invalid_not_saved"); return; }
    event.target.value = "";
    try { await keepSignIn(value, "", account.playing || null); } catch (error) { toast(String(error), true); }
  });
  $("[data-reveal]").addEventListener("click", (event) => {
    const field = $("[data-token-field]");
    field.type = field.type === "password" ? "text" : "password";
    event.currentTarget.textContent = field.type === "password" ? t("account.token.show") : t("account.token.hide");
  });

  // ---------------------------------------------------------------- buttons
  $$("[data-open]").forEach((button) => button.addEventListener("click", async () => {
    if (button.dataset.install !== undefined) return;            // a downloaded update: installUpdate handles it
    try {
      await invoke("open_target", { target: button.dataset.open });
    } catch (error) {
      toast(String(error), true);
    }
  }));
  // Report a problem (Dashboard): a dialog with an optional note; Send logs zips the app's logs (scrubbed) and sends
  // them with the game UID it last saw.
  const report = $("[data-report]");
  const closeReport = () => { report.hidden = true; };
  $("[data-report-open]").addEventListener("click", () => {
    report.hidden = false;
    $("[data-logs-note]").focus();
  });
  $("[data-report-close]").addEventListener("click", closeReport);

  // Screenshots for the report (optional, up to 5): picked from files or pasted from the clipboard. Big ones (a 4K
  // PNG is 6-13 MB) are made into WebP, at most 2560 px wide, to fit the API's 4 MB a picture.
  const reportShots = [];
  const SHOT_TYPES = ["image/png", "image/jpeg", "image/webp"];
  async function shotBlob(file) {
    if (SHOT_TYPES.includes(file.type) && file.size <= 3.8 * 1024 * 1024) return file;
    const bitmap = await createImageBitmap(file);
    const scale = Math.min(1, 2560 / bitmap.width);
    const canvas = new OffscreenCanvas(Math.round(bitmap.width * scale), Math.round(bitmap.height * scale));
    canvas.getContext("2d").drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    bitmap.close();
    let blob = await canvas.convertToBlob({ type: "image/webp", quality: 0.9 });
    if (blob.size > 3.8 * 1024 * 1024) blob = await canvas.convertToBlob({ type: "image/webp", quality: 0.7 });
    return blob;
  }
  function renderShots() {
    $("[data-logs-shots]").replaceChildren(...reportShots.map((shot, index) => {
      const item = document.createElement("div");
      item.className = "report-shot";
      const img = document.createElement("img");
      img.src = shot.url; img.alt = t("report.shot.alt", { n: index + 1 });
      const remove = document.createElement("button");
      remove.type = "button"; remove.className = "report-shot-remove"; remove.textContent = "×"; remove.title = t("report.shot.remove");
      remove.addEventListener("click", () => { URL.revokeObjectURL(shot.url); reportShots.splice(index, 1); renderShots(); });
      item.append(img, remove);
      return item;
    }));
    $("[data-logs-shots-add]").disabled = reportShots.length >= 5;
  }
  async function addShots(files) {
    for (const file of files) {
      if (!file.type.startsWith("image/")) continue;
      if (reportShots.length >= 5) { toast(t("report.shots_max", { n: 5 }), true); break; }
      try {
        const blob = await shotBlob(file);
        reportShots.push({ blob, url: URL.createObjectURL(blob) });
      } catch {
        toast(t("report.shot_unreadable"), true);
      }
    }
    renderShots();
  }
  function clearShots() {
    for (const shot of reportShots) URL.revokeObjectURL(shot.url);
    reportShots.length = 0;
    renderShots();
  }
  $("[data-logs-shots-add]").addEventListener("click", () => $("[data-logs-shots-file]").click());
  $("[data-logs-shots-file]").addEventListener("change", (event) => {
    void addShots([...event.target.files]);
    event.target.value = "";
  });
  document.addEventListener("paste", (event) => {
    if (report.hidden) return;
    const files = [...(event.clipboardData?.files || [])].filter((file) => file.type.startsWith("image/"));
    if (!files.length) return;
    event.preventDefault();
    void addShots(files);
  });
  report.addEventListener("click", (event) => { if (event.target === report) closeReport(); });
  document.addEventListener("keydown", (event) => { if (event.key === "Escape" && !report.hidden) closeReport(); });
  // One report to the site: the logs, a note and any screenshots. With devFeedback the logs also carry what the tester
  // said about the Dev switches (dev-feedback.json, made in dev.rs), which is how Beta Menu > Dev sends it (dev-menu.js).
  // Throws with words for the user.
  const NO_UID = t("report.no_uid");
  async function sendReport({ note = "", shots = [], devFeedback = false } = {}) {
    const uid = status.character?.uid;
    if (!uid) throw new Error(NO_UID);
    const zip = Uint8Array.from(atob(await invoke("collect_logs", { devFeedback })), (c) => c.charCodeAt(0));
    const version = await window.__TAURI__.app.getVersion();
    const rc = await invoke("build_number").catch(() => 0);
    const form = new FormData();
    form.set("uid", uid);
    form.set("note", note);
    form.set("app_version", rc ? `${version}+rc.${rc}` : version);
    form.set("logs", new Blob([zip], { type: "application/zip" }), "logs.zip");
    shots.forEach((shot, index) => form.append("screenshot", shot, `screenshot-${index + 1}`));
    const response = await fetch(`${api()}/logs/reports`, { method: "POST", body: form });
    const result = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(serverText(result, t("error.server_answered", { status: response.status })));
    await invoke("report_sent").catch(() => {});   // the diagnostic pictures it carried are deleted (diagnostics.rs)
  }
  window.alogsSendReport = sendReport;

  $("[data-logs-send]").addEventListener("click", async () => {
    const button = $("[data-logs-send]");
    if (!status.character?.uid) {
      toast(NO_UID, true);
      return;
    }
    button.disabled = true;
    button.textContent = t("report.sending");
    try {
      await sendReport({ note: $("[data-logs-note]").value.trim(), shots: reportShots.map((shot) => shot.blob) });
      $("[data-logs-note]").value = "";
      const shots = reportShots.length;
      clearShots();
      closeReport();
      toast(shots ? tn("report.sent_with_shots", shots) : t("report.sent"));
    } catch (error) {
      toast(t("report.failed", { error: error.message || error }), true);
    } finally {
      button.disabled = false;
      button.textContent = t("report.send");
    }
  });

  // ---------------------------------------------------------------- Beta Menu (testers only)
  // The tests to do and bug reports, sent like Report a problem but always with the logs and the tester's sign-in
  // (testers have the developer role; the server checks it). Shown only when the account says "beta": the developer
  // role with Developer Mode on (players' log reports need more: administrators). The test list is shared: it comes
  // from the server (beta-tests.json, written for each RC, is the fallback offline and what the owner publishes), and
  // only an account with the "beta.manage" permission (the owner today) can publish it or retire a test. Each tester's
  // own results come back with it, so "Hide what I marked Working" follows them; notes stay in this window until sent.
  const BETA_KEY = "alogs:beta:v1";
  const BETA_HIDE_KEY = "alogs:beta:hide-working";
  const BUG_SHOTS = 3, BUG_CARDS = 10;
  const AREAS = ["DPS meter", "Overlay / DPS window", "Capture button", "Sanctum Helper", "Leaderboards & profile", "Photos",
    "Sign-in & account", "Install & updates", "Something else"];
  const SEVERITY = [["blocks", "Stops me testing"], ["wrong", "Wrong result"], ["annoying", "Annoying"], ["looks", "Looks off"]];
  let bundledTests = { build: "", items: [] };   // this build's own list
  let betaDeleted = [];                          // tests the site deleted 30 days after they were retired
  let betaTests = { build: "", items: [] };      // what's shown: the shared list (retired ones only for the owner)
  let betaShared = false;                        // false: the server couldn't be reached, the bundled list is shown
  let betaOwner = false;
  let hideWorking = false;
  let beta = { build: "", tests: {}, bugs: [] };
  const bugShots = new Map();   // bug card key -> [{ blob, url }]: pictures stay in memory only (not in the saved notes)
  let activeBug = null;         // where a pasted picture goes
  const el = (tag, className, props = {}) => Object.assign(document.createElement(tag), className ? { className } : {}, props);
  const newBug = () => ({ key: crypto.randomUUID(), title: "", area: "", severity: "", text: "" });
  const dayLabel = (seconds) => new Date(seconds * 1000).toLocaleDateString(undefined, { day: "numeric", month: "short" });
  let betaSaveTimer = 0;
  function saveBeta() {
    clearTimeout(betaSaveTimer);
    betaSaveTimer = setTimeout(() => {
      try { localStorage.setItem(BETA_KEY, JSON.stringify(beta)); } catch { /* kept for this session anyway */ }
    }, 300);
  }
  async function loadBeta() {
    try { bundledTests = await (await fetch("beta-tests.json")).json(); } catch { bundledTests = { build: "", items: [] }; }
    try { beta = { ...beta, ...JSON.parse(localStorage.getItem(BETA_KEY) || "{}") }; } catch { /* a fresh start */ }
    try { hideWorking = localStorage.getItem(BETA_HIDE_KEY) === "1"; } catch { /* off */ }
    $("[data-beta-hide-working]").checked = hideWorking;
    if (!Array.isArray(beta.bugs) || !beta.bugs.length) beta.bugs = [newBug()];
    betaTests = bundledTests;
    showTests();
    renderBugs();
  }
  // The shared list and this tester's own last results ({ id: { working, at } }), each time the Beta Menu opens.
  async function refreshBetaList() {
    try {
      const response = await fetch(`${api()}/beta/tests`, { headers: authHeaders() });
      if (!response.ok) throw new Error(String(response.status));
      const body = await response.json();
      betaTests = { build: body.build || bundledTests.build, items: Array.isArray(body.items) ? body.items : [] };
      betaDeleted = Array.isArray(body.deleted) ? body.deleted : [];
      for (const [id, mine] of Object.entries(body.mine || {})) {
        const state = (beta.tests[id] ??= { tested: false, result: "", note: "" });
        if (!state.sentAt || mine.at > state.sentAt) Object.assign(state, { sent: mine.working ? "working" : "broken", sentAt: mine.at });
      }
      betaShared = true;
    } catch {
      betaTests = bundledTests;
      betaShared = false;
    }
    showTests();
  }
  function showTests() {
    // a test no longer on the shared list loses its notes (kept while offline)
    if (betaShared) {
      const ids = new Set(betaTests.items.map((item) => item.id));
      beta.tests = Object.fromEntries(Object.entries(beta.tests || {}).filter(([id]) => ids.has(id)));
    }
    beta.build = betaTests.build;
    $("[data-beta-build]").textContent = betaTests.build;
    $("[data-beta-offline]").hidden = betaShared;
    renderOwner();
    renderTests();
    saveBeta();
  }
  // Testers get all of it. On a beta build everyone gets the menu, with just its Dev tab (dev-menu.js).
  let betaTester = false, betaBuild = false;
  function showBeta(on, permissions = []) {
    betaTester = on;
    $("[data-beta-nav]").hidden = !on && !betaBuild;
    $$("[data-beta-tester]").forEach((tab) => { tab.hidden = !on; });
    betaOwner = on && permissions.includes("beta.manage");
    if (on) void refreshBetaList();
    formulaChecksShown(on);
    if (!on && betaBuild) showTab("beta", "dev");
    if (!on && !betaBuild && $('[data-page-body="beta"]').classList.contains("is-active")) $('[data-page="dashboard"]').click();
  }
  invoke("sanctum_state").then((found) => {
    betaBuild = found?.beta === true;
    $("[data-beta-build-only]").hidden = !betaBuild;
    showBeta(betaTester, betaOwner ? ["beta.manage"] : []);
  }).catch(() => {});
  $('[data-page="beta"]').addEventListener("click", () => { if (betaTester) void refreshBetaList(); });
  $("[data-beta-hide-working]").addEventListener("change", (event) => {
    hideWorking = event.target.checked;
    try { localStorage.setItem(BETA_HIDE_KEY, hideWorking ? "1" : "0"); } catch { /* this session only */ }
    renderTests();
  });

  // ---------------------------------------------------------------- Beta Menu > Formulas (testers only)
  // The formula guide's "Needs verification" cards, to test in the game: one card per check, with the skills and the
  // Aniimo that cause the effect, what is being tested and how, an answer and a comment. The list is the guide's own
  // guides/verification.json (rebuilt with the guide); the answers live on the server (/beta/formula-checks), so every
  // tester sees everyone's answers and what's left. While the tab is open it asks for what changed every few seconds.
  const FORMULA_LIST_URL = () => `${api()}/content/releases/3535596/guides/verification.json`;
  const FORMULA_POLL_MS = 5000;
  const FORMULA_LIST_MS = 5 * 60 * 1000;
  let formulaOn = false;
  let formulaList = { build: "", checks: [] };
  let formulaListAt = 0;
  let formulaSince = 0;
  let formulaManager = false;
  let formulaTimer = 0;
  let formulaError = "";
  const formulaAnswers = new Map();   // check id -> Map(tester key -> { answer, note, by, mine, at })
  const formulaStatus = new Map();    // check id -> { settled, note, at }
  const formulaCards = new Map();     // check id -> { card, update }
  const formulaView = { show: "open", search: "" };
  const formulaTabOpen = () => formulaOn && !document.hidden
    && $('[data-page-body="beta"]').classList.contains("is-active") && $('[data-panel="formulas"]').classList.contains("is-active");

  function formulaChecksShown(on) {
    formulaOn = on;
    clearTimeout(formulaTimer);
    if (on) void formulaTick();
  }
  async function formulaTick() {
    clearTimeout(formulaTimer);
    if (!formulaOn) return;
    if (formulaTabOpen()) {
      if (!formulaList.checks.length || Date.now() - formulaListAt > FORMULA_LIST_MS) await loadFormulaList();
      await pollFormulaAnswers();
    }
    formulaTimer = setTimeout(() => void formulaTick(), FORMULA_POLL_MS);
  }
  async function loadFormulaList() {
    try {
      const response = await fetch(FORMULA_LIST_URL(), { cache: "no-cache" });
      if (!response.ok) throw new Error(response.status === 404 ? "The list isn't published yet." : `The server answered ${response.status}.`);
      const body = await response.json();
      formulaList = { build: String(body.build || ""), checks: Array.isArray(body.checks) ? body.checks.filter((c) => c && typeof c.id === "string") : [] };
      formulaListAt = Date.now();
      formulaError = "";
    } catch (error) {
      formulaError = `Couldn't load the checks: ${error.message || error}`;
    }
    renderFormulas();
  }
  async function pollFormulaAnswers() {
    try {
      const response = await fetch(`${api()}/beta/formula-checks?since=${formulaSince}`, { headers: authHeaders(), cache: "no-store" });
      const body = await response.json().catch(() => ({}));
      if (!response.ok) throw new Error(serverText(body, `The server answered ${response.status}.`));
      formulaManager = body.manager === true;
      for (const row of body.answers || []) {
        const forCheck = formulaAnswers.get(row.checkId) || new Map();
        if (!row.answer && !row.note) forCheck.delete(row.tester); else forCheck.set(row.tester, row);
        formulaAnswers.set(row.checkId, forCheck);
      }
      for (const row of body.status || []) formulaStatus.set(row.checkId, row);
      const changed = (body.answers || []).length + (body.status || []).length;
      formulaSince = Number(body.now) || formulaSince;
      if (formulaError) { formulaError = ""; renderFormulas(); } else if (changed) updateFormulaCards();
    } catch (error) {
      formulaError = `Couldn't reach AniiLogs: ${error.message || error}. Answers can't be saved until it's back.`;
      renderFormulas();
    }
  }
  async function sendFormulaAnswer(check, answer, note) {
    const response = await fetch(`${api()}/beta/formula-checks/${encodeURIComponent(check.id)}`, {
      method: "POST", headers: { ...authHeaders(), "content-type": "application/json" },
      body: JSON.stringify({ answer, note, build: formulaList.build }),
    });
    const body = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(serverText(body, `The server answered ${response.status}.`));
  }
  async function settleFormulaCheck(check, settled, note) {
    const response = await fetch(`${api()}/beta/formula-checks/${encodeURIComponent(check.id)}/settle`, {
      method: "POST", headers: { ...authHeaders(), "content-type": "application/json" }, body: JSON.stringify({ settled, note }),
    });
    const body = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(serverText(body, `The server answered ${response.status}.`));
    await pollFormulaAnswers();
  }
  const formulaIcon = (path) => (typeof path === "string" && /^assets\/[A-Za-z0-9_./ -]+\.png$/u.test(path)
    ? el("img", "formula-icon", { src: `${api()}/content/releases/3535596/${path.split("/").map(encodeURIComponent).join("/")}`, alt: "", loading: "lazy" })
    : null);
  const answerLabel = (check, id) => (check.answers || []).find((a) => a.id === id)?.label || id;
  const formulaSettled = (check) => formulaStatus.get(check.id)?.settled === true;
  const formulaMine = (check) => [...(formulaAnswers.get(check.id)?.values() || [])].find((row) => row.mine);

  function formulaCard(check) {
    const card = el("article", "beta-card formula-card");
    card.dataset.id = check.id;
    // who causes it: each skill with its Aniimo
    const skills = el("div", "formula-skills");
    for (const skill of Array.isArray(check.skills) ? check.skills : []) {
      const row = el("div", "formula-skill");
      const icon = formulaIcon(skill.icon);
      if (icon) row.append(icon);
      const text = el("div");
      text.append(el("strong", "", { textContent: skill.name || skill.id || "" }),
        el("small", "", { textContent: [Array.isArray(skill.aniimo) && skill.aniimo.length ? skill.aniimo.join(", ") : "", skill.type || ""].filter(Boolean).join(" · ") }));
      row.append(text);
      skills.append(row);
    }
    const effect = check.effect && typeof check.effect === "object" ? check.effect : null;
    const facts = [effect?.name ? `Effect: ${effect.name}` : effect?.id ? `Effect ${effect.id}` : "",
      effect?.duration ? `lasts ${effect.duration} s` : "", effect?.cooldown ? `skill wait ${effect.cooldown} s` : "",
      check.cards ? `${check.cards === 1 ? "1 guide card" : `${check.cards} guide cards`}${check.lead ? " settled by this one" : ""}` : ""].filter(Boolean);
    const question = el("div", "beta-title");
    question.append(el("strong", "", { textContent: check.question || "" }), el("small", "", { textContent: facts.join(" · ") }));
    // what the game's code says so far (the guide's proof), for whoever wants it
    if (typeof check.proof === "string" && check.proof) question.append(el("small", "formula-proof", { textContent: `From the game's code: ${check.proof}` }));
    const how = el("p", "formula-how", { textContent: check.testable === false ? `Nothing on screen shows this: ${check.why || "no icon or timer"}.` : (check.how || "") });
    const effectIcon = formulaIcon(effect?.icon);
    const top = el("div", "formula-top");
    top.append(skills, effectIcon ? el("div", "formula-effect-icon", { title: "The effect's icon" }) : el("span"));
    if (effectIcon) top.lastChild.append(effectIcon);

    // this tester's answer and comment
    const mine = formulaMine(check);
    const answer = el("select", "beta-result");
    answer.setAttribute("aria-label", `Answer: ${check.question || check.id}`);
    answer.append(el("option", "", { value: "", textContent: "Your answer" }),
      ...(Array.isArray(check.answers) ? check.answers : []).map((a) => el("option", "", { value: a.id, textContent: a.label || a.id })));
    answer.value = mine?.answer || "";
    answer.disabled = check.testable === false;
    const note = el("input", "beta-note formula-note", { type: "text", maxLength: 2000, value: mine?.note || "",
      placeholder: "Comment: what you saw, which Aniimo and level, anything odd" });
    const saved = el("span", "hint formula-saved");
    const mineRow = el("div", "formula-mine");
    mineRow.append(answer, note, saved);
    let noteTimer = 0;
    let sentNote = mine?.note || "";
    const save = async () => {
      clearTimeout(noteTimer);
      saved.textContent = "Saving…";
      try {
        await sendFormulaAnswer(check, answer.value, note.value.trim());
        sentNote = note.value.trim();
        saved.textContent = "Saved";
        void pollFormulaAnswers();
      } catch (error) {
        saved.textContent = "";
        toast(`Couldn't save your answer: ${error.message || error}`, true);
      }
    };
    answer.addEventListener("change", () => void save());
    note.addEventListener("input", () => { saved.textContent = ""; clearTimeout(noteTimer); noteTimer = setTimeout(() => void save(), 1500); });
    note.addEventListener("blur", () => { if (note.value.trim() !== sentNote) void save(); });

    // everyone's answers, live
    const others = el("ul", "formula-answers");
    const status = el("p", "formula-status");
    card.append(top, question, how, mineRow, others, status);

    let ownerRow = null;
    const update = () => {
      const rows = [...(formulaAnswers.get(check.id)?.values() || [])].sort((a, b) => b.at - a.at);
      others.replaceChildren(...rows.map((row) => {
        const li = el("li");
        li.append(el("strong", "", { textContent: row.mine ? "You" : row.by }),
          el("span", `formula-answer${row.answer ? "" : " is-empty"}`, { textContent: row.answer ? answerLabel(check, row.answer) : "no answer" }),
          row.note ? el("span", "formula-answer-note", { textContent: row.note }) : el("span"),
          el("small", "", { textContent: dayLabel(row.at) }));
        return li;
      }));
      others.hidden = !rows.length;
      const settled = formulaStatus.get(check.id);
      status.hidden = !settled?.settled;
      status.textContent = settled?.settled ? `Settled${settled.note ? `: ${settled.note}` : ""}` : "";
      card.classList.toggle("is-tested", rows.length > 0 && !settled?.settled);
      card.classList.toggle("is-settled", settled?.settled === true);
      // a fresh answer from this tester's other window: shown unless they're typing here
      const own = rows.find((row) => row.mine);
      if (document.activeElement !== answer) answer.value = own?.answer || "";
      if (document.activeElement !== note && note.value.trim() === sentNote) { note.value = own?.note || ""; sentNote = note.value; }
      if (formulaManager && !ownerRow) {
        ownerRow = el("div", "beta-owner-row");
        const ownerNote = el("input", "beta-note formula-owner-note", { type: "text", maxLength: 2000, placeholder: "What decided it (shown to everyone)" });
        const settle = el("button", "", { type: "button" });
        settle.addEventListener("click", async () => {
          settle.disabled = true;
          try { await settleFormulaCheck(check, !formulaSettled(check), ownerNote.value.trim()); ownerNote.value = ""; } catch (error) {
            toast(`Couldn't change it: ${error.message || error}`, true);
          } finally { settle.disabled = false; }
        });
        ownerRow.append(ownerNote, settle);
        card.append(ownerRow);
      }
      if (ownerRow) ownerRow.lastChild.textContent = formulaSettled(check) ? "Open again" : "Settle for everyone";
    };
    update();
    formulaCards.set(check.id, { card, update });
    return card;
  }
  function formulaShown(check) {
    const settled = formulaSettled(check);
    if (formulaView.show === "open" && settled) return false;
    if (formulaView.show === "settled" && !settled) return false;
    if (formulaView.show === "unanswered" && (settled || formulaAnswers.get(check.id)?.size)) return false;
    const search = formulaView.search.trim().toLowerCase();
    if (!search) return true;
    const words = [check.question, check.group, check.how, check.effect?.name,
      ...(check.skills || []).flatMap((s) => [s.name, ...(Array.isArray(s.aniimo) ? s.aniimo : [])])].join(" ").toLowerCase();
    return words.includes(search);
  }
  function renderFormulas() {
    formulaCards.clear();
    $("[data-formula-error]").hidden = !formulaError;
    $("[data-formula-error]").textContent = formulaError;
    $("[data-formula-build]").textContent = formulaList.build ? `Guide built from game build ${formulaList.build}.` : "";
    const groups = new Map();
    for (const check of formulaList.checks.filter(formulaShown)) {
      const name = check.group || "Other checks";
      if (!groups.has(name)) groups.set(name, []);
      groups.get(name).push(check);
    }
    // the check that settles a whole group first
    $("[data-formula-list]").replaceChildren(...[...groups].flatMap(([name, checks]) => [
      el("h3", "beta-section", { textContent: `${name} (${checks.length})` }),
      ...checks.sort((a, b) => Number(b.lead === true) - Number(a.lead === true)).map(formulaCard),
    ]));
    if (!groups.size && formulaList.checks.length) {
      $("[data-formula-list]").replaceChildren(el("p", "hint", { textContent: "Nothing to show with these filters." }));
    }
    formulaSummary();
  }
  function updateFormulaCards() {
    // a check that just got settled (or answered, under "Not answered yet") leaves the list at the next full draw;
    // here only the cards change, so nobody loses what they're typing
    for (const { update } of formulaCards.values()) update();
    formulaSummary();
  }
  function formulaSummary() {
    const checks = formulaList.checks;
    const settled = checks.filter(formulaSettled).length;
    const open = checks.length - settled;
    const answered = checks.filter((check) => !formulaSettled(check) && formulaAnswers.get(check.id)?.size).length;
    const testable = checks.filter((check) => !formulaSettled(check) && check.testable !== false).length;
    $("[data-formula-count]").textContent = open ? String(open) : "";
    $("[data-formula-summary]").textContent = checks.length
      ? `${open} of ${checks.length} still open (${testable} can be tested in game), ${answered} answered by someone, ${settled} settled.`
      : "";
  }
  $("[data-formula-show]").addEventListener("change", (event) => { formulaView.show = event.target.value; renderFormulas(); });
  $("[data-formula-search]").addEventListener("input", (event) => { formulaView.search = event.target.value; renderFormulas(); });
  $('[data-page-body="beta"] [data-tab="formulas"]').addEventListener("click", () => void formulaTick());
  $('[data-page="beta"]').addEventListener("click", () => void formulaTick());
  document.addEventListener("visibilitychange", () => { if (!document.hidden) void formulaTick(); });

  // The owner's part: publish this build's list (new tests added, wording updated, retired ones stay retired) and
  // retire or bring back a test for everyone.
  async function ownerCall(path, body) {
    const response = await fetch(`${api()}/beta/tests${path}`, { method: "POST", headers: { ...authHeaders(), "content-type": "application/json" },
      body: JSON.stringify(body) });
    const result = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(result.error || `The server answered ${response.status}.`);
    return result;
  }
  function renderOwner() {
    const box = $("[data-beta-owner]");
    box.hidden = !betaOwner;
    if (!betaOwner) return;
    // (a test deleted 30 days after it was retired isn't "new": the site says which)
    const listed = new Set([...betaTests.items.map((item) => item.id), ...(betaDeleted || [])]);
    const fresh = bundledTests.items.filter((item) => !listed.has(item.id)).length;
    $("[data-beta-owner-text]").textContent = !betaShared ? "The shared list couldn't be reached, so this is the build's own list."
      : fresh ? `This build (${bundledTests.build}) has ${fresh === 1 ? "1 test" : `${fresh} tests`} the shared list doesn't have yet.`
        : `The shared list has every test from ${bundledTests.build}.`;
    $("[data-beta-publish]").disabled = !betaShared;
  }
  $("[data-beta-publish]").addEventListener("click", async (event) => {
    const button = event.currentTarget;
    button.disabled = true;
    try {
      const result = await ownerCall("", { build: bundledTests.build, items: bundledTests.items });
      toast(`Published ${bundledTests.build}: ${result.added ?? 0} added, ${result.updated ?? 0} updated${result.skipped ? `, ${Array.isArray(result.skipped) ? result.skipped.length : result.skipped} already deleted` : ""}.`);
      await refreshBetaList();
    } catch (error) {
      toast(`Couldn't publish: ${error.message || error}`, true);
    } finally {
      button.disabled = false;
    }
  });
  async function retireTest(item, retired) {
    try {
      await ownerCall(`/${encodeURIComponent(item.id)}/retire`, { retired });
      toast(retired ? `Retired "${item.title}" for everyone.` : `"${item.title}" is back on everyone's list.`);
      await refreshBetaList();
    } catch (error) {
      toast(`Couldn't change it: ${error.message || error}`, true);
    }
  }

  function testCard(item) {
    const state = (beta.tests[item.id] ??= { tested: false, result: "", note: "" });
    const card = el("article", "beta-card");
    const head = el("div", "beta-card-head");
    const tick = el("input", "beta-tick", { type: "checkbox", checked: state.tested, title: "I tested this" });
    tick.setAttribute("aria-label", `Tested: ${item.title}`);
    const title = el("div", "beta-title");
    const name = el("strong", "", { textContent: item.title });
    if (state.sent) {
      name.append(" ", el("span", `beta-sent-tag${state.sent === "broken" ? " bad" : ""}`,
        { textContent: `You sent: ${state.sent === "working" ? "Working" : "Not working"}${state.sentAt ? ` · ${dayLabel(state.sentAt)}` : ""}` }));
    }
    title.append(name, el("small", "", { textContent: item.how }));
    const result = el("select", "beta-result");
    result.setAttribute("aria-label", `Result: ${item.title}`);
    result.append(el("option", "", { value: "", textContent: "Working?", disabled: true }),
      el("option", "", { value: "working", textContent: "Working" }), el("option", "", { value: "broken", textContent: "Not working" }));
    result.value = state.result;
    head.append(tick, title, result);
    const more = item.details?.length ? el("button", "beta-more", { type: "button", textContent: "More", title: "Show the details" }) : null;
    head.append(more || el("span"));   // the dropdowns line up whether a card has More or not
    const note = el("input", "beta-note", { type: "text", maxLength: 1000, value: state.note, placeholder: "Notes (optional): what you saw, where, which settings" });
    const need = el("p", "beta-need", { textContent: "Choose Working or Not working for a test you ticked.", hidden: true });
    card.append(head, need, note);
    if (more) {
      const details = el("div", "beta-details", { hidden: true });
      details.append(...item.details.map((line) => el("p", "", { textContent: line })));
      card.insertBefore(details, need);
      more.addEventListener("click", () => {
        details.hidden = !details.hidden;
        card.classList.toggle("is-open", !details.hidden);
        more.textContent = details.hidden ? "More" : "Less";
      });
    }
    if (betaOwner) {
      const owner = el("div", "beta-owner-row");
      const counts = item.results ? `${item.results.working ?? 0} working, ${item.results.broken ?? 0} not working` : "";
      const retire = el("button", "link", { type: "button", textContent: "Retire for everyone" });
      retire.addEventListener("click", () => void retireTest(item, true));
      owner.append(el("span", "hint", { textContent: counts ? `Testers so far: ${counts}` : "No results yet" }), retire);
      card.append(owner);
    }
    const update = () => {
      card.classList.toggle("is-tested", state.tested);
      card.classList.toggle("is-broken", state.result === "broken");
      if (!state.tested || state.result) { card.classList.remove("needs-result"); need.hidden = true; }
      testsSummary();
      saveBeta();
    };
    tick.addEventListener("change", () => { state.tested = tick.checked; update(); });
    result.addEventListener("change", () => { state.result = result.value; state.tested = tick.checked = true; update(); });
    note.addEventListener("input", () => { state.note = note.value; saveBeta(); });
    card.classList.toggle("is-tested", state.tested);
    card.classList.toggle("is-broken", state.result === "broken");
    card.dataset.id = item.id;
    return card;
  }
  const activeTests = () => betaTests.items.filter((item) => !item.retired);
  // hidden by the filter: what this tester last sent as Working and hasn't ticked again since
  const hiddenByFilter = (item) => hideWorking && beta.tests[item.id]?.sent === "working" && !beta.tests[item.id]?.tested;
  // Each test under the plug-in it tests (its "plugin": the list's id, or "core" for aLogs itself), in the list's order
  function pluginOfTest(item) {
    return item.plugin || bundledTests.items.find((own) => own.id === item.id)?.plugin || "core";
  }
  function renderTests() {
    const shown = activeTests().filter((item) => !hiddenByFilter(item));
    const hidden = activeTests().length - shown.length;
    const sections = [{ id: "core", name: "aLogs itself" }, ...pluginList.map((p) => ({ id: p.id, name: p.name }))];
    const known = new Set(sections.map((s) => s.id));
    $("[data-beta-tests]").replaceChildren(...sections.flatMap((section) => {
      const mine = shown.filter((item) => (known.has(pluginOfTest(item)) ? pluginOfTest(item) : "core") === section.id);
      return mine.length ? [el("h3", "beta-section", { textContent: section.name }), ...mine.map(testCard)] : [];
    }));
    $("[data-beta-hidden]").textContent = hidden ? `(${hidden} hidden)` : "";
    const retired = betaOwner ? betaTests.items.filter((item) => item.retired) : [];
    $("[data-beta-retired]").hidden = !retired.length;
    $("[data-beta-retired-count]").textContent = String(retired.length);
    $("[data-beta-retired-list]").replaceChildren(...retired.map((item) => {
      const row = el("li");
      const back = el("button", "link", { type: "button", textContent: "Bring back" });
      back.addEventListener("click", () => void retireTest(item, false));
      const gone = item.deletesAt ? ` (deleted ${new Date(item.deletesAt * 1000).toLocaleDateString()})` : "";
      row.append(el("span", "", { textContent: item.title + gone }), back);
      return row;
    }));
    testsSummary();
  }
  function testsSummary() {
    const items = activeTests();
    const states = items.map((item) => beta.tests[item.id] || {});
    const tested = states.filter((s) => s.tested).length;
    const broken = states.filter((s) => s.tested && s.result === "broken").length;
    const open = states.filter((s) => !s.tested && !s.sent).length;
    $("[data-beta-count]").textContent = `${tested}/${items.length}`;
    $("[data-beta-tests-summary]").textContent = tested
      ? `${tested} to send${broken ? `, ${broken} not working` : ""}, ${open} never tested. Your logs go with them.`
      : `Nothing ticked yet. ${open} never tested.`;
    $("[data-beta-tests-send]").disabled = !tested;
  }

  function bugCard(bug, index) {
    const card = el("article", "beta-card bug-card");
    const head = el("div", "bug-head");
    head.append(el("strong", "", { textContent: `Bug ${index + 1}` }));
    if (beta.bugs.length > 1) {
      const remove = el("button", "bug-remove", { type: "button", textContent: "×", title: "Remove this bug" });
      remove.setAttribute("aria-label", `Remove bug ${index + 1}`);
      remove.addEventListener("click", () => {
        for (const shot of bugShots.get(bug.key) || []) URL.revokeObjectURL(shot.url);
        bugShots.delete(bug.key);
        beta.bugs = beta.bugs.filter((b) => b !== bug);
        renderBugs();
        saveBeta();
      });
      head.append(remove);
    }
    const field = (label, input) => { const f = el("label", "field"); f.append(el("span", "", { textContent: label }), input); return f; };
    const title = el("input", "", { type: "text", maxLength: 120, value: bug.title, placeholder: "e.g. The DPS window froze after a BREAK" });
    const area = el("select");
    area.append(el("option", "", { value: "", textContent: "Choose…" }), ...AREAS.map((a) => el("option", "", { value: a, textContent: a })));
    area.value = bug.area;
    const severity = el("select");
    severity.append(el("option", "", { value: "", textContent: "Choose…" }), ...SEVERITY.map(([v, t]) => el("option", "", { value: v, textContent: t })));
    severity.value = bug.severity;
    const text = el("textarea", "", { rows: 4, maxLength: 4000, value: bug.text,
      placeholder: "What you did, what happened, and what you expected instead. When it happened helps too (e.g. \"about 21:40, second Interlink run\")." });
    const pair = el("div", "bug-pair");
    pair.append(field("Where", area), field("How bad", severity));
    const shots = el("div", "field");
    const list = el("div", "report-shots");
    const add = el("button", "", { type: "button", textContent: "Add screenshots" });
    const file = el("input", "", { type: "file", accept: "image/png,image/jpeg,image/webp", multiple: true, hidden: true });
    const row = el("div", "row labeled");
    row.append(add, file, el("span", "hint", { textContent: `Up to ${BUG_SHOTS}, or paste with Ctrl+V. Crop out anything private.` }));
    shots.append(el("span", "", { textContent: "Screenshots (optional)" }), list, row);
    const need = el("p", "beta-need", { textContent: "A bug needs a title and what happened.", hidden: true });
    card.append(head, field("Title", title), pair, field("What happened", text), shots, need);
    const renderShots = () => {
      const mine = bugShots.get(bug.key) || [];
      list.replaceChildren(...mine.map((shot, i) => {
        const item = el("div", "report-shot");
        const remove = el("button", "report-shot-remove", { type: "button", textContent: "×", title: "Remove" });
        remove.addEventListener("click", () => { URL.revokeObjectURL(shot.url); mine.splice(i, 1); renderShots(); bugsSummary(); });
        item.append(el("img", "", { src: shot.url, alt: `Screenshot ${i + 1}` }), remove);
        return item;
      }));
      add.disabled = mine.length >= BUG_SHOTS;
    };
    card.addShots = async (files) => {
      const mine = bugShots.get(bug.key) || [];
      bugShots.set(bug.key, mine);
      for (const f of files) {
        if (!f.type.startsWith("image/")) continue;
        if (mine.length >= BUG_SHOTS) { toast(`Up to ${BUG_SHOTS} screenshots per bug.`, true); break; }
        try { const blob = await shotBlob(f); mine.push({ blob, url: URL.createObjectURL(blob) }); } catch { toast("That picture couldn't be read.", true); }
      }
      renderShots();
      bugsSummary();
    };
    add.addEventListener("click", () => file.click());
    file.addEventListener("change", () => { void card.addShots([...file.files]); file.value = ""; });
    const changed = () => {
      Object.assign(bug, { title: title.value, area: area.value, severity: severity.value, text: text.value });
      if (bug.title.trim() && bug.text.trim()) { card.classList.remove("needs-result"); need.hidden = true; }
      bugsSummary();
      saveBeta();
    };
    for (const input of [title, area, severity, text]) input.addEventListener(input.tagName === "SELECT" ? "change" : "input", changed);
    card.addEventListener("focusin", () => { activeBug = card; });
    renderShots();
    return card;
  }
  function renderBugs() {
    const cards = beta.bugs.map(bugCard);
    $("[data-bugs]").replaceChildren(...cards);
    activeBug = cards.at(-1);
    $("[data-bug-add]").disabled = beta.bugs.length >= BUG_CARDS;
    bugsSummary();
  }
  const bugFilled = (bug) => bug.title.trim() || bug.text.trim() || (bugShots.get(bug.key) || []).length;
  function bugsSummary() {
    const filled = beta.bugs.filter(bugFilled).length;
    $("[data-bug-count]").textContent = filled ? String(filled) : "";
    $("[data-bugs-summary]").textContent = filled ? `${filled === 1 ? "1 bug" : `${filled} bugs`}, with your logs.` : "";
    $("[data-bugs-send]").disabled = !filled;
  }
  $("[data-bug-add]").addEventListener("click", () => {
    beta.bugs.push(newBug());
    renderBugs();
    saveBeta();
    $("[data-bugs] .bug-card:last-child input").focus();
  });
  document.addEventListener("paste", (event) => {
    if (!$('[data-page-body="beta"]').classList.contains("is-active") || !$('[data-panel="bugs"]').classList.contains("is-active")) return;
    const files = [...(event.clipboardData?.files || [])].filter((file) => file.type.startsWith("image/"));
    if (!files.length || !activeBug) return;
    event.preventDefault();
    void activeBug.addShots(files);
  });

  // Both tabs send one report each (kind "beta-tests" or "beta-bugs"), always with the logs.
  async function sendBeta(kind, button, fields, shots) {
    const uid = status.character?.uid;
    if (!uid) { toast("aLogs hasn't seen your game UID yet: open Aniimo with the meter running, then try again.", true); return null; }
    if (!signInToken()) { toast("Sign in with Discord first: the Beta Menu sends as you.", true); return null; }
    const label = button.textContent;
    button.disabled = true;
    button.textContent = "Sending…";
    try {
      const zip = Uint8Array.from(atob(await invoke("collect_logs")), (c) => c.charCodeAt(0));
      const version = await window.__TAURI__.app.getVersion();
      const rc = await invoke("build_number").catch(() => 0);
      const form = new FormData();
      form.set("kind", kind);
      form.set("uid", uid);
      form.set("app_version", rc ? `${version}+rc.${rc}` : version);
      // the checklist's build for its tests; bugs are this aLogs' own ("0.1.33", "0.1.33 B2"): the shared list's
      // build stayed "0.1.28-RC43" for bugs sent from 0.1.31
      const running = `${version} ${await invoke("build_label").catch(() => "")}`.trim();
      form.set("build", kind === "beta-tests" ? betaTests.build : running);
      for (const [key, value] of Object.entries(fields)) form.set(key, JSON.stringify(value));
      form.set("logs", new Blob([zip], { type: "application/zip" }), "logs.zip");
      for (const [name, blob] of shots) form.append("screenshot", blob, name);
      const response = await fetch(`${api()}/logs/beta`, { method: "POST", headers: authHeaders(), body: form });
      const result = await response.json().catch(() => ({}));
      if (!response.ok) throw new Error(result.error || `The server answered ${response.status}.`);
      await invoke("report_sent").catch(() => {});   // the diagnostic pictures it carried are deleted (diagnostics.rs)
      return result;
    } catch (error) {
      toast(`Couldn't send: ${error.message || error}`, true);
      return null;
    } finally {
      button.disabled = false;
      button.textContent = label;
    }
  }
  function showSent(title, lines, reportId) {
    $("[data-beta-sent-title]").textContent = title;
    $("[data-beta-sent-list]").replaceChildren(...lines.map((line) => el("li", "", { textContent: line })));
    $("[data-beta-sent-id]").textContent = reportId ? `Report ${reportId}, with your logs.` : "With your logs.";
    $("[data-beta-sent]").hidden = false;
  }
  $("[data-beta-sent-close]").addEventListener("click", () => { $("[data-beta-sent]").hidden = true; });
  $("[data-beta-tests-send]").addEventListener("click", async (event) => {
    const ticked = activeTests().filter((item) => beta.tests[item.id]?.tested);
    const missing = ticked.filter((item) => !beta.tests[item.id].result);
    $$("[data-beta-tests] .beta-card").forEach((card) => {
      const bad = missing.some((item) => item.id === card.dataset.id);
      card.classList.toggle("needs-result", bad);
      $(".beta-need", card).hidden = !bad;
    });
    if (missing.length) {
      $(`[data-beta-tests] .beta-card[data-id="${missing[0].id}"]`).scrollIntoView({ behavior: "smooth", block: "center" });
      toast(`Choose Working or Not working for ${missing.length === 1 ? "the test" : `the ${missing.length} tests`} you ticked.`, true);
      return;
    }
    const tests = activeTests().map((item) => {
      const s = beta.tests[item.id] || {};
      return { id: item.id, title: item.title, tested: Boolean(s.tested), working: s.tested ? s.result === "working" : null, note: (s.note || "").trim() };
    });
    const result = await sendBeta("beta-tests", event.currentTarget, { tests }, []);
    if (!result) return;
    const broken = ticked.filter((item) => beta.tests[item.id].result === "broken");
    showSent("Test results sent. Thanks!", [
      `${ticked.length} tested: ${ticked.length - broken.length} working, ${broken.length} not working`,
      ...broken.map((item) => `Not working: ${item.title}`),
      `${activeTests().length - ticked.length} not in this send (they stay here with your notes)`,
    ], result.reportId);
    const now = Math.floor(Date.now() / 1000);                // sent: remembered for the filter, the rest kept
    for (const item of ticked) beta.tests[item.id] = { tested: false, result: "", note: "", sent: beta.tests[item.id].result, sentAt: now };
    renderTests();
    saveBeta();
  });
  $("[data-bugs-send]").addEventListener("click", async (event) => {
    const filled = beta.bugs.filter(bugFilled);
    const cards = $$("[data-bugs] .bug-card");
    const incomplete = filled.filter((bug) => !bug.title.trim() || !bug.text.trim());
    beta.bugs.forEach((bug, i) => {
      const bad = incomplete.includes(bug);
      cards[i].classList.toggle("needs-result", bad);
      $(".beta-need", cards[i]).hidden = !bad;
    });
    if (incomplete.length) {
      cards[beta.bugs.indexOf(incomplete[0])].scrollIntoView({ behavior: "smooth", block: "center" });
      toast("Every bug needs a title and what happened.", true);
      return;
    }
    const shots = [];
    const bugs = filled.map((bug, i) => {
      const mine = bugShots.get(bug.key) || [];
      mine.forEach((shot, k) => shots.push([`bug-${i + 1}-${k + 1}`, shot.blob]));
      return { title: bug.title.trim(), area: bug.area || null, severity: bug.severity || null, text: bug.text.trim(), screenshots: mine.length };
    });
    const result = await sendBeta("beta-bugs", event.currentTarget, { bugs }, shots);
    if (!result) return;
    showSent(bugs.length === 1 ? "Bug report sent. Thanks!" : `${bugs.length} bug reports sent. Thanks!`,
      bugs.map((bug) => `${bug.title}${bug.screenshots ? ` (${bug.screenshots === 1 ? "1 screenshot" : `${bug.screenshots} screenshots`})` : ""}`),
      result.reportId);
    for (const list of bugShots.values()) for (const shot of list) URL.revokeObjectURL(shot.url);
    bugShots.clear();
    beta.bugs = [newBug()];
    renderBugs();
    saveBeta();
  });
  void loadBeta();

  $("[data-dispute-send]").addEventListener("click", async () => {
    try {
      await invoke("send_character_dispute", { note: $("[data-dispute-note]").value.trim() });
      toast(t("character.dispute.saved"));
    } catch (error) {
      toast(String(error), true);
    }
  });
  // aLogs' old controller driver (HidHide, from the controller blocking earlier versions had): asked once whether to
  // remove it (hidhide.rs; never for Nefarius' own HidHide); declined, General Settings keeps the button
  async function driverState() {
    try { return (await invoke("controller_driver_state")).state; } catch { return "none"; }
  }
  function showDriverOffer(state) {
    for (const node of $$("[data-driver-offer]")) node.hidden = state !== "offer";
  }
  async function removeDriver(button) {
    if (button) button.disabled = true;
    try {
      toast(await invoke("remove_controller_driver"));
    } catch (error) {
      toast(String(error), true);
    }
    if (button) button.disabled = false;
    showDriverOffer(await driverState());
  }
  async function askDriver() {
    const state = await driverState();
    showDriverOffer(state);
    if (state !== "ask") return;
    if (!guide.hidden) { setTimeout(askDriver, 5000); return; }     // after the setup guide, not over it
    $("[data-driver-ask]").hidden = false;
  }
  $("[data-driver-yes]").addEventListener("click", async (event) => {
    $("[data-driver-note]").textContent = t("driver.approve");
    await removeDriver(event.currentTarget);
    $("[data-driver-note]").textContent = "";
    $("[data-driver-ask]").hidden = true;
  });
  $("[data-driver-later]").addEventListener("click", async () => {
    $("[data-driver-ask]").hidden = true;
    try { await invoke("decline_controller_driver_removal"); } catch {}
    showDriverOffer(await driverState());
  });
  $("[data-driver-remove]").addEventListener("click", (event) => removeDriver(event.currentTarget));

  // ---------------------------------------------------------------- status
  const n = (value) => (value === null || value === undefined ? "—" : Number(value).toLocaleString());
  function text(key, value) {
    for (const node of $$(`[data-s="${key}"]`)) node.textContent = value;
  }
  let siteUid = null;
  function render() {
    const seen = JSON.stringify(status.accounts || null);
    if (seen !== accountsSeen) { accountsSeen = seen; void loadAccounts(); }
    if ((status.character?.uid || null) !== siteUid) {               // the game switched characters: their checklists
      siteUid = status.character?.uid || null;
      if (siteOpen()) placeSite();
    }
    const running = Boolean(status.running);
    $("[data-meter-dot]").classList.toggle("on", running);
    // the meter runs with the game (1 Dec: aLogs rests while Aniimo isn't running); otherwise a gap only means it is
    // (re)starting
    const meterOn = captureOn;                               // the button over the game is the meter's switch
    const waiting = meterOn && !running && Boolean(status.waiting_for_game);
    $("[data-meter-state]").textContent = !meterOn ? t("dash.meter.off") : running ? t("dash.meter.running")
      : waiting ? t("dash.meter.waiting") : t("dash.meter.starting");
    const fresh = running && status.time && Date.now() / 1000 - status.time < 5;
    text("game", !meterOn ? t("dash.game.meter_off")
      : waiting ? t("dash.game.waiting_aniimo") : !running ? t("dash.game.meter_starting") : !fresh ? t("dash.game.starting")
      : status.game_window ? t("dash.game.found") : t("dash.game.waiting_game"));
    // the meter's capture_code, named in aLogs' language (an older meter's English name otherwise)
    const method = { window_copy: t("dash.capture.method.window_copy"), duplication: t("dash.capture.method.duplication"),
      window_capture: t("dash.capture.method.window_capture") }[status.capture_code] || status.capture || "?";
    text("capture", fresh && status.frame ? t("dash.capture.frame", { width: status.frame[0], height: status.frame[1], method }) : "");
    text("bar", fresh ? (status.boss_bar ? t("dash.bar.on") : t("dash.bar.none")) : "—");
    const line = fresh ? String(status.status || "").replace("...", "…") : "";
    text("status", line.charAt(0).toUpperCase() + line.slice(1));   // the meter writes some lines lowercase
    const fight = fresh ? status.fight : null;
    // boss_of: a two-boss middle fight's boss on the bar, [1, 2] or [2, 2] (the meter's write_status); its damage and
    // max HP are then the run's, both bosses' so far
    // boss_of and segment each add a part to the line: a whole sentence for each combination
    const ofBoss = Array.isArray(fight?.boss_of);
    const fightKey = ofBoss && fight?.segment ? "dash.fight.title_of_segment" : ofBoss ? "dash.fight.title_of"
      : fight?.segment ? "dash.fight.title_segment" : "dash.fight.title";
    text("fight", fight ? t(fightKey, { boss: fight.boss, level: fight.level, index: ofBoss ? fight.boss_of[0] : "",
      count: ofBoss ? fight.boss_of[1] : "", segment: fight.segment || "", dps: n(fight.avg_dps) }) : t("dash.fight.none"));
    text("fight-detail", fight ? t("dash.fight.detail", { damage: n(fight.damage), max_hp: n(fight.max_hp), seconds: fight.seconds,
      recent: n(fight.recent_dps) }) : "");
    const character = status.character || {};
    const who = !character.uid ? t("character.who.waiting")
      : character.name ? t("character.who.named", { name: character.name, uid: character.uid })
      : t("character.who.unnamed", { uid: character.uid });
    text("character", who);
    $("[data-logs-uid]").textContent = character.uid ? t("report.uid.sent_as", { uid: character.uid }) : t("report.uid.waiting");
    text("character-proof", !character.uid ? "" : character.verified
      ? t("character.proof.proven")
      : t("character.proof.not_proven"));
    renderLink(fresh ? character.link : null);
    const rename = fresh ? character.rename : null;
    $("[data-rename]").hidden = !rename;
    if (rename) {
      $("[data-rename-text]").textContent = t("character.rename.text", rename);
      $("[data-rename-yes]").textContent = t("character.rename.yes", rename);
      $("[data-rename-no]").textContent = t("character.rename.no", rename);
    }
    const dispute = character.dispute;
    $("[data-dispute]").hidden = !dispute;
    if (dispute) $("[data-dispute-text]").textContent = t("character.dispute.text", { uid: dispute.gameUid, name: dispute.name });
    const lb = status.leaderboard || {};
    text("lb", !get("leaderboard.submit") ? t("dash.lb.off") : (account.uid ? account.state !== "signed_in" : !signInToken())
      ? t(account.state === "off" ? "dash.lb.account_off" : account.uid && account.sign_ins.length ? "dash.lb.account_not_chosen" : "dash.lb.not_signed_in")
      : lb.on ? t("dash.lb.on") : t("dash.lb.starting"));
    text("lb-detail", lb.on ? (lb.last ? t("dash.lb.detail_last", { pending: lb.pending || 0, last: lb.last[1] })
      : t("dash.lb.detail", { pending: lb.pending || 0 })) : "");
    text("data-dir", status.data_dir || "…");
    // Windows 10 can't capture the game window without a yellow border: About explains what that means for streams
    document.querySelectorAll("[data-win10-capture]").forEach((el) => { el.hidden = status.borderless_capture !== false; });
    renderOcr();
  }
  // Windows' OCR in English: the meter reads the game's text with it (boss names and levels, result screens, Battle
  // Data, the prep and Party screens). Without it (status.json's ocr.english false: no OCR language, another one, or
  // the OCR helper didn't start) runs aren't read, and before only meter.log said so. The Dashboard and the DPS Meter
  // page show a warning then, never with English OCR (true) nor when the helper doesn't say (null), with a button that
  // installs it (install_english_ocr: Windows' admin prompt, then minutes of installing; the meter then restarts to
  // pick it up, and the warning goes once the restarted meter's status says English).
  let ocrJob = null;   // the install: {state: "running", since} / "declined" / "failed" (message) / "installed" (restart, at)
  const languageName = (tag) => {
    try { return new Intl.DisplayNames([window.alogsI18n.lang, "en"], { type: "language" }).of(tag) || tag; } catch { return tag; }
  };
  function renderOcr() {
    const ocr = status.ocr || {};
    // only from a status the running meter wrote (fresh, as render()'s): status.json stays on disk between sessions,
    // so after English was added and Windows restarted, the last session's "english": false showed the warning, with
    // an install button that worked, until the new meter's first write
    const fresh = Number(status.time) > Date.now() / 1000 - 5;
    const missing = Boolean(status.running) && fresh && ocr.english === false;
    // the game in another language (status.json's ocr.wanted: its OCR, game_lang.rs in the meter): that language's OCR is
    // what's missing and what the button installs (the ocr.lang.* texts, its name in aLogs' language). Without it aLogs'
    // own model reads the game's screens (status.json's ocr.engine): nothing is missing, and the box only offers Windows'
    // OCR for that language as a speed-up (none exists for Thai)
    const want = ocr.wanted && !/^en/i.test(ocr.wanted) ? languageName(ocr.wanted) : null;
    const o = (id, args = {}) => want ? t(`ocr.lang.${id}`, { language: want, ...args }) : t(`ocr.${id}`, args);
    const optional = Boolean(status.running) && fresh && Boolean(ocr.engine) && Boolean(want) && !/^th/i.test(ocr.wanted || "");
    const running = ocrJob?.state === "running";
    // installed: the old meter's status until the restarted one writes its own (a minute at most: a meter switched off
    // meanwhile never does)
    const restarting = ocrJob?.state === "installed" && !(Number(status.time) > ocrJob.at) && Date.now() / 1000 - ocrJob.at < 60;
    if (ocrJob?.state === "installed" && !restarting && !missing) ocrJob = null;      // English now: done
    const shown = missing || running || restarting || optional;
    for (const box of $$("[data-ocr-warn]")) box.hidden = !shown;
    if (!shown) return;
    const noHelper = ocr.started === false;
    // switching (status.json's ocr.switching): the meter found English OCR on the PC while it ran, but one of its OCR
    // helpers hasn't restarted with it yet (it tries again every minute). Before, this said the PC has no OCR language
    // (or reads in another one) and offered to install English OCR, with an admin prompt, though it's installed
    const switching = !noHelper && ocr.switching === true;
    const other = !noHelper && !switching && ocr.language ? languageName(ocr.language) : "";      // "Korean (South Korea)"
    for (const node of $$("[data-ocr-title]")) node.textContent = noHelper
      ? t("ocr.title.no_helper")
      : optional && !missing ? t("ocr.optional.title", { language: want })
      : switching ? o("title.switching")
      : other ? (want ? t("ocr.lang.title.other", { language: want, other }) : t("ocr.title.other", { language: other }))
      : t("ocr.title.none");
    for (const node of $$("[data-ocr-what]")) node.textContent = optional && !missing
      ? t("ocr.optional.what", { language: want })
      : switching ? t("ocr.what.switching")
      : other ? o("what.other")
      : noHelper ? t("ocr.what.no_helper") : o("what.none");
    const seconds = running ? Math.floor((Date.now() - ocrJob.since) / 1000) : 0;
    const took = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
    const state = running ? o("state.installing", { time: took })
      : restarting ? o("state.restarting")
      : switching ? ""                                          // the title says it's installed
      : ocrJob?.state === "installed" ? (ocrJob.restart ? o("state.installed_restart")
        : o("state.installed_unseen"))
      : ocrJob?.message || "";
    for (const node of $$("[data-ocr-state]")) {
      node.hidden = !state; node.textContent = state;
      node.className = ocrJob?.state === "failed" || ocrJob?.state === "declined" ? "note-warn" : "";
    }
    for (const node of $$("[data-ocr-progress]")) node.hidden = !running && !restarting;
    for (const button of $$("[data-ocr-install]")) {
      // installing OCR can't start a helper that won't start; switching: it's installed
      button.closest(".row").hidden = noHelper || switching;
      button.disabled = running || restarting;
      button.textContent = running ? t("ocr.button.installing") : ocrJob?.state === "failed" || ocrJob?.state === "declined" ? t("ocr.button.retry")
        : o("button.install");
    }
    // Settings' page is Language on Windows 10, Language & region on 11; adding English (United States), or the game's
    // language, there installs its OCR with it (a required language feature)
    const settings = o("settings_path");
    for (const node of $$("[data-ocr-manual]")) node.textContent = noHelper
      ? t("ocr.manual.no_helper")
      : switching ? t("ocr.manual.switching")
      : ocrJob?.state === "failed" ? t("ocr.manual.failed", { settings })
      : t("ocr.manual.ask", { settings });
  }
  async function installOcr() {
    if (ocrJob?.state === "running") return;
    ocrJob = { state: "running", since: Date.now() };
    renderOcr();
    const tick = setInterval(renderOcr, 1000);                  // the time it's taken so far; the window stays free
    let outcome;
    // the game's language's OCR when it isn't English, and its name in aLogs' language for the outcome's message
    const wanted = status.ocr?.wanted && !/^en/i.test(status.ocr.wanted) ? status.ocr.wanted : null;
    const languageShown = wanted ? languageName(wanted) : null;
    try { outcome = await invoke("install_english_ocr", { language: wanted, languageName: languageShown }); }
    catch (error) {
      outcome = { state: "failed", message: wanted ? t("ocr.lang.failed", { language: languageShown, error }) : t("ocr.failed", { error }) };
    }
    clearInterval(tick);
    ocrJob = outcome?.state === "installed" ? { ...outcome, at: Date.now() / 1000 } : outcome || { state: "failed", message: "" };
    renderOcr();
    void refresh();
  }
  for (const button of $$("[data-ocr-install]")) button.addEventListener("click", installOcr);
  // The game runs as administrator: Windows (UIPI) keeps aLogs' keys and clicks from it, so Sanctum Helper's hold key
  // and controller button and aLogs' automatic presses do nothing. The Dashboard and the Sanctum Helper page say so
  // (elevation_state, elevated_session.rs), with the fix (start the game normally) and "Let aLogs reach the game"
  // (elevate_helpers: one admin prompt, then only the meter and Sanctum Helper run elevated, until the game closes).
  let elevation = null;
  let elevationAsking = false;
  function renderElevation() {
    const e = elevation || {};
    const shown = Boolean(e.show) || elevationAsking;
    for (const box of $$("[data-elev-warn]")) box.hidden = !shown;
    if (!shown) return;
    const prompting = elevationAsking || e.session === "prompting";
    const line = prompting ? t("elev.state.prompting")
      : e.session === "declined" ? t("elev.state.declined")
      : e.session === "failed" ? t("elev.state.failed", { hex: e.error || "" })
      : "";
    for (const node of $$("[data-elev-state]")) {
      node.hidden = !line; node.textContent = line;
      node.className = e.session === "declined" || e.session === "failed" ? "note-warn" : "";
    }
    for (const button of $$("[data-elev-button]")) button.disabled = prompting;
  }
  async function refreshElevation() {
    try { elevation = await invoke("elevation_state"); } catch { elevation = null; }
    renderElevation();
  }
  async function elevateHelpers() {
    if (elevationAsking) return;
    elevationAsking = true;
    renderElevation();
    try { elevation = await invoke("elevate_helpers"); } catch { elevation = { ...(elevation || {}), session: "failed", error: "" }; }
    elevationAsking = false;
    renderElevation();
  }
  for (const button of $$("[data-elev-button]")) button.addEventListener("click", elevateHelpers);
  setInterval(() => { if (!document.hidden) void refreshElevation(); }, 2000);
  void refreshElevation();
  // Link character: the meter reads your Profile screen (three reads that agree) and you confirm what it read.
  let linkShown = false;      // a request from this window, so a finished one shows "Linked" once and then clears
  function renderLink(link) {
    const box = $("[data-link]");
    box.hidden = !linkShown || !link;
    $("[data-link-start]").disabled = Boolean(linkShown && link && link.state !== "done" && link.state !== "timeout");
    if (box.hidden) return;
    const found = link.state === "found";
    $("[data-link-text]").textContent = link.state === "waiting"
      ? t(link.seen ? "character.link.reading" : "character.link.waiting")
      : found ? t("character.link.found", { name: link.name, uid: link.uid })
      : link.state === "done" ? t("character.link.done", { name: link.name })
      : t("character.link.timeout");
    $("[data-link-confirm]").hidden = !found;
    $("[data-link-retry]").hidden = link.state !== "timeout";
    $("[data-link-cancel]").textContent = link.state === "done" ? t("character.link.close") : t("character.link.cancel");
  }
  async function linkAction(action, extra = {}) {
    try {
      await invoke("character_link", { action, uid: null, name: null, ...extra });
    } catch (error) {
      toast(t("character.link.failed", { error }), true);
    }
  }
  $("[data-link-start]").addEventListener("click", async () => { linkShown = true; await linkAction("request"); refresh(); });
  $("[data-link-retry]").addEventListener("click", async () => { await linkAction("request"); refresh(); });
  $("[data-link-confirm]").addEventListener("click", async () => {
    const link = status.character?.link;
    if (link?.state === "found") await linkAction("confirm", { uid: link.uid, name: link.name });
    refresh();
  });
  $("[data-link-cancel]").addEventListener("click", async () => { linkShown = false; await linkAction("cancel"); refresh(); });

  for (const [button, yes] of [["[data-rename-yes]", true], ["[data-rename-no]", false]]) {
    $(button).addEventListener("click", async () => {
      const rename = status.character?.rename;
      if (!rename) return;
      $("[data-rename]").hidden = true;
      try { await invoke("character_renamed", { uid: rename.uid, name: rename.name, yes }); toast(t("save.saved")); }
      catch (error) { toast(t("save.failed", { error }), true); }
    });
  }

  async function refresh() {
    try {
      status = await invoke("get_status");
    } catch {
      status = {};
    }
    render();
    void pluginStatuses();
  }

  // ---------------------------------------------------------------- first run
  // ---------------------------------------------------------------- setup guide
  // Shown when aLogs starts while General Settings › "Show the setup guide" is on (new installs and after this
  // update); finishing or skipping it turns that off. Its switches are the same settings as the pages behind them.
  const guide = $("[data-guide]");
  const guideSteps = $$("[data-step]", guide);
  let guideAt = 1;
  function guideShow(step) {
    guideAt = Math.max(1, Math.min(guideSteps.length, step));
    for (const el of guideSteps) el.hidden = Number(el.dataset.step) !== guideAt;
    $("[data-guide-dots]").replaceChildren(...guideSteps.map((_, i) => {
      const dot = document.createElement("li"); dot.classList.toggle("on", i + 1 === guideAt); return dot;
    }));
    $("[data-guide-back]").hidden = guideAt === 1;
    $("[data-guide-next]").textContent = guideAt === guideSteps.length ? t("guide.done") : t("guide.next");
    $("[data-guide-skip]").hidden = guideAt === guideSteps.length;
    for (const box of $$("[data-guide-k]", guide)) box.checked = Boolean(get(box.dataset.guideK));
    guideAccount();
  }
  function guideAccount() {
    const token = signInToken();
    $("[data-guide-account]").textContent = token ? ($("[data-account-state]")?.textContent || t("guide.account.signed_in")) : t("guide.account.signed_out");
    $("[data-guide-sign-in]").hidden = Boolean(token);
  }
  function openGuide() { guide.hidden = false; guideShow(1); }
  async function closeGuide() {
    guide.hidden = true;
    set("app.show_guide", false);
    set("app.welcome_done", true);
    fill();
    try { await saveChanges(); } catch (error) { toast(String(error), true); }
    refresh();
  }
  for (const box of $$("[data-guide-k]", guide)) {
    box.addEventListener("change", () => { set(box.dataset.guideK, box.checked); fill(); scheduleSave(); });
  }
  $("[data-guide-next]").addEventListener("click", () => (guideAt === guideSteps.length ? closeGuide() : guideShow(guideAt + 1)));
  $("[data-guide-back]").addEventListener("click", () => guideShow(guideAt - 1));
  $("[data-guide-skip]").addEventListener("click", closeGuide);
  $("[data-guide-open]").addEventListener("click", openGuide);
  // the account step uses the same sign-in as Leaderboards › Account, and follows it
  $("[data-guide-sign-in]").addEventListener("click", (event) => signIn(event.currentTarget));
  new MutationObserver(() => { if (!guide.hidden) guideAccount(); }).observe($("[data-account-state]"), { childList: true, characterData: true, subtree: true });

  // About: the last three updates' notes, from the GitHub Releases (loadReleases); the copy built into the app
  // (ui/patch-notes.js, from CHANGELOG.md) shows until they load, or when GitHub can't be reached. **bold** is the only markup.
  const rich = (text) => {
    const node = document.createElement("span");
    text.split(/\*\*(.+?)\*\*/u).forEach((part, i) => {
      node.append(i % 2 ? Object.assign(document.createElement("strong"), { textContent: part }) : part);
    });
    return node;
  };
  // One version's notes, closed; `current`: the version installed (aLogs' own, or a plug-in's: pluginNotes)
  function noteItem(release, current) {
    const isNew = Boolean(current) && newer(release.version, current);
    const item = document.createElement("details");
    item.className = `note${isNew ? " is-new" : ""}`;
    const summary = document.createElement("summary");
    summary.textContent = release.beta ? t("about.notes.beta", { version: release.version })
      : release.version === current ? t("about.notes.installed", { version: release.version })
      : isNew ? t("about.notes.new", { version: release.version }) : release.version;
    item.append(summary);
    if (release.intro) item.append(Object.assign(document.createElement("p"), { textContent: release.intro }));
    for (const section of release.sections) {
      item.append(Object.assign(document.createElement("h3"), { textContent: section.heading }));
      const list = document.createElement("ul");
      for (const text of section.items) {
        const li = document.createElement("li");
        li.append(rich(text));
        list.append(li);
      }
      item.append(list);
    }
    return item;
  }
  function renderPatchNotes(current, releases = window.PATCH_NOTES || []) {
    const box = $("[data-patch-notes]");
    // in aLogs' language where translated (app/changelog/<language>.md, built into patch-notes.js as PATCH_NOTES_I18N);
    // GitHub's release notes and any version not translated stay English
    const translated = (window.PATCH_NOTES_I18N || {})[window.alogsI18n.lang] || [];
    const localized = (release) => {
      const own = translated.find((r) => r.version === release.version);
      return own ? { ...release, intro: own.intro, sections: own.sections } : release;
    };
    releases = releases.map(localized);
    const builtIn = (window.PATCH_NOTES || []).map(localized);
    const shown = releases.slice(0, 3);
    // A beta: its version isn't released yet, so GitHub's list doesn't have it; its notes so far (built into the app)
    // go on top
    if (current && !releases.some((release) => release.version === current) && releases.every((release) => newer(current, release.version))) {
      const own = builtIn.find((release) => release.version === current);
      if (own) shown.unshift({ ...own, beta: true });
    }
    // A 4th slot when the installed version is older than all three: how far behind it is, with its own notes if known.
    const behind = current ? releases.filter((release) => newer(release.version, current)).length : 0;
    if (current && behind && !shown.some((release) => release.version === current)) {
      const own = releases.find((release) => release.version === current) || builtIn.find((release) => release.version === current);
      shown.push({ version: current, outdated: behind, intro: own?.intro || "", sections: own?.sections || [] });
    }
    box.replaceChildren(...shown.map((release) => {
      if (release.outdated) {
        const item = document.createElement("details");
        item.className = "note is-outdated";
        item.append(Object.assign(document.createElement("summary"), { textContent: tn("about.notes.behind", release.outdated, { version: release.version }) }),
          Object.assign(document.createElement("p"), { className: "note-warn",
            textContent: tn("about.notes.out_of_date", release.outdated) }));
        if (release.intro) item.append(Object.assign(document.createElement("p"), { textContent: release.intro }));
        for (const section of release.sections) {
          item.append(Object.assign(document.createElement("h3"), { textContent: section.heading }));
          const list = document.createElement("ul");
          for (const text of section.items) {
            const li = document.createElement("li");
            li.append(rich(text));
            list.append(li);
          }
          item.append(list);
        }
        return item;
      }
      return noteItem(release, current);
    }));
  }

  // ---------------------------------------------------------------- updates
  // The GitHub Releases (the newest is what the Companion page's Download button gives): the last three fill Patch notes,
  // and when the newest is newer than this install there is an update button next to Patch notes and a dot on About.
  const RELEASES_API = "https://api.github.com/repos/AniiLogs/aniilogs.github.io/releases?per_page=20";
  const newer = (a, b) => {
    const [x, y] = [a, b].map((v) => String(v).split(".").map((part) => Number.parseInt(part, 10) || 0));
    for (let i = 0; i < 3; i += 1) if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0);
    return false;
  };
  // A release's notes (CHANGELOG.md format) as {intro, sections}; the Install part is for the website only.
  function parseNotes(body) {
    const notes = { intro: "", sections: [] };
    let section = null;
    for (const line of String(body || "").replace(/\r\n/gu, "\n").split("\n")) {
      if (/^## /u.test(line)) break;
      const heading = /^### (.+)$/u.exec(line);
      if (heading) { section = { heading: heading[1].trim(), items: [] }; notes.sections.push(section); }
      else if (line.startsWith("- ") && section) section.items.push(line.slice(2).trim());
      else if (line.trim() && !section) notes.intro = `${notes.intro} ${line.trim()}`.trim();
    }
    return notes;
  }
  // A whole CHANGELOG.md: its "## <version>" sections, newest first, each as parseNotes gives it. Lines wrapped for
  // editing are joined, as a release's notes have them.
  function parseChangelog(text) {
    const parts = String(text || "").replace(/\r\n/gu, "\n").split(/^## +v?(\d+\.\d+\.\d+)[^\n]*$/mu);
    const releases = [];
    for (let i = 1; i < parts.length; i += 2) {
      releases.push({ version: parts[i], ...parseNotes(parts[i + 1].replace(/\n[ \t]+(?=\S)/gu, " ")) });
    }
    return releases.sort((a, b) => (newer(a.version, b.version) ? -1 : newer(b.version, a.version) ? 1 : 0));
  }
  async function loadReleases(current) {
    try {
      const response = await fetch(RELEASES_API, { headers: { accept: "application/vnd.github+json" } });
      if (!response.ok) return;
      const releases = (await response.json())
        .filter((release) => !release.draft && !release.prerelease && /^companion-v\d+\.\d+\.\d+$/u.test(release.tag_name || ""))
        .map((release) => ({ version: release.tag_name.slice("companion-v".length), url: release.html_url, ...parseNotes(release.body) }))
        .sort((a, b) => (newer(a.version, b.version) ? -1 : newer(b.version, a.version) ? 1 : 0));
      if (!releases.length) return;
      renderPatchNotes(current, releases);                // installing an update is the sidebar's job
    } catch {
      // offline or GitHub unreachable: try again at the next check
    }
  }

  // Self-update (update.rs): the app downloads a newer build in the background; then the sidebar button and About's
  // update button restart aLogs into it. Before that, About's button still links to the download page.
  function showUpdate(info) {
    if (!info) return;
    // a beta says which one it is; a release is its version alone (its RC only tells the updater its builds apart)
    const label = info.beta ? t("update.label.beta", { version: info.version, beta: info.beta }) : t("update.label.plain", { version: info.version });
    const opened = !$("[data-update-box]").hidden;
    $("[data-update-pill]").hidden = opened;
    $("[data-update-pill]").textContent = info.next_start ? t("update.pill.next_start", { label }) : t("update.pill.available", { label });
    $("[data-update-progress]").hidden = true;
    $("[data-update-title]").textContent = info.next_start ? t("update.title.next_start", { label })
      : info.downloaded ? t("update.title.ready", { label }) : t("update.title.available", { label });
    $("[data-install-later]").hidden = Boolean(info.next_start);
    for (const button of $$("[data-update-box] button")) button.disabled = false;
    $("[data-update-note]").textContent = info.next_start ? t("update.note.next_start", { label })
      : info.downloaded ? t("update.note.ready", { label }) : t("update.note.available", { label });
  }
  function showProgress(p) {                         // the download, from update.rs (update-progress)
    if ($("[data-update-box]").hidden) {             // a download on its own (automatic): on the button
      $("[data-update-pill]").hidden = false;
      $("[data-update-pill]").textContent = p.percent >= 0 ? t("update.pill.downloading", { percent: p.percent }) : t("update.pill.downloading_unknown");
      return;
    }
    $("[data-update-progress]").hidden = false;
    $("[data-update-bar]").style.width = `${Math.max(2, p.percent)}%`;
    $("[data-update-title]").textContent = p.percent >= 0 ? t("update.title.downloading", { percent: p.percent }) : t("update.title.downloading_unknown");
  }
  async function installUpdate() {
    for (const button of $$("[data-update-box] button")) button.disabled = true;
    try {
      await invoke("install_update");                  // downloads if needed; then aLogs closes and the installer runs
    } catch (error) {
      toast(String(error), true);
      for (const button of $$("[data-update-box] button")) button.disabled = false;
    }
  }
  $("[data-install-update]").addEventListener("click", installUpdate);
  $("[data-update-pill]").addEventListener("click", () => {
    $("[data-update-pill]").hidden = true;
    $("[data-update-box]").hidden = false;
  });
  // (the card opens where the button was: the second half of a double click presses nothing in it)
  $("[data-update-box]").addEventListener("click", (event) => { if (event.detail > 1) event.stopPropagation(); }, true);
  $("[data-install-later]").addEventListener("click", async () => {
    for (const button of $$("[data-update-box] button")) button.disabled = true;
    try {
      showUpdate(await invoke("install_update_later"));
      toast(t("update.toast.later"));
    } catch (error) {
      toast(String(error), true);
      for (const button of $$("[data-update-box] button")) button.disabled = false;
    }
  });
  $("[data-check-update]").addEventListener("click", async () => {
    const note = $("[data-update-note]");
    note.textContent = t("update.check.checking");
    // the plug-ins too, at once (owner, 11 Dec 2026), as General Settings › Plug-ins › Check now does: their updates
    // show under their names in the sidebar and on the Plug-ins tab
    const plugins = invoke("plugin_check", { forced: true }).then((h) => { hosting = h; showHosting(); }).catch(() => {});
    try {
      const info = await invoke("check_update");
      if (info) { showUpdate(info); $("[data-update-pill]").click(); }      // asked for: straight to the choice
      else note.textContent = t("update.check.up_to_date");
    } catch (error) {
      note.textContent = t("update.check.failed", { error });
    }
    await plugins;
  });

  async function start() {
    let version = "";
    try {
      version = await window.__TAURI__.app.getVersion();
      const build = await invoke("build_label").catch(() => "");
      $("[data-app-version]").textContent = build ? `${version} · ${build}` : version;
      // beside "aLogs" in the sidebar (owner, 11 Dec 2026): "v0.1.40" on a release, "v0.1.40 B13" in amber on a beta
      const brand = $("[data-brand-ver]");
      brand.textContent = build ? `v${version} ${build}` : `v${version}`;
      brand.classList.toggle("beta", Boolean(build));
    } catch {
      // version is cosmetic
    }
    renderPatchNotes(version);
    void loadReleases(version);
    // About's Sanctum Helper line: its version and map data's game build (it has no About of its own)
    $('[data-page="about"]').addEventListener("click", async () => {
      try {
        const info = (await invoke("sanctum_state"))?.info || {};
        // the whole line from the catalogue (a sentence per combination), never edited in place
        const version = info.version || "", build = /\d/u.test(info.gameDataVersion || "") ? info.gameDataVersion : "";
        $("[data-sanctum-credit]").textContent = version && build ? t("about.sanctum.credit_version_build", { version, build })
          : version ? t("about.sanctum.credit_version", { version })
          : build ? t("about.sanctum.credit_build", { build })
          : t("about.sanctum.credit");
      } catch {
        // Sanctum Helper not installed or not started: the plain credit stays
      }
    });
    setInterval(() => loadReleases(version), 6 * 3600 * 1000);
    try {
      let stored;
      for (let look = 1; stored === undefined; look++) {   // (another program may hold the file for a moment)
        try { stored = await invoke("get_settings"); } catch (error) {
          if (look >= 10) throw error;
          await new Promise((done) => setTimeout(done, 1000));
        }
      }
      migrateStored(stored);
      const overlay = stored?.overlay;                    // settings from before 0.1.28: hide_from_capture, the opposite
      if (overlay && overlay.in_recordings === undefined && overlay.hide_from_capture !== undefined) overlay.in_recordings = !overlay.hide_from_capture;
      settings = merge(DEFAULTS, stored);
      showSanctumSwitch(settings.sanctum?.enabled ?? true);
      if (settings.overlay.world_position === "quests") settings.overlay.world_position = "right";   // B9: under the quests is gone
      // 14 Nov: the load-time resets of app.priority ("not set" before B8 = low) and capture.fight_rate (60 before B6 =
      // 30 unless picked) are gone: perf.js apply() writes both on every save from the Performance choice, and an old
      // fight rate 60 nobody picked doesn't become a choice (perf.js migrate checks user_set)
    } catch {
      settings = structuredClone(DEFAULTS);
    }
    await loadAccounts();
    fill();
    await loadPlugins();
    await refresh();
    void syncAccountPrefs();
    try {
      showUpdate(await invoke("update_state"));
      await window.__TAURI__.event.listen("update-ready", (event) => showUpdate(event.payload));
      await window.__TAURI__.event.listen("update-progress", (event) => showProgress(event.payload));
    } catch {
      // older app without the updater
    }
    void captureSwitch().then(async () => {
      if (get("meter.enabled") === false) {               // "Run the DPS meter" was its own setting before B7
        set("meter.enabled", true);
        await saveChanges();
        await setSwitch({ captureOn: false });
      }
    });
    // back on the page that was open before a new language reloaded the window
    const page = sessionStorage.getItem("alogs:page");
    sessionStorage.removeItem("alogs:page");
    if (page) $(`[data-page="${page}"]`)?.click();
    if (settings.app.show_guide !== false) openGuide();
    void askDriver();
    // once a second while the window is up; nothing while it sits in the tray, and fresh the moment it's shown
    setInterval(() => { if (!document.hidden) void refresh(); }, 1000);
    document.addEventListener("visibilitychange", () => { if (!document.hidden) void refresh(); });
  }
  start();
});
