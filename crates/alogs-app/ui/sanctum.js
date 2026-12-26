// Sanctum Helper page: its options as tabs across the top. The options are Sanctum Helper's own settings.json
// (edited through sanctum_save; it reloads them live); the choices come from its hosted\info.json and what it
// sees from hosted\status.json (see app/src-tauri/src/sanctum.rs).
// (after the page's text is in: i18n.js)
window.alogsI18n.ready.then(() => {
  const invoke = window.__TAURI__.core.invoke;
  const { t, tn } = window.alogsI18n;
  const root = document.querySelector("[data-sanctum]");
  if (!root) return;

  // Sanctum Helper's defaults (Settings.cs), used until it has written its settings file once.
  const DEFAULTS = {
    HoldKey: 0xa2, ToggleMode: false, MapOpacity: 0.55, MarkerScale: 1, ShowMapImage: true, ShowLabels: true,
    ShowViewCone: true, CaptionPosition: "Below", CaptionLayout: true, CaptionDifficulty: true, UseGameLog: true,
    ShowNotifications: true, HoldButton: 0, GameLanguage: "Auto", Language: "Auto", ShowPlayer: true,
    Layers: { doors: true, nest: true, key: true, challenge: true, lucky: true, altar: true, legendary: true, luxurious: true, exquisite: false, simple: false, pot: false, pile: false },
    RecordableOverlay: true, MiniMapMode: "Corner", MiniMapCorner: "TopRight", MiniMapSize: 300, MiniMapZoom: 0.33,
    MiniMapOpacity: 0.85, OverlayZoom: 0.55, BigMapZoom: 0.8, BigMapSize: 0.8, OverlayOpacity: 0.65, IslandMap: true,
    Difficulty: "Auto", ForcedLayout: 0, TrackMinimap: true, WindowTitle: "Aniimo", SaveDebugFrames: false, WebMapNetwork: false,
  };
  // Marker layers as Sanctum Helper's settings window groups them: (group, key, label, icon).
  const OBJECTIVES = t("sanctum.markers.group.objectives");
  const TREASURE = t("sanctum.markers.group.treasure");
  const OTHER = t("sanctum.markers.group.other");
  const LAYERS = [
    [OBJECTIVES, "doors", t("sanctum.markers.layer.doors"), "door_orange"],
    [OBJECTIVES, "nest", t("sanctum.markers.layer.nest"), "nest"],
    [OBJECTIVES, "key", t("sanctum.markers.layer.key"), "key"],
    [OBJECTIVES, "challenge", t("sanctum.markers.layer.challenge"), "challenge"],
    [OBJECTIVES, "lucky", t("sanctum.markers.layer.lucky"), "lucky"],
    [OBJECTIVES, "altar", t("sanctum.markers.layer.altar"), "altar"],
    [TREASURE, "legendary", t("sanctum.markers.layer.legendary"), "chest_gold"],
    [TREASURE, "luxurious", t("sanctum.markers.layer.luxurious"), "chest_purple"],
    [TREASURE, "exquisite", t("sanctum.markers.layer.exquisite"), "chest_blue"],
    [TREASURE, "simple", t("sanctum.markers.layer.simple"), "chest_white"],
    [OTHER, "pot", t("sanctum.markers.layer.pot"), "chest"],
    [OTHER, "pile", t("sanctum.markers.layer.pile"), "chest"],
  ];
  const TABS = [
    ["status", t("sanctum.tab.status.name"), t("sanctum.tab.status.desc")],
    ["overlay", t("sanctum.tab.overlay.name"), t("sanctum.tab.overlay.desc")],
    ["mini", t("sanctum.tab.mini.name"), t("sanctum.tab.mini.desc")],
    ["markers", t("sanctum.tab.markers.name"), t("sanctum.tab.markers.desc")],
    ["detection", t("sanctum.tab.detection.name"), t("sanctum.tab.detection.desc")],
    ["general", t("sanctum.tab.general.name"), t("sanctum.tab.general.desc")],
    ["layouts", t("sanctum.tab.layouts.name"), t("sanctum.tab.layouts.desc")],
  ];

  let state = { settings: {}, info: {}, status: null };
  let s = structuredClone(DEFAULTS);
  let activeTab = "status";
  let rendered = "";

  const el = (tag, props = {}, ...children) => {
    const node = document.createElement(tag);
    for (const [key, value] of Object.entries(props)) {
      if (key === "class") node.className = value;
      else if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
      else if (key in node) node[key] = value;
      else node.setAttribute(key, value);
    }
    node.append(...children.flat().filter((c) => c !== null && c !== undefined && c !== false));
    return node;
  };
  // app.js's notice when it's there (errors stay until closed, and the two never fight over the same timer)
  function toast(text, bad = false) {
    if (window.alogsToast) return window.alogsToast(text, bad);
    const node = document.querySelector("[data-toast]");
    node.textContent = text;
    node.classList.toggle("bad", bad);
    node.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(() => { node.hidden = true; }, 3200);
  }

  // ---------------------------------------------------------------- saving
  let pending = {};
  let saveTimer = 0;
  function change(key, value) {
    s[key] = value;
    pending[key] = value;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      const changes = pending;
      pending = {};
      try {
        await invoke("sanctum_save", { changes });
      } catch (error) {
        toast(String(error), true);
      }
    }, 250);
  }
  // true when it went through, so a button only says it worked when it did
  async function command(name, args) {
    try {
      await invoke("sanctum_command", { command: name, args: args || null });
      return true;
    } catch (error) {
      toast(String(error), true);
      return false;
    }
  }

  // ---------------------------------------------------------------- controls
  function toggle(key, title, hint, onChange) {
    const input = el("input", { type: "checkbox", checked: Boolean(s[key]) });
    input.addEventListener("change", () => (onChange ? onChange(input.checked) : change(key, input.checked)));
    return el("label", { class: "toggle" }, input, el("span"), el("div", {}, el("strong", { textContent: title }), hint && el("small", { textContent: hint })));
  }
  function slider(key, title, hint, min, max, step, format = (v) => `${Math.round(v * 100)}%`, disabled = false) {
    const value = el("span", { class: "slider-value", textContent: format(s[key]) });
    const input = el("input", { type: "range", min, max, step, value: s[key], disabled });
    input.addEventListener("input", () => { value.textContent = format(Number(input.value)); });
    input.addEventListener("change", () => change(key, Math.round(Number(input.value) * 100) / 100));
    return el("div", { class: "setting" }, el("div", {}, el("strong", { textContent: title }), hint && el("small", { textContent: hint })), el("div", { class: "slider" }, input, value));
  }
  function select(key, title, hint, options, onChange) {
    const input = el("select", {}, options.map(([value, label]) => el("option", { value: String(value), textContent: label, selected: String(s[key]) === String(value) })));
    input.addEventListener("change", () => {
      const value = typeof s[key] === "number" ? Number(input.value) : input.value;
      if (onChange) onChange(value);
      else change(key, value);
    });
    const row = el("div", { class: "setting" }, el("div", {}, el("strong", { textContent: title }), hint && el("small", { textContent: hint })), input);
    if (options.length > 10 && window.makeCombobox) queueMicrotask(() => window.makeCombobox(input));   // long lists: searchable
    return row;
  }
  const group = (title, ...children) => el("div", { class: "group" }, title && el("h2", { textContent: title }), children);
  const card = (label, value, sub, good) => el("article", { class: "card" }, el("h2", { textContent: label }), el("p", { class: good ? "good" : "", textContent: value }), el("small", { textContent: sub || "" }));

  // ---------------------------------------------------------------- tabs
  const info = () => state.info || {};
  const status = () => state.status || {};

  function statusTab() {
    const st = status();
    const found = Boolean(st.gameFound);
    const inRun = Boolean(st.inRun);
    const layout = st.layout;
    const nodes = [];
    if (state.standaloneRunning) {
      nodes.push(el("p", { class: "notice" }, t("sanctum.status.standalone")));
    } else if (!state.installed) {
      nodes.push(el("p", { class: "notice" }, t("sanctum.status.not_included")));
    }
    nodes.push(group(null, toggle("__enabled", t("sanctum.status.run.title"), t("sanctum.status.run.hint"), async (on) => {
      try {
        const settings = await invoke("get_settings");
        settings.sanctum = { ...(settings.sanctum || {}), enabled: on };
        await invoke("save_settings", { settings });
        state.enabled = on;
        document.dispatchEvent(new CustomEvent("sanctum-enabled", { detail: on }));   // the sidebar's switch follows
        // 14 Nov: it runs only while the game does, so with the game closed it waits for it
        toast(!on ? t("sanctum.toast.stopped") : state.gameOpen === false ? t("sanctum.toast.starts_with_game") : t("sanctum.toast.starting"));
      } catch (error) {
        toast(String(error), true);
      }
    })));
    nodes.push(el("div", { class: "cards" },
      // 14 Nov, the owner's call: it starts with the game (and stops a minute after it closes), so not "Starting…" then
      card(t("sanctum.card.game.title"), !state.running ? (!state.enabled ? t("sanctum.card.game.off") : state.waitingForGame ? t("sanctum.card.game.waiting") : t("sanctum.card.game.starting")) : found ? t("sanctum.card.game.found") : t("sanctum.card.game.not_running"), found ? t("sanctum.card.game.watching") : t("sanctum.card.game.start_aniimo"), found),
      card(t("sanctum.card.run.title"), inRun ? t("sanctum.card.run.in") : t("sanctum.card.run.out"), inRun ? t("sanctum.card.run.in_sub") : t("sanctum.card.run.out_sub"), inRun),
      card(t("sanctum.card.difficulty.title"), st.difficulty || "—", { party: t("sanctum.card.difficulty.from_party"), party_once: t("sanctum.card.difficulty.from_party_once"),
        hand: t("sanctum.card.difficulty.from_hand") }[st.difficultySource] || ""),
      card(t("sanctum.card.layout.title"), layout ? layout.title : t("sanctum.card.layout.not_found"), layout ? t("sanctum.card.layout.found", { compass: layout.compass, source: layout.source }) : inRun ? t("sanctum.card.layout.explore") : t("sanctum.card.layout.during_run"), Boolean(layout)),
    ));
    nodes.push(el("div", { class: "row" },
      // (these two need it running: with the game closed it isn't, 14 Nov; Open log folder works either way)
      el("button", { class: "primary", textContent: t("sanctum.status.new_run"), title: t("sanctum.status.new_run.title"), disabled: !state.running, onclick: () => command("new-run").then((ok) => ok && toast(t("sanctum.toast.new_run"))) }),
      el("button", { textContent: t("sanctum.status.position_map"), disabled: !state.running, onclick: () => command("position-map").then((ok) => ok && toast(t("sanctum.toast.drag_map"))) }),
      openLiveMapButton(),
      el("button", { textContent: t("sanctum.status.open_logs"), onclick: () => command("open-logs") }),
    ));
    const capture = st.sharedCapture ? t("sanctum.status.capture.shared") : st.windowCapture === false ? t("sanctum.status.capture.screen") : t("sanctum.status.capture.window");
    nodes.push(el("p", { class: "hint" }, state.running ? capture : ""));
    // the map matcher's last result: a diagnostic in English, so on beta builds only (for testers' reports)
    if (st.lastMatch && state.beta === true) nodes.push(el("p", { class: "hint faint" }, t("sanctum.status.last_match", { match: st.lastMatch })));
    nodes.push(group(t("sanctum.how.title"),
      el("p", { class: "hint" }, t("sanctum.how.step1")),
      el("p", { class: "hint" }, t("sanctum.how.step2")),
      el("p", { class: "hint" }, t("sanctum.how.step3", { key: st.keyName || t("sanctum.how.key_fallback") })),
    ));
    return nodes;
  }

  // The live map page (Sanctum Helper 1.0.13+, its web_map.rs): its addresses come in status.json's webMap.
  const liveMap = () => (state.running && status().webMap) || {};
  function openLiveMapButton() {
    const local = liveMap().local;
    return el("button", {
      textContent: t("sanctum.status.open_live_map"), title: t("sanctum.status.open_live_map.title"), disabled: !local,
      onclick: () => invoke("open_target", { target: local }).catch((error) => toast(String(error), true)),
    });
  }
  function liveMapGroup() {
    const { local, network } = liveMap();
    const nodes = [
      el("p", { class: "hint" }, local ? t("sanctum.general.live_map.hint", { address: local }) : t("sanctum.general.live_map.not_running")),
      local && el("div", { class: "row" }, openLiveMapButton()),
      toggle("WebMapNetwork", t("sanctum.general.web_network.title"), t("sanctum.general.web_network.hint")),
    ];
    if (s.WebMapNetwork) {
      if (network) {
        const field = el("input", { type: "text", readOnly: true, value: network, onfocus: (e) => e.target.select() });
        nodes.push(el("div", { class: "setting" },
          el("div", {}, el("strong", { textContent: t("sanctum.general.web_network.address") })),
          el("div", { class: "row" }, field, el("button", { textContent: t("sanctum.general.web_network.copy"), onclick: () => navigator.clipboard.writeText(network).then(() => toast(t("sanctum.general.web_network.copied")), (error) => toast(String(error), true)) })),
        ));
      } else nodes.push(el("p", { class: "hint" }, t("sanctum.general.web_network.waiting")));
    }
    return group(t("sanctum.general.live_map"), ...nodes.filter(Boolean));
  }

  // ---------------------------------------------------------------- maps built from the player's own game
  // Sanctum Helper builds its maps from the installed game (its build.rs) by itself after a game update; the button
  // has it do so now, at full pace (sanctum_build_maps runs its one-shot `--build-maps`). What sanctum_state's `maps`
  // says: can, built, building, failed. A Sanctum Helper from before 1.0.24 can't: no group for it.
  let mapsAsked = 0;   // when the button was last pressed: "Starting…" until the build says how far it is
  const mapsStarting = () => Date.now() - mapsAsked < 4000;
  function mapsLine(m) {
    if (m.building) return t("sanctum.general.maps.building", { done: m.building.done ?? 0, total: m.building.total ?? 0 });
    if (mapsStarting()) return t("sanctum.general.maps.starting");
    if (m.failed) return t(m.failed.code === "no_game" ? "sanctum.general.maps.failed.no_game" : "sanctum.general.maps.failed");
    if (m.built) return t("sanctum.general.maps.built", { version: m.built.version || "", maps: tn("sanctum.general.maps.count", m.built.layouts || 0), size: Math.round((m.built.bytes || 0) / 1e6) });
    return t("sanctum.general.maps.none");
  }
  const mapsLabel = (m) => t(m.built ? "sanctum.general.maps.rebuild" : "sanctum.general.maps.build");
  function mapsGroup() {
    const m = state.maps || {};
    if (!m.can) return null;
    const button = el("button", { type: "button", "data-maps-build": "", textContent: mapsLabel(m), disabled: Boolean(m.building) || mapsStarting() });
    button.addEventListener("click", async () => {
      mapsAsked = Date.now();
      drawMaps();
      try {
        await invoke("sanctum_build_maps");
      } catch (error) {
        mapsAsked = 0;
        toast(String(error), true);
      }
      drawMaps();
    });
    return group(t("sanctum.general.maps"),
      el("div", { class: "setting" }, el("div", {}, el("strong", { textContent: t("sanctum.general.maps.title") }), el("small", { textContent: t("sanctum.general.maps.hint") })), button),
      el("p", { class: "hint", "data-maps-line": "", textContent: mapsLine(m) }));
  }
  // The line and the button follow the build each second without the tab being built again (a list open on it stays open).
  function drawMaps() {
    const line = body.querySelector("[data-maps-line]");
    const button = body.querySelector("[data-maps-build]");
    if (!line || !button) return;
    const m = state.maps || {};
    line.textContent = mapsLine(m);
    button.textContent = mapsLabel(m);
    button.disabled = Boolean(m.building) || mapsStarting();
  }

  function keyButton(kind) {
    const st = status();
    const capturing = st.capturing === kind;
    const label = capturing ? (kind === "key" ? t("sanctum.overlay.press_key") : t("sanctum.overlay.press_button")) : (kind === "key" ? st.keyName : st.padName) || "—";
    return el("button", {
      class: capturing ? "capturing" : "",
      textContent: label,
      disabled: !state.running,
      onclick: () => command(kind === "key" ? "capture-key" : "capture-pad"),
      oncontextmenu: kind === "pad" ? (event) => { event.preventDefault(); command("clear-pad"); } : undefined,
    });
  }

  function overlayTab() {
    return [
      group(t("sanctum.overlay.hotkey"),
        el("div", { class: "setting" }, el("div", {}, el("strong", { textContent: t("sanctum.overlay.key.title") }), el("small", { textContent: t("sanctum.overlay.key.hint") })), keyButton("key")),
        el("div", { class: "setting" }, el("div", {}, el("strong", { textContent: t("sanctum.overlay.pad.title") }), el("small", { textContent: t("sanctum.overlay.pad.hint") })), keyButton("pad")),
        toggle("ToggleMode", t("sanctum.overlay.toggle_mode.title"), t("sanctum.overlay.toggle_mode.hint")),
      ),
      group(t("sanctum.overlay.full_map"),
        toggle("ShowMapImage", t("sanctum.overlay.map_image.title"), t("sanctum.overlay.map_image.hint")),
        slider("MapOpacity", t("sanctum.overlay.map_opacity.title"), t("sanctum.overlay.map_opacity.hint"), 0.1, 1, 0.05),
        slider("MarkerScale", t("sanctum.overlay.marker_scale.title"), t("sanctum.overlay.marker_scale.hint"), 0.6, 2, 0.05),
        toggle("ShowLabels", t("sanctum.overlay.labels.title"), t("sanctum.overlay.labels.hint")),
        toggle("ShowPlayer", t("sanctum.overlay.player.title"), t("sanctum.overlay.player.hint")),
        toggle("ShowViewCone", t("sanctum.overlay.view_cone.title"), t("sanctum.overlay.view_cone.hint")),
      ),
    ];
  }

  function miniTab() {
    const mode = s.MiniMapMode;
    const overlay = mode === "Overlay";
    const off = mode === "Off";
    const styles = info().styles || [];
    const zoomKey = overlay ? "OverlayZoom" : "MiniMapZoom";
    const opacityKey = overlay ? "OverlayOpacity" : "MiniMapOpacity";
    return [
      group(t("sanctum.mini.style"),
        el("div", { class: "style-cards" }, styles.map((style) => el("button", {
          class: `style-card${style.value === mode ? " is-active" : ""}`,
          onclick: () => { change("MiniMapMode", style.value); draw(true); },
        }, el("strong", { textContent: style.name }), el("small", { textContent: style.description })))),
        el("p", { class: "hint" }, t("sanctum.mini.style.island_hint")),
      ),
      group(t("sanctum.mini.placement"),
        el("div", { class: "setting" },
          el("div", {}, el("strong", { textContent: t("sanctum.mini.position.title") }), el("small", { textContent: t("sanctum.mini.position.hint") })),
          el("div", { class: "row" },
            select("MiniMapCorner", "", "", [["TopRight", t("sanctum.mini.position.top_right")], ["TopCenter", t("sanctum.mini.position.top_center")], ["OverGame", t("sanctum.mini.position.over_game")]]).lastChild,
            el("button", { textContent: t("sanctum.mini.position.drag"), disabled: overlay || off || !state.running, onclick: () => command("position-map") }),
          ),
        ),
      ),
      group(t("sanctum.mini.caption.group"),
        select("CaptionPosition", t("sanctum.mini.caption.title"), t("sanctum.mini.caption.hint"), [["Below", t("sanctum.mini.caption.below")], ["Above", t("sanctum.mini.caption.above")], ["Off", t("sanctum.mini.caption.off")]]),
        toggle("CaptionLayout", t("sanctum.mini.caption_layout.title"), t("sanctum.mini.caption_layout.hint")),
        toggle("CaptionDifficulty", t("sanctum.mini.caption_difficulty.title"), t("sanctum.mini.caption_difficulty.hint")),
      ),
      group(t("sanctum.mini.look"),
        slider("MiniMapSize", t("sanctum.mini.size.title"), t("sanctum.mini.size.hint"), 180, 520, 10, (v) => t("sanctum.mini.size.px", { n: Math.round(v) }), overlay || off),
        slider(zoomKey, t("sanctum.mini.zoom.title"), t("sanctum.mini.zoom.hint"), 0.25, 1.5, 0.05, undefined, off),
        slider(opacityKey, t("sanctum.mini.opacity.title"), t("sanctum.mini.opacity.hint"), 0.15, 1, 0.05, undefined, off),
      ),
      group(t("sanctum.mini.zoom_map"),
        el("p", { class: "hint" }, t("sanctum.mini.zoom_map.hint")),
        slider("BigMapSize", t("sanctum.mini.big_map_size.title"), t("sanctum.mini.big_map_size.hint"), 0.4, 0.95, 0.05),
        slider("BigMapZoom", t("sanctum.mini.big_map_zoom.title"), t("sanctum.mini.big_map_zoom.hint"), 0.4, 1.6, 0.05),
      ),
    ];
  }

  const icons = {};
  function layerIcon(name) {
    const img = el("img", { class: "layer-icon", alt: "" });
    if (icons[name]) img.src = icons[name];
    else invoke("sanctum_icon", { name }).then((url) => { if (url) { icons[name] = url; img.src = url; } }).catch(() => {});
    return img;
  }
  function markersTab() {
    const groups = [...new Set(LAYERS.map(([g]) => g))];
    return [
      ...groups.map((name) => group(name, el("div", { class: "layer-grid" }, LAYERS.filter(([g]) => g === name).map(([, key, label, icon]) => {
        const input = el("input", { type: "checkbox", checked: (s.Layers || {})[key] ?? DEFAULTS.Layers[key] });
        input.addEventListener("change", () => {
          const layers = { ...(s.Layers || {}), [key]: input.checked };
          // added to what's still waiting to save: two ticks within the 250 ms used to lose the first
          change("Layers", { ...(pending.Layers || {}), [key]: input.checked });
          s.Layers = layers;   // change() kept only the changed ones; the page shows them all
        });
        return el("label", { class: "layer" }, input, layerIcon(icon), el("span", { textContent: label }));
      })))),
      el("p", { class: "hint" }, t("sanctum.markers.hint")),
    ];
  }

  function detectionTab() {
    const difficulties = (info().difficulties || []).map((d) => [d.value, d.name]);
    const layouts = (info().layouts || []).map((l) => [l.number, t("sanctum.detection.layout.option", { title: l.title, difficulties: l.difficulties.join("/"), compass: l.compass })]);
    return [
      group(t("sanctum.detection.run"),
        select("Difficulty", t("sanctum.detection.difficulty.title"), t("sanctum.detection.difficulty.hint"), [["Auto", t("sanctum.option.auto")], ...difficulties]),
        select("ForcedLayout", t("sanctum.detection.layout.title"), t("sanctum.detection.layout.hint"), [[0, t("sanctum.detection.layout.auto")], ...layouts]),
      ),
      group(t("sanctum.detection.tracking"),
        toggle("TrackMinimap", t("sanctum.detection.track_minimap.title"), t("sanctum.detection.track_minimap.hint")),
        toggle("IslandMap", t("sanctum.detection.island_map.title"), t("sanctum.detection.island_map.hint")),
        toggle("UseGameLog", t("sanctum.detection.game_log.title"), t("sanctum.detection.game_log.hint")),
      ),
      group(t("sanctum.detection.troubleshooting"),
        toggle("SaveDebugFrames", t("sanctum.detection.debug_frames.title"), t("sanctum.detection.debug_frames.hint")),
        keepDaysRow(),
      ),
    ];
  }


  // How long the zips of sent diagnostic pictures stay (aLogs' own setting, sanctum.diagnostics_keep_days; 0 = keep)
  function keepDaysRow() {
    const days = [[7, 7], [14, 14], [30, 30], [90, 90]].map(([v]) => [v, t("sanctum.detection.keep_zips.days", { days: v })]);
    const options = [...days, [0, t("sanctum.detection.keep_zips.never")]];
    const input = el("select", {}, options.map(([value, label]) => el("option", { value: String(value), textContent: label, selected: Number(state.keepDays ?? 14) === value })));
    input.addEventListener("change", async () => {
      try {
        const settings = await invoke("get_settings");
        settings.sanctum = { ...(settings.sanctum || {}), diagnostics_keep_days: Number(input.value) };
        await invoke("save_settings", { settings });
        state.keepDays = Number(input.value);
      } catch (error) {
        toast(String(error), true);
      }
    });
    return el("div", { class: "setting" }, el("div", {}, el("strong", { textContent: t("sanctum.detection.keep_zips.title") }), el("small", { textContent: t("sanctum.detection.keep_zips.hint") })), input);
  }
  function generalTab() {
    const languages = (info().languages || []).map((l) => [l.code, l.name]);
    const st = status();
    return [
      group(t("sanctum.general.language"),
        select("GameLanguage", t("sanctum.general.game_language.title"), t("sanctum.general.game_language.hint"), [["Auto", t("sanctum.option.auto")], ...languages]),
        st.ocrMissingLanguage && el("p", { class: "hint warn" }, t("sanctum.general.ocr_missing", { language: st.ocrMissingLanguage })),
        // Sanctum Helper's own language is aLogs' (languages.rs hands it over: sanctum::share_language), so no picker here
        el("p", { class: "hint" }, t("sanctum.general.language_follows_alogs")),
      ),
      group(t("sanctum.general.app"),
        toggle("ShowNotifications", t("sanctum.general.notifications.title"), t("sanctum.general.notifications.hint")),
      ),
      liveMapGroup(),
      mapsGroup(),
      el("p", { class: "hint" }, t("sanctum.general.runs_with_game")),
    ];
  }
  let browserLayout = 0;
  function layoutsTab() {
    const layouts = info().layouts || [];
    if (!layouts.length) return [el("p", { class: "hint" }, state.running ? t("sanctum.layouts.loading") : state.waitingForGame ? t("sanctum.layouts.needs_running_with_game") : t("sanctum.layouts.needs_running"))];
    if (!layouts.some((l) => l.number === browserLayout)) browserLayout = layouts[0].number;
    const picked = layouts.find((l) => l.number === browserLayout);
    const image = el("img", { class: "layout-image", alt: picked.title });
    const select = el("select", {}, layouts.map((l) => el("option", { value: l.number, textContent: t("sanctum.layouts.option", { title: l.title, difficulties: l.difficulties.join(" / "), compass: l.compass }), selected: l.number === browserLayout })));
    select.addEventListener("change", () => { browserLayout = Number(select.value); draw(true); });
    if (window.makeCombobox) queueMicrotask(() => window.makeCombobox(select));   // 33 layouts: searchable
    const keys = tn("sanctum.layouts.key_rooms", picked.keyRooms);
    const nests = tn("sanctum.layouts.nests", picked.nests);
    loadLayoutImage(picked.number, image);
    return [
      el("div", { class: "field" }, select),
      el("div", { class: "layout-frame" }, image),
      el("p", { class: "hint" }, t("sanctum.layouts.summary", { title: picked.title, compass: picked.compass, keys, nests })),
    ];
  }
  const layoutImages = {};
  async function loadLayoutImage(number, img) {
    if (layoutImages[number]) { img.src = layoutImages[number]; return; }
    if (!state.running) {
      // Sanctum Helper runs only with the game: draw the layout with its one-shot render instead.
      const url = await invoke("sanctum_render_layout", { layout: number }).catch(() => null);
      if (url && browserLayout === number) { layoutImages[number] = url; img.src = url; }
      return;
    }
    await command("render-layout", { layout: number, width: 900, height: 600 });
    for (let i = 0; i < 20 && browserLayout === number; i++) {
      await new Promise((resolve) => setTimeout(resolve, 250));
      const url = await invoke("sanctum_layout_image", { layout: number }).catch(() => null);
      if (url) { layoutImages[number] = url; img.src = url; return; }
    }
  }

  const BUILDERS = { status: statusTab, overlay: overlayTab, mini: miniTab, markers: markersTab, detection: detectionTab, general: generalTab, layouts: layoutsTab };

  // ---------------------------------------------------------------- frame
  const tabRow = el("div", { class: "tabs", role: "tablist" });
  const subtitle = el("p", { class: "lead" });
  const body = el("div", { class: "tab-body" });
  root.append(tabRow, subtitle, body);
  for (const [id, label] of TABS) {
    tabRow.append(el("button", { role: "tab", "data-tab": id, textContent: label, onclick: () => { activeTab = id; draw(true); } }));
  }

  /** Redraws the active tab. Live-only tabs (status, hotkeys) redraw on every poll; the rest only when asked or
   *  when what they show changes, so a slider being dragged isn't rebuilt under the mouse. */
  function draw(force = false) {
    const key = JSON.stringify([activeTab, state.running, state.waitingForGame, state.standaloneRunning, state.enabled, Boolean(state.info?.layouts),
      activeTab === "status" || activeTab === "overlay" ? state.status : null,
      activeTab === "general" ? [state.status?.ocrMissingLanguage, Boolean(state.maps?.can)] : null]);
    if (!force && key === rendered) return;
    // not while you're typing in or dragging a field (it'd be rebuilt under you); a focused button (Overlay key) still updates
    const editing = document.activeElement?.matches?.("input:not([type=checkbox]):not([type=radio]):not([type=button]), select, textarea");
    if (!force && editing && body.contains(document.activeElement) && activeTab !== "status") return;
    rendered = key;
    for (const button of tabRow.children) button.setAttribute("aria-selected", String(button.dataset.tab === activeTab));
    subtitle.textContent = TABS.find(([id]) => id === activeTab)[2];
    body.replaceChildren(...BUILDERS[activeTab]());
    const enabled = body.querySelector("input[type=checkbox]");
    if (activeTab === "status" && enabled) enabled.checked = state.enabled;
  }
  // the sidebar's Sanctum Helper switch (app.js): this page shows it at once
  document.addEventListener("sanctum-enabled", (event) => {
    if (state.enabled !== event.detail) { state.enabled = event.detail; draw(true); }
  });

  // the game's Baked Global Illumination off: a one-line tip, until hidden (sanctum_state bakedGi; null: not known, none)
  const TIP_KEY = "alogs:sanctum-xgi-tip-hidden:v1";
  const tip = document.querySelector("[data-xgi-tip]");
  const tipHidden = () => { try { return localStorage.getItem(TIP_KEY) === "1"; } catch { return false; } };
  document.querySelector("[data-xgi-dismiss]")?.addEventListener("click", () => {
    try { localStorage.setItem(TIP_KEY, "1"); } catch { /* hidden for this session anyway */ }
    if (tip) tip.hidden = true;
  });
  function drawTip() {
    if (tip) tip.hidden = state?.bakedGi !== false || tipHidden();
  }

  async function refresh() {
    if (document.hidden || !root.closest(".page").classList.contains("is-active")) return;
    try {
      const next = await invoke("sanctum_state");
      const settings = await invoke("get_settings").catch(() => ({}));
      state = { ...next, enabled: settings?.sanctum?.enabled ?? true, keepDays: settings?.sanctum?.diagnostics_keep_days ?? 14 };
      if (!Object.keys(pending).length && next.settings && typeof next.settings === "object") {
        s = { ...structuredClone(DEFAULTS), ...next.settings, Layers: { ...DEFAULTS.Layers, ...(next.settings.Layers || {}) } };
      }
    } catch {
      // keep the last state
    }
    draw();
    drawMaps();
    drawTip();
  }
  document.querySelector('[data-page="sanctum"]')?.addEventListener("click", () => { rendered = ""; refresh(); });
  setInterval(refresh, 1000);
});
