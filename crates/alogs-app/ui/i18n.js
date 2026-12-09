// aLogs' languages on its pages (docs/languages.md). The text comes from the app (the `i18n_catalogue` command: the
// catalogues in crates/alogs-i18n/lang, English filled in for anything a language lacks), so the pages, the tray, the
// meter's overlay and Sanctum Helper all show the same words.
//
//   data-i18n="id"              the element's text
//   data-i18n-html="id"         the element's HTML (only our own catalogue's: <strong>, <code>, <em>, <br>)
//   data-i18n-title="id"        its title; likewise -placeholder, -aria-label, -alt
//   t("id", { name: value })    a text with its {name} placeholders filled in
//   tn("id", n, { ... })        the plural form for n (id.one / id.few / id.many / id.other), {n} filled in
//
// Every page script waits for `alogsI18n.ready` before it builds anything, so nothing shows an id; until the catalogue
// is in, the page's own English shows.
(() => {
  const invoke = window.__TAURI__?.core?.invoke;
  let lang = "en";
  let strings = {};
  let languages = [["en", "English"]];
  let info = { setting: "auto", game: null };   // the picker's setting, and the game's language (null: unknown)
  let plural = new Intl.PluralRules("en");

  const fill = (text, vars) => (vars ? String(text).replace(/\{([A-Za-z0-9_]+)\}/g, (all, name) => (name in vars ? String(vars[name]) : all)) : String(text));
  // a missing id shows as itself, never blank (the catalogue test makes sure every id used exists)
  const t = (key, vars) => fill(Object.hasOwn(strings, key) ? strings[key] : key, vars);
  const tn = (key, n, vars) => {
    const form = plural.select(Number(n));
    const text = strings[`${key}.${form}`] ?? strings[`${key}.other`] ?? key;
    return fill(text, { n, ...(vars || {}) });
  };
  // A message from the AniiLogs server (a reply's JSON body) in aLogs' language: its `code` as the catalogue says it
  // (`server.<code>`, lang/<language>/server.json; its `params` and other plain fields fill the placeholders), else the
  // server's own English `error` (an older server, or a code this build doesn't know), else `fallback`. alogs_i18n
  // server_message does the same for the meter.
  const serverText = (body, fallback = "") => {
    const code = body && typeof body.code === "string" ? `server.${body.code}` : null;
    if (code && Object.hasOwn(strings, code)) {
      const vars = {};
      for (const fields of [body, body.params]) {
        for (const [k, v] of Object.entries(fields && typeof fields === "object" ? fields : {})) {
          if (typeof v === "string" || typeof v === "number") vars[k] = v;
        }
      }
      return fill(strings[code], vars);
    }
    const error = body && typeof body.error === "string" ? body.error.trim() : "";
    return error || fallback;
  };
  const ATTRS = ["title", "placeholder", "aria-label", "alt"];
  function apply(root = document) {
    const scope = root.querySelectorAll ? root : document;
    const all = (sel) => (scope.matches?.(sel) ? [scope] : []).concat([...scope.querySelectorAll(sel)]);
    for (const el of all("[data-i18n]")) el.textContent = t(el.dataset.i18n);
    for (const el of all("[data-i18n-html]")) el.innerHTML = t(el.dataset.i18nHtml);
    for (const attr of ATTRS) {
      const data = `data-i18n-${attr}`;
      for (const el of all(`[${data}]`)) el.setAttribute(attr, t(el.getAttribute(data)));
    }
  }

  const ready = (async () => {
    if (!invoke) return;
    try {
      const got = await invoke("i18n_catalogue");
      lang = got.lang || "en";
      strings = got.strings || {};
      languages = got.languages || languages;
      info = { setting: got.setting || "auto", game: got.game || null };
      try { plural = new Intl.PluralRules(lang); } catch { plural = new Intl.PluralRules("en"); }
      document.documentElement.lang = lang;
      if (document.readyState === "loading") await new Promise((done) => document.addEventListener("DOMContentLoaded", done, { once: true }));
      apply(document);
    } catch (error) {
      console.error("aLogs languages:", error);   // the pages' own English stays
    }
  })();

  window.alogsI18n = {
    ready,
    t,
    tn,
    apply,
    serverText,
    get lang() { return lang; },
    get languages() { return languages; },
    get info() { return info; },
  };
})();
