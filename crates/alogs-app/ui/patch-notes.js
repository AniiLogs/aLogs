// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
 {
  "version": "0.1.40",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**aLogs in your language:** the app, everything it shows over the game, Sanctum Helper's maps and notices, the tray, the update windows, the installer and these patch notes, in all 13 of the game's languages. **Use the game's language** (General Settings › General, on by default) follows the language you picked in Aniimo, and changes with it when you change it there. Turn it off to pick a language yourself; signed in, that is your AniiLogs account's language, the same as the website's, so changing it in either changes both. The game's own names use the game's wording in that language.",
     "**The game's screens are read in every language:** with Aniimo in any of its 13 languages, aLogs now reads its screens (boss bar, result screens, Battle Data, Holo-Battle Sim, Egg Heist, your Profile) in that language, with the game's own words, so your runs are recorded and sent whatever language you play in. Nothing to install: where Windows has no text recognition for the language (Thai, or Chinese, Japanese, Korean and Russian without their Windows OCR), aLogs reads it with its own built-in text reader. Player names are also read in Chinese, Japanese and Thai letters.",
     "**When the game runs as administrator,** the Dashboard and the Sanctum Helper page say so: Windows then keeps Sanctum Helper's hold key and controller button and aLogs' automatic presses from reaching the game. Start the game normally, or press **Let aLogs reach the game**: after one Windows admin prompt, the meter and Sanctum Helper run as administrator until the game closes (the aLogs window never does).",
     "**General Settings › Account:** your AniiLogs account in one place: sign in and out, your linked character, who can see your profile (Public, Custom or Private), the name the site shows you by, who can see My runs, being found by your display name or in search engines, and Show my online status. They're kept with your account, so the website's Edit profile and aLogs always match. (They were under Leaderboards › Account and on the website only.)",
     "**Beta Menu › Formulas** (testers): the formula guide's checks that still need testing in game, one card each: which skill of which Aniimo causes the effect, what to try, and an answer and a comment box. Everyone's answers show up live, so you can see what's left to test.",
     "**Plug-ins made by others:** aLogs can now install plug-ins made outside it, once AniiLogs has looked at them and signed them. Each gets its own place in the sidebar with its own switch and page, and when a newer approved version is out, **Update available** shows under its name: one click installs it, without restarting aLogs. General Settings › Plug-ins lists them. Sanctum Helper is the first: its updates, new Sanctum maps included, can now come on their own, between aLogs updates.",
     "**Developer mode, for plug-in makers:** start aLogs with `--dev-plugins` to also run your own unsigned plug-in from `%LOCALAPPDATA%\\aLogs\\plugins-dev`. A banner says it's on, and nothing is sent to the leaderboards until aLogs starts normally again.",
     "**Sanctum Helper updates on its own:** it now comes from its own releases (github.com/AniiLogs/SanctumHelper) and lives in aLogs' plug-ins folder like every plug-in. When AniiLogs approves a new release, **Update available** shows under its name.",
     "**Developer mode adds General Settings › Plug-ins:** with `--dev-plugins`, open the plug-ins folder, and turn any plug-in off completely (no place in the sidebar, nothing over the game) until you turn it back on.",
     "**Install approved plug-ins yourself:** General Settings › Plug-ins lists the plug-ins AniiLogs has approved. **Install** adds one with one click; it gets its own place in the sidebar and updates the same way. (Developer mode still adds the plug-ins folder and the switches that turn a plug-in off completely.)",
     "**Approved plug-ins update as soon as their makers release:** AniiLogs approves a plug-in once, and every new release in its own repository shows **Update available** under its name, checked against GitHub's own fingerprint of the file. A version AniiLogs withdraws stops running until the next one.",
     "**Plug-in updates show up within about 15 minutes:** aLogs looks for them every 15 minutes, also when minimized or in the tray, and whenever you open General Settings › Plug-ins or a plug-in's page.",
     "**Each plug-in's version at a glance:** it shows under the plug-in's name in the sidebar (\"v1.0.2\"). When there's an update, the update notice takes its place.",
     "**aLogs' version beside its name in the sidebar:** \"v0.1.40\", or with the beta number in amber on a beta (\"v0.1.40 B14\").",
     "**About › Check for updates checks every plug-in too,** so a plug-in's update shows under its name at the same time as aLogs' own.",
     "**Aniimo Outings, a new plug-in, comes with aLogs and is on:** it reads the Trip Rewards screen when your Aniimo come back from an Outing and sends what they brought to AniiLogs for drop charts. It has no place in the sidebar: switch it off in General Settings › Plug-ins if you don't want it; it stays off."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Ready for Aniimo's Season 2 update (10 Dec):** the meter and the leaderboards know the new and changed bosses, the Interlink weeks run to 18 January, and Sanctum Helper has maps for the new Sanctum layouts.",
     "**A tip for instant Sanctum maps:** with the game's Settings › Display › Baked Global Illumination off, the Sanctum Helper page suggests turning it on. The game then says which Sanctum it loads, and Sanctum Helper shows its map at once instead of waiting to recognise your minimap.",
     "**Sanctum Helper tells lookalike Sanctums apart more safely:** where two layouts look alike from your minimap, it compares the parts where their maps differ, and waits instead of guessing while two still fit what you've explored.",
     "**Report a problem sends the game's own area-loading lines** from its log, so a Sanctum that was named wrong can be checked against what the game loaded.",
     "**Your controls come back as soon as aLogs has captured the screen:** in Egg Heist, Interlink and the Holo-Battle Sim, aLogs holds your controls only until the screen is read and its screenshots are kept; sending happens in the background. On Egg Heist's rank screen they come back after 15 s at most, and the screen is still read and sent.",
     "**Everything aLogs shows is now in your language,** including messages from the AniiLogs server (signing in, profile photos, Report a problem, the leaderboards' line on the Dashboard), Sanctum Helper's map labels, compass and key names, the plug-ins' descriptions and the installer's language box.",
     "**Up to date with the game's 11 Dec update (build 4168523):** the renamed bosses (Alpha Thunderstorm Turbo, Alpha Jartillary) and the new names the game added are known in all 13 languages, so the meter and the leaderboards show them as the game does."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Sanctum Helper's Layout browser shows every layout with the game closed:** it showed a broken picture for each one unless Aniimo was running.",
     "**Europe server: Sanctum Helper sees your Egg Heist runs.** The Europe server names its game servers differently from Americas and Asia-Pacific, so aLogs never knew you were in a match there.",
     "**Link character works when aLogs started before you logged in,** and the app shows when your Profile is being read.",
     "**Egg Heist matches send their clips again:** since the game's 11 Dec update, some meters sent no clips with an Egg Heist match.",
     "**Plug-ins: Check now can be clicked again after its first check.**",
     "**Updating a plug-in while the game runs as administrator no longer breaks it until a restart** (Sanctum Helper lost its map).",
     "**Holo-Battle Sim: opening a reward chest next to the exit gate no longer holds your inputs for 8 seconds.**",
     "**Holo-Battle Sim: the Gizmo screen reads every gizmo again since Season 2** (it read only some of them).",
     "**Holo-Battle Sim: your controller no longer reaches the game while aLogs reads the Gizmo screen.**",
     "**Interlink runs carry their Party picture again** (the Party screen is titled Team since Season 2).",
     "**Holo-Battle Sim: an upgraded Core gizmo (Final) counts 3 picks again,** so every gizmo is read."
    ]
   }
  ]
 },
 {
  "version": "0.1.39",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Your support skill uses are counted:** aLogs counts how often you use your three support Aniimo's Core skills and your Ultimate in an Interlink fight, and sends the counts with the run.",
     "**Open Player.log folder:** a button on the Dashboard that opens the folder of the game's own log.",
     "**Your ping, in General Settings › Network:** aLogs measures your ping to the game's server every few seconds while the tab is open, and shows how long the game took to connect to each area's own server (shared world, your own world, dungeons).",
     "**Your ping on the game (Network › Show my ping on the game, on by default):** bottom left, drawn the way the game draws your UID bottom right. The Network tab also names the server region and the servers being pinged."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Holo-Battle Sim runs say which form each Aniimo was in,** read from its card on the Victory screen.",
     "**Only runs go to the Interlink leaderboards:** your best from the game's menu stays in your own score log, and is sent only when the site counts menu scores for your account.",
     "**Lighter on your PC during an Egg Heist match:** while no screen is up, aLogs looks at the top of the game's picture, where a boss bar and the end screen's title show, and reads that title a few times a second. It used to copy the whole window on every look and read every text box each time. The end screen is still held the moment it shows, then read and sent.",
     "**Sanctum Helper is lighter on your PC in an Egg Heist run:** it looks at the minimap 30 times a second (60 before) and draws its map up to 30 times a second (60 before), and working out where you are takes a quarter to a little over half of the time it did, depending on the map (still about 15 times a second). The arrow, the view cone and the map move in steps of 1/30 s.",
     "**The Performance option \"Corner map redraws while you move\" is gone:** it changed nothing, both of its choices drew the map the same way.",
     "**Egg Heist: the Dashboard says a match you got out of was \"extracted\",** the game's own word (it said \"escaped\")."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**The leader's Special Offering is read even while the characters behind the Party screen move,** and read again after the seats change.",
     "**Egg Heist loot of a million or more is read (up to 999,999,999):** a seven-digit loot was cut off at its last digit, so the match was sent without its loot and didn't show on the loot board.",
     "**Holo-Battle Sim: the MVP is never left out of the team,** even when another Aniimo looks a lot like it: the MVP card is matched against the party from the Training Details screen."
    ]
   }
  ]
 },
 {
  "version": "0.1.38",
  "intro": "",
  "sections": [
   {
    "heading": "Improved",
    "items": [
     "**aLogs rests completely while Aniimo isn't running:** no keyboard or mouse watching and nothing over your screen; the meter and Sanctum Helper start with the game and stop a minute after it closes. Anything not yet sent goes the next time you play.",
     "**Controller blocking is gone:** it couldn't stop a running game, and aLogs holds the game's controller another way. aLogs removes its old driver once, with one Windows prompt; if you say Not now, General Settings keeps a button for it."
    ]
   }
  ]
 },
 {
  "version": "0.1.37",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Breaks on your Interlink runs:** each run sends how many times the boss was broken, and the run view on the site shows it. Runs you sent before get theirs once, from your saved fight logs.",
     "**Cyrillic names** show as they are on the result, Battle Data, Party, menu and Profile screens, not as Latin look-alike letters.",
     "**Your seat is linked even when the result screen went by too fast:** aLogs tells the site you were in the run (seat and name only), so a team-mate's copy links you.",
     "**A Performance tab in General Settings:** the options that make aLogs lighter or finer sit together under one main switch, off by default. Priority and the meter's fight read rate moved here.",
     "**Diagnostics (Performance › Diagnostics, off by default):** if aLogs seems to slow your PC, turn it on and send a report; the log then says how much each part of aLogs uses.",
     "**A size limit for the meter's pictures** (Captures & logs › Size limit, 1 GB): the oldest go first, never a record waiting to be sent, your proofs or fight logs."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**The DPS meter reads the boss bar sooner and more truly:** a fight counts from the bar's first sight, the HP % shows at once, under the bar, and a mark on the bar is no longer taken for its end.",
     "**No yellow border in menus on Windows 10:** it only shows for the few seconds aLogs records a run, or while a window covers the game.",
     "**No stutter while another window is focused (Windows 10).**",
     "**A smaller download, no .NET:** the meter and Sanctum Helper are rebuilt; the download is about 46 MB instead of 80, and Sanctum Helper no longer needs Microsoft's .NET runtime.",
     "**A new first install:** a small aLogs window with a desktop-shortcut and start-with-Windows choice, instead of Windows' installer pages.",
     "**Lighter on your PC, with the same readings:** faster boss HP and counter reads, a cheaper screen-change check, work that had nothing to do now rests, and fewer pictures are kept unless Save test pictures is on.",
     "**Runs are sent sooner:** an Interlink run goes as soon as its result screen is read (it used to wait up to 45 s for Battle Data), and Battle Data or a corrected read is added to it afterwards.",
     "**Names are read side by side** in Latin, Korean and Cyrillic, about half a second a screen.",
     "**Egg Heist is sent like Interlink and Holo-Battle Sim:** your controls are held from the end screen until the match and your rank are sent, then given back at once. Ctrl+F12 always takes control back.",
     "**A notice stays up while aLogs has your controls**, and you get them back at once when the leaderboards can't be reached (everything saved is sent later).",
     "**One notice per run:** \"submitted\", or \"ranking updated\" with your place when it beats your best.",
     "**Every record says which version of the game it was played in.**",
     "**Sanctum Helper runs with the game**, knows a Sanctum's layout from the game's log as it loads, says the chosen difficulty each time, and shows the boss room in the Sanctums that have one.",
     "**The About page fills a wide window**, with the patch notes in two columns."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**The leader's Special Offering is read on the controller layout,** and offerings that share an icon are told apart.",
     "**Battle Data is read with a controller,** where the cards sit higher.",
     "**0 and O, 1 and l are no longer mixed up in names,** on every screen aLogs reads names from.",
     "**A misread boss level no longer makes the DPS far too low,** and a burst of damage across several health bars is counted in full.",
     "**The boss bar's true ends are kept for the whole fight,** so the damage no longer stands still or jumps ahead.",
     "**Breaks count only when the boss is really broken:** not on a skill flash, a misread gauge or the lock icon.",
     "**Every player on the Party screen goes with the run,** even with an unread or one- or two-character name, and a run never goes with the previous run's players or team.",
     "**A record isn't lost** when you quit aLogs right after a run, when it waits hours to be sent, or when you skip the result screen quickly.",
     "**Bots are told apart from real players** by the Party screen's card (a real player has CP).",
     "**A team-mate's new best is no longer taken for yours.**",
     "**Holo-Battle Sim:** every gizmo and count is read, quickly, no gizmo is counted twice, and your team is known by its pictures even with nicknames.",
     "**Your Aniimo are known by their picture,** not the name you gave them.",
     "**Screens are read in your homeland,** so the Egg Heist rank after a match queued from home is sent.",
     "**Sanctum Helper** keeps your place on the map and the door you went in by (through a restart too), finds the layout faster, keeps it through long fights and while the game is minimized, shows the egg steadily while twined, and no longer shows a wrong map in a Sanctum it doesn't know.",
     "**Game data is read where the game keeps it:** an Interlink week's Special Offerings, two bosses' HP and the rarity of 11 Sim gizmos are now right.",
     "**Up to date with the game's 26 November update.**",
     "**aLogs opens again from the tray** after you've visited the Site tab.",
     "**The button over the game blinks less** on older installs, and 60 fight reads a second now works."
    ]
   }
  ]
 },
 {
  "version": "0.1.36",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Each part of aLogs runs on its own switch:** the DPS meter, Sanctum Helper and sending to the leaderboards turn on and off separately, and none needs another. With the DPS meter off, your records are still sent and Sanctum Helper keeps running.",
     "**The button over the game turns everything off, and back on:** one press turns off the parts it controls, the next brings back the ones that were on. Pick those parts in General Settings › The button over the game.",
     "**A status line in the sidebar** under a part that needs a look: not signed in to the leaderboards, Sanctum Helper needing .NET 9, or a part stopped after errors.",
     "**Egg Heist runs have their party:** who played, their lead Aniimo and their team are read from the Party screen and sent with each match.",
     "**Egg Heist's rank screen is read and sent after a match,** on keyboard or controller, with the points that match gained or lost.",
     "**aLogs can press Next on Egg Heist's end screen:** with Leaderboards › Automation on, it moves on to the rank screen once the end screen is read. Turn just this off under Sanctum Helper › Egg Heist on the leaderboards.",
     "**Inputs are held until a run is sent:** with Leaderboards › Automation on, your presses are ignored while a result is read and sent, so nothing gets skipped. The notice shows, then they come back, after 10 seconds at most.",
     "**Show an example of the DPS window:** DPS Meter › Overlay can show it with made-up numbers, so you can place it without a fight.",
     "**Windows 10: capture only the game window:** a new switch in General Settings keeps other programs' overlays out of what aLogs reads and out of your proof pictures. Windows then draws a yellow border round the game while aLogs is capturing. About explains both ways.",
     "**A heads-up about Discord's overlay:** Discord draws it inside the game's own picture, so it ends up in proof pictures. aLogs says so once, with where to turn it off."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Result, Party, menu and Battle Data screens are read from the game window itself on Windows 10,** so nothing on top of the game gets into what's read or sent. Windows shows its yellow border for a moment while one of these screens is up, even with the switch above off.",
     "**Runs are sent sooner:** a run goes as soon as its pictures are taken and its numbers are read, and your inputs come back right after.",
     "**Battle Data opens sooner:** View Battle Data is clicked as soon as the result screen is read, and moving your mouse no longer pulls the click off the button.",
     "**Party screen reads take under half the time,** with the same answers.",
     "**Scores the site already has aren't sent again:** this covers a menu best on your board row and an unchanged Egg Heist rank.",
     "**Checking for updates copes with GitHub hiccups:** it tries again when a download server has trouble, and an update it found still shows if its download fails.",
     "**The updating window** shows the animated aLogs icon and says which beta it's installing.",
     "**Notices belong to their part:** each shows only while its part is on. \"Tell me when a record is sent\" moved to Leaderboards › Sending.",
     "**A problem in one part no longer stops the others:** only that part stops and the sidebar says so. Turn it off and on to try again.",
     "**Lighter with only sending on:** with the DPS meter off, bosses out in the world aren't followed."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Teams on the Party screen** are read far more often, look-alike Aniimo aren't mixed up, and each run sends its own teams instead of the previous run's.",
     "**Special Offerings and Season Buffs** are read wherever the game draws the panel, including offerings like Resurgence, a change made late, and someone else's party. Your own lobby's Season Buffs no longer go with their run.",
     "**Party screens aren't missed or cut short:** one is read right up to the fight, even when its title reads oddly. A name missed on one read no longer drops that player, and lead Aniimo and your own name stay on their cards.",
     "**Battle Data numbers are read far more strictly:** each comes from its own spot on its own card once the cards stop moving, and only goes out after two reads agree. One player's numbers can no longer land on another's card.",
     "**Result pictures are the screen that was read,** never a loading screen the game had moved on to.",
     "**Names go to the leaderboards correctly:** a misread on the Party screen can't replace a clearer read from the result screen, a Korean name read from your menu or Profile stays Korean, and AI teammates the game renames stay marked as AI.",
     "**Egg Heist results are read properly:** Loot This Match and Total Defeats are sent once two reads agree, a match can't be sent twice, and leaving the rank screen quickly doesn't lose your rank.",
     "**Sanctum Helper's maps in Egg Heist:** they stay up after Interlink or Holo-Battle Sim and with the \"Escape Condition\" panel showing, and they go away after you leave. They no longer show in a Pathfinder challenge.",
     "**Sanctum Helper keeps your spot on the map screen:** backing out of the map (M, or Select on a controller) carries on from where you were.",
     "**The DPS meter no longer starts on the Party screen:** a player's title banner there could pass for a boss bar.",
     "**HP labels stay put:** a boss bar read short could put a label over its right end, and then labels disappeared or the HP % froze.",
     "**Dragging the DPS window or an HP label no longer loses it off screen,** and a spot saved off screen is forgotten so the window comes back.",
     "**General Settings no longer has a second scrollbar.**"
    ]
   }
  ]
 }
];
// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.
window.PATCH_NOTES_I18N = {
 "de-DE": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**aLogs in deiner Sprache:** die App, alles, was sie über dem Spiel zeigt, die Karten und Hinweise von Sanctum Helper, das Tray, die Update-Fenster, das Installationsprogramm und diese Patchnotes, in allen 13 Sprachen des Spiels. **Sprache des Spiels verwenden** (Allgemeine Einstellungen › Allgemein, standardmäßig an) folgt der Sprache, die du in Aniimo gewählt hast, und wechselt mit, wenn du sie dort änderst. Schalte es aus, um selbst eine Sprache zu wählen; wenn du angemeldet bist, ist das die Sprache deines AniiLogs-Kontos, dieselbe wie auf der Website, sodass eine Änderung an einer Stelle beide ändert. Die Namen aus dem Spiel stehen im Wortlaut des Spiels in dieser Sprache.",
      "**Die Bildschirme des Spiels werden in jeder Sprache gelesen:** Ist Aniimo auf eine seiner 13 Sprachen eingestellt, liest aLogs jetzt seine Bildschirme (Bossleiste, Ergebnisbildschirme, Kampfdaten, Holo-Kampfsimulation, Eierraub, dein Profil) in dieser Sprache, mit den eigenen Worten des Spiels, sodass deine Durchläufe aufgezeichnet und gesendet werden, egal in welcher Sprache du spielst. Nichts zu installieren: Wo Windows keine Texterkennung für die Sprache hat (Thai, oder Chinesisch, Japanisch, Koreanisch und Russisch ohne ihre Windows-OCR), liest aLogs sie mit seiner eigenen eingebauten Texterkennung. Spielernamen werden jetzt auch in chinesischen, japanischen und thailändischen Schriftzeichen gelesen.",
      "**Wenn das Spiel als Administrator läuft,** sagen das Dashboard und die Sanctum-Helper-Seite das: Windows lässt dann die Haltetaste und Controllertaste von Sanctum Helper und die automatischen Eingaben von aLogs nicht an das Spiel heran. Starte das Spiel normal oder drücke **aLogs an das Spiel heranlassen**: Nach einer Administratoranfrage von Windows laufen das Meter und Sanctum Helper als Administrator, bis das Spiel geschlossen wird (das aLogs-Fenster nie).",
      "**Allgemeine Einstellungen › Konto:** dein AniiLogs-Konto an einem Ort: An- und Abmelden, dein verknüpfter Charakter, wer dein Profil sehen kann (Öffentlich, Individuell oder Privat), unter welchem Namen dich die Website zeigt, wer „Meine Durchläufe“ sehen kann, ob man dich über deinen Anzeigenamen oder in Suchmaschinen findet, und „Meinen Online-Status zeigen“. Alles wird bei deinem Konto gespeichert, sodass „Profil bearbeiten“ auf der Website und aLogs immer übereinstimmen. (Bisher unter Bestenlisten › Konto und nur auf der Website.)",
      "**Beta Menu › Formulas** (Tester): die Prüfungen des Formel-Guides, die noch im Spiel getestet werden müssen, je eine Karte: welche Fähigkeit welches Aniimo den Effekt auslöst, was du ausprobieren sollst, dazu ein Antwort- und ein Kommentarfeld. Die Antworten aller erscheinen sofort, so siehst du, was noch zu testen ist.",
      "**Plug-ins von anderen:** aLogs kann jetzt Plug-ins installieren, die außerhalb von aLogs entstanden sind, sobald AniiLogs sie geprüft und signiert hat. Jedes bekommt einen eigenen Platz in der Seitenleiste mit eigenem Schalter und eigener Seite, und wenn eine neuere freigegebene Version da ist, steht **Update verfügbar** unter seinem Namen: Ein Klick installiert es, ohne aLogs neu zu starten. Allgemeine Einstellungen › Plug-ins listet sie auf. Sanctum Helper ist das erste: Seine Updates, auch neue Sanctum-Karten, können jetzt eigenständig kommen, zwischen den aLogs-Updates.",
      "**Entwicklermodus für Plug-in-Macher:** Starte aLogs mit `--dev-plugins`, um zusätzlich dein eigenes unsigniertes Plug-in aus `%LOCALAPPDATA%\\aLogs\\plugins-dev` laufen zu lassen. Ein Banner zeigt, dass er an ist, und nichts wird an die Bestenlisten gesendet, bis aLogs wieder normal startet.",
      "**Sanctum Helper aktualisiert sich selbst:** Es kommt jetzt aus seinen eigenen Releases (github.com/AniiLogs/SanctumHelper) und liegt wie jedes Plug-in im Plug-in-Ordner von aLogs. Hat AniiLogs ein neues Release freigegeben, steht **Update verfügbar** unter seinem Namen.",
      "**Der Entwicklermodus bringt Allgemeine Einstellungen › Plug-ins:** Mit `--dev-plugins` öffnest du den Plug-in-Ordner und schaltest jedes Plug-in ganz ab (kein Platz in der Seitenleiste, nichts über dem Spiel), bis du es wieder einschaltest.",
      "**Freigegebene Plug-ins selbst installieren:** Allgemeine Einstellungen › Plug-ins listet die Plug-ins, die AniiLogs freigegeben hat. **Installieren** fügt eines mit einem Klick hinzu; es bekommt einen eigenen Platz in der Seitenleiste und aktualisiert sich genauso. (Der Entwicklermodus bringt weiterhin den Plug-in-Ordner und die Schalter, die ein Plug-in ganz abschalten.)",
      "**Freigegebene Plug-ins aktualisieren sich, sobald ihre Macher ein Release veröffentlichen:** AniiLogs gibt ein Plug-in einmal frei, und jedes neue Release in seinem eigenen Repository zeigt **Update verfügbar** unter seinem Namen, geprüft gegen GitHubs eigenen Fingerabdruck der Datei. Eine Version, die AniiLogs zurückzieht, läuft bis zur nächsten nicht mehr.",
      "**Plug-in-Updates erscheinen nach etwa 15 Minuten:** aLogs sieht alle 15 Minuten nach, auch minimiert oder im Infobereich, und immer wenn du Allgemeine Einstellungen › Plug-ins oder die Seite eines Plug-ins öffnest.",
      "**Die Version jedes Plug-ins auf einen Blick:** Sie steht unter dem Namen des Plug-ins in der Seitenleiste („v1.0.2“). Gibt es ein Update, steht dort stattdessen der Update-Hinweis.",
      "**Die Version von aLogs neben seinem Namen in der Seitenleiste:** „v0.1.40“, in einer Beta mit der Beta-Nummer in Bernstein („v0.1.40 B14“).",
      "**Info › Nach Updates suchen prüft auch jedes Plug-in,** sodass das Update eines Plug-ins gleichzeitig mit dem von aLogs unter seinem Namen erscheint.",
      "**Aniimo Outings, ein neues Plug-in, kommt mit aLogs und ist eingeschaltet:** Es liest den Belohnungsbildschirm, wenn deine Aniimo von einem Ausflug zurückkommen, und sendet, was sie mitgebracht haben, für Beute-Tabellen an AniiLogs. Es hat keinen Platz in der Seitenleiste: Willst du es nicht, schalte es unter Allgemeine Einstellungen › Plug-ins aus; es bleibt aus."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Bereit für Aniimos Season-2-Update (10. Dez.):** die neuen und geänderten Bosse sind dem Meter und den Ranglisten bekannt, die Interlink-Wochen reichen bis zum 18. Januar, und Sanctum Helper hat Karten für die neuen Sanctum-Layouts.",
      "**Ein Tipp für sofortige Sanctum-Karten:** Ist im Spiel Einstellungen › Anzeige › Globale Beleuchtung (Statisch) aus, schlägt die Sanctum-Helper-Seite vor, sie einzuschalten. Das Spiel sagt dann, welches Sanctum es lädt, und Sanctum Helper zeigt dessen Karte sofort, statt zu warten, bis es deine Minikarte erkennt.",
      "**Sanctum Helper unterscheidet ähnliche Sanctums sicherer:** Wo zwei Layouts auf deiner Minikarte gleich aussehen, vergleicht es die Stellen, an denen sich ihre Karten unterscheiden, und wartet, statt zu raten, solange noch zwei zu dem passen, was du erkundet hast.",
      "**„Problem melden“ sendet die Zeilen, in denen das Spiel seine Gebiete lädt,** aus seinem Log mit, damit ein falsch erkanntes Sanctum mit dem verglichen werden kann, was das Spiel geladen hat.",
      "**Deine Steuerung kommt zurück, sobald aLogs den Bildschirm erfasst hat:** In Eierraub, Interlink und der Holo-Kampfsimulation hält aLogs deine Steuerung nur, bis der Bildschirm gelesen ist und seine Screenshots aufgenommen sind; gesendet wird im Hintergrund. Auf dem Rang-Bildschirm von Eierraub kommt sie nach höchstens 15 s zurück, und der Bildschirm wird trotzdem gelesen und gesendet.",
      "**Alles, was aLogs zeigt, ist jetzt in deiner Sprache,** auch die Meldungen des AniiLogs-Servers (Anmeldung, Profilfotos, „Problem melden“, die Bestenlisten-Zeile in der Übersicht), die Kartenbeschriftungen, der Kompass und die Tastennamen von Sanctum Helper, die Beschreibungen der Plug-ins und das Sprachfenster des Installationsprogramms.",
      "**Auf dem Stand des Spiel-Updates vom 11. Dez. (Build 4168523):** Die umbenannten Bosse (Alpha Thunderstorm Turbo, Alpha Jartillary) und die neuen Namen, die das Spiel hinzugefügt hat, sind in allen 13 Sprachen bekannt, sodass das Meter und die Bestenlisten sie so zeigen wie das Spiel."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Der Layout-Browser von Sanctum Helper zeigt jedes Layout auch bei geschlossenem Spiel:** ohne laufendes Aniimo zeigte er für jedes ein defektes Bild.",
      "**Europa-Server: Sanctum Helper erkennt deine Eierraub-Runden.** Der Europa-Server benennt seine Spielserver anders als Amerika und Asien-Pazifik, daher wusste aLogs dort nie, dass du in einem Match warst.",
      "**„Charakter verknüpfen“ funktioniert auch, wenn aLogs vor deiner Anmeldung im Spiel gestartet wurde,** und die App zeigt, wenn dein Profil gerade gelesen wird.",
      "**Eierraub-Matches senden wieder ihre Clips:** Seit dem Spiel-Update vom 11. Dez. schickten manche Meter keine Clips mit einem Eierraub-Match.",
      "**Plug-ins: „Jetzt prüfen“ lässt sich nach der ersten Prüfung wieder anklicken.**",
      "**Ein Plug-in-Update, während das Spiel als Administrator läuft, macht das Plug-in nicht mehr bis zu einem Neustart kaputt** (Sanctum Helper verlor seine Karte).",
      "**Holo-Kampfsimulation: Eine Belohnungstruhe neben dem Ausgangstor zu öffnen, hält deine Eingaben nicht mehr 8 Sekunden lang zurück.**",
      "**Holo-Kampfsimulation: Der Apparat-Bildschirm liest seit Season 2 wieder jeden Apparat** (er las nur einen Teil davon).",
      "**Holo-Kampfsimulation: Dein Controller erreicht das Spiel nicht mehr, während aLogs den Apparat-Bildschirm liest.**",
      "**Interlink-Durchläufe haben wieder ihr Team-Bild** (der Team-Bildschirm hat seit Staffel 2 einen neuen Titel).",
      "**Holo-Kampfsimulation: Ein verbesserter Kern-Apparat (Final) zählt wieder 3 Wahlen,** sodass jeder Apparat gelesen wird."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Deine Einsätze von Unterstützer-Fähigkeiten werden gezählt:** aLogs zählt, wie oft du in einem Interlink-Kampf die Kernfähigkeiten deiner drei Unterstützer-Aniimo und deine Ultimate einsetzt, und sendet die Zahlen mit dem Durchlauf.",
      "**Player.log-Ordner öffnen:** eine Schaltfläche in der Übersicht, die den Ordner mit dem eigenen Log des Spiels öffnet.",
      "**Dein Ping, unter Allgemeine Einstellungen › Netzwerk:** aLogs misst alle paar Sekunden deinen Ping zum Server des Spiels, solange der Tab offen ist, und zeigt, wie lange das Spiel gebraucht hat, um sich mit dem eigenen Server jedes Bereichs zu verbinden (gemeinsame Welt, deine eigene Welt, Dungeons).",
      "**Dein Ping im Spiel (Netzwerk › Meinen Ping im Spiel zeigen, standardmäßig an):** unten links, so gezeichnet, wie das Spiel deine UID unten rechts zeichnet. Der Tab Netzwerk nennt außerdem die Serverregion und die Server, die angepingt werden."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Durchläufe der Holo-Kampfsimulation zeigen, in welcher Form jedes Aniimo war,** gelesen von seiner Karte auf dem Sieg-Bildschirm.",
      "**Nur Durchläufe kommen in die Interlink-Bestenlisten:** dein Bestwert aus dem Menü des Spiels bleibt in deinem eigenen Punkteprotokoll und wird nur gesendet, wenn die Website für dein Konto Menüwerte zählt.",
      "**Schonender für deinen PC während eines Eierraub-Matches:** solange kein Bildschirm offen ist, schaut aLogs auf den oberen Rand des Spielbilds, wo eine Bossleiste und der Titel des Endbildschirms erscheinen, und liest diesen Titel ein paar Mal pro Sekunde. Früher kopierte es bei jedem Blick das ganze Fenster und las jedes Mal jedes Textfeld. Der Endbildschirm wird weiterhin in dem Moment festgehalten, in dem er erscheint, dann gelesen und gesendet.",
      "**Sanctum Helper schont deinen PC in einem Eierraub-Durchlauf:** es schaut 30-mal pro Sekunde auf die Minikarte (vorher 60) und zeichnet seine Karte bis zu 30-mal pro Sekunde (vorher 60), und herauszufinden, wo du bist, dauert je nach Karte ein Viertel bis etwas mehr als die Hälfte der früheren Zeit (weiterhin etwa 15-mal pro Sekunde). Der Pfeil, der Sichtkegel und die Karte bewegen sich in Schritten von 1/30 s.",
      "**Die Leistungsoption „Eckkarte beim Bewegen neu zeichnen“ ist weg:** sie änderte nichts, beide Auswahlmöglichkeiten zeichneten die Karte gleich.",
      "**Eierraub: Die Übersicht nennt ein Match, aus dem du herausgekommen bist, „extrahiert“,** das Wort des Spiels (vorher stand dort „entkommen“)."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Das Sonderangebot des Anführers wird gelesen, auch während sich die Figuren hinter dem Team-Bildschirm bewegen,** und erneut gelesen, nachdem sich die Plätze geändert haben.",
      "**Eierraub-Beute ab einer Million wird gelesen (bis 999.999.999):** bei siebenstelliger Beute wurde die letzte Ziffer abgeschnitten, sodass das Match ohne seine Beute gesendet wurde und nicht in der Beute-Bestenliste erschien.",
      "**Holo-Kampfsimulation: Das MVP fehlt nie mehr im Team,** auch wenn ein anderes Aniimo ihm sehr ähnlich sieht: Die MVP-Karte wird mit dem Team aus dem Bildschirm Trainingsdetails abgeglichen."
     ]
    }
   ]
  }
 ],
 "es-ES": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**aLogs en tu idioma:** la app, todo lo que muestra sobre el juego, los mapas y avisos de Sanctum Helper, la bandeja del sistema, las ventanas de actualización, el instalador y estas notas del parche, en los 13 idiomas del juego. **Usar el idioma del juego** (Ajustes generales › General, activado por defecto) sigue el idioma que elegiste en Aniimo y cambia con él cuando lo cambias allí. Desactívalo para elegir tú un idioma; con la sesión iniciada, ese es el idioma de tu cuenta de AniiLogs, el mismo que el de la web, así que cambiarlo en uno de los dos lo cambia en ambos. Los nombres propios del juego usan los términos del juego en ese idioma.",
      "**Las pantallas del juego se leen en todos los idiomas:** con Aniimo en cualquiera de sus 13 idiomas, aLogs ahora lee sus pantallas (barra del jefe, pantallas de resultados, Datos de batalla, Holosimulador de batalla, Robo de huevos, tu Perfil) en ese idioma, con las propias palabras del juego, así que tus partidas se registran y se envían juegues en el idioma que juegues. Nada que instalar: cuando Windows no tiene reconocimiento de texto para el idioma (tailandés, o chino, japonés, coreano y ruso sin su OCR de Windows), aLogs lo lee con su propio lector de texto integrado. Los nombres de los jugadores también se leen en caracteres chinos, japoneses y tailandeses.",
      "**Cuando el juego se ejecuta como administrador,** el Panel y la página de Sanctum Helper lo indican: Windows no deja entonces que la tecla de mantener y el botón del mando de Sanctum Helper ni las pulsaciones automáticas de aLogs lleguen al juego. Inicia el juego de forma normal o pulsa **Dejar que aLogs llegue al juego**: tras un aviso de administrador de Windows, el medidor y Sanctum Helper se ejecutan como administrador hasta que se cierra el juego (la ventana de aLogs nunca).",
      "**Ajustes generales › Cuenta:** tu cuenta de AniiLogs en un solo lugar: iniciar y cerrar sesión, tu personaje vinculado, quién puede ver tu perfil (Público, Personalizado o Privado), el nombre con el que te muestra la web, quién puede ver Mis partidas, si te encuentran por tu nombre visible o en buscadores, y Mostrar mi estado en línea. Se guardan con tu cuenta, así que Editar perfil en la web y aLogs siempre coinciden. (Antes estaban en Clasificaciones › Cuenta y solo en la web.)",
      "**Beta Menu › Formulas** (testers): las comprobaciones de la guía de fórmulas que aún hay que probar en el juego, una tarjeta por cada una: qué habilidad de qué Aniimo causa el efecto, qué probar, y una casilla de respuesta y otra de comentario. Las respuestas de todos aparecen al momento, así ves qué queda por probar.",
      "**Plug-ins hechos por otras personas:** aLogs ya puede instalar plug-ins creados fuera de aLogs, una vez que AniiLogs los ha revisado y firmado. Cada uno tiene su propio sitio en la barra lateral, con su interruptor y su página, y cuando sale una versión aprobada más nueva aparece **Actualización disponible** bajo su nombre: un clic la instala, sin reiniciar aLogs. Ajustes generales › Plug-ins los muestra. Sanctum Helper es el primero: sus actualizaciones, incluidos los nuevos mapas de Sanctum, ya pueden llegar por su cuenta, entre actualizaciones de aLogs.",
      "**Modo de desarrollador, para quienes crean plug-ins:** inicia aLogs con `--dev-plugins` para ejecutar también tu propio plug-in sin firmar desde `%LOCALAPPDATA%\\aLogs\\plugins-dev`. Un aviso indica que está activado, y no se envía nada a las clasificaciones hasta que aLogs vuelva a iniciarse con normalidad.",
      "**Sanctum Helper se actualiza por su cuenta:** ahora llega desde sus propias versiones (github.com/AniiLogs/SanctumHelper) y está en la carpeta de plug-ins de aLogs, como todos. Cuando AniiLogs aprueba una versión nueva, aparece **Actualización disponible** bajo su nombre.",
      "**El modo de desarrollador añade Ajustes generales › Plug-ins:** con `--dev-plugins`, abre la carpeta de plug-ins y desactiva por completo cualquier plug-in (sin sitio en la barra lateral, nada sobre el juego) hasta que lo vuelvas a activar.",
      "**Instala tú mismo los plug-ins aprobados:** Ajustes generales › Plug-ins muestra los plug-ins que AniiLogs ha aprobado. **Instalar** añade uno con un clic; tiene su propio sitio en la barra lateral y se actualiza igual. (El modo de desarrollador sigue añadiendo la carpeta de plug-ins y los interruptores que desactivan un plug-in por completo.)",
      "**Los plug-ins aprobados se actualizan en cuanto sus creadores publican:** AniiLogs aprueba un plug-in una vez, y cada nueva versión en su propio repositorio muestra **Actualización disponible** bajo su nombre, comprobada con la huella del archivo que da GitHub. Una versión que AniiLogs retire deja de ejecutarse hasta la siguiente.",
      "**Las actualizaciones de plug-ins aparecen en unos 15 minutos:** aLogs las busca cada 15 minutos, también minimizado o en la bandeja, y cada vez que abres Ajustes generales › Plug-ins o la página de un plug-in.",
      "**La versión de cada plug-in de un vistazo:** aparece bajo su nombre en la barra lateral («v1.0.2»). Cuando hay una actualización, el aviso de actualización ocupa su lugar.",
      "**La versión de aLogs junto a su nombre en la barra lateral:** «v0.1.40», o con el número de beta en ámbar en una beta («v0.1.40 B14»).",
      "**Acerca de › Buscar actualizaciones también comprueba cada plug-in,** así la actualización de un plug-in aparece bajo su nombre a la vez que la de aLogs.",
      "**Aniimo Outings, un plug-in nuevo, viene con aLogs y está activado:** lee la pantalla de recompensas cuando tus Aniimo vuelven de una salida y envía lo que han traído a AniiLogs para las tablas de botín. No tiene sitio en la barra lateral: si no lo quieres, desactívalo en Ajustes generales › Plug-ins; se queda desactivado."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**Listo para la actualización de la Temporada 2 de Aniimo (10 dic.):** el medidor y las clasificaciones conocen los jefes nuevos y modificados, las semanas de Interlink llegan hasta el 18 de enero y Sanctum Helper tiene mapas de las nuevas distribuciones de Sanctum.",
      "**Un consejo para ver al instante los mapas de los Sanctum:** con Ajustes › Pantalla › Iluminación global precalculada desactivada en el juego, la página de Sanctum Helper sugiere activarla. El juego indica entonces qué Sanctum carga, y Sanctum Helper muestra su mapa al instante en lugar de esperar a reconocer tu minimapa.",
      "**Sanctum Helper distingue con más seguridad los Sanctum que se parecen:** cuando dos disposiciones se ven iguales en tu minimapa, compara las zonas en las que sus mapas difieren, y espera en vez de adivinar mientras dos sigan encajando con lo que has explorado.",
      "**Informar de un problema envía las líneas en las que el juego carga sus zonas,** de su propio registro, para comprobar un Sanctum mal identificado con lo que cargó el juego.",
      "**Recuperas los controles en cuanto aLogs ha capturado la pantalla:** en Robo de huevos, Interconexión y el Holosimulador de batalla, aLogs retiene tus controles solo hasta leer la pantalla y guardar sus capturas; el envío se hace en segundo plano. En la pantalla de rango de Robo de huevos vuelven tras 15 s como máximo, y la pantalla se sigue leyendo y enviando.",
      "**Todo lo que muestra aLogs está ahora en tu idioma,** también los mensajes del servidor de AniiLogs (inicio de sesión, fotos del perfil, Informar de un problema, la línea de las clasificaciones en el Panel), las etiquetas del mapa, la brújula y los nombres de teclas de Sanctum Helper, las descripciones de los complementos y la ventana de idioma del instalador.",
      "**Al día con la actualización del juego del 11 de dic. (build 4168523):** los jefes renombrados (Alpha Thunderstorm Turbo, Alpha Jartillary) y los nombres nuevos que añadió el juego se conocen en los 13 idiomas, así que el medidor y las clasificaciones los muestran como el juego."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**El explorador de distribuciones de Sanctum Helper muestra todas con el juego cerrado:** sin Aniimo abierto mostraba una imagen rota en cada una.",
      "**Servidor de Europa: Sanctum Helper ve tus partidas de Robo de huevos.** El servidor de Europa nombra sus servidores de juego de forma distinta a América y Asia-Pacífico, así que aLogs nunca sabía que estabas en una partida allí.",
      "**Vincular personaje funciona aunque aLogs se iniciara antes de que entraras en el juego,** y la app muestra cuándo se está leyendo tu Perfil.",
      "**Las partidas de Robo de huevos vuelven a enviar sus clips:** desde la actualización del juego del 11 de dic., algunos medidores no enviaban clips con una partida.",
      "**Plug-ins: «Comprobar ahora» se puede volver a pulsar después de la primera comprobación.**",
      "**Actualizar un plug-in mientras el juego se ejecuta como administrador ya no lo rompe hasta reiniciar** (Sanctum Helper perdía su mapa).",
      "**Holosimulador: abrir un cofre de recompensa junto a la puerta de salida ya no retiene tus entradas durante 8 segundos.**",
      "**Holosimulador: la pantalla de Gizmo vuelve a leer todos los gizmos desde la Temporada 2** (solo leía algunos).",
      "**Holosimulador: tu mando ya no llega al juego mientras aLogs lee la pantalla de Gizmo.**",
      "**Las partidas de Interlink vuelven a llevar su imagen de Alineación** (la pantalla de Alineación tiene un título nuevo desde la Temporada 2).",
      "**Holosimulador: un Gizmo de Núcleo mejorado (Final) vuelve a contar 3 elecciones,** así que se lee cada Gizmo."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Se cuentan los usos de las habilidades de tus Aniimo de apoyo:** aLogs cuenta cuántas veces usas las habilidades de núcleo de tus tres Aniimo de apoyo y tu Definitiva en un combate de Interconexión, y envía los recuentos con la partida.",
      "**Abrir carpeta de Player.log:** un botón en el Panel que abre la carpeta del registro propio del juego.",
      "**Tu ping, en Ajustes generales › Red:** aLogs mide tu ping al servidor del juego cada pocos segundos mientras la pestaña está abierta, y muestra cuánto tardó el juego en conectarse al servidor propio de cada zona (mundo compartido, tu propio mundo, mazmorras).",
      "**Tu ping en el juego (Red › Mostrar mi ping en el juego, activado por defecto):** abajo a la izquierda, dibujado igual que el juego dibuja tu UID abajo a la derecha. La pestaña Red también indica la región del servidor y los servidores a los que se hace ping."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**Las partidas del Holosimulador de batalla indican en qué forma estaba cada Aniimo,** leída de su tarjeta en la pantalla de Victoria.",
      "**Solo las partidas van a las clasificaciones de Interconexión:** tu mejor puntuación del menú del juego se queda en tu propio registro de puntuaciones, y solo se envía cuando la web cuenta las puntuaciones del menú para tu cuenta.",
      "**Más ligero para tu PC durante una partida de Robo de huevos:** mientras no hay ninguna pantalla abierta, aLogs mira la parte superior de la imagen del juego, donde aparecen la barra de un jefe y el título de la pantalla final, y lee ese título unas cuantas veces por segundo. Antes copiaba la ventana entera en cada vistazo y leía cada cuadro de texto cada vez. La pantalla final se sigue reteniendo en cuanto aparece, y luego se lee y se envía.",
      "**Sanctum Helper es más ligero para tu PC en una partida de Robo de huevos:** mira el minimapa 30 veces por segundo (antes 60) y dibuja su mapa hasta 30 veces por segundo (antes 60), y averiguar dónde estás lleva entre una cuarta parte y algo más de la mitad del tiempo que antes, según el mapa (sigue siendo unas 15 veces por segundo). La flecha, el cono de visión y el mapa se mueven en pasos de 1/30 s.",
      "**La opción de Rendimiento \"Redibujar el mapa de esquina mientras te mueves\" ya no existe:** no cambiaba nada, sus dos opciones dibujaban el mapa igual.",
      "**Robo de huevos: el Panel indica \"extracción\" en una partida de la que saliste,** la palabra del propio juego (antes decía \"huida\")."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**La Oferta especial del líder se lee aunque se muevan los personajes que hay detrás de la pantalla de Alineación,** y se vuelve a leer después de que cambien los puestos.",
      "**Se lee el botín de Robo de huevos de un millón o más (hasta 999.999.999):** a un botín de siete cifras se le cortaba la última cifra, así que la partida se enviaba sin su botín y no aparecía en la clasificación de botín.",
      "**Holosimulador de batalla: el MVP nunca se queda fuera del equipo,** aunque otro Aniimo se le parezca mucho: la tarjeta de MVP se compara con la alineación de la pantalla de Detalles del entrenamiento."
     ]
    }
   ]
  }
 ],
 "fr-FR": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**aLogs dans votre langue :** l’application, tout ce qu’elle affiche par-dessus le jeu, les cartes et notifications de Sanctum Helper, la zone de notification, les fenêtres de mise à jour, l’installateur et ces notes de version, dans les 13 langues du jeu. **Utiliser la langue du jeu** (Paramètres généraux › Général, activé par défaut) suit la langue choisie dans Aniimo, et change avec elle quand vous la changez dans le jeu. Désactivez-le pour choisir vous-même une langue ; une fois connecté, c’est la langue de votre compte AniiLogs, la même que celle du site, donc la changer à un endroit la change aux deux. Les noms propres au jeu reprennent les termes du jeu dans cette langue.",
      "**Les écrans du jeu sont lus dans toutes les langues :** avec Aniimo dans l’une de ses 13 langues, aLogs lit désormais ses écrans (barre du boss, écrans de résultats, Données de combat, Simulateur de holo-combat, Chasse aux œufs, votre Profil) dans cette langue, avec les propres mots du jeu : vos parties sont enregistrées et envoyées quelle que soit la langue dans laquelle vous jouez. Rien à installer : quand Windows n’a pas de reconnaissance de texte pour la langue (le thaï, ou le chinois, le japonais, le coréen et le russe sans leur OCR Windows), aLogs la lit avec son propre lecteur de texte intégré. Les noms des joueurs sont aussi lus en caractères chinois, japonais et thaïs.",
      "**Quand le jeu s’exécute en tant qu’administrateur,** le Tableau de bord et la page de Sanctum Helper le signalent : Windows empêche alors la touche de maintien et le bouton de manette de Sanctum Helper ainsi que les appuis automatiques d’aLogs d’atteindre le jeu. Lancez le jeu normalement, ou appuyez sur **Laisser aLogs atteindre le jeu** : après une demande d’administrateur de Windows, le compteur et Sanctum Helper s’exécutent en tant qu’administrateur jusqu’à la fermeture du jeu (la fenêtre d’aLogs, jamais).",
      "**Paramètres généraux › Compte :** ton compte AniiLogs au même endroit : connexion et déconnexion, ton personnage lié, qui peut voir ton profil (Public, Personnalisé ou Privé), le nom sous lequel le site t’affiche, qui peut voir Mes parties, être trouvé par ton nom d’affichage ou dans les moteurs de recherche, et Afficher mon statut en ligne. Ils sont enregistrés avec ton compte : Modifier le profil sur le site et aLogs restent toujours identiques. (Avant : Classements › Compte, et sur le site seulement.)",
      "**Beta Menu › Formulas** (testeurs) : les vérifications du guide des formules qui restent à tester en jeu, une carte chacune : quelle compétence de quel Aniimo cause l’effet, quoi essayer, avec une case de réponse et une de commentaire. Les réponses de tous s’affichent en direct, pour voir ce qu’il reste à tester.",
      "**Des plug-ins faits par d'autres :** aLogs peut désormais installer des plug-ins créés en dehors d'aLogs, une fois qu'AniiLogs les a examinés et signés. Chacun a sa place dans la barre latérale, avec son interrupteur et sa page, et quand une version approuvée plus récente sort, **Mise à jour disponible** s'affiche sous son nom : un clic l'installe, sans redémarrer aLogs. Paramètres généraux › Plug-ins les liste. Sanctum Helper est le premier : ses mises à jour, nouvelles cartes de Sanctum comprises, peuvent désormais arriver d'elles-mêmes, entre deux mises à jour d'aLogs.",
      "**Mode développeur, pour les créateurs de plug-ins :** lancez aLogs avec `--dev-plugins` pour faire aussi tourner votre propre plug-in non signé depuis `%LOCALAPPDATA%\\aLogs\\plugins-dev`. Une bannière indique qu'il est activé, et rien n'est envoyé aux classements tant qu'aLogs ne redémarre pas normalement.",
      "**Sanctum Helper se met à jour tout seul :** il vient désormais de ses propres versions (github.com/AniiLogs/SanctumHelper) et se trouve dans le dossier des plug-ins d'aLogs, comme tous les plug-ins. Quand AniiLogs approuve une nouvelle version, **Mise à jour disponible** s'affiche sous son nom.",
      "**Le mode développeur ajoute Paramètres généraux › Plug-ins :** avec `--dev-plugins`, ouvrez le dossier des plug-ins et désactivez complètement n'importe quel plug-in (aucune place dans la barre latérale, rien par-dessus le jeu) jusqu'à ce que vous le réactiviez.",
      "**Installez vous-même les plug-ins approuvés :** Paramètres généraux › Plug-ins liste les plug-ins qu'AniiLogs a approuvés. **Installer** en ajoute un en un clic ; il a sa propre place dans la barre latérale et se met à jour de la même façon. (Le mode développeur ajoute toujours le dossier des plug-ins et les interrupteurs qui désactivent complètement un plug-in.)",
      "**Les plug-ins approuvés se mettent à jour dès que leurs créateurs publient :** AniiLogs approuve un plug-in une fois, et chaque nouvelle version de son propre dépôt affiche **Mise à jour disponible** sous son nom, vérifiée avec l'empreinte du fichier donnée par GitHub. Une version retirée par AniiLogs ne tourne plus jusqu'à la suivante.",
      "**Les mises à jour de plug-ins apparaissent en 15 minutes environ :** aLogs les cherche toutes les 15 minutes, même réduit ou dans la zone de notification, et chaque fois que vous ouvrez Paramètres généraux › Plug-ins ou la page d'un plug-in.",
      "**La version de chaque plug-in d'un coup d'œil :** elle s'affiche sous son nom dans la barre latérale (« v1.0.2 »). Quand une mise à jour existe, l'avis de mise à jour prend sa place.",
      "**La version d'aLogs à côté de son nom dans la barre latérale :** « v0.1.40 », ou avec le numéro de bêta en ambre sur une bêta (« v0.1.40 B14 »).",
      "**À propos › Rechercher des mises à jour vérifie aussi chaque plug-in,** pour que la mise à jour d'un plug-in s'affiche sous son nom en même temps que celle d'aLogs.",
      "**Aniimo Outings, un nouveau plug-in, est fourni avec aLogs et activé :** il lit l’écran des récompenses quand vos Aniimo reviennent d’une sortie et envoie ce qu’ils ont rapporté à AniiLogs pour les tableaux de butin. Il n’a pas de place dans la barre latérale : si vous n’en voulez pas, désactivez-le dans Paramètres généraux › Plug-ins ; il reste désactivé."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Prêt pour la mise à jour Saison 2 d'Aniimo (10 déc.) :** le compteur et les classements connaissent les boss nouveaux et modifiés, les semaines d'Interlink vont jusqu'au 18 janvier, et Sanctum Helper a les cartes des nouvelles dispositions de Sanctum.",
      "**Une astuce pour des cartes de Sanctum instantanées :** quand Paramètres › Paramètres d'affichage › Illumination globale précalculée est désactivée dans le jeu, la page de Sanctum Helper propose de l’activer. Le jeu indique alors quel Sanctum il charge, et Sanctum Helper affiche sa carte aussitôt au lieu d’attendre de reconnaître votre mini-carte.",
      "**Sanctum Helper distingue plus sûrement les Sanctums qui se ressemblent :** quand deux agencements se ressemblent sur votre mini-carte, il compare les endroits où leurs cartes diffèrent, et attend au lieu de deviner tant que deux correspondent encore à ce que vous avez exploré.",
      "**Signaler un problème envoie les lignes où le jeu charge ses zones,** tirées de son propre journal, pour vérifier un Sanctum mal identifié par rapport à ce que le jeu a chargé.",
      "**Vos commandes reviennent dès qu’aLogs a capturé l’écran :** en Chasse aux œufs, au Nexus et au Simulateur de holo-combat, aLogs garde vos commandes seulement jusqu’à ce que l’écran soit lu et ses captures conservées ; l’envoi se fait en arrière-plan. Sur l’écran de rang de la Chasse aux œufs, elles reviennent au bout de 15 s au plus, et l’écran est quand même lu et envoyé.",
      "**Tout ce qu’affiche aLogs est désormais dans votre langue,** y compris les messages du serveur AniiLogs (connexion, photos de profil, Signaler un problème, la ligne des classements sur le Tableau de bord), les étiquettes de carte, la boussole et les noms de touches de Sanctum Helper, les descriptions des modules et la fenêtre de langue du programme d’installation.",
      "**À jour avec la mise à jour du jeu du 11 déc. (build 4168523) :** les boss renommés (Alpha Thunderstorm Turbo, Alpha Jartillary) et les nouveaux noms ajoutés par le jeu sont connus dans les 13 langues, donc le compteur et les classements les affichent comme le jeu."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Le navigateur de dispositions de Sanctum Helper affiche chaque disposition jeu fermé :** sans Aniimo lancé, il affichait une image cassée pour chacune.",
      "**Serveur Europe : Sanctum Helper voit vos parties de Chasse aux œufs.** Le serveur Europe nomme ses serveurs de jeu autrement que les serveurs Amériques et Asie-Pacifique, si bien qu’aLogs ne savait jamais que vous étiez en partie là-bas.",
      "**Lier le personnage fonctionne même si aLogs a démarré avant votre connexion,** et l'appli indique quand votre Profil est en cours de lecture.",
      "**Les parties de Chasse aux œufs renvoient leurs clips :** depuis la mise à jour du jeu du 11 déc., certains compteurs n'envoyaient aucun clip avec une partie.",
      "**Plug-ins : « Vérifier maintenant » peut de nouveau être cliqué après la première vérification.**",
      "**Mettre à jour un plug-in pendant que le jeu tourne en administrateur ne le casse plus jusqu'au prochain redémarrage** (Sanctum Helper perdait sa carte).",
      "**Simulateur : ouvrir un coffre de récompense près de la porte de sortie ne bloque plus vos commandes pendant 8 secondes.**",
      "**Simulateur : l'écran Gizmo lit de nouveau chaque gizmo depuis la Saison 2** (il n'en lisait qu'une partie).",
      "**Simulateur : votre manette n'atteint plus le jeu pendant qu'aLogs lit l'écran Gizmo.**",
      "**Les parties du Nexus ont de nouveau leur image de Composition** (l’écran Composition a un nouveau titre depuis la Saison 2).",
      "**Simulateur : un Gizmo de Noyau amélioré (Final) compte de nouveau 3 choix,** donc chaque Gizmo est lu."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Vos utilisations de compétences de soutien sont comptées :** aLogs compte combien de fois vous utilisez les compétences de noyau de vos trois Aniimo de soutien et votre Ultime dans un combat du Nexus, et envoie ces décomptes avec la partie.",
      "**Ouvrir le dossier de Player.log :** un bouton du Tableau de bord qui ouvre le dossier du journal propre au jeu.",
      "**Votre ping, dans Paramètres généraux › Réseau :** tant que l’onglet est ouvert, aLogs mesure votre ping vers le serveur du jeu toutes les quelques secondes, et montre combien de temps le jeu a mis à se connecter au serveur propre à chaque zone (monde partagé, votre propre monde, donjons).",
      "**Votre ping sur le jeu (Réseau › Afficher mon ping sur le jeu, activé par défaut) :** en bas à gauche, affiché comme le jeu affiche votre UID en bas à droite. L’onglet Réseau indique aussi la région du serveur et les serveurs pingés."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Les parties du Simulateur de holo-combat indiquent la forme de chaque Aniimo,** lue sur sa carte à l’écran Victoire.",
      "**Seules les parties vont dans les classements du Nexus :** votre meilleur score du menu du jeu reste dans votre propre historique de scores, et n’est envoyé que si le site compte les scores du menu pour votre compte.",
      "**Plus léger pour votre PC pendant un match de Chasse aux œufs :** tant qu’aucun écran n’est affiché, aLogs regarde le haut de l’image du jeu, où s’affichent une barre de boss et le titre de l’écran de fin, et lit ce titre quelques fois par seconde. Avant, il copiait toute la fenêtre à chaque coup d’œil et lisait chaque zone de texte à chaque fois. L’écran de fin est toujours retenu dès qu’il s’affiche, puis lu et envoyé.",
      "**Sanctum Helper est plus léger pour votre PC pendant une partie de Chasse aux œufs :** il regarde la mini-carte 30 fois par seconde (60 avant) et dessine sa carte jusqu’à 30 fois par seconde (60 avant), et déterminer où vous êtes prend d’un quart à un peu plus de la moitié du temps d’avant, selon la carte (toujours environ 15 fois par seconde). La flèche, le cône de vue et la carte bougent par pas de 1/30 s.",
      "**L’option de Performances « Redessiner la carte de coin pendant vos déplacements » a disparu :** elle ne changeait rien, ses deux choix dessinaient la carte de la même façon.",
      "**Chasse aux œufs : le Tableau de bord indique « extraction » pour un match dont vous êtes sorti,** le mot du jeu lui-même (il disait « évasion »)."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**L’Offre spéciale du chef d’équipe est lue même quand les personnages derrière l’écran Composition bougent,** et relue après un changement de places.",
      "**Le butin de Chasse aux œufs d’un million ou plus est lu (jusqu’à 999 999 999) :** un butin à sept chiffres perdait son dernier chiffre, donc le match était envoyé sans son butin et n’apparaissait pas au classement du butin.",
      "**Simulateur de holo-combat : le MVP n’est plus jamais laissé hors de l’équipe,** même quand un autre Aniimo lui ressemble beaucoup : la carte MVP est comparée à la composition de l’écran Détails de l’entraînement."
     ]
    }
   ]
  }
 ],
 "id-ID": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**aLogs dalam bahasamu:** aplikasi, semua yang ditampilkannya di atas game, peta dan notifikasi Sanctum Helper, ikon tray, jendela pembaruan, installer, dan patch notes ini, dalam ke-13 bahasa game. **Gunakan bahasa game** (Pengaturan Umum › Umum, menyala secara default) mengikuti bahasa yang kamu pilih di Aniimo, dan ikut berubah saat kamu mengubahnya di sana. Matikan untuk memilih bahasa sendiri; jika kamu masuk, itu adalah bahasa akun AniiLogs-mu, sama dengan bahasa situs web, jadi mengubahnya di salah satu tempat akan mengubah keduanya. Nama-nama dari game memakai istilah game dalam bahasa itu.",
      "**Layar game dibaca dalam semua bahasa:** dengan Aniimo dalam salah satu dari 13 bahasanya, aLogs kini membaca layarnya (bilah bos, layar hasil, Data Pertempuran, Sim Tempur Holo, Curi Telur, Profil-mu) dalam bahasa itu, dengan kata-kata game sendiri, jadi run-mu tercatat dan terkirim apa pun bahasa yang kamu mainkan. Tidak perlu memasang apa pun: jika Windows tidak punya pengenalan teks untuk bahasa itu (Thai, atau Mandarin, Jepang, Korea, dan Rusia tanpa OCR Windows-nya), aLogs membacanya dengan pembaca teks bawaannya sendiri. Nama pemain kini juga dibaca dalam huruf Mandarin, Jepang, dan Thai.",
      "**Saat game berjalan sebagai administrator,** Dasbor dan halaman Sanctum Helper memberitahukannya: Windows lalu mencegah tombol tahan dan tombol kontroler Sanctum Helper serta tekanan otomatis aLogs menjangkau game. Jalankan game secara normal, atau tekan **Biarkan aLogs menjangkau game**: setelah satu permintaan admin Windows, meter dan Sanctum Helper berjalan sebagai administrator sampai game ditutup (jendela aLogs tidak pernah).",
      "**Pengaturan Umum › Akun:** akun AniiLogs-mu di satu tempat: masuk dan keluar, karakter yang tertaut, siapa yang bisa melihat profilmu (Publik, Kustom, atau Pribadi), nama yang dipakai situs untukmu, siapa yang bisa melihat Run-ku, bisa ditemukan lewat nama tampilan atau mesin pencari, dan Tampilkan status online-ku. Semuanya disimpan di akunmu, jadi Edit profil di situs dan aLogs selalu sama. (Sebelumnya di Papan Peringkat › Akun dan hanya di situs.)",
      "**Beta Menu › Formulas** (tester): pemeriksaan panduan rumus yang masih perlu diuji di game, satu kartu masing-masing: skill apa dari Aniimo mana yang memicu efeknya, apa yang perlu dicoba, serta kotak jawaban dan komentar. Jawaban semua orang langsung muncul, jadi kamu bisa melihat apa yang masih perlu diuji.",
      "**Plug-in buatan orang lain:** aLogs kini bisa memasang plug-in yang dibuat di luar aLogs, setelah diperiksa dan ditandatangani AniiLogs. Masing-masing punya tempat sendiri di bilah samping dengan sakelar dan halamannya sendiri, dan saat versi baru yang disetujui keluar, **Pembaruan tersedia** muncul di bawah namanya: satu klik memasangnya, tanpa memulai ulang aLogs. Pengaturan Umum › Plug-in mencantumkannya. Sanctum Helper yang pertama: pembaruannya, termasuk peta Sanctum baru, kini bisa datang sendiri, di antara pembaruan aLogs.",
      "**Mode pengembang, untuk pembuat plug-in:** mulai aLogs dengan `--dev-plugins` untuk juga menjalankan plug-in buatanmu yang belum ditandatangani dari `%LOCALAPPDATA%\\aLogs\\plugins-dev`. Sebuah spanduk menandakan mode ini aktif, dan tidak ada yang dikirim ke papan peringkat sampai aLogs dimulai secara normal lagi.",
      "**Sanctum Helper memperbarui dirinya sendiri:** kini berasal dari rilisnya sendiri (github.com/AniiLogs/SanctumHelper) dan berada di folder plug-in aLogs seperti plug-in lainnya. Saat AniiLogs menyetujui rilis baru, **Pembaruan tersedia** muncul di bawah namanya.",
      "**Mode pengembang menambahkan Pengaturan Umum › Plug-in:** dengan `--dev-plugins`, buka folder plug-in, dan matikan plug-in apa pun sepenuhnya (tanpa tempat di bilah samping, tidak ada apa pun di atas game) sampai kamu menyalakannya lagi.",
      "**Pasang sendiri plug-in yang disetujui:** Pengaturan Umum › Plug-in mencantumkan plug-in yang sudah disetujui AniiLogs. **Pasang** menambahkannya dengan satu klik; plug-in itu punya tempat sendiri di bilah samping dan diperbarui dengan cara yang sama. (Mode pengembang tetap menambahkan folder plug-in dan sakelar untuk mematikan plug-in sepenuhnya.)",
      "**Plug-in yang disetujui diperbarui begitu pembuatnya merilis:** AniiLogs menyetujui plug-in sekali, dan setiap rilis baru di repositorinya sendiri menampilkan **Pembaruan tersedia** di bawah namanya, diperiksa dengan sidik jari berkas dari GitHub. Versi yang ditarik AniiLogs berhenti berjalan sampai versi berikutnya.",
      "**Pembaruan plug-in muncul dalam sekitar 15 menit:** aLogs memeriksanya setiap 15 menit, juga saat diperkecil atau di baki, dan setiap kali kamu membuka Pengaturan Umum › Plug-in atau halaman sebuah plug-in.",
      "**Versi tiap plug-in sekilas:** tampil di bawah nama plug-in di bilah samping (\"v1.0.2\"). Saat ada pembaruan, pemberitahuan pembaruan menggantikannya.",
      "**Versi aLogs di samping namanya di bilah samping:** \"v0.1.40\", atau dengan nomor beta berwarna amber pada beta (\"v0.1.40 B14\").",
      "**Tentang › Periksa pembaruan juga memeriksa setiap plug-in,** jadi pembaruan plug-in muncul di bawah namanya bersamaan dengan pembaruan aLogs.",
      "**Aniimo Outings, plug-in baru, ikut bersama aLogs dan aktif:** plug-in ini membaca layar hadiah saat Aniimo-mu pulang dari perjalanan dan mengirim apa yang mereka bawa ke AniiLogs untuk tabel drop. Plug-in ini tidak punya tempat di bilah samping: kalau tidak mau, matikan di Pengaturan Umum › Plug-in; plug-in tetap mati."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Siap untuk pembaruan Season 2 Aniimo (10 Des):** meter dan papan peringkat mengenali bos baru dan yang berubah, minggu Interlink berlanjut hingga 18 Januari, dan Sanctum Helper punya peta untuk tata letak Sanctum yang baru.",
      "**Tips agar peta Sanctum langsung muncul:** jika Pengaturan › Tampilan › Penerangan Global Prakomputasi di game mati, halaman Sanctum Helper menyarankan untuk menyalakannya. Game lalu menyebut Sanctum yang dimuatnya, dan Sanctum Helper langsung menampilkan petanya tanpa menunggu mengenali minimap-mu.",
      "**Sanctum Helper membedakan Sanctum yang mirip dengan lebih aman:** saat dua tata letak tampak sama di minimap-mu, ia membandingkan bagian di mana peta keduanya berbeda, dan menunggu alih-alih menebak selama keduanya masih cocok dengan yang sudah kamu jelajahi.",
      "**Laporkan masalah mengirim baris-baris saat game memuat areanya** dari log game sendiri, agar Sanctum yang salah dikenali bisa dicek terhadap apa yang dimuat game.",
      "**Kendalimu kembali begitu aLogs selesai menangkap layar:** di Curi Telur, Interlink, dan Sim Tempur Holo, aLogs menahan kendalimu hanya sampai layar terbaca dan tangkapan layarnya disimpan; pengiriman berjalan di latar belakang. Di layar peringkat Curi Telur, kendali kembali paling lama 15 dtk, dan layar tetap dibaca dan dikirim.",
      "**Semua yang ditampilkan aLogs kini dalam bahasamu,** termasuk pesan dari server AniiLogs (masuk, foto profil, Laporkan masalah, baris papan peringkat di Dasbor), label peta, kompas, dan nama tombol Sanctum Helper, deskripsi plug-in, dan jendela bahasa penginstal.",
      "**Mengikuti pembaruan game 11 Des (build 4168523):** bos yang namanya berubah (Alpha Thunderstorm Turbo, Alpha Jartillary) dan nama baru yang ditambahkan game dikenali dalam ke-13 bahasa, jadi meter dan papan peringkat menampilkannya seperti di game."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Penjelajah tata letak Sanctum Helper menampilkan setiap tata letak saat game tertutup:** tanpa Aniimo berjalan, setiap tata letak tampil sebagai gambar rusak.",
      "**Server Eropa: Sanctum Helper melihat permainan Curi Telur-mu.** Server Eropa menamai server game-nya berbeda dari Amerika dan Asia-Pasifik, jadi aLogs tidak pernah tahu kamu sedang dalam pertandingan di sana.",
      "**Tautkan karakter berfungsi meski aLogs dimulai sebelum kamu masuk ke game,** dan aplikasi menunjukkan saat Profilmu sedang dibaca.",
      "**Permainan Curi Telur mengirim klipnya lagi:** sejak pembaruan game 11 Des, beberapa meter tidak mengirim klip bersama permainan Curi Telur.",
      "**Plug-in: \"Periksa sekarang\" bisa diklik lagi setelah pemeriksaan pertama.**",
      "**Memperbarui plug-in saat game berjalan sebagai administrator tidak lagi merusaknya sampai dimulai ulang** (Sanctum Helper kehilangan petanya).",
      "**Sim Tempur Holo: membuka peti hadiah di dekat gerbang keluar tidak lagi menahan input kamu selama 8 detik.**",
      "**Sim Tempur Holo: layar Gizmo kembali membaca setiap gizmo sejak Season 2** (sebelumnya hanya membaca sebagian).",
      "**Sim Tempur Holo: controller kamu tidak lagi sampai ke game saat aLogs membaca layar Gizmo.**",
      "**Run Interlink kembali membawa gambar Roster-nya** (layar Roster punya judul baru sejak Season 2).",
      "**Sim Tempur Holo: Gizmo Inti yang ditingkatkan (Final) kembali dihitung 3 pilihan,** jadi setiap gizmo terbaca."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Penggunaan skill support-mu dihitung:** aLogs menghitung seberapa sering kamu memakai Skill Inti dari tiga Aniimo support-mu dan Ultimate-mu dalam pertarungan Interlink, lalu mengirim hitungannya bersama run.",
      "**Buka folder Player.log:** tombol di Dasbor yang membuka folder log milik game.",
      "**Ping-mu, di Pengaturan Umum › Jaringan:** aLogs mengukur ping-mu ke server game setiap beberapa detik selama tab itu terbuka, dan menunjukkan berapa lama game butuh untuk terhubung ke server masing-masing area (dunia bersama, duniamu sendiri, dungeon).",
      "**Ping-mu di game (Jaringan › Tampilkan ping-ku di game, menyala secara default):** di kiri bawah, digambar seperti cara game menggambar UID-mu di kanan bawah. Tab Jaringan juga menyebut region server dan server yang di-ping."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Run Sim Tempur Holo mencatat wujud setiap Aniimo,** dibaca dari kartunya di layar Menang.",
      "**Hanya run yang masuk ke papan peringkat Interlink:** skor terbaikmu dari menu game tetap ada di catatan skormu sendiri, dan hanya dikirim jika situs menghitung skor menu untuk akunmu.",
      "**Lebih ringan untuk PC-mu selama match Curi Telur:** saat tidak ada layar yang tampil, aLogs melihat bagian atas gambar game, tempat bar bos dan judul layar akhir muncul, dan membaca judul itu beberapa kali per detik. Sebelumnya ia menyalin seluruh jendela setiap kali melihat dan membaca semua kotak teks setiap kali. Layar akhir tetap ditahan begitu muncul, lalu dibaca dan dikirim.",
      "**Sanctum Helper lebih ringan untuk PC-mu dalam run Curi Telur:** ia melihat minimap 30 kali per detik (sebelumnya 60) dan menggambar petanya hingga 30 kali per detik (sebelumnya 60), dan menentukan posisimu kini butuh seperempat hingga sedikit di atas separuh waktu sebelumnya, tergantung petanya (tetap sekitar 15 kali per detik). Panah, kerucut pandang, dan peta bergerak dalam langkah 1/30 detik.",
      "**Opsi Performa \"Gambar ulang peta sudut saat kamu bergerak\" dihapus:** opsi ini tidak mengubah apa pun, kedua pilihannya menggambar peta dengan cara yang sama.",
      "**Curi Telur: Dasbor menyebut match yang berhasil kamu tinggalkan sebagai \"extracted\",** sesuai istilah game (Ekstraksi Berhasil); sebelumnya tertulis \"escaped\"."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Penawaran Spesial milik pemimpin tetap terbaca meski karakter di belakang layar Roster bergerak,** dan dibaca ulang setelah posisi kursi berubah.",
      "**Rampas Curi Telur sejuta atau lebih kini terbaca (hingga 999,999,999):** Rampas tujuh digit terpotong di digit terakhirnya, sehingga match terkirim tanpa Rampas-nya dan tidak muncul di papan Rampas.",
      "**Sim Tempur Holo: MVP tidak pernah lagi tertinggal dari tim,** bahkan saat Aniimo lain sangat mirip dengannya: kartu MVP dicocokkan dengan tim dari layar Detail Latihan."
     ]
    }
   ]
  }
 ],
 "ja": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**aLogsがあなたの言語に：** アプリ本体、ゲーム上に表示するすべて、Sanctum Helperのマップと通知、トレイ、アップデートのウィンドウ、インストーラー、そしてこのパッチノートが、ゲームの13言語すべてに対応しました。**ゲームの言語を使う**（一般設定 › 一般、初期設定でオン）はAniimoで選んだ言語に合わせ、ゲーム内で言語を変えると一緒に切り替わります。オフにすると自分で言語を選べます。ログイン中は、それがAniiLogsアカウントの言語になり、Webサイトの言語と共通なので、どちらで変えても両方が変わります。ゲーム内の名前は、その言語でのゲームの表記を使います。",
      "**ゲーム画面をすべての言語で読み取り：** Aniimoが13言語のどれに設定されていても、aLogsはその言語のまま画面（BOSSバー、リザルト画面、戦闘データ、ホログラフィ訓練、タマゴ争奪、プロフィール）をゲーム自身の言葉で読み取るようになりました。どの言語でプレイしても、プレイが記録され、送信されます。インストールは不要です。Windowsにその言語の文字認識がない場合（タイ語、またはWindows OCRのない中国語・日本語・韓国語・ロシア語）は、aLogs内蔵の文字認識で読み取ります。プレイヤー名も中国語・日本語・タイ語の文字で読み取れるようになりました。",
      "**ゲームが管理者として実行されている場合、** ダッシュボードとSanctum Helperのページでお知らせします。この場合、WindowsはSanctum Helperの長押しキーとコントローラーのボタン、aLogsの自動操作がゲームに届かないようにします。ゲームを通常どおり起動するか、**aLogsがゲームを操作できるようにする**を押してください。Windowsの管理者確認を一度承認すると、ゲームを閉じるまでメーターとSanctum Helperが管理者として動作します（aLogsのウィンドウは管理者になりません）。",
      "**一般設定 › アカウント：** AniiLogsアカウントの設定を1か所に：サインインとサインアウト、リンクしたキャラクター、プロフィールの公開範囲（公開・カスタム・非公開）、サイトでの表示名、「自分のプレイ」の公開範囲、表示名や検索エンジンで見つけられるかどうか、オンライン状態の表示。アカウントに保存されるので、サイトの「プロフィールを編集」とaLogsは常に同じです。（これまではリーダーボード › アカウントとサイトのみにありました。）",
      "**Beta Menu › Formulas**（テスター向け）：数式ガイドのうち、まだゲーム内で確かめる必要がある項目を1枚ずつのカードで表示：どのAniimoのどのスキルが効果を起こすか、何を試すか、回答欄とコメント欄。全員の回答がすぐに表示されるので、残りのテスト項目がわかります。",
      "**ほかの人が作ったプラグイン：** AniiLogs が確認して署名したプラグインなら、aLogs の外で作られたものもインストールできるようになりました。それぞれサイドバーに専用の場所（スイッチとページ）があり、新しい承認済みバージョンが出ると名前の下に **アップデートあり** と表示されます。クリックひとつで、aLogs を再起動せずにインストールできます。一覧は 一般設定 › プラグイン にあります。最初のプラグインは Sanctum Helper です：新しい Sanctum マップを含むアップデートが、aLogs のアップデートを待たずに届くようになりました。",
      "**プラグイン作者向けの開発者モード：** aLogs を `--dev-plugins` 付きで起動すると、`%LOCALAPPDATA%\\aLogs\\plugins-dev` にある署名なしの自作プラグインも動かせます。オンの間はバナーが表示され、aLogs を通常どおり起動し直すまでランキングには何も送信されません。",
      "**Sanctum Helper が単独でアップデート：** 専用のリリース（github.com/AniiLogs/SanctumHelper）から届くようになり、ほかのプラグインと同じく aLogs のプラグインフォルダーに置かれます。AniiLogs が新しいリリースを承認すると、名前の下に **アップデートあり** と表示されます。",
      "**開発者モードに 一般設定 › プラグイン を追加：** `--dev-plugins` で起動すると、プラグインフォルダーを開いたり、どのプラグインも完全にオフ（サイドバーにもゲーム上にも出ない）にしたりできます。オンに戻すまでそのままです。",
      "**承認済みプラグインを自分でインストール：** 一般設定 › プラグイン に AniiLogs が承認したプラグインが表示されます。**インストール** でクリックひとつで追加でき、サイドバーに専用の場所ができ、同じ方法でアップデートされます。（開発者モードでは引き続き、プラグインフォルダーと、プラグインを完全にオフにするスイッチが追加されます。）",
      "**承認済みプラグインは作者がリリースするとすぐ更新：** AniiLogs がプラグインを一度承認すると、そのリポジトリの新しいリリースごとに名前の下へ **アップデートあり** と表示され、GitHub 自身によるファイルの指紋で確認されます。AniiLogs が取り下げたバージョンは、次のバージョンまで実行されません。",
      "**プラグインのアップデートは約 15 分以内に表示：** aLogs は 15 分ごとに確認します（最小化中やトレイにあるときも）。一般設定 › プラグイン やプラグインのページを開いたときにも確認します。",
      "**各プラグインのバージョンがひと目でわかる：** サイドバーのプラグイン名の下に表示されます（「v1.0.2」）。アップデートがあるときは、その場所にアップデートの通知が表示されます。",
      "**サイドバーの aLogs の名前の横にバージョンを表示：** 「v0.1.40」、ベータ版ではベータ番号つきで琥珀色（「v0.1.40 B14」）。",
      "**情報 › アップデートを確認 で、すべてのプラグインも確認するように：** プラグインのアップデートも aLogs 本体と同時に名前の下へ表示されます。",
      "**新しいプラグイン「Aniimo Outings」が aLogs に同梱され、オンになっています：** Aniimo がお出かけから戻ったときの報酬画面を読み取り、持ち帰ったものをドロップ表のために AniiLogs へ送ります。サイドバーには表示されません。不要なら 一般設定 › プラグイン でオフにしてください。オフのままになります。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**Aniimo シーズン2 アップデート（12月10日）に対応：** 新しいボスと変更されたボスをメーターとランキングが認識し、Interlink の週は1月18日まで、Sanctum Helper は新しい Sanctum 配置のマップを持っています。",
      "**Sanctumのマップをすぐ表示するためのヒント：** ゲームの 設定 › 表示設定 › ベイクGI がオフのとき、Sanctum Helperのページでオンにするよう提案します。ゲームが読み込むSanctumを知らせるので、Sanctum Helperはミニマップの認識を待たずにすぐマップを表示します。",
      "**Sanctum Helperが似たSanctumをより確実に見分けるように：** ミニマップ上で2つのレイアウトが似て見える場合、マップが異なる部分を比べ、探索した範囲に2つとも当てはまる間は推測せずに待ちます。",
      "**「問題を報告」で、ゲームがエリアを読み込んだ行をゲーム自身のログから送信するように：** 誤って判別されたSanctumを、ゲームが読み込んだものと照らし合わせられます。",
      "**aLogsが画面をキャプチャし終えたらすぐに操作が戻るように：** タマゴ争奪、協力バトル、ホログラフィ訓練で、aLogsが操作を止めるのは画面を読み取ってスクリーンショットを保存するまでです。送信はバックグラウンドで行います。タマゴ争奪のランキング画面では最長15秒で操作が戻り、画面はその後も読み取って送信します。",
      "**aLogsが表示するものはすべてあなたの言語に：** AniiLogsサーバーからのメッセージ（サインイン、プロフィール写真、問題を報告、ダッシュボードのリーダーボードの行）、Sanctum Helperのマップのラベル、コンパスとキーの名前、プラグインの説明、インストーラーの言語選択画面も含みます。",
      "**12月11日のゲームアップデート（ビルド 4168523）に対応：** 名前が変わったボス（Alpha Thunderstorm Turbo、Alpha Jartillary）とゲームに追加された新しい名前を 13 言語すべてで認識し、メーターとランキングでゲームと同じ名前で表示します。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**Sanctum Helper の配置ブラウザがゲームを閉じていても全配置を表示：** Aniimo が起動していないと、どの配置も壊れた画像になっていました。",
      "**ヨーロッパサーバー：Sanctum Helper がタマゴ争奪のプレイを認識するようになりました。**ヨーロッパサーバーはゲームサーバーの名前の付け方がアメリカやアジア太平洋と異なるため、aLogs はそこで対戦中であることを認識できていませんでした。",
      "**ゲームにログインする前に aLogs を起動していても、「キャラクターを紐付け」が動作するようになりました。** プロフィールを読み取っている間はアプリに表示されます。",
      "**タマゴ争奪の試合でクリップが再び送られるように：** 12月11日のゲームアップデート以降、一部のメーターが試合のクリップを送っていませんでした。",
      "**プラグイン：「今すぐ確認」が最初の確認のあとも再びクリックできるようになりました。**",
      "**ゲームを管理者として実行中にプラグインをアップデートしても、再起動するまで動かなくなることはなくなりました**（Sanctum Helper のマップが消えていました）。",
      "**ホログラフィ訓練：出口ゲートの隣で報酬の宝箱を開けても、入力が 8 秒間止められなくなりました。**",
      "**ホログラフィ訓練：シーズン2以降、回路画面がすべての回路を再び読み取るようになりました**（一部しか読み取れていませんでした）。",
      "**ホログラフィ訓練：aLogs が回路画面を読み取っている間、コントローラーの操作がゲームに届かなくなりました。**",
      "**Interlink の記録にチーム画面の画像が再び付くように。**（シーズン2からチーム画面のタイトルが変わったため）",
      "**ホログラフィ訓練：強化したコア回路（Final）が再び3回分として数えられ、** すべての回路を読み取れるように。"
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**サポートスキルの使用回数をカウント：** 協力バトルの戦闘で、サポートの3体のAniimoのコアスキルとあなたの必殺技を使った回数をaLogsが数え、プレイと一緒に送信します。",
      "**Player.logのフォルダーを開く：** ゲーム自体のログがあるフォルダーを開く、ダッシュボードのボタンです。",
      "**Ping表示、一般設定 › ネットワークに：** タブを開いている間、aLogsが数秒ごとにゲームサーバーへのPingを測り、ゲームが各エリアのサーバー（共有ワールド、自分のワールド、ダンジョン）への接続にかかった時間を表示します。",
      "**ゲーム上にPingを表示（ネットワーク › ゲーム上にPingを表示、初期設定でオン）：** 左下に、ゲームが右下にUIDを表示するのと同じ見た目で表示します。ネットワークタブには、サーバーのリージョンとPingを送っているサーバーも表示されます。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**ホログラフィ訓練のプレイに、各Aniimoのフォームが記録されるようになりました。** 勝利画面のカードから読み取ります。",
      "**協力バトルのリーダーボードに載るのはプレイだけに：** ゲームのメニューのベスト記録は自分のスコア記録に残り、Webサイトがあなたのアカウントでメニューのスコアを数える場合にのみ送信されます。",
      "**タマゴ争奪の試合中のPCへの負荷を軽減：** 画面が開いていない間、aLogsはBOSSバーと終了画面のタイトルが表示されるゲーム画面の上部だけを見て、そのタイトルを1秒に数回読み取ります。以前は確認のたびにウィンドウ全体をコピーし、毎回すべてのテキスト欄を読み取っていました。終了画面は表示された瞬間に保持され、その後読み取って送信されるのは変わりません。",
      "**タマゴ争奪のプレイ中、Sanctum HelperのPCへの負荷を軽減：** ミニマップを見る回数は1秒に30回（以前は60回）、マップの描画は1秒に最大30回（以前は60回）になり、現在地の計算にかかる時間はマップによって以前の4分の1から半分強に減りました（1秒に約15回なのは変わりません）。矢印、カメラの視野、マップは1/30秒刻みで動きます。",
      "**パフォーマンスのオプション「移動中の隅のマップの再描画」を削除：** 効果がなく、どちらの選択肢でもマップの描画は同じでした。",
      "**タマゴ争奪：撤退できた試合は、ダッシュボードにゲーム自体の言葉で「撤退成功」と表示されます。** （以前は「逃走」と表示していました。）"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**チーム画面の後ろでキャラクターが動いていても、リーダーの今期の特別提供を読み取れるように。** 席が変わった後も読み直します。",
      "**100万以上のタマゴ争奪の収穫（最大999,999,999）を読み取れるように：** 7桁の収穫は最後の1桁が切れていたため、試合が収穫なしで送信され、収穫のボードに表示されませんでした。",
      "**ホログラフィ訓練：MVPがチームから漏れることがなくなりました。** 別のAniimoとよく似ていても、MVPのカードを訓練詳細画面のチームと照合します。"
     ]
    }
   ]
  }
 ],
 "ko": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**내 언어로 쓰는 aLogs:** 앱 자체, 게임 위에 표시하는 모든 것, Sanctum Helper의 지도와 알림, 트레이, 업데이트 창, 설치 프로그램, 그리고 이 패치 노트까지 게임의 13개 언어를 모두 지원합니다. **게임 언어 사용**(일반 설정 › 일반, 기본값 켜짐)은 Aniimo에서 선택한 언어를 따르며, 게임에서 언어를 바꾸면 함께 바뀝니다. 끄면 언어를 직접 고를 수 있습니다. 로그인한 상태라면 그것이 AniiLogs 계정의 언어가 되며 웹사이트의 언어와 같으므로, 어느 쪽에서 바꾸든 둘 다 바뀝니다. 게임 속 이름은 해당 언어의 게임 표기를 따릅니다.",
      "**모든 언어로 게임 화면 읽기:** Aniimo를 13개 언어 중 어느 언어로 설정해도 aLogs가 그 언어 그대로 화면(보스 바, 결과 화면, 전투 데이터, 홀로그램 훈련, 알 쟁탈, 프로필)을 게임 자체의 단어로 읽습니다. 어떤 언어로 플레이하든 플레이가 기록되고 전송됩니다. 설치할 것은 없습니다. Windows에 그 언어의 문자 인식이 없으면(태국어, 또는 Windows OCR이 없는 중국어·일본어·한국어·러시아어) aLogs에 내장된 문자 인식으로 읽습니다. 플레이어 이름도 이제 중국어, 일본어, 태국어 문자로 읽습니다.",
      "**게임이 관리자 권한으로 실행 중이면** 대시보드와 Sanctum Helper 페이지에서 알려 줍니다. 이때 Windows가 Sanctum Helper의 누르고 있기 키와 컨트롤러 버튼, aLogs의 자동 입력이 게임에 닿지 못하게 막습니다. 게임을 일반 권한으로 실행하거나 **aLogs가 게임을 조작할 수 있게 하기**를 누르세요. Windows 관리자 권한 요청을 한 번 승인하면 게임을 닫을 때까지 미터와 Sanctum Helper가 관리자 권한으로 실행됩니다(aLogs 창은 그렇지 않습니다).",
      "**일반 설정 › 계정:** AniiLogs 계정을 한곳에서: 로그인과 로그아웃, 연결된 캐릭터, 내 프로필을 볼 수 있는 사람(공개, 사용자 지정, 비공개), 사이트에 표시되는 이름, 내 플레이를 볼 수 있는 사람, 표시 이름이나 검색 엔진으로 찾을 수 있는지, 온라인 상태 표시. 계정에 저장되므로 웹사이트의 프로필 편집과 aLogs가 항상 같습니다. (전에는 리더보드 › 계정과 웹사이트에만 있었습니다.)",
      "**Beta Menu › Formulas** (테스터): 공식 가이드 중 아직 게임에서 확인해야 하는 항목을 하나씩 카드로 보여 줍니다. 어떤 Aniimo의 어떤 스킬이 효과를 일으키는지, 무엇을 해 볼지, 답변 칸과 댓글 칸이 있습니다. 모두의 답변이 바로 표시되어 남은 테스트를 알 수 있습니다.",
      "**다른 사람이 만든 플러그인:** 이제 aLogs 밖에서 만든 플러그인도 AniiLogs가 검토하고 서명하면 설치할 수 있습니다. 각각 사이드바에 자체 스위치와 페이지가 있는 자리가 생기고, 승인된 새 버전이 나오면 이름 아래에 **업데이트 있음**이 표시됩니다. 한 번 클릭하면 aLogs를 다시 시작하지 않고 설치됩니다. 목록은 일반 설정 › 플러그인에 있습니다. 첫 플러그인은 Sanctum Helper입니다. 새 Sanctum 지도를 포함한 업데이트가 이제 aLogs 업데이트와 별도로 올 수 있습니다.",
      "**플러그인 제작자를 위한 개발자 모드:** aLogs를 `--dev-plugins`로 시작하면 `%LOCALAPPDATA%\\aLogs\\plugins-dev`에 있는 서명되지 않은 자신의 플러그인도 실행할 수 있습니다. 켜져 있다는 배너가 표시되며, aLogs를 다시 일반적으로 시작할 때까지 순위표에는 아무것도 전송되지 않습니다.",
      "**Sanctum Helper가 스스로 업데이트됩니다:** 이제 자체 릴리스(github.com/AniiLogs/SanctumHelper)에서 오며, 다른 플러그인처럼 aLogs의 플러그인 폴더에 있습니다. AniiLogs가 새 릴리스를 승인하면 이름 아래에 **업데이트 있음**이 표시됩니다.",
      "**개발자 모드에 일반 설정 › 플러그인 추가:** `--dev-plugins`로 플러그인 폴더를 열고, 어떤 플러그인이든 다시 켤 때까지 완전히 끌 수 있습니다(사이드바 자리도, 게임 위 표시도 없음).",
      "**승인된 플러그인을 직접 설치:** 일반 설정 › 플러그인에 AniiLogs가 승인한 플러그인이 표시됩니다. **설치**를 한 번 누르면 추가되며, 사이드바에 자기 자리가 생기고 같은 방식으로 업데이트됩니다. (개발자 모드에서는 여전히 플러그인 폴더와 플러그인을 완전히 끄는 스위치가 추가됩니다.)",
      "**승인된 플러그인은 제작자가 릴리스하면 바로 업데이트:** AniiLogs가 플러그인을 한 번 승인하면, 자체 저장소의 새 릴리스마다 이름 아래에 **업데이트 있음**이 표시되며 GitHub가 제공하는 파일 지문으로 확인됩니다. AniiLogs가 철회한 버전은 다음 버전이 나올 때까지 실행되지 않습니다.",
      "**플러그인 업데이트가 약 15분 안에 표시됩니다:** aLogs는 최소화되었거나 트레이에 있을 때도 15분마다 확인하며, 일반 설정 › 플러그인이나 플러그인 페이지를 열 때마다 확인합니다.",
      "**각 플러그인의 버전을 한눈에:** 사이드바의 플러그인 이름 아래에 표시됩니다(\"v1.0.2\"). 업데이트가 있으면 그 자리에 업데이트 알림이 표시됩니다.",
      "**사이드바의 aLogs 이름 옆에 버전 표시:** \"v0.1.40\", 베타에서는 베타 번호와 함께 호박색으로 표시됩니다(\"v0.1.40 B14\").",
      "**정보 › 업데이트 확인이 모든 플러그인도 확인합니다.** 플러그인 업데이트가 aLogs 업데이트와 동시에 이름 아래에 표시됩니다.",
      "**새 플러그인 Aniimo Outings가 aLogs와 함께 설치되고 켜져 있습니다:** Aniimo가 외출에서 돌아올 때 보상 화면을 읽고, 가져온 것을 드롭 표를 위해 AniiLogs로 보냅니다. 사이드바에는 표시되지 않습니다. 원하지 않으면 일반 설정 › 플러그인에서 끄세요. 꺼진 상태로 유지됩니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**Aniimo 시즌 2 업데이트(12월 10일) 대응:** 미터와 순위표가 새 보스와 바뀐 보스를 알고, Interlink 주간은 1월 18일까지 이어지며, Sanctum Helper에 새 Sanctum 배치의 지도가 있습니다.",
      "**Sanctum 지도를 바로 보기 위한 팁:** 게임의 설정 › 표시 설정 › 베이크된 전역 조명이 꺼져 있으면 Sanctum Helper 페이지에서 켜도록 권합니다. 그러면 게임이 불러오는 Sanctum을 알려 주어, Sanctum Helper가 미니맵을 알아볼 때까지 기다리지 않고 바로 지도를 보여 줍니다.",
      "**Sanctum Helper가 비슷한 Sanctum을 더 안전하게 구별합니다:** 미니맵에서 두 배치가 비슷해 보이면 지도가 다른 부분을 비교하고, 탐색한 곳에 두 배치가 모두 맞는 동안에는 추측하지 않고 기다립니다.",
      "**문제 신고에 게임이 지역을 불러온 줄이 게임 자체 로그에서 함께 전송됩니다:** 잘못 인식된 Sanctum을 게임이 불러온 것과 비교할 수 있습니다.",
      "**aLogs가 화면을 캡처하는 즉시 조작이 돌아옵니다:** 알 쟁탈, 협동전, 홀로그램 훈련에서 aLogs는 화면을 읽고 스크린샷을 저장할 때까지만 조작을 붙잡으며, 전송은 백그라운드에서 이루어집니다. 알 쟁탈 랭킹 화면에서는 최대 15초 후 조작이 돌아오고, 화면은 그래도 읽혀서 전송됩니다.",
      "**aLogs가 보여 주는 모든 것이 이제 내 언어로:** AniiLogs 서버의 메시지(로그인, 프로필 사진, 문제 신고, 대시보드의 리더보드 줄), Sanctum Helper의 지도 라벨, 나침반과 키 이름, 플러그인 설명, 설치 프로그램의 언어 선택 창까지 포함합니다.",
      "**12월 11일 게임 업데이트(빌드 4168523) 반영:** 이름이 바뀐 보스(Alpha Thunderstorm Turbo, Alpha Jartillary)와 게임에 추가된 새 이름을 13개 언어 모두에서 인식하므로, 미터와 순위표가 게임과 똑같이 표시합니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**Sanctum Helper 배치 브라우저가 게임이 꺼져 있어도 모든 배치를 표시:** Aniimo가 실행 중이 아니면 모든 배치가 깨진 그림으로 보였습니다.",
      "**유럽 서버: Sanctum Helper가 알 쟁탈 플레이를 인식합니다.** 유럽 서버는 게임 서버 이름을 아메리카 및 아시아 태평양과 다르게 붙이기 때문에, aLogs는 그곳에서 매치 중이라는 것을 알지 못했습니다.",
      "**게임에 로그인하기 전에 aLogs를 시작해도 캐릭터 연결이 작동합니다.** 프로필을 읽는 중일 때 앱에 표시됩니다.",
      "**알 쟁탈 경기가 다시 클립을 보냅니다:** 12월 11일 게임 업데이트 이후 일부 미터가 경기 클립을 보내지 않았습니다.",
      "**플러그인: \"지금 확인\"을 첫 확인 후에도 다시 누를 수 있습니다.**",
      "**게임을 관리자 권한으로 실행하는 중에 플러그인을 업데이트해도 다시 시작할 때까지 고장 나지 않습니다** (Sanctum Helper의 지도가 사라졌었습니다).",
      "**홀로그램 훈련: 출구 게이트 옆에서 보상 상자를 열어도 더 이상 입력이 8초 동안 막히지 않습니다.**",
      "**홀로그램 훈련: 시즌 2 이후 회로 화면이 다시 모든 회로를 읽습니다** (일부만 읽고 있었습니다).",
      "**홀로그램 훈련: aLogs가 회로 화면을 읽는 동안 컨트롤러 입력이 더 이상 게임에 전달되지 않습니다.**",
      "**Interlink 기록에 편성 화면 사진이 다시 함께 갑니다.** (시즌 2부터 편성 화면의 제목이 바뀌었습니다.)",
      "**홀로그램 훈련: 강화된 코어 회로(Final)가 다시 3번의 선택으로 계산되어,** 모든 회로를 읽습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**서포트 스킬 사용 횟수 집계:** aLogs가 협동전 전투에서 서포터 Aniimo 3마리의 핵심 스킬과 내 궁극기를 몇 번 사용했는지 세어 플레이와 함께 전송합니다.",
      "**Player.log 폴더 열기:** 게임 자체 로그가 있는 폴더를 여는 대시보드의 버튼입니다.",
      "**내 핑, 일반 설정 › 네트워크에서:** 탭이 열려 있는 동안 aLogs가 몇 초마다 게임 서버까지의 핑을 측정하고, 게임이 각 지역의 서버(공유 월드, 내 월드, 던전)에 연결하는 데 걸린 시간을 보여 줍니다.",
      "**게임 화면에 내 핑 표시(네트워크 › 게임 화면에 핑 표시, 기본값 켜짐):** 게임이 오른쪽 아래에 UID를 표시하는 것과 같은 모습으로 왼쪽 아래에 표시합니다. 네트워크 탭에는 서버 지역과 핑을 보내는 서버도 표시됩니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**홀로그램 훈련 플레이에 각 Aniimo의 형태가 기록됩니다.** 승리 화면의 카드에서 읽습니다.",
      "**협동전 리더보드에는 플레이만 올라갑니다:** 게임 메뉴의 최고 기록은 내 점수 기록에 남고, 웹사이트가 내 계정에 대해 메뉴 점수를 집계할 때만 전송됩니다.",
      "**알 쟁탈 매치 중 PC 부담 감소:** 화면이 떠 있지 않을 때 aLogs는 보스 HP 바와 종료 화면의 제목이 나타나는 게임 화면 위쪽만 보고, 그 제목을 1초에 몇 번 읽습니다. 예전에는 볼 때마다 창 전체를 복사하고 매번 모든 텍스트 칸을 읽었습니다. 종료 화면은 여전히 나타나는 순간 붙잡아 둔 뒤 읽어서 전송합니다.",
      "**알 쟁탈 플레이 중 Sanctum Helper의 PC 부담 감소:** 미니맵을 1초에 30번(이전 60번) 보고, 지도를 1초에 최대 30번(이전 60번) 그리며, 현재 위치를 계산하는 시간이 지도에 따라 이전의 4분의 1에서 절반 조금 넘는 정도로 줄었습니다(여전히 1초에 약 15번). 화살표, 카메라 시야, 지도는 1/30초 단위로 움직입니다.",
      "**성능 옵션 \"이동 중 모서리 지도 다시 그리기\" 삭제:** 아무 효과가 없었으며, 두 선택지 모두 지도를 똑같이 그렸습니다.",
      "**알 쟁탈: 탈출한 매치를 대시보드가 게임 자체의 표기인 \"탈출 성공\"으로 표시합니다.** (이전에는 \"도주\"로 표시했습니다.)"
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**편성 화면 뒤의 캐릭터가 움직여도 리더의 시즌 특별 제공을 읽습니다.** 자리가 바뀐 뒤에도 다시 읽습니다.",
      "**100만 이상의 알 쟁탈 수확(최대 999,999,999)을 읽습니다:** 7자리 수확은 마지막 자리가 잘려서, 매치가 수확 없이 전송되고 수확 보드에 표시되지 않았습니다.",
      "**홀로그램 훈련: MVP가 팀에서 빠지지 않습니다.** 다른 Aniimo와 많이 닮았더라도 MVP 카드를 훈련 상세 화면의 편성과 대조합니다."
     ]
    }
   ]
  }
 ],
 "pt-PT": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**O aLogs no seu idioma:** a aplicação, tudo o que mostra sobre o jogo, os mapas e avisos do Sanctum Helper, a área de notificação, as janelas de atualização, o instalador e estas notas de atualização, nos 13 idiomas do jogo. **Usar o idioma do jogo** (Definições gerais › Geral, ativado por predefinição) segue o idioma que escolheu no Aniimo, e muda com ele quando o altera lá. Desative-o para escolher um idioma; com sessão iniciada, esse é o idioma da sua conta AniiLogs, o mesmo do site, por isso alterá-lo num dos dois altera ambos. Os nomes próprios do jogo usam os termos do jogo nesse idioma.",
      "**Os ecrãs do jogo são lidos em todos os idiomas:** com o Aniimo em qualquer um dos seus 13 idiomas, o aLogs passa a ler os seus ecrãs (barra do chefe, ecrãs de resultados, Dados de batalha, Simulador de Holobatalha, Roubo dos Ovos, o seu Perfil) nesse idioma, com as próprias palavras do jogo, por isso as suas partidas são registadas e enviadas seja qual for o idioma em que joga. Nada para instalar: quando o Windows não tem reconhecimento de texto para o idioma (tailandês, ou chinês, japonês, coreano e russo sem o seu OCR do Windows), o aLogs lê-o com o seu próprio leitor de texto incorporado. Os nomes dos jogadores também passam a ser lidos em caracteres chineses, japoneses e tailandeses.",
      "**Quando o jogo está a ser executado como administrador,** o Painel e a página do Sanctum Helper indicam-no: o Windows impede então que a tecla de manter e o botão do comando do Sanctum Helper e os toques automáticos do aLogs cheguem ao jogo. Inicie o jogo normalmente ou prima **Deixar o aLogs chegar ao jogo**: após um pedido de administrador do Windows, o medidor e o Sanctum Helper são executados como administrador até o jogo fechar (a janela do aLogs nunca).",
      "**Definições gerais › Conta:** a tua conta AniiLogs num só sítio: iniciar e terminar sessão, a tua personagem ligada, quem pode ver o teu perfil (Público, Personalizado ou Privado), o nome com que o site te mostra, quem pode ver As minhas partidas, ser encontrado pelo nome de apresentação ou em motores de busca, e Mostrar o meu estado online. Ficam guardadas na tua conta, por isso Editar perfil no site e o aLogs coincidem sempre. (Antes estavam em Classificações › Conta e só no site.)",
      "**Beta Menu › Formulas** (testers): as verificações do guia de fórmulas que ainda precisam de ser testadas no jogo, um cartão cada: que habilidade de que Aniimo causa o efeito, o que experimentar, e uma caixa de resposta e outra de comentário. As respostas de todos aparecem logo, para veres o que falta testar.",
      "**Plug-ins feitos por outras pessoas:** o aLogs já pode instalar plug-ins criados fora do aLogs, depois de a AniiLogs os analisar e assinar. Cada um tem o seu lugar na barra lateral, com interruptor e página próprios, e quando sai uma versão aprovada mais recente aparece **Atualização disponível** por baixo do nome: um clique instala-a, sem reiniciar o aLogs. Definições gerais › Plug-ins mostra a lista. O Sanctum Helper é o primeiro: as suas atualizações, incluindo novos mapas do Sanctum, já podem chegar sozinhas, entre atualizações do aLogs.",
      "**Modo de programador, para quem cria plug-ins:** arranca o aLogs com `--dev-plugins` para correres também o teu próprio plug-in não assinado a partir de `%LOCALAPPDATA%\\aLogs\\plugins-dev`. Uma faixa indica que está ligado, e nada é enviado para as classificações até o aLogs voltar a arrancar normalmente.",
      "**O Sanctum Helper atualiza-se sozinho:** agora vem das suas próprias versões (github.com/AniiLogs/SanctumHelper) e fica na pasta de plug-ins do aLogs, como todos os plug-ins. Quando a AniiLogs aprova uma versão nova, aparece **Atualização disponível** por baixo do nome.",
      "**O modo de programador acrescenta Definições gerais › Plug-ins:** com `--dev-plugins`, abre a pasta de plug-ins e desliga por completo qualquer plug-in (sem lugar na barra lateral, nada por cima do jogo) até o voltares a ligar.",
      "**Instala tu mesmo os plug-ins aprovados:** Definições gerais › Plug-ins mostra os plug-ins que a AniiLogs aprovou. **Instalar** acrescenta um com um clique; fica com o seu lugar na barra lateral e atualiza-se da mesma forma. (O modo de programador continua a acrescentar a pasta de plug-ins e os interruptores que desligam um plug-in por completo.)",
      "**Os plug-ins aprovados atualizam-se assim que os criadores publicam:** a AniiLogs aprova um plug-in uma vez, e cada nova versão no seu próprio repositório mostra **Atualização disponível** por baixo do nome, verificada com a impressão digital do ficheiro dada pelo GitHub. Uma versão que a AniiLogs retire deixa de correr até à seguinte.",
      "**As atualizações de plug-ins aparecem em cerca de 15 minutos:** o aLogs procura-as a cada 15 minutos, também minimizado ou na bandeja, e sempre que abres Definições gerais › Plug-ins ou a página de um plug-in.",
      "**A versão de cada plug-in num relance:** aparece por baixo do nome do plug-in na barra lateral («v1.0.2»). Quando há uma atualização, o aviso de atualização ocupa o seu lugar.",
      "**A versão do aLogs ao lado do nome na barra lateral:** «v0.1.40», ou com o número da beta em âmbar numa beta («v0.1.40 B14»).",
      "**Acerca › Procurar atualizações também verifica cada plug-in,** para que a atualização de um plug-in apareça por baixo do nome ao mesmo tempo que a do aLogs.",
      "**Aniimo Outings, um plug-in novo, vem com o aLogs e está ligado:** lê o ecrã de recompensas quando os teus Aniimo voltam de uma saída e envia o que trouxeram para o AniiLogs, para as tabelas de saque. Não tem lugar na barra lateral: se não o quiseres, desliga-o em Definições gerais › Plug-ins; fica desligado."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**Pronto para a atualização da Temporada 2 de Aniimo (10 dez.):** o medidor e as classificações conhecem os chefes novos e alterados, as semanas de Interlink vão até 18 de janeiro e o Sanctum Helper tem mapas das novas disposições de Sanctum.",
      "**Uma dica para mapas de Sanctum imediatos:** com Configurações › Vídeo › Iluminação Global Pré-calculada desligada no jogo, a página do Sanctum Helper sugere ligá-la. O jogo passa a indicar que Sanctum carrega, e o Sanctum Helper mostra logo o seu mapa em vez de esperar até reconhecer o seu minimapa.",
      "**O Sanctum Helper distingue com mais segurança Sanctums parecidos:** quando dois esquemas parecem iguais no seu minimapa, compara as partes em que os mapas diferem, e espera em vez de adivinhar enquanto ambos ainda corresponderem ao que explorou.",
      "**Comunicar um problema envia as linhas em que o jogo carrega as suas áreas,** do próprio registo do jogo, para que um Sanctum mal identificado possa ser comparado com o que o jogo carregou.",
      "**Os seus controlos voltam assim que o aLogs captura o ecrã:** no Roubo dos Ovos, na Interligação e no Simulador de Holobatalha, o aLogs retém os seus controlos só até o ecrã ser lido e as capturas de ecrã guardadas; o envio é feito em segundo plano. No ecrã de ranque do Roubo dos Ovos, voltam após 15 s no máximo, e o ecrã continua a ser lido e enviado.",
      "**Tudo o que o aLogs mostra está agora no seu idioma,** incluindo as mensagens do servidor do AniiLogs (início de sessão, fotos do perfil, Comunicar um problema, a linha das classificações no Painel), as etiquetas do mapa, a bússola e os nomes das teclas do Sanctum Helper, as descrições dos plug-ins e a janela de idioma do instalador.",
      "**Atualizado com a atualização do jogo de 11 de dez. (build 4168523):** os chefes renomeados (Alpha Thunderstorm Turbo, Alpha Jartillary) e os nomes novos que o jogo acrescentou são conhecidos nas 13 línguas, por isso o medidor e as classificações mostram-nos como o jogo."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**O navegador de disposições do Sanctum Helper mostra todas com o jogo fechado:** sem o Aniimo aberto, mostrava uma imagem partida em cada uma.",
      "**Servidor da Europa: o Sanctum Helper vê as suas partidas do Roubo dos Ovos.** O servidor da Europa dá nomes aos servidores de jogo de forma diferente das Américas e da Ásia-Pacífico, por isso o aLogs nunca sabia que estava numa partida lá.",
      "**Associar personagem funciona mesmo que o aLogs tenha arrancado antes de entrares no jogo,** e a app mostra quando o teu Perfil está a ser lido.",
      "**As partidas do Roubo dos Ovos voltam a enviar os clips:** desde a atualização do jogo de 11 de dez., alguns medidores não enviavam clips com uma partida.",
      "**Plug-ins: \"Verificar agora\" volta a poder ser clicado depois da primeira verificação.**",
      "**Atualizar um plug-in enquanto o jogo corre como administrador já não o estraga até reiniciar** (o Sanctum Helper perdia o mapa).",
      "**Simulador: abrir um baú de recompensa junto ao portão de saída já não retém as tuas ações durante 8 segundos.**",
      "**Simulador: o ecrã de Engenhocas volta a ler todas as engenhocas desde a Temporada 2** (só lia algumas).",
      "**Simulador: o teu comando já não chega ao jogo enquanto o aLogs lê o ecrã de Engenhocas.**",
      "**As partidas de Interlink voltam a levar a imagem de Formação** (o ecrã de Formação tem um título novo desde a Temporada 2).",
      "**Simulador: uma Engenhoca de Núcleo melhorada (Final) volta a contar 3 escolhas,** por isso todas as engenhocas são lidas."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Os usos das habilidades dos seus Aniimo de apoio são contados:** o aLogs conta quantas vezes usa as Habilidades de Núcleo dos seus três Aniimo de apoio e o seu Supremo num combate da Interligação, e envia as contagens com a partida.",
      "**Abrir pasta do Player.log:** um botão no Painel que abre a pasta do registo do próprio jogo.",
      "**O seu ping, em Definições gerais › Rede:** o aLogs mede o seu ping para o servidor do jogo a cada poucos segundos enquanto o separador está aberto, e mostra quanto tempo o jogo demorou a ligar-se ao servidor próprio de cada zona (mundo partilhado, o seu próprio mundo, masmorras).",
      "**O seu ping no jogo (Rede › Mostrar o meu ping no jogo, ativado por predefinição):** no canto inferior esquerdo, desenhado como o jogo desenha o seu UID no canto inferior direito. O separador Rede indica também a região do servidor e os servidores que recebem o ping."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**As partidas do Simulador de Holobatalha indicam em que forma estava cada Aniimo,** lida a partir do seu cartão no ecrã de Vitória.",
      "**Só as partidas vão para as classificações da Interligação:** o seu melhor resultado do menu do jogo fica no seu próprio registo de pontuações, e só é enviado quando o site conta as pontuações do menu para a sua conta.",
      "**Mais leve para o seu PC durante uma partida do Roubo dos Ovos:** enquanto nenhum ecrã está aberto, o aLogs olha para o topo da imagem do jogo, onde aparecem a barra de um chefe e o título do ecrã final, e lê esse título algumas vezes por segundo. Antes, copiava a janela inteira a cada olhar e lia todas as caixas de texto de cada vez. O ecrã final continua a ser retido no momento em que aparece, e depois é lido e enviado.",
      "**O Sanctum Helper é mais leve para o seu PC numa partida do Roubo dos Ovos:** olha para o minimapa 30 vezes por segundo (antes 60) e desenha o seu mapa até 30 vezes por segundo (antes 60), e descobrir onde está demora entre um quarto e pouco mais de metade do tempo que demorava, consoante o mapa (continua a ser cerca de 15 vezes por segundo). A seta, o cone de visão e o mapa movem-se em passos de 1/30 s.",
      "**A opção de Desempenho \"Redesenhar o mapa de canto enquanto se move\" desapareceu:** não mudava nada, as duas escolhas desenhavam o mapa da mesma forma.",
      "**Roubo dos Ovos: o Painel indica \"extração\" numa partida de que saiu,** a palavra do próprio jogo (antes dizia \"fuga\")."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**A Oferta especial do líder é lida mesmo quando as personagens atrás do ecrã de Formação se movem,** e lida de novo depois de os lugares mudarem.",
      "**O saque do Roubo dos Ovos de um milhão ou mais é lido (até 999 999 999):** um saque de sete dígitos perdia o último dígito, por isso a partida era enviada sem o saque e não aparecia na classificação de saque.",
      "**Simulador de Holobatalha: o MVP nunca fica de fora da equipa,** mesmo quando outro Aniimo é muito parecido com ele: o cartão de MVP é comparado com a formação do ecrã de Detalhes do treino."
     ]
    }
   ]
  }
 ],
 "ru-RU": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**aLogs на вашем языке:** приложение, всё, что оно показывает поверх игры, карты и уведомления Sanctum Helper, значок в трее, окна обновления, установщик и эти примечания к обновлению — на всех 13 языках игры. **Использовать язык игры** (Общие настройки › Общие, включено по умолчанию) следует за языком, выбранным вами в Aniimo, и меняется вместе с ним, когда вы меняете его там. Выключите, чтобы выбрать язык самостоятельно; если вы вошли в аккаунт, это язык вашего аккаунта AniiLogs, тот же, что и на сайте, поэтому его изменение в одном месте меняет его в обоих. Игровые названия используют формулировки игры на этом языке.",
      "**Экраны игры читаются на любом языке:** если в Aniimo выбран любой из 13 языков, aLogs теперь читает её экраны (полоса босса, экраны результатов, «О бое», Голосимулятор боя, «Кража яиц», ваш профиль) на этом языке, по собственным словам игры, поэтому ваши забеги записываются и отправляются, на каком бы языке вы ни играли. Ничего устанавливать не нужно: если у Windows нет распознавания текста для этого языка (тайский, а также китайский, японский, корейский и русский без их OCR Windows), aLogs читает его своим встроенным распознаванием текста. Имена игроков теперь читаются и китайскими, японскими и тайскими буквами.",
      "**Если игра запущена от имени администратора,** панель и страница Sanctum Helper сообщают об этом: Windows тогда не пропускает к игре клавишу удержания и кнопку контроллера Sanctum Helper и автоматические нажатия aLogs. Запустите игру обычным образом или нажмите **Дать aLogs доступ к игре**: после одного запроса администратора Windows счетчик и Sanctum Helper работают от имени администратора, пока игра не закроется (окно aLogs — никогда).",
      "**Общие настройки › Учётная запись:** ваша учётная запись AniiLogs в одном месте: вход и выход, привязанный персонаж, кто видит ваш профиль (публичный, выборочный или закрытый), имя, под которым вас показывает сайт, кто видит «Мои забеги», можно ли найти вас по отображаемому имени или в поисковиках, и показ статуса в сети. Всё хранится в учётной записи, поэтому «Редактировать профиль» на сайте и aLogs всегда совпадают. (Раньше это было в Таблицы лидеров › Учётная запись и только на сайте.)",
      "**Beta Menu › Formulas** (для тестеров): проверки из гайда по формулам, которые ещё нужно испытать в игре, по карточке на каждую: какое умение какого Aniimo вызывает эффект, что попробовать, поле для ответа и для комментария. Ответы всех появляются сразу, так видно, что осталось проверить.",
      "**Плагины от других людей:** теперь aLogs может устанавливать плагины, созданные вне aLogs, после того как AniiLogs их проверит и подпишет. У каждого своё место на боковой панели со своим переключателем и страницей, а когда выходит новая одобренная версия, под названием появляется **Есть обновление**: один щелчок — и она установлена, без перезапуска aLogs. Список — в Общих настройках › Плагины. Первым стал Sanctum Helper: его обновления, включая новые карты Sanctum, теперь могут приходить сами, между обновлениями aLogs.",
      "**Режим разработчика для авторов плагинов:** запустите aLogs с `--dev-plugins`, чтобы также запускать свой неподписанный плагин из `%LOCALAPPDATA%\\aLogs\\plugins-dev`. Баннер показывает, что режим включён, и в рейтинги ничего не отправляется, пока aLogs снова не запущен в обычном режиме.",
      "**Sanctum Helper обновляется сам:** теперь он приходит из собственных релизов (github.com/AniiLogs/SanctumHelper) и лежит в папке плагинов aLogs, как любой плагин. Когда AniiLogs одобряет новый релиз, под его названием появляется **Есть обновление**.",
      "**В режиме разработчика появились Общие настройки › Плагины:** с `--dev-plugins` можно открыть папку плагинов и полностью отключить любой плагин (ни места на боковой панели, ни чего-либо поверх игры), пока не включите его снова.",
      "**Устанавливайте одобренные плагины сами:** в Общих настройках › Плагины перечислены плагины, одобренные AniiLogs. «Установить» добавляет плагин в один щелчок; у него появляется своё место на боковой панели, и обновляется он так же. (Режим разработчика по-прежнему добавляет папку плагинов и переключатели, полностью отключающие плагин.)",
      "**Одобренные плагины обновляются, как только авторы выпускают релиз:** AniiLogs одобряет плагин один раз, и каждый новый релиз в его собственном репозитории показывает **Есть обновление** под его названием, с проверкой по отпечатку файла от самого GitHub. Версия, отозванная AniiLogs, не запускается до следующей.",
      "**Обновления плагинов появляются примерно за 15 минут:** aLogs проверяет их каждые 15 минут, даже свёрнутый или в трее, а также при каждом открытии Общих настроек › Плагины или страницы плагина.",
      "**Версия каждого плагина видна сразу:** она показывается под названием плагина на боковой панели («v1.0.2»). Когда есть обновление, на её месте появляется уведомление об обновлении.",
      "**Версия aLogs рядом с его названием на боковой панели:** «v0.1.40», а в бета-версии — с номером беты янтарным цветом («v0.1.40 B14»).",
      "**«О программе › Проверить обновления» проверяет и все плагины,** поэтому обновление плагина появляется под его названием одновременно с обновлением aLogs.",
      "**Новый плагин Aniimo Outings входит в aLogs и включён:** он читает экран наград, когда ваши Aniimo возвращаются с прогулки, и отправляет принесённое в AniiLogs для таблиц добычи. В боковой панели его нет: если он вам не нужен, выключите его в разделе Общие настройки › Плагины — он останется выключенным."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**Готов к обновлению 2-го сезона Aniimo (10 дек.):** счётчик и таблицы лидеров знают новых и изменённых боссов, недели Interlink расписаны до 18 января, а у Sanctum Helper есть карты новых раскладок Sanctum.",
      "**Совет для мгновенных карт Sanctum:** если в игре выключено Настройки › Изображение › Предварительно рассчитанное глобальное освещение, страница Sanctum Helper предлагает его включить. Тогда игра сообщает, какой Sanctum загружает, и Sanctum Helper сразу показывает его карту, не дожидаясь, пока узнает вашу мини-карту.",
      "**Sanctum Helper надежнее различает похожие Sanctum:** когда две раскладки выглядят одинаково на вашей мини-карте, он сравнивает места, где их карты различаются, и ждет вместо догадки, пока обе еще подходят к тому, что вы исследовали.",
      "**«Сообщить о проблеме» отправляет строки, в которых игра загружает свои зоны,** из ее собственного журнала, чтобы неверно определенный Sanctum можно было сверить с тем, что загрузила игра.",
      "**Управление возвращается, как только aLogs захватил экран:** в «Краже яиц», командном бою и голосимуляторе боя aLogs удерживает управление только до тех пор, пока экран не прочитан и его скриншоты не сохранены; отправка идет в фоне. На экране ранга «Кражи яиц» управление возвращается не позже чем через 15 с, а экран все равно читается и отправляется.",
      "**Всё, что показывает aLogs, теперь на вашем языке,** включая сообщения сервера AniiLogs (вход, фото профиля, «Сообщить о проблеме», строка таблиц лидеров на Панели), подписи на карте, компас и названия клавиш Sanctum Helper, описания плагинов и окно выбора языка установщика.",
      "**С учётом обновления игры от 11 дек. (сборка 4168523):** переименованные боссы (Alpha Thunderstorm Turbo, Alpha Jartillary) и новые имена, добавленные игрой, известны на всех 13 языках, поэтому измеритель и рейтинги показывают их так же, как игра."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Обозреватель раскладок Sanctum Helper показывает все раскладки при закрытой игре:** без запущенной Aniimo вместо каждой была битая картинка.",
      "**Европейский сервер: Sanctum Helper видит ваши забеги в «Краже яиц».** Европейский сервер называет свои игровые серверы иначе, чем Америка и Азиатско-Тихоокеанский регион, поэтому aLogs не знал, что вы там в матче.",
      "**Привязка персонажа работает, даже если aLogs был запущен до входа в игру,** а приложение показывает, когда читается ваш профиль.",
      "**Матчи «Кражи яиц» снова отправляют клипы:** после обновления игры 11 дек. некоторые измерители не отправляли клипы с матчем.",
      "**Плагины: «Проверить сейчас» снова можно нажать после первой проверки.**",
      "**Обновление плагина, пока игра запущена от имени администратора, больше не ломает его до перезапуска** (Sanctum Helper терял карту).",
      "**Голосимулятор: открытие сундука с наградой рядом с выходными вратами больше не задерживает ваш ввод на 8 секунд.**",
      "**Голосимулятор: экран гаджетов снова читает все гаджеты после Сезона 2** (читалась только часть).",
      "**Голосимулятор: ваш контроллер больше не влияет на игру, пока aLogs читает экран гаджетов.**",
      "**Забеги Interlink снова отправляются с картинкой экрана группы** (с 2-го сезона у этого экрана новый заголовок).",
      "**Голосимулятор: улучшенный гаджет ядра (Final) снова считается за 3 выбора,** поэтому читаются все гаджеты."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Подсчёт использования навыков поддержки:** aLogs считает, сколько раз вы используете базовые навыки трёх ваших Aniimo поддержки и свой супернавык в командном бою, и отправляет эти данные вместе с забегом.",
      "**Открыть папку Player.log:** кнопка на Панели, которая открывает папку собственного журнала игры.",
      "**Ваш пинг (Общие настройки › Сеть):** aLogs измеряет ваш пинг до сервера игры каждые несколько секунд, пока открыта эта вкладка, и показывает, сколько времени игре понадобилось, чтобы подключиться к собственному серверу каждой локации (общий мир, ваш собственный мир, подземелья).",
      "**Ваш пинг в игре (Сеть › Показывать мой пинг в игре, включено по умолчанию):** внизу слева, в том же стиле, в каком игра показывает ваш UID внизу справа. Вкладка «Сеть» также называет регион сервера и серверы, которые пингуются."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**Забеги голосимулятора боя указывают, в какой форме был каждый Aniimo:** это читается с его карточки на экране «Победа».",
      "**В таблицы лидеров командного боя попадают только забеги:** ваш лучший результат из меню игры остаётся в вашем собственном журнале результатов и отправляется, только если сайт засчитывает результаты из меню для вашего аккаунта.",
      "**Меньше нагрузки на ПК во время матча «Кражи яиц»:** пока на экране ничего не открыто, aLogs смотрит на верхнюю часть картинки игры, где появляются полоса босса и заголовок финального экрана, и читает этот заголовок несколько раз в секунду. Раньше он при каждом взгляде копировал всё окно и каждый раз читал все текстовые поля. Финальный экран по-прежнему фиксируется в момент появления, затем читается и отправляется.",
      "**Sanctum Helper меньше нагружает ПК в забеге «Кражи яиц»:** он смотрит на мини-карту 30 раз в секунду (раньше 60) и рисует свою карту до 30 раз в секунду (раньше 60), а определение вашего местоположения занимает от четверти до чуть больше половины прежнего времени, в зависимости от карты (по-прежнему около 15 раз в секунду). Стрелка, конус обзора и карта движутся шагами по 1/30 с.",
      "**Убран параметр раздела «Производительность» «Перерисовка угловой карты во время движения»:** он ничего не менял, оба его варианта рисовали карту одинаково.",
      "**«Кража яиц»: на Панели матч, из которого вы выбрались, отмечен как \"extracted\",** как в самой игре («Успешная эвакуация»); раньше было \"escaped\"."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**«Особое предложение» лидера читается, даже когда персонажи за экраном группы двигаются,** и читается заново после смены мест.",
      "**Добыча «Кражи яиц» от миллиона и выше читается (до 999,999,999):** у семизначной добычи обрезалась последняя цифра, поэтому матч отправлялся без добычи и не появлялся в таблице добычи.",
      "**Голосимулятор боя: MVP больше никогда не выпадает из команды,** даже когда другой Aniimo очень на него похож: карточка MVP сопоставляется с группой с экрана «Детали тренировки»."
     ]
    }
   ]
  }
 ],
 "th-TH": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**aLogs ในภาษาของคุณ:** ตัวแอป ทุกอย่างที่แสดงบนเกม แผนที่และการแจ้งเตือนของ Sanctum Helper ไอคอนในถาดระบบ หน้าต่างอัปเดต ตัวติดตั้ง และบันทึกแพตช์นี้ มีครบทั้ง 13 ภาษาของเกม **ใช้ภาษาของเกม** (การตั้งค่าทั่วไป › ทั่วไป เปิดอยู่เป็นค่าเริ่มต้น) จะใช้ภาษาที่คุณเลือกไว้ใน Aniimo และเปลี่ยนตามเมื่อคุณเปลี่ยนภาษาในเกม ปิดตัวเลือกนี้เพื่อเลือกภาษาเอง เมื่อเข้าสู่ระบบอยู่ ภาษานั้นคือภาษาของบัญชี AniiLogs ของคุณ ซึ่งเป็นภาษาเดียวกับบนเว็บไซต์ การเปลี่ยนที่ใดที่หนึ่งจึงเปลี่ยนทั้งสองที่ ชื่อต่างๆ ของเกมใช้คำของเกมในภาษานั้น",
      "**อ่านหน้าจอของเกมได้ทุกภาษา:** เมื่อตั้ง Aniimo เป็นภาษาใดก็ได้จาก 13 ภาษา ตอนนี้ aLogs จะอ่านหน้าจอของเกม (แถบบอส หน้าจอผลลัพธ์ ข้อมูลการต่อสู้ จําลองศึกโฮโล ขโมยไข่ และโปรไฟล์ของคุณ) ในภาษานั้นด้วยคำของเกมเอง รอบการเล่นของคุณจึงถูกบันทึกและส่งไม่ว่าคุณจะเล่นภาษาใด ไม่ต้องติดตั้งอะไร: เมื่อ Windows ไม่มีการรู้จำข้อความสำหรับภาษานั้น (ภาษาไทย หรือจีน ญี่ปุ่น เกาหลี และรัสเซียที่ไม่มี OCR ของ Windows) aLogs จะอ่านด้วยตัวอ่านข้อความในตัวของมันเอง ตอนนี้ยังอ่านชื่อผู้เล่นที่เป็นตัวอักษรจีน ญี่ปุ่น และไทยได้ด้วย",
      "**เมื่อเกมทำงานในฐานะผู้ดูแลระบบ** แดชบอร์ดและหน้า Sanctum Helper จะแจ้งให้ทราบ เพราะ Windows จะกันปุ่มกดค้างและปุ่มคอนโทรลเลอร์ของ Sanctum Helper รวมถึงการกดอัตโนมัติของ aLogs ไม่ให้ถึงเกม ให้เปิดเกมตามปกติ หรือกด **ให้ aLogs เข้าถึงเกม** หลังอนุมัติคำขอผู้ดูแลระบบของ Windows หนึ่งครั้ง มิเตอร์และ Sanctum Helper จะทำงานในฐานะผู้ดูแลระบบจนกว่าเกมจะปิด (หน้าต่าง aLogs ไม่เคยเป็น)",
      "**การตั้งค่าทั่วไป › บัญชี:** บัญชี AniiLogs ของคุณในที่เดียว: ลงชื่อเข้าและออก ตัวละครที่เชื่อมไว้ ใครเห็นโปรไฟล์ของคุณได้ (สาธารณะ กำหนดเอง หรือส่วนตัว) ชื่อที่เว็บไซต์ใช้แสดงคุณ ใครเห็นรอบของฉันได้ การให้ค้นหาคุณด้วยชื่อที่แสดงหรือในเครื่องมือค้นหา และการแสดงสถานะออนไลน์ ทั้งหมดเก็บไว้กับบัญชีของคุณ แก้ไขโปรไฟล์บนเว็บไซต์กับ aLogs จึงตรงกันเสมอ (ก่อนหน้านี้อยู่ที่กระดานจัดอันดับ › บัญชี และบนเว็บไซต์เท่านั้น)",
      "**Beta Menu › Formulas** (ผู้ทดสอบ): รายการตรวจสอบจากคู่มือสูตรที่ยังต้องทดสอบในเกม รายการละการ์ด: สกิลไหนของ Aniimo ตัวไหนทำให้เกิดเอฟเฟกต์ ต้องลองอะไร พร้อมช่องคำตอบและช่องความคิดเห็น คำตอบของทุกคนขึ้นทันที จึงเห็นว่าเหลืออะไรต้องทดสอบ",
      "**ปลั๊กอินที่คนอื่นสร้าง:** ตอนนี้ aLogs ติดตั้งปลั๊กอินที่สร้างนอก aLogs ได้แล้ว เมื่อ AniiLogs ตรวจและลงลายเซ็นแล้ว แต่ละตัวจะมีที่ของตัวเองในแถบด้านข้างพร้อมสวิตช์และหน้าของตัวเอง และเมื่อมีเวอร์ชันใหม่ที่อนุมัติแล้ว จะแสดง **มีอัปเดต** ใต้ชื่อ คลิกครั้งเดียวเพื่อติดตั้งโดยไม่ต้องรีสตาร์ต aLogs ดูรายการได้ที่ การตั้งค่าทั่วไป › ปลั๊กอิน Sanctum Helper เป็นตัวแรก: อัปเดตของมัน รวมถึงแผนที่ Sanctum ใหม่ มาได้เองแล้ว ระหว่างอัปเดตของ aLogs",
      "**โหมดนักพัฒนา สำหรับผู้สร้างปลั๊กอิน:** เริ่ม aLogs ด้วย `--dev-plugins` เพื่อเรียกใช้ปลั๊กอินของคุณเองที่ไม่มีลายเซ็นจาก `%LOCALAPPDATA%\\aLogs\\plugins-dev` ได้ด้วย จะมีแถบแจ้งว่าเปิดอยู่ และจะไม่มีการส่งข้อมูลไปยังกระดานอันดับจนกว่า aLogs จะเริ่มแบบปกติอีกครั้ง",
      "**Sanctum Helper อัปเดตได้เอง:** ตอนนี้มาจากรีลีสของตัวเอง (github.com/AniiLogs/SanctumHelper) และอยู่ในโฟลเดอร์ปลั๊กอินของ aLogs เหมือนปลั๊กอินอื่น ๆ เมื่อ AniiLogs อนุมัติรีลีสใหม่ จะแสดง **มีอัปเดต** ใต้ชื่อ",
      "**โหมดนักพัฒนาเพิ่ม การตั้งค่าทั่วไป › ปลั๊กอิน:** ด้วย `--dev-plugins` คุณเปิดโฟลเดอร์ปลั๊กอิน และปิดปลั๊กอินใดก็ได้อย่างสมบูรณ์ (ไม่มีที่ในแถบด้านข้าง ไม่มีอะไรบนเกม) จนกว่าจะเปิดอีกครั้ง",
      "**ติดตั้งปลั๊กอินที่อนุมัติแล้วได้เอง:** การตั้งค่าทั่วไป › ปลั๊กอิน แสดงปลั๊กอินที่ AniiLogs อนุมัติแล้ว กด **ติดตั้ง** ครั้งเดียวเพื่อเพิ่ม จะมีที่ของตัวเองในแถบด้านข้างและอัปเดตด้วยวิธีเดียวกัน (โหมดนักพัฒนายังคงเพิ่มโฟลเดอร์ปลั๊กอินและสวิตช์ที่ปิดปลั๊กอินได้อย่างสมบูรณ์)",
      "**ปลั๊กอินที่อนุมัติแล้วอัปเดตทันทีที่ผู้สร้างออกรีลีส:** AniiLogs อนุมัติปลั๊กอินครั้งเดียว และทุกรีลีสใหม่ในรีโพของมันจะแสดง **มีอัปเดต** ใต้ชื่อ โดยตรวจสอบกับลายนิ้วมือไฟล์ของ GitHub เอง เวอร์ชันที่ AniiLogs ถอนจะหยุดทำงานจนกว่าจะมีเวอร์ชันถัดไป",
      "**อัปเดตปลั๊กอินแสดงภายในประมาณ 15 นาที:** aLogs ตรวจทุก 15 นาที แม้ย่อหน้าต่างหรืออยู่ในถาด และทุกครั้งที่คุณเปิด การตั้งค่าทั่วไป › ปลั๊กอิน หรือหน้าของปลั๊กอิน",
      "**ดูเวอร์ชันของปลั๊กอินแต่ละตัวได้ทันที:** แสดงใต้ชื่อปลั๊กอินในแถบด้านข้าง (\"v1.0.2\") เมื่อมีอัปเดต ข้อความแจ้งอัปเดตจะแสดงแทน",
      "**เวอร์ชันของ aLogs ข้างชื่อในแถบด้านข้าง:** \"v0.1.40\" หรือมีหมายเลขเบต้าเป็นสีอำพันในรุ่นเบต้า (\"v0.1.40 B14\")",
      "**เกี่ยวกับ › ตรวจหาอัปเดต ตรวจปลั๊กอินทุกตัวด้วย** อัปเดตของปลั๊กอินจึงแสดงใต้ชื่อพร้อมกับอัปเดตของ aLogs",
      "**Aniimo Outings ปลั๊กอินใหม่ มาพร้อมกับ aLogs และเปิดอยู่:** จะอ่านหน้าจอรางวัลเมื่อ Aniimo ของคุณกลับจากการออกไปเที่ยว แล้วส่งสิ่งที่พวกมันนำกลับมาให้ AniiLogs เพื่อทำตารางดรอป ไม่มีในแถบด้านข้าง หากไม่ต้องการ ให้ปิดได้ที่ การตั้งค่าทั่วไป › ปลั๊กอิน และจะปิดอยู่อย่างนั้น"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**พร้อมสำหรับอัปเดต Season 2 ของ Aniimo (10 ธ.ค.):** มิเตอร์และกระดานอันดับรู้จักบอสใหม่และบอสที่เปลี่ยนไป สัปดาห์ Interlink ต่อไปถึง 18 มกราคม และ Sanctum Helper มีแผนที่ของผัง Sanctum ใหม่",
      "**เคล็ดลับให้แผนที่ Sanctum ขึ้นทันที:** เมื่อปิด การตั้งค่า › การแสดงผล › แสงถาวรทั่วทั้งฉาก ไว้ในเกม หน้า Sanctum Helper จะแนะนำให้เปิด แล้วเกมจะบอกว่ากำลังโหลด Sanctum ใด Sanctum Helper จึงแสดงแผนที่ได้ทันทีโดยไม่ต้องรอจดจำมินิแมปของคุณ",
      "**Sanctum Helper แยก Sanctum ที่หน้าตาคล้ายกันได้ปลอดภัยขึ้น:** เมื่อสองเลย์เอาต์ดูเหมือนกันบนมินิแมปของคุณ จะเปรียบเทียบส่วนที่แผนที่ต่างกัน และรอแทนการเดาตราบที่ทั้งสองยังตรงกับส่วนที่คุณสำรวจแล้ว",
      "**รายงานปัญหาจะส่งบรรทัดที่เกมโหลดพื้นที่ต่าง ๆ** จากบันทึกของเกมเอง เพื่อให้ตรวจ Sanctum ที่ระบุผิดเทียบกับสิ่งที่เกมโหลดได้",
      "**คุณได้การควบคุมคืนทันทีที่ aLogs จับภาพหน้าจอเสร็จ:** ในขโมยไข่ อินเตอร์ลิงก์ และจำลองศึกโฮโล aLogs จะยึดการควบคุมไว้จนกว่าจะอ่านหน้าจอและเก็บภาพหน้าจอไว้เท่านั้น การส่งจะทำเบื้องหลัง บนหน้าจออันดับของขโมยไข่ การควบคุมจะกลับมาภายใน 15 วินาที และหน้าจอยังถูกอ่านและส่งตามปกติ",
      "**ทุกอย่างที่ aLogs แสดงเป็นภาษาของคุณแล้ว:** รวมถึงข้อความจากเซิร์ฟเวอร์ AniiLogs (การลงชื่อเข้าใช้ รูปโปรไฟล์ รายงานปัญหา บรรทัดกระดานจัดอันดับบนแดชบอร์ด) ป้ายบนแผนที่ เข็มทิศ และชื่อปุ่มของ Sanctum Helper คำอธิบายปลั๊กอิน และหน้าต่างเลือกภาษาของตัวติดตั้ง",
      "**อัปเดตตามแพตช์เกมวันที่ 11 ธ.ค. (บิลด์ 4168523):** บอสที่เปลี่ยนชื่อ (Alpha Thunderstorm Turbo, Alpha Jartillary) และชื่อใหม่ที่เกมเพิ่มเข้ามารองรับครบทั้ง 13 ภาษา มิเตอร์และกระดานอันดับจึงแสดงชื่อเหมือนในเกม"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**ตัวเรียกดูผังของ Sanctum Helper แสดงทุกผังแม้ปิดเกมอยู่:** ถ้าไม่ได้เปิด Aniimo ทุกผังจะแสดงเป็นภาพเสีย",
      "**เซิร์ฟเวอร์ยุโรป: Sanctum Helper เห็นรอบขโมยไข่ของคุณแล้ว** เซิร์ฟเวอร์ยุโรปตั้งชื่อเซิร์ฟเวอร์เกมต่างจากอเมริกาและเอเชียแปซิฟิก aLogs จึงไม่เคยรู้ว่าคุณอยู่ในแมตช์ที่นั่น",
      "**ลิงก์ตัวละครใช้งานได้แม้ aLogs เริ่มก่อนที่คุณจะล็อกอินเข้าเกม** และแอปจะแสดงเมื่อกำลังอ่านโปรไฟล์ของคุณ",
      "**รอบขโมยไข่ส่งคลิปได้อีกครั้ง:** ตั้งแต่อัปเดตเกมวันที่ 11 ธ.ค. มิเตอร์บางเครื่องไม่ส่งคลิปไปกับแมตช์",
      "**ปลั๊กอิน: \"ตรวจสอบตอนนี้\" กดได้อีกครั้งหลังการตรวจสอบครั้งแรก**",
      "**การอัปเดตปลั๊กอินขณะที่เกมทำงานในฐานะผู้ดูแลระบบจะไม่ทำให้ปลั๊กอินเสียจนกว่าจะรีสตาร์ทอีกต่อไป** (Sanctum Helper เคยไม่มีแผนที่)",
      "**จำลองศึกโฮโล: การเปิดหีบรางวัลข้างประตูทางออกจะไม่กักการกดปุ่มของคุณไว้ 8 วินาทีอีกต่อไป**",
      "**จำลองศึกโฮโล: หน้าจอกิซโมอ่านกิซโมได้ครบทุกชิ้นอีกครั้งหลังซีซัน 2** (ก่อนหน้านี้อ่านได้เพียงบางส่วน)",
      "**จำลองศึกโฮโล: คอนโทรลเลอร์ของคุณจะไม่ส่งถึงเกมอีกต่อไปขณะที่ aLogs อ่านหน้าจอกิซโม**",
      "**รอบ Interlink มีภาพหน้าจอปาร์ตี้แนบไปอีกครั้ง** (หน้าจอปาร์ตี้มีชื่อใหม่ตั้งแต่ซีซัน 2)",
      "**จำลองศึกโฮโล: กิซโมแกนที่อัปเกรดแล้ว (Final) นับเป็น 3 ครั้งที่เลือกอีกครั้ง** จึงอ่านกิซโมได้ครบทุกชิ้น"
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**นับการใช้สกิลของซัพพอร์ต:** aLogs นับว่าคุณใช้สกิลหลักของ Aniimo ซัพพอร์ตทั้งสามตัวและอัลติเมทของคุณกี่ครั้งในการต่อสู้อินเตอร์ลิงก์ แล้วส่งจำนวนนั้นไปพร้อมกับรอบนั้น",
      "**เปิดโฟลเดอร์ Player.log:** ปุ่มบนแดชบอร์ดที่เปิดโฟลเดอร์ล็อกของเกมเอง",
      "**ปิงของคุณ ใน การตั้งค่าทั่วไป › เครือข่าย:** aLogs วัดปิงของคุณไปยังเซิร์ฟเวอร์ของเกมทุกๆ ไม่กี่วินาทีขณะที่แท็บนี้เปิดอยู่ และแสดงว่าเกมใช้เวลานานเท่าไรในการเชื่อมต่อกับเซิร์ฟเวอร์ของแต่ละพื้นที่ (โลกที่ใช้ร่วมกัน โลกของคุณเอง ดันเจียน)",
      "**ปิงของคุณบนเกม (เครือข่าย › แสดงปิงของฉันบนเกม เปิดอยู่เป็นค่าเริ่มต้น):** มุมซ้ายล่าง แสดงแบบเดียวกับที่เกมแสดง UID ของคุณที่มุมขวาล่าง แท็บเครือข่ายยังบอกภูมิภาคของเซิร์ฟเวอร์และเซิร์ฟเวอร์ที่กำลังปิงด้วย"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**รอบจำลองศึกโฮโลบอกว่า Aniimo แต่ละตัวอยู่ในร่างไหน** อ่านจากการ์ดของมันบนหน้าจอชัยชนะ",
      "**เฉพาะรอบการเล่นเท่านั้นที่เข้าสู่กระดานจัดอันดับอินเตอร์ลิงก์:** คะแนนดีที่สุดของคุณจากเมนูของเกมจะอยู่ในบันทึกคะแนนของคุณเอง และจะถูกส่งเฉพาะเมื่อเว็บไซต์นับคะแนนจากเมนูสำหรับบัญชีของคุณ",
      "**เบาเครื่องขึ้นระหว่างแมตช์ขโมยไข่:** ขณะที่ไม่มีหน้าจอใดเปิดอยู่ aLogs จะดูเฉพาะส่วนบนของภาพเกม ที่ซึ่งแถบบอสและหัวข้อของหน้าจอจบเกมแสดงขึ้น และอ่านหัวข้อนั้นไม่กี่ครั้งต่อวินาที เดิมทีจะคัดลอกทั้งหน้าต่างทุกครั้งที่ดูและอ่านกล่องข้อความทุกกล่องทุกครั้ง หน้าจอจบเกมยังคงถูกเก็บไว้ทันทีที่แสดงขึ้น แล้วจึงอ่านและส่ง",
      "**Sanctum Helper เบาเครื่องขึ้นในรอบขโมยไข่:** ดูมินิแมพ 30 ครั้งต่อวินาที (เดิม 60) และวาดแผนที่ของตัวเองสูงสุด 30 ครั้งต่อวินาที (เดิม 60) และการหาตำแหน่งของคุณใช้เวลาเพียงหนึ่งในสี่ถึงเกินครึ่งเล็กน้อยของเวลาเดิม ขึ้นอยู่กับแผนที่ (ยังคงประมาณ 15 ครั้งต่อวินาที) ลูกศร กรวยมุมมอง และแผนที่ขยับเป็นขั้นละ 1/30 วินาที",
      "**นำตัวเลือกประสิทธิภาพ \"วาดแผนที่มุมจอใหม่ขณะเคลื่อนที่\" ออกแล้ว:** ตัวเลือกนี้ไม่ได้เปลี่ยนอะไรเลย ทั้งสองตัวเลือกวาดแผนที่แบบเดียวกัน",
      "**ขโมยไข่: แดชบอร์ดบอกว่าแมตช์ที่คุณออกมาได้เป็น \"extracted\"** ตามคำของเกม (ถอนกำลังสำเร็จ!) เดิมเขียนว่า \"escaped\""
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**ข้อเสนอพิเศษของหัวหน้าทีมถูกอ่านได้แม้ตัวละครด้านหลังหน้าจอปาร์ตี้จะขยับ** และจะอ่านใหม่หลังจากที่นั่งเปลี่ยน",
      "**อ่านของที่เก็บได้ในขโมยไข่ตั้งแต่หนึ่งล้านขึ้นไปได้แล้ว (สูงสุด 999,999,999):** ของที่เก็บได้แบบเจ็ดหลักเคยถูกตัดหลักสุดท้ายออก แมตช์จึงถูกส่งไปโดยไม่มีของที่เก็บได้และไม่แสดงบนกระดานของที่เก็บได้",
      "**จำลองศึกโฮโล: MVP จะไม่ถูกตัดออกจากทีมอีก** แม้ Aniimo ตัวอื่นจะดูคล้ายกันมาก: การ์ด MVP จะถูกจับคู่กับปาร์ตี้จากหน้าจอรายละเอียดการฝึกฝน"
     ]
    }
   ]
  }
 ],
 "vi-VN": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**aLogs bằng ngôn ngữ của bạn:** ứng dụng, mọi thứ nó hiển thị trên trò chơi, bản đồ và thông báo của Sanctum Helper, biểu tượng khay hệ thống, các cửa sổ cập nhật, trình cài đặt và các ghi chú cập nhật này, bằng cả 13 ngôn ngữ của trò chơi. **Dùng ngôn ngữ của trò chơi** (Cài đặt chung › Chung, bật theo mặc định) đi theo ngôn ngữ bạn đã chọn trong Aniimo, và thay đổi theo khi bạn đổi ngôn ngữ ở đó. Tắt mục này để tự chọn ngôn ngữ; khi đã đăng nhập, đó là ngôn ngữ của tài khoản AniiLogs của bạn, giống với ngôn ngữ của trang web, nên đổi ở một nơi sẽ đổi cả hai. Các tên trong trò chơi dùng đúng cách gọi của trò chơi trong ngôn ngữ đó.",
      "**Màn hình trò chơi được đọc ở mọi ngôn ngữ:** khi Aniimo đặt ở bất kỳ ngôn ngữ nào trong 13 ngôn ngữ của nó, aLogs giờ đọc các màn hình (thanh máu trùm, màn hình kết quả, Dữ Liệu Chiến Đấu, Mô Phỏng Chiến Đấu Holo, Trộm Trứng, Trang Cá Nhân của bạn) bằng chính ngôn ngữ đó, với từ ngữ của trò chơi, nên lượt chơi của bạn được ghi lại và gửi đi dù bạn chơi bằng ngôn ngữ nào. Không cần cài gì: khi Windows không có nhận dạng chữ cho ngôn ngữ đó (tiếng Thái, hoặc tiếng Trung, Nhật, Hàn và Nga khi chưa có OCR của Windows), aLogs đọc bằng bộ đọc chữ có sẵn của riêng nó. Tên người chơi giờ cũng được đọc bằng chữ Trung, Nhật và Thái.",
      "**Khi trò chơi chạy với quyền quản trị,** Bảng điều khiển và trang Sanctum Helper sẽ báo cho bạn: khi đó Windows không cho phím giữ và nút tay cầm của Sanctum Helper cùng các thao tác bấm tự động của aLogs tác động đến trò chơi. Hãy khởi động trò chơi bình thường, hoặc nhấn **Cho aLogs tác động đến trò chơi**: sau một lần Windows hỏi quyền quản trị, bộ đo và Sanctum Helper chạy với quyền quản trị cho đến khi trò chơi đóng (cửa sổ aLogs thì không bao giờ).",
      "**Cài đặt chung › Tài khoản:** tài khoản AniiLogs của bạn ở một nơi: đăng nhập và đăng xuất, nhân vật đã liên kết, ai có thể xem hồ sơ của bạn (Công khai, Tùy chỉnh hoặc Riêng tư), tên trang web dùng để hiển thị bạn, ai có thể xem Lượt của tôi, cho phép tìm bạn bằng tên hiển thị hay trên công cụ tìm kiếm, và Hiện trạng thái trực tuyến. Tất cả được lưu cùng tài khoản, nên Sửa hồ sơ trên trang web và aLogs luôn khớp nhau. (Trước đây nằm ở Bảng xếp hạng › Tài khoản và chỉ có trên trang web.)",
      "**Beta Menu › Formulas** (người thử nghiệm): các mục kiểm tra trong hướng dẫn công thức vẫn cần thử trong game, mỗi mục một thẻ: kỹ năng nào của Aniimo nào gây ra hiệu ứng, cần thử gì, cùng ô trả lời và ô bình luận. Câu trả lời của mọi người hiện ngay, nên bạn thấy còn gì cần thử.",
      "**Plug-in do người khác làm:** aLogs giờ có thể cài plug-in được làm bên ngoài aLogs, sau khi AniiLogs đã xem xét và ký. Mỗi plug-in có chỗ riêng ở thanh bên với công tắc và trang riêng, và khi có phiên bản mới đã duyệt, **Có bản cập nhật** hiện dưới tên: một cú nhấp để cài, không cần khởi động lại aLogs. Danh sách ở Cài đặt chung › Plug-in. Sanctum Helper là plug-in đầu tiên: các bản cập nhật của nó, kể cả bản đồ Sanctum mới, giờ có thể tự đến, giữa các lần cập nhật aLogs.",
      "**Chế độ nhà phát triển, cho người làm plug-in:** khởi động aLogs với `--dev-plugins` để chạy thêm plug-in chưa ký của riêng bạn từ `%LOCALAPPDATA%\\aLogs\\plugins-dev`. Một biểu ngữ cho biết chế độ đang bật, và không gửi gì lên bảng xếp hạng cho đến khi aLogs khởi động bình thường trở lại.",
      "**Sanctum Helper tự cập nhật:** giờ nó đến từ các bản phát hành riêng (github.com/AniiLogs/SanctumHelper) và nằm trong thư mục plug-in của aLogs như mọi plug-in. Khi AniiLogs duyệt bản phát hành mới, **Có bản cập nhật** hiện dưới tên của nó.",
      "**Chế độ nhà phát triển thêm Cài đặt chung › Plug-in:** với `--dev-plugins`, mở thư mục plug-in và tắt hẳn bất kỳ plug-in nào (không có chỗ ở thanh bên, không hiện gì trên game) cho đến khi bạn bật lại.",
      "**Tự cài plug-in đã duyệt:** Cài đặt chung › Plug-in liệt kê các plug-in AniiLogs đã duyệt. **Cài đặt** thêm một plug-in chỉ với một cú nhấp; nó có chỗ riêng ở thanh bên và cập nhật theo cùng cách. (Chế độ nhà phát triển vẫn thêm thư mục plug-in và các công tắc tắt hẳn một plug-in.)",
      "**Plug-in đã duyệt cập nhật ngay khi tác giả phát hành:** AniiLogs duyệt một plug-in một lần, và mỗi bản phát hành mới trong kho mã của nó sẽ hiện **Có bản cập nhật** dưới tên, được kiểm tra bằng dấu vân tay tệp do chính GitHub cung cấp. Phiên bản bị AniiLogs rút sẽ ngừng chạy cho đến bản tiếp theo.",
      "**Bản cập nhật plug-in xuất hiện trong khoảng 15 phút:** aLogs kiểm tra mỗi 15 phút, kể cả khi thu nhỏ hoặc ở khay hệ thống, và mỗi khi bạn mở Cài đặt chung › Plug-in hoặc trang của một plug-in.",
      "**Xem nhanh phiên bản của từng plug-in:** hiện dưới tên plug-in ở thanh bên (\"v1.0.2\"). Khi có bản cập nhật, thông báo cập nhật sẽ hiện thay vào đó.",
      "**Phiên bản aLogs cạnh tên ở thanh bên:** \"v0.1.40\", hoặc kèm số beta màu hổ phách trên bản beta (\"v0.1.40 B14\").",
      "**Giới thiệu › Kiểm tra cập nhật cũng kiểm tra mọi plug-in,** nên bản cập nhật của plug-in hiện dưới tên cùng lúc với của aLogs.",
      "**Aniimo Outings, một plug-in mới, đi kèm aLogs và được bật:** nó đọc màn hình phần thưởng khi Aniimo của bạn trở về từ chuyến đi chơi và gửi những gì chúng mang về cho AniiLogs để làm bảng rơi đồ. Nó không có mục ở thanh bên: nếu không muốn, hãy tắt nó trong Cài đặt chung › Plug-in; nó sẽ luôn tắt."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Sẵn sàng cho bản cập nhật Mùa 2 của Aniimo (10/12):** đồng hồ đo và bảng xếp hạng nhận biết các boss mới và đã thay đổi, các tuần Interlink kéo dài đến 18/1, và Sanctum Helper có bản đồ cho các bố cục Sanctum mới.",
      "**Mẹo để bản đồ Sanctum hiện ngay:** khi Cài Đặt › Hiển Thị › Chiếu Sáng Toàn Cục Tính Toán Trước trong trò chơi đang tắt, trang Sanctum Helper gợi ý bật nó. Khi đó trò chơi cho biết Sanctum đang tải, và Sanctum Helper hiện bản đồ ngay thay vì chờ nhận ra bản đồ nhỏ của bạn.",
      "**Sanctum Helper phân biệt các Sanctum trông giống nhau an toàn hơn:** khi hai bố cục trông giống nhau trên bản đồ nhỏ của bạn, nó so sánh những chỗ bản đồ của chúng khác nhau, và chờ thay vì đoán khi cả hai vẫn khớp với những gì bạn đã khám phá.",
      "**Báo cáo sự cố gửi kèm các dòng trò chơi tải khu vực** từ nhật ký của chính trò chơi, để một Sanctum bị nhận sai có thể được đối chiếu với những gì trò chơi đã tải.",
      "**Quyền điều khiển trở lại ngay khi aLogs ghi nhận xong màn hình:** trong Trộm Trứng, Liên Kết và Mô Phỏng Chiến Đấu Holo, aLogs chỉ giữ quyền điều khiển cho đến khi đọc màn hình và giữ lại ảnh chụp màn hình; việc gửi diễn ra ở chế độ nền. Trên màn hình Hạng của Trộm Trứng, quyền điều khiển trở lại sau tối đa 15 giây, và màn hình vẫn được đọc và gửi.",
      "**Mọi thứ aLogs hiển thị giờ đều bằng ngôn ngữ của bạn,** kể cả tin nhắn từ máy chủ AniiLogs (đăng nhập, ảnh hồ sơ, Báo cáo sự cố, dòng bảng xếp hạng trên Bảng điều khiển), nhãn bản đồ, la bàn và tên phím của Sanctum Helper, mô tả plug-in và hộp chọn ngôn ngữ của trình cài đặt.",
      "**Cập nhật theo bản cập nhật game ngày 11/12 (build 4168523):** các boss được đổi tên (Alpha Thunderstorm Turbo, Alpha Jartillary) và các tên mới mà game thêm vào đều được nhận biết ở cả 13 ngôn ngữ, nên đồng hồ đo và bảng xếp hạng hiển thị đúng như trong game."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Trình xem bố cục của Sanctum Helper hiện mọi bố cục khi đã đóng game:** khi Aniimo không chạy, bố cục nào cũng hiện ảnh lỗi.",
      "**Máy chủ Châu Âu: Sanctum Helper nhận ra các lượt Trộm Trứng của bạn.** Máy chủ Châu Âu đặt tên máy chủ trò chơi khác với Châu Mỹ và Châu Á - Thái Bình Dương, nên aLogs chưa bao giờ biết bạn đang ở trong trận tại đó.",
      "**Liên kết nhân vật hoạt động kể cả khi aLogs khởi động trước khi bạn đăng nhập game,** và ứng dụng cho biết khi đang đọc Hồ sơ của bạn.",
      "**Trận Trộm Trứng gửi lại clip:** từ bản cập nhật game ngày 11/12, một số đồng hồ đo không gửi clip kèm trận Trộm Trứng.",
      "**Plug-in: \"Kiểm tra ngay\" lại có thể nhấp sau lần kiểm tra đầu tiên.**",
      "**Cập nhật plug-in khi game đang chạy với quyền quản trị viên không còn làm nó hỏng cho đến khi khởi động lại** (Sanctum Helper bị mất bản đồ).",
      "**Mô Phỏng: mở rương phần thưởng cạnh cổng thoát không còn giữ thao tác của bạn trong 8 giây.**",
      "**Mô Phỏng: màn hình Gizmo lại đọc đủ mọi gizmo kể từ Mùa 2** (trước đó chỉ đọc được một phần).",
      "**Mô Phỏng: tay cầm của bạn không còn tác động vào game khi aLogs đang đọc màn hình Gizmo.**",
      "**Lượt Interlink lại có ảnh màn hình Đội Hình** (màn hình Đội Hình có tiêu đề mới từ Mùa 2).",
      "**Mô Phỏng: Gizmo Lõi đã nâng cấp (Final) lại được tính là 3 lượt chọn,** nên mọi gizmo đều được đọc."
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Số lần dùng kỹ năng hỗ trợ được đếm:** aLogs đếm số lần bạn dùng Kỹ Năng Cốt Lõi của ba Aniimo hỗ trợ và Tuyệt Kỹ của bạn trong một trận Liên Kết, rồi gửi các số đếm cùng với lượt chơi.",
      "**Mở thư mục Player.log:** một nút trên Bảng điều khiển để mở thư mục chứa nhật ký riêng của trò chơi.",
      "**Ping của bạn, trong Cài đặt chung › Mạng:** aLogs đo ping của bạn đến máy chủ trò chơi vài giây một lần khi thẻ này đang mở, và cho biết trò chơi mất bao lâu để kết nối đến máy chủ riêng của từng khu vực (thế giới chung, thế giới của riêng bạn, hầm ngục).",
      "**Ping của bạn trên trò chơi (Mạng › Hiện ping của tôi trên trò chơi, bật theo mặc định):** ở góc dưới bên trái, hiển thị giống cách trò chơi hiển thị UID của bạn ở góc dưới bên phải. Thẻ Mạng cũng cho biết khu vực máy chủ và các máy chủ đang được ping."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Lượt Mô Phỏng Chiến Đấu Holo cho biết mỗi Aniimo ở dạng nào,** đọc từ thẻ của nó trên màn hình Chiến Thắng.",
      "**Chỉ các lượt chơi mới được đưa lên bảng xếp hạng Liên Kết:** điểm cao nhất của bạn từ menu trò chơi được giữ trong nhật ký điểm của riêng bạn, và chỉ được gửi khi trang web tính điểm từ menu cho tài khoản của bạn.",
      "**Nhẹ hơn cho PC của bạn trong trận Trộm Trứng:** khi không có màn hình nào đang mở, aLogs chỉ nhìn phần trên của hình ảnh trò chơi, nơi thanh máu trùm và tiêu đề của màn hình kết thúc hiện ra, và đọc tiêu đề đó vài lần mỗi giây. Trước đây nó sao chép cả cửa sổ mỗi lần nhìn và đọc mọi ô chữ mỗi lần. Màn hình kết thúc vẫn được giữ lại ngay khi hiện ra, rồi được đọc và gửi đi.",
      "**Sanctum Helper nhẹ hơn cho PC của bạn trong lượt Trộm Trứng:** nó nhìn bản đồ nhỏ 30 lần mỗi giây (trước đây 60) và vẽ bản đồ của mình tối đa 30 lần mỗi giây (trước đây 60), và việc xác định vị trí của bạn chỉ mất từ một phần tư đến hơn một nửa một chút so với thời gian trước đây, tùy theo bản đồ (vẫn khoảng 15 lần mỗi giây). Mũi tên, hình nón tầm nhìn và bản đồ di chuyển theo từng bước 1/30 giây.",
      "**Đã bỏ tùy chọn Hiệu năng \"Vẽ lại bản đồ góc khi bạn di chuyển\":** nó không thay đổi gì cả, cả hai lựa chọn của nó đều vẽ bản đồ theo cùng một cách.",
      "**Trộm Trứng: Bảng điều khiển ghi trận mà bạn đã thoát ra được là \"extracted\",** đúng như cách gọi của trò chơi (Rút Lui Thành Công); trước đây ghi là \"escaped\"."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Ưu Đãi Đặc Biệt của trưởng nhóm được đọc ngay cả khi các nhân vật phía sau màn hình Đội Hình đang cử động,** và được đọc lại sau khi các vị trí thay đổi.",
      "**Chiến Lợi Phẩm Trộm Trứng từ một triệu trở lên được đọc đúng (tối đa 999,999,999):** Chiến Lợi Phẩm bảy chữ số từng bị cắt mất chữ số cuối, nên trận được gửi đi mà không có Chiến Lợi Phẩm và không hiện trên bảng Chiến Lợi Phẩm.",
      "**Mô Phỏng Chiến Đấu Holo: MVP không bao giờ bị bỏ sót khỏi đội nữa,** ngay cả khi một Aniimo khác trông rất giống nó: thẻ MVP được so khớp với đội hình từ màn hình Chi Tiết Huấn Luyện."
     ]
    }
   ]
  }
 ],
 "zh-CN": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**aLogs 支持你的语言：** 应用本身、它在游戏上显示的所有内容、Sanctum Helper 的地图和通知、托盘、更新窗口、安装程序以及这些更新说明，现已支持游戏的全部 13 种语言。**使用游戏语言**（常规设置 › 常规，默认开启）会跟随你在 Aniimo 中选择的语言，你在游戏中更改时它也会随之更改。关闭它即可自行选择语言；登录后，这就是你 AniiLogs 账号的语言，与网站的语言相同，因此在任意一处更改都会同时更改两者。游戏中的名称使用游戏在该语言下的用词。",
      "**游戏画面支持所有语言读取：** 无论 Aniimo 设置为 13 种语言中的哪一种，aLogs 现在都会用游戏自己的用词按该语言读取游戏画面（BOSS 血条、结算画面、战斗数据、全息训练、抢蛋、你的个人资料），无论你用哪种语言游玩，对局都会被记录并发送。无需安装任何东西：当 Windows 没有该语言的文字识别时（泰文，或未安装 Windows OCR 的中文、日文、韩文和俄文），aLogs 会用自带的文字识别读取。玩家名称现在也能以中文、日文和泰文字符读取。",
      "**游戏以管理员身份运行时，** 仪表盘和 Sanctum Helper 页面会提示：此时 Windows 会阻止 Sanctum Helper 的按住键和手柄按键以及 aLogs 的自动按键作用于游戏。请正常启动游戏，或点击 **让 aLogs 能操作游戏**：批准一次 Windows 管理员提示后，统计和 Sanctum Helper 会以管理员身份运行，直到游戏关闭（aLogs 窗口始终不会）。",
      "**常规设置 › 账号：** 你的 AniiLogs 账号设置集中在一处：登录和退出、已关联的角色、谁能查看你的个人主页（公开、自定义或私密）、网站显示你的名字、谁能查看我的对局、能否通过显示名称或搜索引擎找到你，以及显示我的在线状态。它们保存在你的账号中，因此网站的“编辑个人主页”与 aLogs 始终一致。（以前在排行榜 › 账号中，以及仅在网站上。）",
      "**Beta Menu › Formulas**（测试人员）：公式指南中仍需在游戏里验证的检查项，每项一张卡片：哪只 Aniimo 的哪个技能引发该效果、要尝试什么，以及回答框和评论框。所有人的回答会即时显示，方便看出还剩哪些要测试。",
      "**他人制作的插件：** aLogs 现在可以安装在 aLogs 之外制作、并经 AniiLogs 审核和签名的插件。每个插件在侧边栏都有自己的位置、开关和页面；有新的已批准版本时，名称下方会显示 **有可用更新**：点一下即可安装，无需重启 aLogs。列表在 常规设置 › 插件。Sanctum Helper 是第一个：它的更新（包括新的 Sanctum 地图）现在可以在 aLogs 更新之间单独到来。",
      "**面向插件作者的开发者模式：** 使用 `--dev-plugins` 启动 aLogs，即可同时运行 `%LOCALAPPDATA%\\aLogs\\plugins-dev` 中你自己的未签名插件。开启时会显示横幅，在 aLogs 再次正常启动之前，不会向排行榜发送任何内容。",
      "**Sanctum Helper 自行更新：** 它现在来自自己的发布版本（github.com/AniiLogs/SanctumHelper），并像所有插件一样放在 aLogs 的插件文件夹中。AniiLogs 批准新版本后，名称下方会显示 **有可用更新**。",
      "**开发者模式新增 常规设置 › 插件：** 使用 `--dev-plugins` 时，可以打开插件文件夹，并完全关闭任意插件（侧边栏没有位置，游戏上不显示任何内容），直到你重新打开它。",
      "**自己安装已批准的插件：** 常规设置 › 插件 会列出 AniiLogs 已批准的插件。点一下 **安装** 即可添加；它会在侧边栏有自己的位置，并以同样的方式更新。（开发者模式仍会额外提供插件文件夹和完全关闭插件的开关。）",
      "**已批准的插件在作者发布后即可更新：** AniiLogs 对插件批准一次后，其仓库中的每个新发布版本都会在名称下方显示 **有可用更新**，并用 GitHub 自己提供的文件指纹校验。被 AniiLogs 撤回的版本在下一个版本出现前不会运行。",
      "**插件更新约 15 分钟内即可看到：** aLogs 每 15 分钟检查一次（最小化或在托盘中也会），每次打开 常规设置 › 插件 或插件页面时也会检查。",
      "**一眼看到每个插件的版本：** 显示在侧边栏插件名称下方（“v1.0.2”）。有更新时，会改为显示更新提示。",
      "**侧边栏 aLogs 名称旁显示版本：** “v0.1.40”，测试版则以琥珀色附上测试版编号（“v0.1.40 B14”）。",
      "**关于 › 检查更新 也会检查所有插件，** 插件的更新会与 aLogs 本身的更新同时显示在其名称下方。",
      "**新插件 Aniimo Outings 随 aLogs 附带并默认开启：** 在你的 Aniimo 外出归来时读取奖励界面，并把它们带回的东西发送到 AniiLogs，用于掉落统计表。它不在侧边栏中显示；不需要的话，可在 常规设置 › 插件 中关闭，之后会一直保持关闭。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**已适配 Aniimo 第二赛季更新（12月10日）：** 伤害统计和排行榜已识别新增和改动的首领，Interlink 周次已排到1月18日，Sanctum Helper 有了新 Sanctum 布局的地图。",
      "**让 Sanctum 地图立刻显示的提示：** 游戏中的 设置 › 显示设置 › 烘焙全局光照 关闭时，Sanctum Helper 页面会建议开启。开启后游戏会说明正在加载哪个 Sanctum，Sanctum Helper 就能立刻显示它的地图，无需等待识别你的小地图。",
      "**Sanctum Helper 更稳妥地区分相似的 Sanctum：** 当两种布局在你的小地图上看起来相同时，它会比较两张地图不同的地方；只要两者仍都符合你已探索的部分，它就等待而不去猜测。",
      "**报告问题会附上游戏自己日志中加载区域的行，** 以便将识别错误的 Sanctum 与游戏实际加载的内容进行核对。",
      "**aLogs 截取完画面后立即交还控制：** 在抢蛋、全息协战和全息训练中，aLogs 只在读取画面并保存截图期间接管控制，发送在后台进行。在抢蛋的排名画面，控制最多 15 秒后交还，画面仍会被读取并发送。",
      "**aLogs 显示的所有内容现在都使用你的语言：** 包括来自 AniiLogs 服务器的消息（登录、个人资料照片、报告问题、仪表盘上的排行榜状态行）、Sanctum Helper 的地图标签、罗盘和按键名称、插件说明，以及安装程序的语言选择框。",
      "**已跟上 12 月 11 日的游戏更新（版本 4168523）：** 改名的首领（Alpha Thunderstorm Turbo、Alpha Jartillary）以及游戏新增的名称在全部 13 种语言中都能识别，计量器和排行榜会与游戏显示一致。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**Sanctum Helper 的布局浏览器在关闭游戏时也能显示所有布局：** 之前 Aniimo 未运行时，每个布局都显示为损坏的图片。",
      "**欧洲服务器：Sanctum Helper 能识别你的抢蛋对局了。**欧洲服务器给游戏服务器的命名方式与美洲和亚太不同，所以 aLogs 一直不知道你在那里正处于对局中。",
      "**即使 aLogs 在你登录游戏前就已启动，关联角色也能正常使用，** 并且应用会显示正在读取你的个人资料。",
      "**抢蛋对局重新发送片段：** 自 12 月 11 日游戏更新后，部分计量器没有随抢蛋对局发送片段。",
      "**插件：「立即检查」在第一次检查后可以再次点击。**",
      "**游戏以管理员身份运行时更新插件，不会再让插件在重启前一直无法正常工作**（Sanctum Helper 的地图会消失）。",
      "**全息训练：在出口门旁打开奖励宝箱时，不会再把你的操作扣住 8 秒。**",
      "**全息训练：第二赛季以来，回路界面重新能读取全部回路**（之前只读到一部分）。",
      "**全息训练：aLogs 读取回路界面时，你的手柄操作不会再传到游戏。**",
      "**Interlink 记录再次附带队伍界面图片。**（第 2 赛季起队伍界面的标题有所变化）",
      "**全息训练：升级后的核心回路（Final）重新计为 3 次选择，** 所有回路都能读取。"
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**统计你的辅助技能使用次数：** aLogs 会统计你在全息协战战斗中使用三只辅助 Aniimo 的核心技能以及你的终结技的次数，并随对局一起发送。",
      "**打开 Player.log 文件夹：** 仪表盘上的一个按钮，用于打开游戏自身日志所在的文件夹。",
      "**你的延迟，在常规设置 › 网络中：** 该页签打开时，aLogs 每隔几秒测量一次你到游戏服务器的延迟，并显示游戏连接到各区域自己的服务器所用的时间（共享世界、你自己的世界、副本）。",
      "**在游戏上显示你的延迟（网络 › 在游戏上显示我的延迟，默认开启）：** 显示在左下角，样式与游戏在右下角显示你的 UID 相同。网络页签还会列出服务器所在区域和正在测量延迟的服务器。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**全息训练对局会注明每只 Aniimo 所处的形态，** 从胜利画面上它的卡片读取。",
      "**只有对局会进入全息协战排行榜：** 你在游戏菜单中的最佳成绩保留在你自己的成绩记录中，只有当网站为你的账号计入菜单成绩时才会发送。",
      "**抢蛋对局中更省电脑资源：** 没有界面弹出时，aLogs 只查看游戏画面的顶部，也就是 BOSS 血条和结算画面标题出现的位置，并每秒读取该标题几次。以前它每次查看都会复制整个窗口，并且每次都读取所有文本框。结算画面一出现仍会立即保留，然后读取并发送。",
      "**Sanctum Helper 在抢蛋对局中更省电脑资源：** 它每秒查看小地图 30 次（之前为 60 次），每秒最多绘制地图 30 次（之前为 60 次），计算你所在位置所需的时间缩短为之前的四分之一到一半多一点，视地图而定（仍约每秒 15 次）。箭头、镜头视野锥和地图以 1/30 秒为步长移动。",
      "**性能选项“移动时重绘角落地图”已移除：** 它没有任何作用，两个选项绘制地图的方式完全相同。",
      "**抢蛋：仪表盘会将你撤离的对局显示为“撤离成功”，** 这是游戏自己的用词（之前显示为“逃脱”）。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**即使队伍界面后方的角色在移动，也能读取队长的本期特供，** 并在位置变化后重新读取。",
      "**可读取一百万及以上的抢蛋收获（最高 999,999,999）：** 七位数的收获会被截掉最后一位，导致对局发送时没有收获数据，也不会出现在收获排行榜上。",
      "**全息训练：MVP 不会再被排除在队伍之外，** 即使另一只 Aniimo 与它非常相似：MVP 卡片会与训练详情画面中的队伍进行比对。"
     ]
    }
   ]
  }
 ],
 "zh-TW": [
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**aLogs 支援你的語言：** 應用程式本身、它在遊戲上顯示的所有內容、Sanctum Helper 的地圖和通知、系統匣、更新視窗、安裝程式以及這些更新說明，現在支援遊戲的全部 13 種語言。**使用遊戲的語言**（一般設定 › 一般，預設開啟）會跟隨你在 Aniimo 中選擇的語言，你在遊戲中更改時它也會跟著改變。關閉它就能自行選擇語言；登入後，這就是你 AniiLogs 帳號的語言，與網站的語言相同，因此在任一處更改都會同時改變兩者。遊戲中的名稱使用遊戲在該語言下的用詞。",
      "**遊戲畫面支援所有語言讀取：** 無論 Aniimo 設定為 13 種語言中的哪一種，aLogs 現在都會用遊戲自己的用語依該語言讀取遊戲畫面（BOSS 血條、結算畫面、戰鬥資訊、全像訓練、搶蛋、你的個人資料），無論你用哪種語言遊玩，對局都會被記錄並傳送。不需要安裝任何東西：當 Windows 沒有該語言的文字辨識時（泰文，或未安裝 Windows OCR 的中文、日文、韓文和俄文），aLogs 會用內建的文字辨識讀取。玩家名稱現在也能以中文、日文和泰文字元讀取。",
      "**遊戲以系統管理員身分執行時，** 儀表板和 Sanctum Helper 頁面會提示：此時 Windows 會阻止 Sanctum Helper 的按住鍵和手把按鍵以及 aLogs 的自動按鍵作用於遊戲。請正常啟動遊戲，或按下 **讓 aLogs 能操作遊戲**：核准一次 Windows 系統管理員提示後，計量器和 Sanctum Helper 會以系統管理員身分執行，直到遊戲關閉（aLogs 視窗永遠不會）。",
      "**一般設定 › 帳號：** 你的 AniiLogs 帳號設定集中在一處：登入與登出、已連結的角色、誰能看到你的個人檔案（公開、自訂或私人）、網站顯示你的名字、誰能看到我的對局、能否透過顯示名稱或搜尋引擎找到你，以及顯示我的線上狀態。它們儲存在你的帳號中，因此網站的「編輯個人檔案」與 aLogs 永遠一致。（以前在排行榜 › 帳號中，以及只在網站上。）",
      "**Beta Menu › Formulas**（測試人員）：公式指南中仍需在遊戲裡驗證的檢查項目，每項一張卡片：哪隻 Aniimo 的哪個技能造成該效果、要嘗試什麼，以及回答欄與留言欄。所有人的回答會即時顯示，方便看出還剩哪些要測試。",
      "**他人製作的外掛：** aLogs 現在可以安裝在 aLogs 之外製作、並經 AniiLogs 審查與簽署的外掛。每個外掛在側邊欄都有自己的位置、開關和頁面；有新的已核准版本時，名稱下方會顯示 **有可用更新**：點一下即可安裝，不必重新啟動 aLogs。清單在 一般設定 › 外掛。Sanctum Helper 是第一個：它的更新（包括新的 Sanctum 地圖）現在可以在 aLogs 更新之間單獨送達。",
      "**給外掛作者的開發者模式：** 以 `--dev-plugins` 啟動 aLogs，即可同時執行 `%LOCALAPPDATA%\\aLogs\\plugins-dev` 中你自己的未簽署外掛。開啟時會顯示橫幅，在 aLogs 再次正常啟動之前，不會向排行榜傳送任何內容。",
      "**Sanctum Helper 自行更新：** 它現在來自自己的發行版本（github.com/AniiLogs/SanctumHelper），並像所有外掛一樣放在 aLogs 的外掛資料夾中。AniiLogs 核准新版本後，名稱下方會顯示 **有可用更新**。",
      "**開發者模式新增 一般設定 › 外掛：** 使用 `--dev-plugins` 時，可以開啟外掛資料夾，並完全關閉任何外掛（側邊欄沒有位置，遊戲上不顯示任何內容），直到你重新開啟它。",
      "**自行安裝已核准的外掛：** 一般設定 › 外掛 會列出 AniiLogs 已核准的外掛。點一下 **安裝** 即可加入；它會在側邊欄有自己的位置，並以同樣的方式更新。（開發者模式仍會額外提供外掛資料夾和完全關閉外掛的開關。）",
      "**已核准的外掛在作者發行後即可更新：** AniiLogs 對外掛核准一次後，其儲存庫中的每個新發行版本都會在名稱下方顯示 **有可用更新**，並用 GitHub 自己提供的檔案指紋驗證。被 AniiLogs 撤回的版本在下一個版本出現前不會執行。",
      "**外掛更新約 15 分鐘內即可看到：** aLogs 每 15 分鐘檢查一次（最小化或在系統匣中也會），每次開啟 一般設定 › 外掛 或外掛頁面時也會檢查。",
      "**一眼看到每個外掛的版本：** 顯示在側邊欄外掛名稱下方（「v1.0.2」）。有更新時，會改為顯示更新提示。",
      "**側邊欄 aLogs 名稱旁顯示版本：** 「v0.1.40」，測試版則以琥珀色附上測試版編號（「v0.1.40 B14」）。",
      "**關於 › 檢查更新 也會檢查所有外掛，** 外掛的更新會與 aLogs 本身的更新同時顯示在其名稱下方。",
      "**新外掛 Aniimo Outings 隨 aLogs 附帶並預設開啟：** 在你的 Aniimo 外出歸來時讀取獎勵畫面，並把牠們帶回的東西傳送到 AniiLogs，用於掉落統計表。它不在側邊欄中顯示；不需要的話，可在 一般設定 › 外掛 中關閉，之後會一直保持關閉。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**已支援 Aniimo 第二賽季更新（12月10日）：** 傷害統計與排行榜已認得新增與改動的首領，Interlink 週次已排到1月18日，Sanctum Helper 有了新 Sanctum 配置的地圖。",
      "**讓 Sanctum 地圖立刻顯示的提示：** 遊戲中的 設定 › 顯示設定 › 烘焙全局光照 關閉時，Sanctum Helper 頁面會建議開啟。開啟後遊戲會說明正在載入哪個 Sanctum，Sanctum Helper 就能立刻顯示它的地圖，不必等待辨識你的小地圖。",
      "**Sanctum Helper 更穩妥地區分相似的 Sanctum：** 當兩種配置在你的小地圖上看起來相同時，它會比較兩張地圖不同的地方；只要兩者仍都符合你已探索的部分，它就會等待而不去猜測。",
      "**回報問題會附上遊戲自己記錄中載入區域的行，** 以便將辨識錯誤的 Sanctum 與遊戲實際載入的內容進行核對。",
      "**aLogs 擷取完畫面後立即交還控制：** 在搶蛋、全像協戰和全像訓練中，aLogs 只在讀取畫面並保存截圖期間接手控制，傳送在背景進行。在搶蛋的排名畫面，控制最多 15 秒後交還，畫面仍會被讀取並傳送。",
      "**aLogs 顯示的所有內容現在都使用你的語言：** 包括來自 AniiLogs 伺服器的訊息（登入、個人檔案照片、回報問題、儀表板上的排行榜狀態列）、Sanctum Helper 的地圖標籤、羅盤和按鍵名稱、外掛說明，以及安裝程式的語言選擇框。",
      "**已跟上 12 月 11 日的遊戲更新（版本 4168523）：** 改名的首領（Alpha Thunderstorm Turbo、Alpha Jartillary）以及遊戲新增的名稱在全部 13 種語言中都能辨識，計量器和排行榜會與遊戲顯示一致。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**Sanctum Helper 的配置瀏覽器在關閉遊戲時也能顯示所有配置：** 之前 Aniimo 未執行時，每個配置都顯示為損壞的圖片。",
      "**歐洲伺服器：Sanctum Helper 能辨識你的搶蛋對局了。**歐洲伺服器為遊戲伺服器命名的方式與美洲和亞太不同，因此 aLogs 一直不知道你在那裡正處於對局中。",
      "**即使 aLogs 在你登入遊戲前就已啟動，連結角色也能正常使用，** 並且應用程式會顯示正在讀取你的個人資料。",
      "**搶蛋對局重新傳送片段：** 自 12 月 11 日遊戲更新後，部分計量器沒有隨搶蛋對局傳送片段。",
      "**外掛：「立即檢查」在第一次檢查後可以再次點擊。**",
      "**遊戲以系統管理員身分執行時更新外掛，不會再讓外掛在重新啟動前一直無法正常運作**（Sanctum Helper 的地圖會消失）。",
      "**全像訓練：在出口門旁打開獎勵寶箱時，不會再把你的操作扣住 8 秒。**",
      "**全像訓練：第二賽季以來，迴路畫面重新能讀取全部迴路**（之前只讀到一部分）。",
      "**全像訓練：aLogs 讀取迴路畫面時，你的控制器操作不會再傳到遊戲。**",
      "**Interlink 紀錄再次附帶隊伍畫面圖片。**（第 2 賽季起隊伍畫面的標題有所變動）",
      "**全像訓練：升級後的核心迴路（Final）重新計為 3 次選擇，** 所有迴路都能讀取。"
     ]
    }
   ]
  },
  {
   "version": "0.1.39",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**計算你的輔助技能使用次數：** aLogs 會計算你在全像協戰戰鬥中使用三隻輔助 Aniimo 的核心技能以及你的終結技的次數，並隨對局一起傳送。",
      "**開啟 Player.log 資料夾：** 儀表板上的一個按鈕，用來開啟遊戲本身日誌所在的資料夾。",
      "**你的 Ping，在一般設定 › 網路中：** 該分頁開啟時，aLogs 每隔幾秒測量一次你到遊戲伺服器的 Ping，並顯示遊戲連線到各區域自己的伺服器所花的時間（共享世界、你自己的世界、副本）。",
      "**在遊戲上顯示你的 Ping（網路 › 在遊戲上顯示我的 Ping，預設開啟）：** 顯示在左下方，樣式與遊戲在右下方顯示你的 UID 相同。網路分頁也會列出伺服器所在區域和正在 Ping 的伺服器。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**全像訓練對局會註明每隻 Aniimo 所處的型態，** 從勝利畫面上它的卡片讀取。",
      "**只有對局會進入全像協戰排行榜：** 你在遊戲選單中的最佳成績保留在你自己的成績紀錄中，只有當網站為你的帳號計入選單成績時才會傳送。",
      "**搶蛋對局中更不吃電腦資源：** 沒有畫面跳出時，aLogs 只查看遊戲畫面的頂部，也就是 BOSS 血條和結算畫面標題出現的位置，並每秒讀取該標題幾次。以前它每次查看都會複製整個視窗，而且每次都讀取所有文字框。結算畫面一出現仍會立即保留，然後讀取並傳送。",
      "**Sanctum Helper 在搶蛋對局中更不吃電腦資源：** 它每秒查看小地圖 30 次（之前為 60 次），每秒最多繪製地圖 30 次（之前為 60 次），計算你所在位置所需的時間縮短為之前的四分之一到一半多一點，視地圖而定（仍約每秒 15 次）。箭頭、鏡頭視野錐和地圖以 1/30 秒為單位移動。",
      "**效能選項「移動時重繪角落地圖」已移除：** 它沒有任何作用，兩個選項繪製地圖的方式完全相同。",
      "**搶蛋：儀表板會將你撤離的對局顯示為「成功撤離」，** 這是遊戲本身的用詞（之前顯示為「逃脫」）。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**即使隊伍畫面後方的角色在移動，也能讀取隊長的本期限定，** 並在位置變動後重新讀取。",
      "**可讀取一百萬以上的搶蛋收獲（最高 999,999,999）：** 七位數的收獲會被截掉最後一位，導致對局傳送時沒有收獲資料，也不會出現在收獲排行榜上。",
      "**全像訓練：MVP 不會再被排除在隊伍之外，** 即使另一隻 Aniimo 與它非常相似：MVP 卡片會與訓練詳情畫面中的隊伍進行比對。"
     ]
    }
   ]
  }
 ]
};
