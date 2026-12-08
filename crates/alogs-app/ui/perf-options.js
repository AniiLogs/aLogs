// General Settings › Performance: the official options, by add-on, under one main switch (perf.on, off by default). Off,
// aLogs runs on every option's default whatever is chosen here; on, the choices apply. A Dev tab switch the owner has
// tested moves here (14 Nov: "official options that i tested"); one that becomes plain better becomes the default.
//
// Each option: id (saved as perf.<id>), the add-on, its title and hint, the choices ([value, label]), the default, and
// `key`: the setting the meter / app already read. The page writes that key on every save (perf.js alogsPerf.apply, from app.js saveChanges): the
// choice while perf.on, the default while it's off, so neither side needs to know about the main switch.
// A new option also goes in bossbar/settings.py DEFAULTS['perf'] (tests/perf_options.py checks they agree).
//
// The texts are ids in the catalogue (crates/alogs-i18n/lang/<language>/perf.json): perf.js shows them through
// alogsI18n.t. The t() below only marks them, so the catalogue test checks every id here exists.
(() => {
  const t = (id) => id;
  window.ALOGS_PERF = {
    sections: [
      ["core", t("perf.section.core.name"), t("perf.section.core.about")],
      ["dps", t("perf.section.dps.name"), t("perf.section.dps.about")],
      ["leaderboards", t("perf.section.leaderboards.name"), t("perf.section.leaderboards.about")],
      ["sanctum", t("perf.section.sanctum.name"), t("perf.section.sanctum.about")],
    ],
    options: [
      {
        id: "priority", plugin: "core", key: "app.priority", default: "low",
        title: t("perf.priority.title"),
        hint: t("perf.priority.hint"),
        choices: [["low", t("perf.priority.low")], ["normal", t("perf.priority.normal")],
                  ["high", t("perf.priority.high")]],
      },
      {
        id: "gpu_priority", plugin: "core", key: "capture.gpu_priority", default: "normal",
        title: t("perf.gpu_priority.title"),
        hint: t("perf.gpu_priority.hint"),
        choices: [["normal", t("perf.gpu_priority.normal")], ["lowest", t("perf.gpu_priority.lowest")]],
      },
      {
        id: "look_interval", plugin: "dps", key: "capture.look_interval", default: 0.05, number: true,
        title: t("perf.look_interval.title"),
        hint: t("perf.look_interval.hint"),
        choices: [[0.05, t("perf.look_interval.per_second_20")], [0.1, t("perf.look_interval.per_second_10")], [0.25, t("perf.look_interval.per_second_4")]],
      },
      {
        id: "fight_rate", plugin: "dps", key: "capture.fight_rate", default: 30, number: true,
        title: t("perf.fight_rate.title"),
        hint: t("perf.fight_rate.hint"),
        choices: [[30, t("perf.fight_rate.per_second_30")], [60, t("perf.fight_rate.per_second_60")]],
      },
    ],
  };
})();
