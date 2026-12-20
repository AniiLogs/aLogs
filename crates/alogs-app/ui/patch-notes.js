// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
 {
  "version": "0.1.43",
  "intro": "",
  "sections": [
   {
    "heading": "Fixed",
    "items": [
     "**Plug-in updates show without a restart:** after a plug-in updated, aLogs kept showing its old page and old settings tab until you restarted aLogs. Now the new ones show right away."
    ]
   }
  ]
 },
 {
  "version": "0.1.42",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Plug-ins in two tabs:** General Settings › Plug-ins now has **Your plug-ins**, every plug-in you have with its on/off switch, its settings and its updates, and **Approved plug-ins**, every one AniiLogs has approved, with **Install** to add it to your aLogs.",
     "**A plug-in's switch under Your plug-ins turns it off completely:** it doesn't run and it leaves the sidebar, until you switch it back on there. The sidebar's switches, the button over the game and its hotkey only pause the plug-ins that are on.",
     "**Plug-ins can keep your checklist in step:** signed in, a pin you mark as collected in a plug-in is ticked in your checklist on the website, and the other way round. Overworld Map, a live map of the world you're in (Approved plug-ins), is the first to use it.",
     "**The aLogs on/off hotkey answers at once:** a new notice over the game now shows right away under the one still up, and scrolls up when that one is gone. The hotkey's own notice never waits."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**The aLogs on/off hotkey brings everything back:** a plug-in it had turned off could stay off for good after a few presses (Aniimo Outings did).",
     "**Interlink: the numbers stay with the right player when someone leaves early:** Battle Data then shows fewer cards than the party had, and aLogs gave them to the wrong players. It now goes by the name on each card.",
     "**Your Profile:** when your name wasn't on the screen yet as the page slid in, aLogs dropped everything it was reading at that moment. It now just looks again."
    ]
   }
  ]
 },
 {
  "version": "0.1.41",
  "intro": "",
  "sections": [
   {
    "heading": "Fixed",
    "items": [
     "**Interlink: a run your team leader ends early is never taken for a boss kill:** when another message was on screen at the same moment, aLogs missed the game's notice and the run went out as a kill.",
     "**Interlink: your numbers stay with your name:** when a name on the result screen couldn't be read yet, aLogs filled it in from the Party screen, which can list the players in another order. It now looks again, and leaves a name empty rather than guess when the order differs."
    ]
   }
  ]
 },
 {
  "version": "0.1.40",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**aLogs in your language:** the app, everything it shows over the game, Sanctum Helper's maps and notices, the tray, the update windows, the installer and these patch notes, in all 13 of the game's languages. **Use the game's language** (General Settings › General, on by default) follows the language you picked in Aniimo, and changes with it when you change it there. Turn it off to pick a language yourself; signed in, that is your AniiLogs account's language, the same as the website's, so changing it in either changes both. The game's own names use the game's wording in that language.",
     "**The game's screens are read in every language:** with Aniimo in any of its 13 languages, aLogs now reads its screens (boss bar, result screens, Battle Data, Holo-Battle Sim, Egg Heist, your Profile) in that language, with the game's own words, so your runs are recorded and sent whatever language you play in. Nothing to install: where Windows has no text recognition for the language (Thai, or Chinese, Japanese, Korean and Russian without their Windows OCR), aLogs reads it with its own built-in text reader. Player names are also read in Chinese, Japanese and Thai letters.",
     "**When the game runs as administrator,** the Dashboard and the Sanctum Helper page say so: Windows then keeps Sanctum Helper's hold key and controller button and aLogs' automatic presses from reaching the game. Start the game normally, or press **Let aLogs reach the game**: after one Windows admin prompt, the meter and Sanctum Helper run as administrator until the game closes (the aLogs window never does). With aLogs itself run as administrator, all of it reaches the game already, so nothing is asked.",
     "**General Settings › Account:** your AniiLogs account in one place: sign in and out, your linked character, who can see your profile (Public, Custom or Private), the name the site shows you by, who can see My runs, being found by your display name or in search engines, and Show my online status. They're kept with your account, so the website's Edit profile and aLogs always match. (They were under Leaderboards › Account and on the website only.)",
     "**Plug-ins:** aLogs can now run plug-ins made outside it, once AniiLogs has looked at them and approved them. General Settings › Plug-ins lists every approved plug-in, and **Install** adds one with one click. Each gets its own place in the sidebar, with its own switch and page and its version under its name. When its maker releases a new version, **Update available** shows there within about 15 minutes (also with aLogs minimized or in the tray, and at once when you check for updates); one click installs it, without restarting aLogs. A version AniiLogs withdraws stops running. In General Settings › Plug-ins, every plug-in, installed or not, is one row, with **Install** or **Update** right beside its name.",
     "**Sanctum Helper is now a plug-in:** it comes from its own releases (github.com/AniiLogs/SanctumHelper) and updates on its own, new Sanctum maps included, between aLogs updates.",
     "**Developer mode, for plug-in makers:** start aLogs with `--dev-plugins` to also run your own unsigned plug-in from `%LOCALAPPDATA%\\aLogs\\plugins-dev`, open the plug-ins folder from General Settings › Plug-ins, and turn any plug-in off completely until you turn it back on. A banner says it's on, and nothing is sent to the leaderboards until aLogs starts normally again.",
     "**aLogs' version beside its name in the sidebar:** \"v0.1.40\", or with the beta number in amber on a beta (\"v0.1.40 B14\").",
     "**Aniimo Outings, a new plug-in, comes with aLogs and is on:** it reads the Trip Rewards screen when your Aniimo come back from an Outing and sends what they brought to AniiLogs for drop charts. It has no place in the sidebar: switch it off in General Settings › Plug-ins if you don't want it; it stays off.",
     "**Read the game's saved data on this PC:** a new switch in General Settings › Account. While the game runs, aLogs reads what the game saves on this PC for the character you're playing, so plug-ins can check what they read from the screen (Aniimo Outings uses it for what your outings brought back). It never leaves this PC and is deleted when the game closes.",
     "**Plug-ins can update themselves:** tick **Auto update** on a plug-in's row in General Settings › Plug-ins, and aLogs installs each new approved version by itself and restarts the plug-in, only between runs, never in the middle of one (also with aLogs minimized or in the tray). A notice says when it's done. It's off unless you tick it.",
     "**Sanctum Helper's live map in a browser:** **Open the live map** on the Sanctum Helper page shows the whole Sanctum map with you on it in your browser, to put on another monitor; zoom, pan, fit it, or let it follow you. Under Sanctum Helper › General, **Other devices on my network** lets a phone or tablet on the same network open it too, with a private address to copy. It draws nothing while no page is open.",
     "**aLogs learns your Aniimo for the Holo-Battle Sim:** while a Sim trial's Training Details screen is open, aLogs matches its team's portraits with the team the game keeps on this PC, and remembers which of your Aniimo each one is. Which Aniimo is which stays on this PC. With sending to the leaderboards on, your Sim teams go to your AniiLogs account as species, for **Import from game** in the website's Team Builder.",
     "**Copy the link to my run:** turn it on in Leaderboards › Sending (off by default), and each time one of your runs is on the leaderboards, its link goes on your clipboard, ready to paste into Discord. The run's notice says **Link copied**."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Teammates are credited from their Profile:** when you open another player's Profile in the game (from chat, your friend list or Say Hello), aLogs sends the name and UID it shows to AniiLogs, so that player's seat in your runs can go to their account. Only with your character linked; nothing is sent from files.",
     "**Sanctum Helper's diagnostic pictures go with Report a problem:** with **Save screenshots when matching fails** on (Sanctum Helper › Detection › Troubleshooting), a report carries the newest of them. Once it's sent they're deleted, and a zip of them is kept in aLogs' folder for as long as you choose (7 to 90 days, or always).",
     "**…and from their player card:** the card that opens when you Say hello to a player (or click one) counts too, so you no longer need to open their Profile. Only out in the world, and never a UID whose end the card cuts off.",
     "**Ready for Aniimo's Season 2 update (10 Dec):** the meter and the leaderboards know the new and changed bosses, the Interlink weeks run to 18 January, and Sanctum Helper has maps for the new Sanctum layouts.",
     "**A tip for instant Sanctum maps:** with the game's Settings › Display › Baked Global Illumination off, the Sanctum Helper page suggests turning it on. The game then says which Sanctum it loads, and Sanctum Helper shows its map at once instead of waiting to recognise your minimap.",
     "**Sanctum Helper tells lookalike Sanctums apart more safely:** where two layouts look alike from your minimap, it compares the parts where their maps differ, and waits instead of guessing while two still fit what you've explored.",
     "**Report a problem sends the game's own area-loading lines** from its log, so a Sanctum that was named wrong can be checked against what the game loaded.",
     "**Your controls come back as soon as aLogs has captured the screen:** in Egg Heist, Interlink and the Holo-Battle Sim, aLogs holds your controls only until the screen is read and its screenshots are kept; sending happens in the background. On Egg Heist's rank screen they come back after 15 s at most, and the screen is still read and sent.",
     "**Everything aLogs shows is now in your language,** including messages from the AniiLogs server (signing in, profile photos, Report a problem, the leaderboards' line on the Dashboard), Sanctum Helper's map labels, compass and key names, the plug-ins' descriptions and the installer's language box.",
     "**Up to date with the game's 11 Dec update (build 4168523):** the renamed bosses (Alpha Thunderstorm Turbo, Alpha Jartillary) and the new names the game added are known in all 13 languages, so the meter and the leaderboards show them as the game does.",
     "**Plug-ins run only when they're needed:** each plug-in says when it runs: with the game, only while its page is open in aLogs, or all the time. One you aren't using costs your PC nothing."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Holo-Battle Sim: the style shown is the one you ended with:** aLogs reads your alpha on the Victory screen, and each alpha belongs to one style. It used to go by your first Core, so a Valor run could show as Energy.",
     "**Holo-Battle Sim: every gizmo is read at the end:** aLogs scrolls through the whole Gizmo list on the result screen instead of stopping after a second or two, so your run is sent with all its gizmos. A Core upgraded to Final counts in full.",
     "**Holo-Battle Sim: the Redeem Alert at the exit gate is yours to answer:** when the game asks whether you want to leave without exchanging your items, aLogs gives your controls back until you've answered, instead of holding them for 8 seconds.",
     "**Sanctum Helper's Layout browser shows every layout with the game closed:** it showed a broken picture for each one unless Aniimo was running.",
     "**Europe server: Sanctum Helper sees your Egg Heist runs.** The Europe server names its game servers differently from Americas and Asia-Pacific, so aLogs never knew you were in a match there.",
     "**Link character works when aLogs started before you logged in,** and the app shows when your Profile is being read.",
     "**Egg Heist matches send their clips again:** since the game's 11 Dec update, some meters sent no clips with an Egg Heist match.",
     "**Holo-Battle Sim: opening a reward chest next to the exit gate no longer holds your inputs for 8 seconds.**",
     "**Holo-Battle Sim: the Gizmo screen reads every gizmo again since Season 2** (it read only some of them).",
     "**Holo-Battle Sim: your controller no longer reaches the game while aLogs reads the Gizmo screen.**",
     "**Interlink runs carry their Party picture again** (the Party screen is titled Team since Season 2).",
     "**Holo-Battle Sim: a run no longer goes out with none of its gizmos read** when the Gizmo screen's title is misread for a moment, and the \"Reading your gizmos\" notice no longer shows after your controls are back.",
     "**The button over the game shows your controller button whenever you play with a controller:** it follows the last thing you used, controller or keyboard and mouse, also while the game hides its icons, and with only a controller button set it always shows it. It was blank there.",
     "**Egg Heist: matches and season standings since 10 December count for Season 2:** aLogs still filed them under Season 1."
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
 }
];
// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.
window.PATCH_NOTES_I18N = {
 "de-DE": [
  {
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Behoben",
     "items": [
      "**Plug-in-Updates ohne Neustart sichtbar:** Nach dem Update eines Plug-ins zeigte aLogs bis zum Neustart weiter dessen alte Seite und alten Einstellungs-Tab. Jetzt erscheinen die neuen sofort."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Plug-ins in zwei Tabs:** Allgemeine Einstellungen › Plug-ins hat jetzt **Deine Plug-ins**, also jedes Plug-in, das du hast, mit Schalter, Einstellungen und Updates, und **Freigegebene Plug-ins**, also alle von AniiLogs freigegebenen, mit **Installieren**, um sie zu deinem aLogs hinzuzufügen.",
      "**Der Schalter unter Deine Plug-ins schaltet ein Plug-in ganz aus:** Es läuft nicht und verschwindet aus der Seitenleiste, bis du es dort wieder einschaltest. Die Schalter in der Seitenleiste, der Knopf über dem Spiel und sein Tastenkürzel pausieren nur die eingeschalteten Plug-ins.",
      "**Plug-ins können deine Checkliste abgleichen:** Bist du angemeldet, wird eine Markierung, die du in einem Plug-in als gesammelt markierst, auch in deiner Checkliste auf der Website abgehakt, und umgekehrt. Overworld Map, eine Live-Karte der Welt, in der du gerade bist (Freigegebene Plug-ins), nutzt das als erstes.",
      "**Das Tastenkürzel für aLogs an/aus reagiert sofort:** Ein neuer Hinweis über dem Spiel erscheint jetzt gleich unter dem noch sichtbaren und rückt nach oben, sobald dieser weg ist. Der Hinweis des Tastenkürzels wartet nie."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Das Tastenkürzel für aLogs an/aus bringt alles zurück:** Ein damit ausgeschaltetes Plug-in konnte nach einigen Malen dauerhaft aus bleiben (so bei Aniimo Outings).",
      "**Interlink: Die Werte bleiben beim richtigen Spieler, wenn jemand früher geht:** Die Kampfdaten zeigen dann weniger Karten, als Spieler im Team waren, und aLogs gab sie den falschen Spielern. Jetzt richtet es sich nach dem Namen auf jeder Karte.",
      "**Dein Profil:** War dein Name beim Einblenden der Seite noch nicht zu sehen, verwarf aLogs alles, was es in dem Moment las. Jetzt schaut es einfach noch einmal nach."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Behoben",
     "items": [
      "**Interlink: Beendet der Teamleiter einen Durchlauf vorzeitig, zählt er nie als besiegter Boss:** Stand im selben Moment eine andere Meldung auf dem Bildschirm, übersah aLogs den Hinweis des Spiels, und der Durchlauf wurde als Sieg gesendet.",
      "**Interlink: Deine Werte bleiben bei deinem Namen:** Konnte ein Name auf dem Ergebnisbildschirm noch nicht gelesen werden, übernahm aLogs ihn vom Teambildschirm, der die Spieler in anderer Reihenfolge zeigen kann. Jetzt schaut aLogs noch einmal nach und lässt einen Namen lieber leer, statt zu raten, wenn die Reihenfolge abweicht."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**aLogs in deiner Sprache:** die App, alles, was sie über dem Spiel zeigt, die Karten und Hinweise von Sanctum Helper, das Tray, die Update-Fenster, das Installationsprogramm und diese Patchnotes, in allen 13 Sprachen des Spiels. **Sprache des Spiels verwenden** (Allgemeine Einstellungen › Allgemein, standardmäßig an) folgt der Sprache, die du in Aniimo gewählt hast, und wechselt mit, wenn du sie dort änderst. Schalte es aus, um selbst eine Sprache zu wählen; wenn du angemeldet bist, ist das die Sprache deines AniiLogs-Kontos, dieselbe wie auf der Website, sodass eine Änderung an einer Stelle beide ändert. Die Namen aus dem Spiel stehen im Wortlaut des Spiels in dieser Sprache.",
      "**Die Bildschirme des Spiels werden in jeder Sprache gelesen:** Ist Aniimo auf eine seiner 13 Sprachen eingestellt, liest aLogs jetzt seine Bildschirme (Bossleiste, Ergebnisbildschirme, Kampfdaten, Holo-Kampfsimulation, Eierraub, dein Profil) in dieser Sprache, mit den eigenen Worten des Spiels, sodass deine Durchläufe aufgezeichnet und gesendet werden, egal in welcher Sprache du spielst. Nichts zu installieren: Wo Windows keine Texterkennung für die Sprache hat (Thai, oder Chinesisch, Japanisch, Koreanisch und Russisch ohne ihre Windows-OCR), liest aLogs sie mit seiner eigenen eingebauten Texterkennung. Spielernamen werden jetzt auch in chinesischen, japanischen und thailändischen Schriftzeichen gelesen.",
      "**Wenn das Spiel als Administrator läuft,** sagen das Dashboard und die Sanctum-Helper-Seite das: Windows lässt dann die Haltetaste und Controllertaste von Sanctum Helper und die automatischen Eingaben von aLogs nicht an das Spiel heran. Starte das Spiel normal oder drücke **aLogs an das Spiel heranlassen**: Nach einer Administratoranfrage von Windows laufen das Meter und Sanctum Helper als Administrator, bis das Spiel geschlossen wird (das aLogs-Fenster nie). Läuft aLogs selbst als Administrator, erreicht alles davon das Spiel bereits, also wird nichts gefragt.",
      "**Allgemeine Einstellungen › Konto:** dein AniiLogs-Konto an einem Ort: An- und Abmelden, dein verknüpfter Charakter, wer dein Profil sehen kann (Öffentlich, Individuell oder Privat), unter welchem Namen dich die Website zeigt, wer „Meine Durchläufe“ sehen kann, ob man dich über deinen Anzeigenamen oder in Suchmaschinen findet, und „Meinen Online-Status zeigen“. Alles wird bei deinem Konto gespeichert, sodass „Profil bearbeiten“ auf der Website und aLogs immer übereinstimmen. (Bisher unter Bestenlisten › Konto und nur auf der Website.)",
      "**Plug-ins:** aLogs kann jetzt Plug-ins ausführen, die außerhalb von aLogs entstanden sind, sobald AniiLogs sie geprüft und freigegeben hat. Allgemeine Einstellungen › Plug-ins listet alle freigegebenen Plug-ins auf, und **Installieren** fügt eines mit einem Klick hinzu. Jedes bekommt einen eigenen Platz in der Seitenleiste, mit eigenem Schalter, eigener Seite und seiner Version unter dem Namen. Veröffentlicht sein Macher eine neue Version, steht dort innerhalb von etwa 15 Minuten **Update verfügbar** (auch wenn aLogs minimiert oder im Infobereich ist, und sofort, wenn du nach Updates suchst); ein Klick installiert sie, ohne aLogs neu zu starten. Eine Version, die AniiLogs zurückzieht, läuft nicht mehr. In Allgemeine Einstellungen › Plug-ins ist jedes Plug-in, ob installiert oder nicht, eine Zeile, mit **Installieren** oder **Aktualisieren** direkt neben seinem Namen.",
      "**Sanctum Helper ist jetzt ein Plug-in:** Es kommt aus seinen eigenen Releases (github.com/AniiLogs/SanctumHelper) und aktualisiert sich selbst, auch mit neuen Sanctum-Karten, zwischen den aLogs-Updates.",
      "**Entwicklermodus, für Plug-in-Macher:** Starte aLogs mit `--dev-plugins`, um auch dein eigenes, unsigniertes Plug-in aus `%LOCALAPPDATA%\\aLogs\\plugins-dev` auszuführen, den Plug-in-Ordner aus Allgemeine Einstellungen › Plug-ins zu öffnen und jedes Plug-in ganz abzuschalten, bis du es wieder einschaltest. Ein Banner zeigt, dass er an ist, und an die Bestenlisten wird nichts gesendet, bis aLogs wieder normal startet.",
      "**Die Version von aLogs neben seinem Namen in der Seitenleiste:** „v0.1.40“, in einer Beta mit der Beta-Nummer in Bernstein („v0.1.40 B14“).",
      "**Aniimo Outings, ein neues Plug-in, kommt mit aLogs und ist eingeschaltet:** Es liest den Belohnungsbildschirm, wenn deine Aniimo von einem Ausflug zurückkommen, und sendet, was sie mitgebracht haben, für Beute-Tabellen an AniiLogs. Es hat keinen Platz in der Seitenleiste: Willst du es nicht, schalte es unter Allgemeine Einstellungen › Plug-ins aus; es bleibt aus.",
      "**Gespeicherte Spieldaten auf diesem PC lesen:** ein neuer Schalter unter Allgemeine Einstellungen › Konto. Während das Spiel läuft, liest aLogs, was das Spiel auf diesem PC für den Charakter speichert, den du spielst, damit Plug-ins prüfen können, was sie vom Bildschirm lesen (Aniimo Outings nutzt das für das, was deine Ausflüge mitgebracht haben). Es verlässt diesen PC nie und wird gelöscht, wenn das Spiel geschlossen wird.",
      "**Plug-ins können sich selbst aktualisieren:** Setze in Allgemeine Einstellungen › Plug-ins in der Zeile eines Plug-ins den Haken bei **Automatisch aktualisieren**, dann installiert aLogs jede neue freigegebene Version von selbst und startet das Plug-in neu, nur zwischen zwei Läufen, nie mitten in einem (auch wenn aLogs minimiert oder im Infobereich ist). Ein Hinweis sagt, wenn es fertig ist. Ohne Haken bleibt es aus.",
      "**Live-Karte von Sanctum Helper im Browser:** **Live-Karte öffnen** auf der Seite von Sanctum Helper zeigt die ganze Karte des Heiligtums mit dir darauf in deinem Browser, etwa für einen zweiten Bildschirm; zoome, verschiebe, passe sie ein oder lass sie dir folgen. Unter Sanctum Helper › Allgemein lässt **Andere Geräte in meinem Netzwerk** auch ein Handy oder Tablet im selben Netzwerk sie öffnen, mit einer privaten Adresse zum Kopieren. Solange keine Seite offen ist, zeichnet sie nichts.",
      "**aLogs lernt deine Aniimo für die Holo-Battle Sim kennen:** Solange der Bildschirm „Trainingsdetails“ eines Sim-Trainings offen ist, gleicht aLogs die Porträts des Teams mit dem Team ab, das das Spiel auf diesem PC speichert, und merkt sich, welches deiner Aniimo jedes ist. Welches Aniimo welches ist, bleibt auf diesem PC. Ist das Senden an die Bestenlisten an, gehen deine Sim-Teams als Arten an dein AniiLogs-Konto, für **Aus dem Spiel importieren** im Team-Builder der Website.",
      "**Den Link zu meinem Durchlauf kopieren:** unter Bestenlisten › Senden einschalten (standardmäßig aus), und jedes Mal, wenn einer deiner Durchläufe in den Bestenlisten ist, kommt sein Link in deine Zwischenablage, bereit zum Einfügen in Discord. Der Hinweis zum Durchlauf sagt dann **Link kopiert**."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Mitspieler über ihr Profil zuordnen:** Wenn du im Spiel das Profil eines anderen Spielers öffnest (aus dem Chat, deiner Freundesliste oder über Hallo sagen), sendet aLogs den dort gezeigten Namen und die UID an AniiLogs, damit sein Platz in deinen Läufen seinem Konto zugeordnet werden kann. Nur mit verknüpftem Charakter; aus Dateien wird nichts gesendet.",
      "**Die Diagnosebilder von Sanctum Helper gehen mit „Problem melden“:** Ist **Screenshots speichern, wenn der Abgleich fehlschlägt** an (Sanctum Helper › Erkennung › Fehlerbehebung), sendet eine Meldung die neuesten davon mit. Danach werden sie gelöscht, und ein ZIP davon bleibt so lange im aLogs-Ordner, wie du wählst (7 bis 90 Tage oder immer).",
      "**…und über ihre Spielerkarte:** Die Karte, die sich öffnet, wenn du einen Spieler grüßt (oder anklickst), zählt ebenfalls; du musst sein Profil nicht mehr öffnen. Nur in der offenen Welt, und nie eine UID, deren Ende die Karte abschneidet.",
      "**Bereit für Aniimos Season-2-Update (10. Dez.):** die neuen und geänderten Bosse sind dem Meter und den Ranglisten bekannt, die Interlink-Wochen reichen bis zum 18. Januar, und Sanctum Helper hat Karten für die neuen Sanctum-Layouts.",
      "**Ein Tipp für sofortige Sanctum-Karten:** Ist im Spiel Einstellungen › Anzeige › Globale Beleuchtung (Statisch) aus, schlägt die Sanctum-Helper-Seite vor, sie einzuschalten. Das Spiel sagt dann, welches Sanctum es lädt, und Sanctum Helper zeigt dessen Karte sofort, statt zu warten, bis es deine Minikarte erkennt.",
      "**Sanctum Helper unterscheidet ähnliche Sanctums sicherer:** Wo zwei Layouts auf deiner Minikarte gleich aussehen, vergleicht es die Stellen, an denen sich ihre Karten unterscheiden, und wartet, statt zu raten, solange noch zwei zu dem passen, was du erkundet hast.",
      "**„Problem melden“ sendet die Zeilen, in denen das Spiel seine Gebiete lädt,** aus seinem Log mit, damit ein falsch erkanntes Sanctum mit dem verglichen werden kann, was das Spiel geladen hat.",
      "**Deine Steuerung kommt zurück, sobald aLogs den Bildschirm erfasst hat:** In Eierraub, Interlink und der Holo-Kampfsimulation hält aLogs deine Steuerung nur, bis der Bildschirm gelesen ist und seine Screenshots aufgenommen sind; gesendet wird im Hintergrund. Auf dem Rang-Bildschirm von Eierraub kommt sie nach höchstens 15 s zurück, und der Bildschirm wird trotzdem gelesen und gesendet.",
      "**Alles, was aLogs zeigt, ist jetzt in deiner Sprache,** auch die Meldungen des AniiLogs-Servers (Anmeldung, Profilfotos, „Problem melden“, die Bestenlisten-Zeile in der Übersicht), die Kartenbeschriftungen, der Kompass und die Tastennamen von Sanctum Helper, die Beschreibungen der Plug-ins und das Sprachfenster des Installationsprogramms.",
      "**Auf dem Stand des Spiel-Updates vom 11. Dez. (Build 4168523):** Die umbenannten Bosse (Alpha Thunderstorm Turbo, Alpha Jartillary) und die neuen Namen, die das Spiel hinzugefügt hat, sind in allen 13 Sprachen bekannt, sodass das Meter und die Bestenlisten sie so zeigen wie das Spiel.",
      "**Plug-ins laufen nur, wenn sie gebraucht werden:** Jedes Plug-in gibt an, wann es läuft: mit dem Spiel, nur solange seine Seite in aLogs offen ist, oder immer. Eines, das du gerade nicht nutzt, kostet deinen PC nichts."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Holo-Kampfsimulation: angezeigt wird der Stil, mit dem du aufhörst:** aLogs liest deinen Alpha auf dem Siegbildschirm, und jeder Alpha gehört zu genau einem Stil. Bisher zählte dein erster Kern, sodass ein Lauf unter dem falschen Stil stehen konnte.",
      "**Holo-Kampfsimulation: am Ende wird jeder Apparat gelesen:** aLogs scrollt auf dem Ergebnisbildschirm durch die ganze Apparat-Liste, statt nach ein, zwei Sekunden aufzuhören; so wird dein Durchlauf mit allen Apparaten gesendet. Ein auf die letzte Stufe verbesserter Core zählt voll.",
      "**Holo-Kampfsimulation: die Nachfrage am Ausgang beantwortest du:** fragt das Spiel, ob du gehen willst, ohne deine Gegenstände einzutauschen, gibt aLogs dir die Steuerung zurück, bis du geantwortet hast, statt sie 8 Sekunden festzuhalten.",
      "**Der Layout-Browser von Sanctum Helper zeigt jedes Layout auch bei geschlossenem Spiel:** ohne laufendes Aniimo zeigte er für jedes ein defektes Bild.",
      "**Europa-Server: Sanctum Helper erkennt deine Eierraub-Runden.** Der Europa-Server benennt seine Spielserver anders als Amerika und Asien-Pazifik, daher wusste aLogs dort nie, dass du in einem Match warst.",
      "**„Charakter verknüpfen“ funktioniert auch, wenn aLogs vor deiner Anmeldung im Spiel gestartet wurde,** und die App zeigt, wenn dein Profil gerade gelesen wird.",
      "**Eierraub-Matches senden wieder ihre Clips:** Seit dem Spiel-Update vom 11. Dez. schickten manche Meter keine Clips mit einem Eierraub-Match.",
      "**Holo-Kampfsimulation: Eine Belohnungstruhe neben dem Ausgangstor zu öffnen, hält deine Eingaben nicht mehr 8 Sekunden lang zurück.**",
      "**Holo-Kampfsimulation: Der Apparat-Bildschirm liest seit Season 2 wieder jeden Apparat** (er las nur einen Teil davon).",
      "**Holo-Kampfsimulation: Dein Controller erreicht das Spiel nicht mehr, während aLogs den Apparat-Bildschirm liest.**",
      "**Interlink-Durchläufe haben wieder ihr Team-Bild** (der Team-Bildschirm hat seit Staffel 2 einen neuen Titel).",
      "**Holo-Kampfsimulation: Ein Lauf wird nicht mehr ohne gelesene Apparate gesendet,** wenn der Titel des Apparat-Bildschirms einen Moment lang falsch gelesen wird, und der Hinweis „Apparate werden gelesen“ erscheint nicht mehr, nachdem du die Steuerung zurückhast.",
      "**Die Schaltfläche über dem Spiel zeigt deine Controller-Taste, sobald du mit Controller spielst:** Sie richtet sich nach dem, was du zuletzt benutzt hast, Controller oder Tastatur und Maus, auch während das Spiel seine Symbole ausblendet; ist nur eine Controller-Taste eingestellt, zeigt sie immer diese. Bisher blieb sie dort leer.",
      "**Operation: Eierraub: Matches und Saisonwertungen seit dem 10. Dezember zählen für Saison 2:** aLogs hat sie noch unter Saison 1 abgelegt."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Correcciones",
     "items": [
      "**Las actualizaciones de plug-ins se ven sin reiniciar:** tras actualizar un plug-in, aLogs seguía mostrando su página y su pestaña de ajustes antiguas hasta reiniciar aLogs. Ahora las nuevas aparecen al momento."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Plug-ins en dos pestañas:** Ajustes generales › Plug-ins tiene ahora **Tus plug-ins**, todos los que tienes con su interruptor, sus ajustes y sus actualizaciones, y **Plug-ins aprobados**, todos los que AniiLogs ha aprobado, con **Instalar** para añadirlos a tu aLogs.",
      "**El interruptor de Tus plug-ins apaga un plug-in del todo:** no se ejecuta y desaparece de la barra lateral hasta que lo vuelvas a encender allí. Los interruptores de la barra lateral, el botón sobre el juego y su atajo solo pausan los plug-ins encendidos.",
      "**Los plug-ins pueden sincronizar tu lista:** con la sesión iniciada, un punto que marcas como recogido en un plug-in queda marcado en tu lista del sitio web, y al revés. Overworld Map, un mapa en vivo del mundo en el que estás (Plug-ins aprobados), es el primero en usarlo.",
      "**El atajo para encender o apagar aLogs responde al instante:** un aviso nuevo sobre el juego aparece enseguida debajo del que sigue visible, y sube cuando ese desaparece. El aviso del atajo nunca espera."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**El atajo para encender o apagar aLogs lo recupera todo:** un plug-in que había apagado podía quedarse apagado para siempre tras varias pulsaciones (le pasaba a Aniimo Outings).",
      "**Interlink: las cifras se quedan con el jugador correcto cuando alguien se va antes:** los datos de combate muestran entonces menos tarjetas que jugadores tenía el equipo, y aLogs las asignaba a quien no era. Ahora se guía por el nombre de cada tarjeta.",
      "**Tu perfil:** si tu nombre aún no se veía mientras la página aparecía, aLogs descartaba todo lo que estaba leyendo en ese momento. Ahora simplemente vuelve a mirar."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Correcciones",
     "items": [
      "**Interlink: una partida que el líder termina antes de tiempo ya no cuenta como jefe derrotado:** si había otro mensaje en pantalla en ese momento, aLogs no veía el aviso del juego y la partida se enviaba como victoria.",
      "**Interlink: tus cifras se quedan con tu nombre:** si un nombre de la pantalla de resultados aún no se podía leer, aLogs lo tomaba de la pantalla de equipo, que puede mostrar a los jugadores en otro orden. Ahora vuelve a mirar y, si el orden es distinto, deja el nombre vacío en vez de adivinarlo."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**aLogs en tu idioma:** la app, todo lo que muestra sobre el juego, los mapas y avisos de Sanctum Helper, la bandeja del sistema, las ventanas de actualización, el instalador y estas notas del parche, en los 13 idiomas del juego. **Usar el idioma del juego** (Ajustes generales › General, activado por defecto) sigue el idioma que elegiste en Aniimo y cambia con él cuando lo cambias allí. Desactívalo para elegir tú un idioma; con la sesión iniciada, ese es el idioma de tu cuenta de AniiLogs, el mismo que el de la web, así que cambiarlo en uno de los dos lo cambia en ambos. Los nombres propios del juego usan los términos del juego en ese idioma.",
      "**Las pantallas del juego se leen en todos los idiomas:** con Aniimo en cualquiera de sus 13 idiomas, aLogs ahora lee sus pantallas (barra del jefe, pantallas de resultados, Datos de batalla, Holosimulador de batalla, Robo de huevos, tu Perfil) en ese idioma, con las propias palabras del juego, así que tus partidas se registran y se envían juegues en el idioma que juegues. Nada que instalar: cuando Windows no tiene reconocimiento de texto para el idioma (tailandés, o chino, japonés, coreano y ruso sin su OCR de Windows), aLogs lo lee con su propio lector de texto integrado. Los nombres de los jugadores también se leen en caracteres chinos, japoneses y tailandeses.",
      "**Cuando el juego se ejecuta como administrador,** el Panel y la página de Sanctum Helper lo indican: Windows no deja entonces que la tecla de mantener y el botón del mando de Sanctum Helper ni las pulsaciones automáticas de aLogs lleguen al juego. Inicia el juego de forma normal o pulsa **Dejar que aLogs llegue al juego**: tras un aviso de administrador de Windows, el medidor y Sanctum Helper se ejecutan como administrador hasta que se cierra el juego (la ventana de aLogs nunca). Si ejecutas aLogs como administrador, todo él llega ya al juego, así que no se pregunta nada.",
      "**Ajustes generales › Cuenta:** tu cuenta de AniiLogs en un solo lugar: iniciar y cerrar sesión, tu personaje vinculado, quién puede ver tu perfil (Público, Personalizado o Privado), el nombre con el que te muestra la web, quién puede ver Mis partidas, si te encuentran por tu nombre visible o en buscadores, y Mostrar mi estado en línea. Se guardan con tu cuenta, así que Editar perfil en la web y aLogs siempre coinciden. (Antes estaban en Clasificaciones › Cuenta y solo en la web.)",
      "**Plug-ins:** aLogs ya puede ejecutar plug-ins creados fuera de aLogs, una vez que AniiLogs los ha revisado y aprobado. Ajustes generales › Plug-ins muestra todos los plug-ins aprobados, e **Instalar** añade uno con un clic. Cada uno tiene su propio sitio en la barra lateral, con su interruptor, su página y su versión bajo el nombre. Cuando su creador publica una versión nueva, aparece ahí **Actualización disponible** en unos 15 minutos (también con aLogs minimizado o en la bandeja, y al momento cuando buscas actualizaciones); un clic la instala, sin reiniciar aLogs. Una versión que AniiLogs retire deja de ejecutarse. En Ajustes generales › Plug-ins, cada plug-in, instalado o no, es una fila, con **Instalar** o **Actualizar** justo al lado de su nombre.",
      "**Sanctum Helper ahora es un plug-in:** llega desde sus propias versiones (github.com/AniiLogs/SanctumHelper) y se actualiza por su cuenta, incluidos los nuevos mapas de Sanctum, entre actualizaciones de aLogs.",
      "**Modo de desarrollador, para creadores de plug-ins:** inicia aLogs con `--dev-plugins` para ejecutar también tu propio plug-in sin firmar desde `%LOCALAPPDATA%\\aLogs\\plugins-dev`, abrir la carpeta de plug-ins desde Ajustes generales › Plug-ins y desactivar por completo cualquier plug-in hasta que lo vuelvas a activar. Un aviso indica que está activo, y no se envía nada a las clasificaciones hasta que aLogs vuelva a iniciarse con normalidad.",
      "**La versión de aLogs junto a su nombre en la barra lateral:** «v0.1.40», o con el número de beta en ámbar en una beta («v0.1.40 B14»).",
      "**Aniimo Outings, un plug-in nuevo, viene con aLogs y está activado:** lee la pantalla de recompensas cuando tus Aniimo vuelven de una salida y envía lo que han traído a AniiLogs para las tablas de botín. No tiene sitio en la barra lateral: si no lo quieres, desactívalo en Ajustes generales › Plug-ins; se queda desactivado.",
      "**Leer los datos guardados del juego en este PC:** un interruptor nuevo en Ajustes generales › Cuenta. Mientras el juego está abierto, aLogs lee lo que el juego guarda en este PC para el personaje con el que juegas, para que los plug-ins puedan comprobar lo que leen de la pantalla (Aniimo Outings lo usa para lo que trajeron tus salidas). Nunca sale de este PC y se borra al cerrar el juego.",
      "**Los plug-ins pueden actualizarse solos:** marca **Actualizar automáticamente** en la fila de un plug-in en Ajustes generales › Plug-ins, y aLogs instala cada versión aprobada nueva por sí mismo y reinicia el plug-in, solo entre partidas, nunca en mitad de una (también con aLogs minimizado o en la bandeja). Un aviso te dice cuándo ha terminado. Está desactivado si no lo marcas.",
      "**El mapa en vivo de Sanctum Helper en el navegador:** **Abrir el mapa en vivo** en la página de Sanctum Helper muestra el mapa completo del Santuario contigo en él en tu navegador, para ponerlo en otro monitor; acércalo, desplázalo, ajústalo o deja que te siga. En Sanctum Helper › General, **Otros dispositivos de mi red** permite que un móvil o una tableta de la misma red también lo abra, con una dirección privada para copiar. No dibuja nada mientras no haya ninguna página abierta.",
      "**aLogs aprende tus Aniimo para el Holo-Battle Sim:** mientras está abierta la pantalla de detalles del entrenamiento de una prueba del Sim, aLogs compara los retratos de su equipo con el equipo que el juego guarda en este PC y recuerda cuál de tus Aniimo es cada uno. Qué Aniimo es cuál se queda en este PC. Con el envío a las clasificaciones activado, tus equipos del Sim van a tu cuenta de AniiLogs como especies, para **Importar del juego** en el creador de equipos de la web.",
      "**Copiar el enlace de mi partida:** actívalo en Clasificaciones › Envío (desactivado de forma predeterminada) y, cada vez que una de tus partidas esté en las clasificaciones, su enlace se copiará en el portapapeles, listo para pegarlo en Discord. El aviso de la partida indica **Enlace copiado**."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**Los compañeros se reconocen por su Perfil:** cuando abres el Perfil de otro jugador en el juego (desde el chat, tu lista de amigos o Saludar), aLogs envía a AniiLogs el nombre y el UID que muestra, para que su puesto en tus partidas pueda ir a su cuenta. Solo con tu personaje vinculado; no se envía nada desde archivos.",
      "**Las imágenes de diagnóstico de Sanctum Helper van con «Informar de un problema»:** con **Guardar capturas cuando falle la coincidencia** activado (Sanctum Helper › Detección › Solución de problemas), el informe lleva las más recientes. Tras enviarlo se borran, y un ZIP con ellas se guarda en la carpeta de aLogs el tiempo que elijas (de 7 a 90 días, o siempre).",
      "**…y desde su tarjeta de jugador:** la tarjeta que se abre al saludar a un jugador (o al hacer clic en él) también cuenta, así que ya no hace falta abrir su Perfil. Solo en el mundo abierto, y nunca un UID cuyo final queda cortado.",
      "**Listo para la actualización de la Temporada 2 de Aniimo (10 dic.):** el medidor y las clasificaciones conocen los jefes nuevos y modificados, las semanas de Interlink llegan hasta el 18 de enero y Sanctum Helper tiene mapas de las nuevas distribuciones de Sanctum.",
      "**Un consejo para ver al instante los mapas de los Sanctum:** con Ajustes › Pantalla › Iluminación global precalculada desactivada en el juego, la página de Sanctum Helper sugiere activarla. El juego indica entonces qué Sanctum carga, y Sanctum Helper muestra su mapa al instante en lugar de esperar a reconocer tu minimapa.",
      "**Sanctum Helper distingue con más seguridad los Sanctum que se parecen:** cuando dos disposiciones se ven iguales en tu minimapa, compara las zonas en las que sus mapas difieren, y espera en vez de adivinar mientras dos sigan encajando con lo que has explorado.",
      "**Informar de un problema envía las líneas en las que el juego carga sus zonas,** de su propio registro, para comprobar un Sanctum mal identificado con lo que cargó el juego.",
      "**Recuperas los controles en cuanto aLogs ha capturado la pantalla:** en Robo de huevos, Interconexión y el Holosimulador de batalla, aLogs retiene tus controles solo hasta leer la pantalla y guardar sus capturas; el envío se hace en segundo plano. En la pantalla de rango de Robo de huevos vuelven tras 15 s como máximo, y la pantalla se sigue leyendo y enviando.",
      "**Todo lo que muestra aLogs está ahora en tu idioma,** también los mensajes del servidor de AniiLogs (inicio de sesión, fotos del perfil, Informar de un problema, la línea de las clasificaciones en el Panel), las etiquetas del mapa, la brújula y los nombres de teclas de Sanctum Helper, las descripciones de los complementos y la ventana de idioma del instalador.",
      "**Al día con la actualización del juego del 11 de dic. (build 4168523):** los jefes renombrados (Alpha Thunderstorm Turbo, Alpha Jartillary) y los nombres nuevos que añadió el juego se conocen en los 13 idiomas, así que el medidor y las clasificaciones los muestran como el juego.",
      "**Los plug-ins solo se ejecutan cuando hacen falta:** cada plug-in indica cuándo se ejecuta: con el juego, solo mientras su página está abierta en aLogs, o siempre. Uno que no estés usando no le cuesta nada a tu PC."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Holosimulador de batalla: el estilo que se muestra es con el que terminas:** aLogs lee tu alfa en la pantalla de victoria, y cada alfa pertenece a un solo estilo. Antes se guiaba por tu primer núcleo, así que una partida podía aparecer con un estilo equivocado.",
      "**Holosimulador de batalla: al final se leen todos los gizmos:** aLogs recorre toda la lista de gizmos en la pantalla de resultados en vez de pararse al cabo de uno o dos segundos, así tu partida se envía con todos. Un núcleo mejorado al nivel final cuenta entero.",
      "**Holosimulador de batalla: el aviso de canje en la salida lo respondes tú:** cuando el juego pregunta si quieres salir sin canjear tus objetos, aLogs te devuelve los controles hasta que respondas, en vez de retenerlos 8 segundos.",
      "**El explorador de distribuciones de Sanctum Helper muestra todas con el juego cerrado:** sin Aniimo abierto mostraba una imagen rota en cada una.",
      "**Servidor de Europa: Sanctum Helper ve tus partidas de Robo de huevos.** El servidor de Europa nombra sus servidores de juego de forma distinta a América y Asia-Pacífico, así que aLogs nunca sabía que estabas en una partida allí.",
      "**Vincular personaje funciona aunque aLogs se iniciara antes de que entraras en el juego,** y la app muestra cuándo se está leyendo tu Perfil.",
      "**Las partidas de Robo de huevos vuelven a enviar sus clips:** desde la actualización del juego del 11 de dic., algunos medidores no enviaban clips con una partida.",
      "**Holosimulador: abrir un cofre de recompensa junto a la puerta de salida ya no retiene tus entradas durante 8 segundos.**",
      "**Holosimulador: la pantalla de Gizmo vuelve a leer todos los gizmos desde la Temporada 2** (solo leía algunos).",
      "**Holosimulador: tu mando ya no llega al juego mientras aLogs lee la pantalla de Gizmo.**",
      "**Las partidas de Interlink vuelven a llevar su imagen de Alineación** (la pantalla de Alineación tiene un título nuevo desde la Temporada 2).",
      "**Holosimulador: una partida ya no se envía sin ningún gizmo leído** cuando el título de la pantalla de Gizmo se lee mal por un momento, y el aviso «Leyendo tus gizmos» ya no aparece después de que recuperas el control.",
      "**El botón sobre el juego muestra tu botón del mando cuando juegas con mando:** sigue lo último que usaste, mando o teclado y ratón, también mientras el juego oculta sus iconos, y si solo tienes un botón del mando asignado, siempre muestra ese. Antes aparecía en blanco.",
      "**Operación: Robo de huevos: las partidas y clasificaciones desde el 10 de diciembre cuentan para la Temporada 2:** aLogs aún las guardaba en la Temporada 1."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Corrections",
     "items": [
      "**Les mises à jour de plug-ins s'affichent sans redémarrage :** après la mise à jour d'un plug-in, aLogs gardait son ancienne page et son ancien onglet de paramètres jusqu'au redémarrage d'aLogs. Les nouveaux s'affichent maintenant tout de suite."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Les plug-ins en deux onglets :** Paramètres généraux › Plug-ins contient maintenant **Vos plug-ins**, tous ceux que vous avez avec leur interrupteur, leurs paramètres et leurs mises à jour, et **Plug-ins approuvés**, tous ceux qu'AniiLogs a approuvés, avec **Installer** pour les ajouter à votre aLogs.",
      "**L'interrupteur de Vos plug-ins désactive un plug-in complètement :** il ne tourne plus et disparaît de la barre latérale jusqu'à ce que vous le réactiviez là. Les interrupteurs de la barre latérale, le bouton sur le jeu et son raccourci ne font que mettre en pause les plug-ins activés.",
      "**Les plug-ins peuvent synchroniser votre liste :** une fois connecté, un point marqué comme récupéré dans un plug-in est coché dans votre liste sur le site, et inversement. Overworld Map, une carte en direct du monde où vous êtes (Plug-ins approuvés), est le premier à s'en servir.",
      "**Le raccourci marche/arrêt d'aLogs répond tout de suite :** un nouvel avis sur le jeu s'affiche aussitôt sous celui encore visible, et remonte quand celui-ci a disparu. L'avis du raccourci n'attend jamais."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Le raccourci marche/arrêt d'aLogs rétablit tout :** un plug-in qu'il avait désactivé pouvait le rester pour de bon après quelques appuis (c'était le cas d'Aniimo Outings).",
      "**Interlink : les chiffres restent avec le bon joueur quand quelqu'un part plus tôt :** les données de combat affichent alors moins de cartes que l'équipe n'avait de joueurs, et aLogs les attribuait aux mauvais joueurs. Il se fie maintenant au nom de chaque carte.",
      "**Votre profil :** si votre nom n'était pas encore affiché pendant l'ouverture de la page, aLogs abandonnait tout ce qu'il lisait à ce moment-là. Il regarde maintenant simplement une nouvelle fois."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Corrections",
     "items": [
      "**Interlink : une partie arrêtée par le chef d'équipe ne passe plus pour un boss vaincu :** si un autre message était à l'écran au même moment, aLogs manquait l'avis du jeu et la partie était envoyée comme une victoire.",
      "**Interlink : vos chiffres restent avec votre nom :** quand un nom de l'écran de résultats n'était pas encore lisible, aLogs le prenait sur l'écran d'équipe, qui peut afficher les joueurs dans un autre ordre. Il regarde maintenant une nouvelle fois et laisse un nom vide plutôt que de deviner quand l'ordre diffère."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**aLogs dans votre langue :** l’application, tout ce qu’elle affiche par-dessus le jeu, les cartes et notifications de Sanctum Helper, la zone de notification, les fenêtres de mise à jour, l’installateur et ces notes de version, dans les 13 langues du jeu. **Utiliser la langue du jeu** (Paramètres généraux › Général, activé par défaut) suit la langue choisie dans Aniimo, et change avec elle quand vous la changez dans le jeu. Désactivez-le pour choisir vous-même une langue ; une fois connecté, c’est la langue de votre compte AniiLogs, la même que celle du site, donc la changer à un endroit la change aux deux. Les noms propres au jeu reprennent les termes du jeu dans cette langue.",
      "**Les écrans du jeu sont lus dans toutes les langues :** avec Aniimo dans l’une de ses 13 langues, aLogs lit désormais ses écrans (barre du boss, écrans de résultats, Données de combat, Simulateur de holo-combat, Chasse aux œufs, votre Profil) dans cette langue, avec les propres mots du jeu : vos parties sont enregistrées et envoyées quelle que soit la langue dans laquelle vous jouez. Rien à installer : quand Windows n’a pas de reconnaissance de texte pour la langue (le thaï, ou le chinois, le japonais, le coréen et le russe sans leur OCR Windows), aLogs la lit avec son propre lecteur de texte intégré. Les noms des joueurs sont aussi lus en caractères chinois, japonais et thaïs.",
      "**Quand le jeu s’exécute en tant qu’administrateur,** le Tableau de bord et la page de Sanctum Helper le signalent : Windows empêche alors la touche de maintien et le bouton de manette de Sanctum Helper ainsi que les appuis automatiques d’aLogs d’atteindre le jeu. Lancez le jeu normalement, ou appuyez sur **Laisser aLogs atteindre le jeu** : après une demande d’administrateur de Windows, le compteur et Sanctum Helper s’exécutent en tant qu’administrateur jusqu’à la fermeture du jeu (la fenêtre d’aLogs, jamais). Si aLogs lui-même est lancé en tant qu’administrateur, tout aLogs atteint déjà le jeu : rien n’est demandé.",
      "**Paramètres généraux › Compte :** ton compte AniiLogs au même endroit : connexion et déconnexion, ton personnage lié, qui peut voir ton profil (Public, Personnalisé ou Privé), le nom sous lequel le site t’affiche, qui peut voir Mes parties, être trouvé par ton nom d’affichage ou dans les moteurs de recherche, et Afficher mon statut en ligne. Ils sont enregistrés avec ton compte : Modifier le profil sur le site et aLogs restent toujours identiques. (Avant : Classements › Compte, et sur le site seulement.)",
      "**Plug-ins :** aLogs peut désormais exécuter des plug-ins créés en dehors d'aLogs, une fois qu'AniiLogs les a examinés et approuvés. Paramètres généraux › Plug-ins liste tous les plug-ins approuvés, et **Installer** en ajoute un en un clic. Chacun a sa place dans la barre latérale, avec son interrupteur, sa page et sa version sous son nom. Quand son créateur publie une nouvelle version, **Mise à jour disponible** s'y affiche en 15 minutes environ (aussi avec aLogs réduit ou dans la zone de notification, et tout de suite quand vous recherchez les mises à jour) ; un clic l'installe, sans redémarrer aLogs. Une version retirée par AniiLogs ne tourne plus. Dans Paramètres généraux › Plug-ins, chaque plug-in, installé ou non, tient sur une ligne, avec **Installer** ou **Mettre à jour** juste à côté de son nom.",
      "**Sanctum Helper est désormais un plug-in :** il vient de ses propres versions (github.com/AniiLogs/SanctumHelper) et se met à jour tout seul, nouvelles cartes de Sanctum comprises, entre deux mises à jour d'aLogs.",
      "**Mode développeur, pour les créateurs de plug-ins :** lancez aLogs avec `--dev-plugins` pour exécuter aussi votre propre plug-in non signé depuis `%LOCALAPPDATA%\\aLogs\\plugins-dev`, ouvrir le dossier des plug-ins depuis Paramètres généraux › Plug-ins et désactiver complètement n'importe quel plug-in jusqu'à ce que vous le réactiviez. Une bannière indique qu'il est actif, et rien n'est envoyé aux classements tant qu'aLogs n'a pas redémarré normalement.",
      "**La version d'aLogs à côté de son nom dans la barre latérale :** « v0.1.40 », ou avec le numéro de bêta en ambre sur une bêta (« v0.1.40 B14 »).",
      "**Aniimo Outings, un nouveau plug-in, est fourni avec aLogs et activé :** il lit l’écran des récompenses quand vos Aniimo reviennent d’une sortie et envoie ce qu’ils ont rapporté à AniiLogs pour les tableaux de butin. Il n’a pas de place dans la barre latérale : si vous n’en voulez pas, désactivez-le dans Paramètres généraux › Plug-ins ; il reste désactivé.",
      "**Lire les données enregistrées du jeu sur ce PC :** un nouvel interrupteur dans Paramètres généraux › Compte. Pendant que le jeu tourne, aLogs lit ce que le jeu enregistre sur ce PC pour le personnage que tu joues, pour que les plug-ins puissent vérifier ce qu'ils lisent à l'écran (Aniimo Outings s'en sert pour ce que tes sorties ont rapporté). Cela ne quitte jamais ce PC et est supprimé à la fermeture du jeu.",
      "**Les plug-ins peuvent se mettre à jour seuls :** cochez **Mise à jour auto** sur la ligne d'un plug-in dans Paramètres généraux › Plug-ins, et aLogs installe lui-même chaque nouvelle version approuvée puis redémarre le plug-in, uniquement entre deux parties, jamais au milieu d'une (aussi avec aLogs réduit ou dans la zone de notification). Un avis indique quand c'est fait. C'est désactivé tant que vous ne cochez pas.",
      "**La carte en direct de Sanctum Helper dans un navigateur :** **Ouvrir la carte en direct** sur la page de Sanctum Helper affiche toute la carte du Sanctuaire avec vous dessus dans votre navigateur, à mettre sur un autre écran ; zoomez, déplacez-la, ajustez-la ou laissez-la vous suivre. Dans Sanctum Helper › Général, **Autres appareils de mon réseau** permet aussi à un téléphone ou une tablette du même réseau de l'ouvrir, avec une adresse privée à copier. Elle ne dessine rien tant qu'aucune page n'est ouverte.",
      "**aLogs apprend à connaître vos Aniimo pour le Holo-Battle Sim :** tant que l’écran des détails de l’entraînement d’une épreuve du Sim est ouvert, aLogs compare les portraits de l’équipe avec l’équipe que le jeu garde sur ce PC, et retient lequel de vos Aniimo est chacun d’eux. Quel Aniimo est lequel reste sur ce PC. Avec l’envoi aux classements activé, vos équipes du Sim partent vers votre compte AniiLogs sous forme d’espèces, pour **Importer depuis le jeu** dans le créateur d’équipes du site.",
      "**Copier le lien de ma partie :** activez-le dans Classements › Envoi (désactivé par défaut), et chaque fois qu’une de vos parties est dans les classements, son lien est placé dans le presse-papiers, prêt à être collé dans Discord. La notification de la partie indique **Lien copié**."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Les coéquipiers sont reconnus par leur Profil :** quand vous ouvrez le Profil d'un autre joueur dans le jeu (depuis le chat, votre liste d'amis ou Dire bonjour), aLogs envoie à AniiLogs le nom et l'UID affichés, pour que sa place dans vos parties puisse aller à son compte. Seulement avec votre personnage lié ; rien n'est envoyé depuis des fichiers.",
      "**Les images de diagnostic de Sanctum Helper partent avec « Signaler un problème » :** avec **Enregistrer des captures quand la correspondance échoue** activé (Sanctum Helper › Détection › Dépannage), un signalement emporte les plus récentes. Une fois envoyé, elles sont supprimées et un ZIP est gardé dans le dossier d’aLogs aussi longtemps que vous le choisissez (7 à 90 jours, ou toujours).",
      "**…et depuis leur carte de joueur :** la carte qui s’ouvre quand vous saluez un joueur (ou cliquez dessus) compte aussi, plus besoin d’ouvrir son Profil. Seulement dans le monde ouvert, et jamais un UID dont la fin est coupée.",
      "**Prêt pour la mise à jour Saison 2 d'Aniimo (10 déc.) :** le compteur et les classements connaissent les boss nouveaux et modifiés, les semaines d'Interlink vont jusqu'au 18 janvier, et Sanctum Helper a les cartes des nouvelles dispositions de Sanctum.",
      "**Une astuce pour des cartes de Sanctum instantanées :** quand Paramètres › Paramètres d'affichage › Illumination globale précalculée est désactivée dans le jeu, la page de Sanctum Helper propose de l’activer. Le jeu indique alors quel Sanctum il charge, et Sanctum Helper affiche sa carte aussitôt au lieu d’attendre de reconnaître votre mini-carte.",
      "**Sanctum Helper distingue plus sûrement les Sanctums qui se ressemblent :** quand deux agencements se ressemblent sur votre mini-carte, il compare les endroits où leurs cartes diffèrent, et attend au lieu de deviner tant que deux correspondent encore à ce que vous avez exploré.",
      "**Signaler un problème envoie les lignes où le jeu charge ses zones,** tirées de son propre journal, pour vérifier un Sanctum mal identifié par rapport à ce que le jeu a chargé.",
      "**Vos commandes reviennent dès qu’aLogs a capturé l’écran :** en Chasse aux œufs, au Nexus et au Simulateur de holo-combat, aLogs garde vos commandes seulement jusqu’à ce que l’écran soit lu et ses captures conservées ; l’envoi se fait en arrière-plan. Sur l’écran de rang de la Chasse aux œufs, elles reviennent au bout de 15 s au plus, et l’écran est quand même lu et envoyé.",
      "**Tout ce qu’affiche aLogs est désormais dans votre langue,** y compris les messages du serveur AniiLogs (connexion, photos de profil, Signaler un problème, la ligne des classements sur le Tableau de bord), les étiquettes de carte, la boussole et les noms de touches de Sanctum Helper, les descriptions des modules et la fenêtre de langue du programme d’installation.",
      "**À jour avec la mise à jour du jeu du 11 déc. (build 4168523) :** les boss renommés (Alpha Thunderstorm Turbo, Alpha Jartillary) et les nouveaux noms ajoutés par le jeu sont connus dans les 13 langues, donc le compteur et les classements les affichent comme le jeu.",
      "**Les plug-ins ne tournent que quand il le faut :** chaque plug-in indique quand il tourne : avec le jeu, seulement tant que sa page est ouverte dans aLogs, ou tout le temps. Un plug-in que vous n’utilisez pas ne coûte rien à votre PC."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Simulateur de holo-combat : le type affiché est celui avec lequel vous finissez :** aLogs lit votre Alpha sur l'écran de victoire, et chaque Alpha correspond à un seul type d'entraînement. Il se fiait à votre premier noyau, et une partie pouvait donc afficher le mauvais type.",
      "**Simulateur de holo-combat : tous les gizmos sont lus à la fin :** aLogs fait défiler toute la liste des gizmos sur l'écran de résultat au lieu de s'arrêter après une ou deux secondes ; ta partie est donc envoyée avec tous ses gizmos. Un noyau amélioré au niveau final compte en entier.",
      "**Simulateur de holo-combat : c'est toi qui réponds à l'alerte d'échange à la sortie :** quand le jeu demande si tu veux partir sans échanger tes objets, aLogs te rend les commandes jusqu'à ta réponse, au lieu de les garder 8 secondes.",
      "**Le navigateur de dispositions de Sanctum Helper affiche chaque disposition jeu fermé :** sans Aniimo lancé, il affichait une image cassée pour chacune.",
      "**Serveur Europe : Sanctum Helper voit vos parties de Chasse aux œufs.** Le serveur Europe nomme ses serveurs de jeu autrement que les serveurs Amériques et Asie-Pacifique, si bien qu’aLogs ne savait jamais que vous étiez en partie là-bas.",
      "**Lier le personnage fonctionne même si aLogs a démarré avant votre connexion,** et l'appli indique quand votre Profil est en cours de lecture.",
      "**Les parties de Chasse aux œufs renvoient leurs clips :** depuis la mise à jour du jeu du 11 déc., certains compteurs n'envoyaient aucun clip avec une partie.",
      "**Simulateur : ouvrir un coffre de récompense près de la porte de sortie ne bloque plus vos commandes pendant 8 secondes.**",
      "**Simulateur : l'écran Gizmo lit de nouveau chaque gizmo depuis la Saison 2** (il n'en lisait qu'une partie).",
      "**Simulateur : votre manette n'atteint plus le jeu pendant qu'aLogs lit l'écran Gizmo.**",
      "**Les parties du Nexus ont de nouveau leur image de Composition** (l’écran Composition a un nouveau titre depuis la Saison 2).",
      "**Simulateur : une partie n'est plus envoyée sans aucun gizmo lu** quand le titre de l'écran Gizmo est mal lu un instant, et l'avis « Lecture des gizmos » ne s'affiche plus une fois vos commandes rendues.",
      "**Le bouton sur le jeu affiche votre touche de manette dès que vous jouez à la manette :** il suit ce que vous avez utilisé en dernier, manette ou clavier et souris, même quand le jeu masque ses icônes, et s’il n’y a qu’une touche de manette, il l’affiche toujours. Il restait vide.",
      "**Chasse aux œufs : les parties et classements depuis le 10 décembre comptent pour la Saison 2 :** aLogs les rangeait encore en Saison 1."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Perbaikan",
     "items": [
      "**Pembaruan plug-in langsung tampil tanpa memulai ulang:** setelah sebuah plug-in diperbarui, aLogs tetap menampilkan halaman dan tab pengaturan lamanya sampai aLogs dimulai ulang. Sekarang yang baru langsung tampil."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Plug-in dalam dua tab:** Pengaturan Umum › Plug-in kini punya **Plug-in kamu**, semua plug-in yang kamu punya dengan sakelar, pengaturan, dan pembaruannya, dan **Plug-in yang disetujui**, semua yang disetujui AniiLogs, dengan **Pasang** untuk menambahkannya ke aLogs kamu.",
      "**Sakelar di Plug-in kamu mematikan plug-in sepenuhnya:** plug-in tidak berjalan dan hilang dari bilah samping sampai kamu menyalakannya lagi di sana. Sakelar di bilah samping, tombol di atas game, dan pintasannya hanya menjeda plug-in yang menyala.",
      "**Plug-in bisa menyelaraskan checklist kamu:** saat kamu masuk, pin yang kamu tandai sudah diambil di sebuah plug-in ikut dicentang di checklist kamu di situs web, dan sebaliknya. Overworld Map, peta langsung dunia tempat kamu berada (Plug-in yang disetujui), adalah yang pertama memakainya.",
      "**Pintasan nyala/mati aLogs langsung merespons:** pemberitahuan baru di atas game kini langsung muncul di bawah yang masih tampil, lalu naik saat yang itu hilang. Pemberitahuan pintasan tidak pernah menunggu."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Pintasan nyala/mati aLogs mengembalikan semuanya:** plug-in yang dimatikannya bisa tetap mati selamanya setelah beberapa kali ditekan (terjadi pada Aniimo Outings).",
      "**Interlink: angka tetap pada pemain yang benar saat ada yang keluar lebih awal:** data pertempuran lalu menampilkan kartu lebih sedikit daripada jumlah pemain, dan aLogs memberikannya ke pemain yang salah. Sekarang aLogs mengikuti nama di setiap kartu.",
      "**Profil kamu:** jika namamu belum tampil saat halamannya muncul, aLogs membuang semua yang sedang dibacanya. Sekarang aLogs cukup melihat lagi."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Perbaikan",
     "items": [
      "**Interlink: run yang diakhiri lebih awal oleh ketua tim tidak lagi dianggap bos kalah:** jika ada pesan lain di layar pada saat yang sama, aLogs melewatkan pemberitahuan game dan run terkirim sebagai kemenangan.",
      "**Interlink: angkamu tetap bersama namamu:** jika sebuah nama di layar hasil belum terbaca, aLogs mengisinya dari layar tim, yang urutan pemainnya bisa berbeda. Sekarang aLogs melihat lagi, dan membiarkan nama kosong daripada menebak jika urutannya berbeda."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**aLogs dalam bahasamu:** aplikasi, semua yang ditampilkannya di atas game, peta dan notifikasi Sanctum Helper, ikon tray, jendela pembaruan, installer, dan patch notes ini, dalam ke-13 bahasa game. **Gunakan bahasa game** (Pengaturan Umum › Umum, menyala secara default) mengikuti bahasa yang kamu pilih di Aniimo, dan ikut berubah saat kamu mengubahnya di sana. Matikan untuk memilih bahasa sendiri; jika kamu masuk, itu adalah bahasa akun AniiLogs-mu, sama dengan bahasa situs web, jadi mengubahnya di salah satu tempat akan mengubah keduanya. Nama-nama dari game memakai istilah game dalam bahasa itu.",
      "**Layar game dibaca dalam semua bahasa:** dengan Aniimo dalam salah satu dari 13 bahasanya, aLogs kini membaca layarnya (bilah bos, layar hasil, Data Pertempuran, Sim Tempur Holo, Curi Telur, Profil-mu) dalam bahasa itu, dengan kata-kata game sendiri, jadi run-mu tercatat dan terkirim apa pun bahasa yang kamu mainkan. Tidak perlu memasang apa pun: jika Windows tidak punya pengenalan teks untuk bahasa itu (Thai, atau Mandarin, Jepang, Korea, dan Rusia tanpa OCR Windows-nya), aLogs membacanya dengan pembaca teks bawaannya sendiri. Nama pemain kini juga dibaca dalam huruf Mandarin, Jepang, dan Thai.",
      "**Saat game berjalan sebagai administrator,** Dasbor dan halaman Sanctum Helper memberitahukannya: Windows lalu mencegah tombol tahan dan tombol kontroler Sanctum Helper serta tekanan otomatis aLogs menjangkau game. Jalankan game secara normal, atau tekan **Biarkan aLogs menjangkau game**: setelah satu permintaan admin Windows, meter dan Sanctum Helper berjalan sebagai administrator sampai game ditutup (jendela aLogs tidak pernah). Jika aLogs sendiri dijalankan sebagai administrator, seluruh aLogs sudah menjangkau game, jadi tidak ada yang ditanyakan.",
      "**Pengaturan Umum › Akun:** akun AniiLogs-mu di satu tempat: masuk dan keluar, karakter yang tertaut, siapa yang bisa melihat profilmu (Publik, Kustom, atau Pribadi), nama yang dipakai situs untukmu, siapa yang bisa melihat Run-ku, bisa ditemukan lewat nama tampilan atau mesin pencari, dan Tampilkan status online-ku. Semuanya disimpan di akunmu, jadi Edit profil di situs dan aLogs selalu sama. (Sebelumnya di Papan Peringkat › Akun dan hanya di situs.)",
      "**Plug-in:** aLogs kini bisa menjalankan plug-in yang dibuat di luar aLogs, setelah diperiksa dan disetujui AniiLogs. Pengaturan Umum › Plug-in mencantumkan semua plug-in yang disetujui, dan **Pasang** menambahkannya dengan satu klik. Masing-masing punya tempat sendiri di bilah samping, dengan sakelar, halaman, dan versinya di bawah namanya. Saat pembuatnya merilis versi baru, **Pembaruan tersedia** muncul di sana dalam sekitar 15 menit (juga saat aLogs diperkecil atau di baki sistem, dan langsung saat kamu memeriksa pembaruan); satu klik memasangnya, tanpa memulai ulang aLogs. Versi yang ditarik AniiLogs berhenti berjalan. Di Pengaturan Umum › Plug-in, setiap plug-in, terpasang atau belum, berada di satu baris, dengan **Pasang** atau **Perbarui** tepat di samping namanya.",
      "**Sanctum Helper kini sebuah plug-in:** berasal dari rilisnya sendiri (github.com/AniiLogs/SanctumHelper) dan memperbarui dirinya sendiri, termasuk peta Sanctum baru, di antara pembaruan aLogs.",
      "**Mode pengembang, untuk pembuat plug-in:** jalankan aLogs dengan `--dev-plugins` untuk juga menjalankan plug-in buatanmu yang belum ditandatangani dari `%LOCALAPPDATA%\\aLogs\\plugins-dev`, membuka folder plug-in dari Pengaturan Umum › Plug-in, dan mematikan plug-in apa pun sepenuhnya sampai kamu menyalakannya lagi. Sebuah spanduk menunjukkan mode ini aktif, dan tidak ada yang dikirim ke papan peringkat sampai aLogs dimulai secara normal lagi.",
      "**Versi aLogs di samping namanya di bilah samping:** \"v0.1.40\", atau dengan nomor beta berwarna amber pada beta (\"v0.1.40 B14\").",
      "**Aniimo Outings, plug-in baru, ikut bersama aLogs dan aktif:** plug-in ini membaca layar hadiah saat Aniimo-mu pulang dari perjalanan dan mengirim apa yang mereka bawa ke AniiLogs untuk tabel drop. Plug-in ini tidak punya tempat di bilah samping: kalau tidak mau, matikan di Pengaturan Umum › Plug-in; plug-in tetap mati.",
      "**Baca data simpanan game di PC ini:** sakelar baru di Pengaturan Umum › Akun. Selama game berjalan, aLogs membaca apa yang disimpan game di PC ini untuk karakter yang kamu mainkan, agar plug-in bisa memeriksa apa yang mereka baca dari layar (Aniimo Outings memakainya untuk apa yang dibawa pulang dari perjalananmu). Data tidak pernah keluar dari PC ini dan dihapus saat game ditutup.",
      "**Plug-in bisa memperbarui dirinya sendiri:** centang **Perbarui otomatis** di baris plug-in pada Pengaturan Umum › Plug-in, dan aLogs memasang setiap versi baru yang disetujui dengan sendirinya lalu memulai ulang plug-in itu, hanya di antara run, tidak pernah di tengah run (juga saat aLogs diminimalkan atau di tray). Sebuah pemberitahuan muncul saat selesai. Mati kecuali kamu mencentangnya.",
      "**Peta langsung Sanctum Helper di browser:** **Buka peta langsung** di halaman Sanctum Helper menampilkan seluruh peta Suaka beserta posisimu di browser, untuk ditaruh di monitor lain; perbesar, geser, paskan, atau biarkan peta mengikutimu. Di Sanctum Helper › Umum, **Perangkat lain di jaringanku** membuat ponsel atau tablet di jaringan yang sama juga bisa membukanya, dengan alamat pribadi untuk disalin. Tidak ada yang digambar selama tidak ada halaman yang terbuka.",
      "**aLogs mengenali Aniimo-mu untuk Holo-Battle Sim:** selama layar detail latihan sebuah ujian Sim terbuka, aLogs mencocokkan potret timnya dengan tim yang disimpan game di PC ini, dan mengingat Aniimo-mu yang mana masing-masing itu. Aniimo mana yang mana tetap di PC ini. Dengan pengiriman ke papan peringkat aktif, tim Sim-mu dikirim ke akun AniiLogs-mu sebagai spesies, untuk **Impor dari game** di Team Builder situs web.",
      "**Salin tautan run-ku:** aktifkan di Papan Peringkat › Pengiriman (nonaktif secara default), dan setiap kali salah satu run-mu masuk papan peringkat, tautannya disalin ke papan klip, siap ditempel di Discord. Notifikasi run itu menyebut **Tautan disalin**."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Rekan tim dikenali dari Profil mereka:** saat kamu membuka Profil pemain lain di game (dari obrolan, daftar teman, atau Sapa), aLogs mengirim nama dan UID yang ditampilkan ke AniiLogs, agar posisinya dalam run-mu bisa masuk ke akunnya. Hanya jika karaktermu terhubung; tidak ada yang dikirim dari file.",
      "**Gambar diagnostik Sanctum Helper ikut dengan Laporkan masalah:** saat **Simpan tangkapan layar saat pencocokan gagal** aktif (Sanctum Helper › Deteksi › Pemecahan masalah), laporan membawa gambar terbaru. Setelah terkirim gambar dihapus, dan ZIP-nya disimpan di folder aLogs selama yang kamu pilih (7 sampai 90 hari, atau selalu).",
      "**…dan dari kartu pemain mereka:** kartu yang terbuka saat kamu menyapa pemain (atau mengekliknya) juga dihitung, jadi kamu tak perlu lagi membuka Profilnya. Hanya di dunia terbuka, dan tidak pernah UID yang ujungnya terpotong.",
      "**Siap untuk pembaruan Season 2 Aniimo (10 Des):** meter dan papan peringkat mengenali bos baru dan yang berubah, minggu Interlink berlanjut hingga 18 Januari, dan Sanctum Helper punya peta untuk tata letak Sanctum yang baru.",
      "**Tips agar peta Sanctum langsung muncul:** jika Pengaturan › Tampilan › Penerangan Global Prakomputasi di game mati, halaman Sanctum Helper menyarankan untuk menyalakannya. Game lalu menyebut Sanctum yang dimuatnya, dan Sanctum Helper langsung menampilkan petanya tanpa menunggu mengenali minimap-mu.",
      "**Sanctum Helper membedakan Sanctum yang mirip dengan lebih aman:** saat dua tata letak tampak sama di minimap-mu, ia membandingkan bagian di mana peta keduanya berbeda, dan menunggu alih-alih menebak selama keduanya masih cocok dengan yang sudah kamu jelajahi.",
      "**Laporkan masalah mengirim baris-baris saat game memuat areanya** dari log game sendiri, agar Sanctum yang salah dikenali bisa dicek terhadap apa yang dimuat game.",
      "**Kendalimu kembali begitu aLogs selesai menangkap layar:** di Curi Telur, Interlink, dan Sim Tempur Holo, aLogs menahan kendalimu hanya sampai layar terbaca dan tangkapan layarnya disimpan; pengiriman berjalan di latar belakang. Di layar peringkat Curi Telur, kendali kembali paling lama 15 dtk, dan layar tetap dibaca dan dikirim.",
      "**Semua yang ditampilkan aLogs kini dalam bahasamu,** termasuk pesan dari server AniiLogs (masuk, foto profil, Laporkan masalah, baris papan peringkat di Dasbor), label peta, kompas, dan nama tombol Sanctum Helper, deskripsi plug-in, dan jendela bahasa penginstal.",
      "**Mengikuti pembaruan game 11 Des (build 4168523):** bos yang namanya berubah (Alpha Thunderstorm Turbo, Alpha Jartillary) dan nama baru yang ditambahkan game dikenali dalam ke-13 bahasa, jadi meter dan papan peringkat menampilkannya seperti di game.",
      "**Plug-in hanya berjalan saat dibutuhkan:** setiap plug-in menentukan kapan ia berjalan: bersama game, hanya selama halamannya terbuka di aLogs, atau terus-menerus. Plug-in yang tidak sedang kamu pakai tidak membebani PC-mu."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Sim Tempur Holo: gaya yang ditampilkan adalah gaya akhirmu:** aLogs membaca alpha-mu di layar Menang, dan setiap alpha hanya milik satu gaya. Sebelumnya aLogs memakai inti pertamamu, jadi run bisa tampil dengan gaya yang salah.",
      "**Sim Tempur Holo: semua gizmo terbaca di akhir:** aLogs menggulir seluruh daftar gizmo di layar hasil, tidak lagi berhenti setelah satu atau dua detik, jadi run kamu terkirim dengan semua gizmo-nya. Core yang ditingkatkan sampai tingkat akhir dihitung penuh.",
      "**Sim Tempur Holo: peringatan penukaran di gerbang keluar kamu yang jawab:** saat game bertanya apakah kamu mau pergi tanpa menukar item, aLogs mengembalikan kontrolmu sampai kamu menjawab, bukan menahannya 8 detik.",
      "**Penjelajah tata letak Sanctum Helper menampilkan setiap tata letak saat game tertutup:** tanpa Aniimo berjalan, setiap tata letak tampil sebagai gambar rusak.",
      "**Server Eropa: Sanctum Helper melihat permainan Curi Telur-mu.** Server Eropa menamai server game-nya berbeda dari Amerika dan Asia-Pasifik, jadi aLogs tidak pernah tahu kamu sedang dalam pertandingan di sana.",
      "**Tautkan karakter berfungsi meski aLogs dimulai sebelum kamu masuk ke game,** dan aplikasi menunjukkan saat Profilmu sedang dibaca.",
      "**Permainan Curi Telur mengirim klipnya lagi:** sejak pembaruan game 11 Des, beberapa meter tidak mengirim klip bersama permainan Curi Telur.",
      "**Sim Tempur Holo: membuka peti hadiah di dekat gerbang keluar tidak lagi menahan input kamu selama 8 detik.**",
      "**Sim Tempur Holo: layar Gizmo kembali membaca setiap gizmo sejak Season 2** (sebelumnya hanya membaca sebagian).",
      "**Sim Tempur Holo: controller kamu tidak lagi sampai ke game saat aLogs membaca layar Gizmo.**",
      "**Run Interlink kembali membawa gambar Roster-nya** (layar Roster punya judul baru sejak Season 2).",
      "**Sim Tempur Holo: run tidak lagi terkirim tanpa satu pun gizmo terbaca** saat judul layar Gizmo sesaat salah terbaca, dan pemberitahuan \"Membaca gizmo-mu\" tidak lagi muncul setelah kendalimu kembali.",
      "**Tombol di atas game menampilkan tombol kontrolermu setiap kali kamu bermain dengan kontroler:** tombol ini mengikuti apa yang terakhir kamu pakai, kontroler atau keyboard dan mouse, juga saat game menyembunyikan ikonnya, dan jika hanya tombol kontroler yang diatur, tombol itulah yang selalu ditampilkan. Sebelumnya kosong.",
      "**Operasi: Curi Telur: pertandingan dan peringkat musim sejak 10 Desember masuk Musim 2:** aLogs masih mencatatnya di Musim 1."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "修正",
     "items": [
      "**プラグインの更新が再起動なしで反映されるように：**プラグインを更新しても、aLogs を再起動するまで古いページと古い設定タブが表示されたままでした。これからは新しいものがすぐに表示されます。"
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**プラグインが 2 つのタブに：**一般設定 › プラグインに、持っているプラグインのオン／オフ、設定、更新をまとめた**あなたのプラグイン**と、AniiLogs が承認したすべてのプラグインを**インストール**できる**承認済みプラグイン**ができました。",
      "**「あなたのプラグイン」のスイッチで完全にオフに：**そこで再びオンにするまで動作せず、サイドバーからも消えます。サイドバーのスイッチ、ゲーム上のボタンとそのホットキーは、オンのプラグインを一時停止するだけです。",
      "**プラグインがチェックリストと同期できるように：**サインイン中は、プラグインで回収済みにしたピンがサイトのチェックリストにも反映され、その逆も同じです。今いる世界のライブマップ「Overworld Map」（承認済みプラグイン）が最初に対応します。",
      "**aLogs のオン／オフのホットキーがすぐ反応：**ゲーム上の新しい通知は、表示中の通知のすぐ下に即座に表示され、それが消えると上に移動します。ホットキーの通知が待たされることはありません。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**aLogs のオン／オフのホットキーがすべてを元に戻すように：**何度か押すと、オフにしたプラグインが戻らないことがありました（Aniimo Outings で発生）。",
      "**Interlink：誰かが途中で抜けても数値は正しいプレイヤーのまま：**戦闘データのカードがチームの人数より少なくなり、aLogs が別のプレイヤーに割り当てていました。今は各カードの名前で判断します。",
      "**あなたのプロフィール：**ページが表示される途中で名前がまだ出ていないと、aLogs はその時に読んでいた内容をすべて捨てていました。今はもう一度読み取るだけです。"
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "修正",
     "items": [
      "**Interlink：リーダーが途中で終了した挑戦をボス撃破と扱わなくなりました：**同時に別のメッセージが表示されていると、aLogs がゲームの通知を見落とし、撃破として送信していました。",
      "**Interlink：あなたの数値はあなたの名前のまま：**結果画面の名前がまだ読み取れないとき、aLogs はチーム画面の名前で補っていましたが、並び順が違うことがありました。今はもう一度読み取り、順番が違うときは推測せずに空欄にします。"
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**aLogsがあなたの言語に：** アプリ本体、ゲーム上に表示するすべて、Sanctum Helperのマップと通知、トレイ、アップデートのウィンドウ、インストーラー、そしてこのパッチノートが、ゲームの13言語すべてに対応しました。**ゲームの言語を使う**（一般設定 › 一般、初期設定でオン）はAniimoで選んだ言語に合わせ、ゲーム内で言語を変えると一緒に切り替わります。オフにすると自分で言語を選べます。ログイン中は、それがAniiLogsアカウントの言語になり、Webサイトの言語と共通なので、どちらで変えても両方が変わります。ゲーム内の名前は、その言語でのゲームの表記を使います。",
      "**ゲーム画面をすべての言語で読み取り：** Aniimoが13言語のどれに設定されていても、aLogsはその言語のまま画面（BOSSバー、リザルト画面、戦闘データ、ホログラフィ訓練、タマゴ争奪、プロフィール）をゲーム自身の言葉で読み取るようになりました。どの言語でプレイしても、プレイが記録され、送信されます。インストールは不要です。Windowsにその言語の文字認識がない場合（タイ語、またはWindows OCRのない中国語・日本語・韓国語・ロシア語）は、aLogs内蔵の文字認識で読み取ります。プレイヤー名も中国語・日本語・タイ語の文字で読み取れるようになりました。",
      "**ゲームが管理者として実行されている場合、** ダッシュボードとSanctum Helperのページでお知らせします。この場合、WindowsはSanctum Helperの長押しキーとコントローラーのボタン、aLogsの自動操作がゲームに届かないようにします。ゲームを通常どおり起動するか、**aLogsがゲームを操作できるようにする**を押してください。Windowsの管理者確認を一度承認すると、ゲームを閉じるまでメーターとSanctum Helperが管理者として動作します（aLogsのウィンドウは管理者になりません）。 aLogs 自体を管理者として実行している場合は、すべてがすでにゲームに届くため、何も確認されません。",
      "**一般設定 › アカウント：** AniiLogsアカウントの設定を1か所に：サインインとサインアウト、リンクしたキャラクター、プロフィールの公開範囲（公開・カスタム・非公開）、サイトでの表示名、「自分のプレイ」の公開範囲、表示名や検索エンジンで見つけられるかどうか、オンライン状態の表示。アカウントに保存されるので、サイトの「プロフィールを編集」とaLogsは常に同じです。（これまではリーダーボード › アカウントとサイトのみにありました。）",
      "**プラグイン：** AniiLogs が確認して承認したプラグインなら、aLogs の外で作られたものも実行できるようになりました。一般設定 › プラグイン に承認済みプラグインがすべて並び、**インストール** でクリックひとつで追加できます。それぞれサイドバーに専用の場所があり、スイッチとページ、名前の下にバージョンが表示されます。作者が新しいバージョンをリリースすると、約 15 分以内に **アップデートあり** と表示されます（aLogs が最小化中やトレイにあるときも。アップデートを確認したときはすぐに）。クリックひとつで、aLogs を再起動せずにインストールできます。AniiLogs が取り下げたバージョンは実行されなくなります。 一般設定 › プラグインでは、インストール済みかどうかにかかわらず各プラグインが1行で表示され、名前のすぐ横に**インストール**または**アップデート**があります。",
      "**Sanctum Helper がプラグインに：** 専用のリリース（github.com/AniiLogs/SanctumHelper）から届き、新しい Sanctum マップを含め、aLogs のアップデートを待たずに単独でアップデートされます。",
      "**開発者モード（プラグイン作者向け）：** `--dev-plugins` で aLogs を起動すると、`%LOCALAPPDATA%\\aLogs\\plugins-dev` にある署名なしの自作プラグインも実行でき、一般設定 › プラグイン からプラグインフォルダーを開いたり、どのプラグインもオンに戻すまで完全にオフにしたりできます。オンの間はバナーが表示され、aLogs を通常どおり起動し直すまでランキングには何も送信されません。",
      "**サイドバーの aLogs の名前の横にバージョンを表示：** 「v0.1.40」、ベータ版ではベータ番号つきで琥珀色（「v0.1.40 B14」）。",
      "**新しいプラグイン「Aniimo Outings」が aLogs に同梱され、オンになっています：** Aniimo がお出かけから戻ったときの報酬画面を読み取り、持ち帰ったものをドロップ表のために AniiLogs へ送ります。サイドバーには表示されません。不要なら 一般設定 › プラグイン でオフにしてください。オフのままになります。",
      "**このPCに保存されたゲームデータを読む:** 一般設定 › アカウントに新しいスイッチ。ゲームの実行中、aLogsはプレイ中のキャラクターについてゲームがこのPCに保存した内容を読み取り、プラグインが画面から読んだ内容を確かめられるようにします（Aniimo Outingsはお出かけで持ち帰ったものに使います）。データはこのPCから出ることはなく、ゲームを閉じると削除されます。",
      "**プラグインが自動で更新できるように：**一般設定 › プラグインでプラグインの行の **自動更新** にチェックを入れると、承認された新しいバージョンを aLogs が自動でインストールし、プラグインを再起動します。更新はプレイの合間だけで、プレイ中には行いません（aLogs が最小化中やトレイにあるときも動きます）。完了すると通知が出ます。チェックを入れない限りオフです。",
      "**Sanctum Helper のライブマップをブラウザで：** Sanctum Helper ページの **ライブマップを開く** で、あなたの位置が入った宮殿のマップ全体をブラウザに表示します。別のモニターに置いて、拡大・移動・全体表示・追従ができます。Sanctum Helper › 一般 の **同じネットワークの他の端末** をオンにすると、同じネットワークのスマホやタブレットでも、コピーできる非公開アドレスで開けます。ページが開かれていない間は何も描画しません。",
      "**Holo-Battle Simのために、aLogsがあなたのAniimoを覚えます：** Simのトレーニング詳細画面が開いている間、aLogsはチームの肖像を、ゲームがこのPCに保存しているチームと照らし合わせ、それぞれがあなたのどのAniimoかを覚えます。どのAniimoがどれかはこのPCに残ります。ランキングへの送信がオンなら、SimのチームはAniimoの種類としてあなたのAniiLogsアカウントに送られ、サイトのチームビルダーの**ゲームから取り込む**で使えます。",
      "**プレイのリンクをコピー：** リーダーボード › 送信でオンにすると（初期設定はオフ）、あなたのプレイがリーダーボードに載るたびにそのリンクがクリップボードにコピーされ、そのままDiscordに貼り付けられます。プレイの通知に**リンクをコピーしました**と表示されます。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**プロフィールからチームメイトを記録：** ゲーム内で他のプレイヤーのプロフィールを開くと（チャット、フレンドリスト、あいさつから）、aLogs は表示された名前と UID を AniiLogs に送り、あなたのランでのその人の枠をその人のアカウントに結び付けられるようにします。キャラクターを連携している場合のみで、ファイルからは何も送りません。",
      "**Sanctum Helper の診断用画像が「問題を報告」で送られるように：** 「照合に失敗したらスクリーンショットを保存」がオン（Sanctum Helper › 検出 › トラブルシューティング）なら、最新の画像がレポートに含まれます。送信後は削除され、その ZIP が aLogs のフォルダーに選んだ期間（7〜90日、または無期限）保存されます。",
      "**…プレイヤーカードからも：** プレイヤーに挨拶したとき（またはクリックしたとき）に開くカードでも記録されるので、プロフィールを開く必要がなくなりました。オープンワールドでのみ動作し、末尾が切れたUIDは送りません。",
      "**Aniimo シーズン2 アップデート（12月10日）に対応：** 新しいボスと変更されたボスをメーターとランキングが認識し、Interlink の週は1月18日まで、Sanctum Helper は新しい Sanctum 配置のマップを持っています。",
      "**Sanctumのマップをすぐ表示するためのヒント：** ゲームの 設定 › 表示設定 › ベイクGI がオフのとき、Sanctum Helperのページでオンにするよう提案します。ゲームが読み込むSanctumを知らせるので、Sanctum Helperはミニマップの認識を待たずにすぐマップを表示します。",
      "**Sanctum Helperが似たSanctumをより確実に見分けるように：** ミニマップ上で2つのレイアウトが似て見える場合、マップが異なる部分を比べ、探索した範囲に2つとも当てはまる間は推測せずに待ちます。",
      "**「問題を報告」で、ゲームがエリアを読み込んだ行をゲーム自身のログから送信するように：** 誤って判別されたSanctumを、ゲームが読み込んだものと照らし合わせられます。",
      "**aLogsが画面をキャプチャし終えたらすぐに操作が戻るように：** タマゴ争奪、協力バトル、ホログラフィ訓練で、aLogsが操作を止めるのは画面を読み取ってスクリーンショットを保存するまでです。送信はバックグラウンドで行います。タマゴ争奪のランキング画面では最長15秒で操作が戻り、画面はその後も読み取って送信します。",
      "**aLogsが表示するものはすべてあなたの言語に：** AniiLogsサーバーからのメッセージ（サインイン、プロフィール写真、問題を報告、ダッシュボードのリーダーボードの行）、Sanctum Helperのマップのラベル、コンパスとキーの名前、プラグインの説明、インストーラーの言語選択画面も含みます。",
      "**12月11日のゲームアップデート（ビルド 4168523）に対応：** 名前が変わったボス（Alpha Thunderstorm Turbo、Alpha Jartillary）とゲームに追加された新しい名前を 13 言語すべてで認識し、メーターとランキングでゲームと同じ名前で表示します。",
      "**プラグインは必要なときだけ動きます：** 各プラグインは、いつ動くかを自分で決めます。ゲームと一緒に、aLogsでそのページを開いている間だけ、または常に。使っていないプラグインはPCに負担をかけません。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**ホログラフィ訓練：表示されるスタイルが、最後に決まったスタイルになりました：**勝利画面の変身先のボスを読み取ります（ボスごとに戦闘スタイルは1つです）。これまでは最初のコアで判断していたため、違うスタイルで表示されることがありました。",
      "**ホログラフィ訓練：最後にすべての回路を読み取ります：**結果画面の回路一覧を1～2秒で止まらずに最後までスクロールするので、すべての回路付きで記録が送信されます。最終段階まで強化したコアも正しく数えます。",
      "**ホログラフィ訓練：出口での交換の確認に自分で答えられます：**アイテムを交換せずに出るかゲームに聞かれたとき、aLogsは操作を8秒間止めたままにせず、答えるまで操作を返します。",
      "**Sanctum Helper の配置ブラウザがゲームを閉じていても全配置を表示：** Aniimo が起動していないと、どの配置も壊れた画像になっていました。",
      "**ヨーロッパサーバー：Sanctum Helper がタマゴ争奪のプレイを認識するようになりました。**ヨーロッパサーバーはゲームサーバーの名前の付け方がアメリカやアジア太平洋と異なるため、aLogs はそこで対戦中であることを認識できていませんでした。",
      "**ゲームにログインする前に aLogs を起動していても、「キャラクターを紐付け」が動作するようになりました。** プロフィールを読み取っている間はアプリに表示されます。",
      "**タマゴ争奪の試合でクリップが再び送られるように：** 12月11日のゲームアップデート以降、一部のメーターが試合のクリップを送っていませんでした。",
      "**ホログラフィ訓練：出口ゲートの隣で報酬の宝箱を開けても、入力が 8 秒間止められなくなりました。**",
      "**ホログラフィ訓練：シーズン2以降、回路画面がすべての回路を再び読み取るようになりました**（一部しか読み取れていませんでした）。",
      "**ホログラフィ訓練：aLogs が回路画面を読み取っている間、コントローラーの操作がゲームに届かなくなりました。**",
      "**Interlink の記録にチーム画面の画像が再び付くように。**（シーズン2からチーム画面のタイトルが変わったため）",
      "**ホログラフィ訓練：回路画面のタイトルが一瞬読み間違えられても、回路が一つも読まれないまま記録が送られることはなくなりました。**また、操作が戻った後に「回路を読み取り中」の通知が表示されることもなくなりました。",
      "**コントローラーで遊んでいるとき、ゲーム上のボタンにコントローラーのボタンが表示されるようになりました：** ゲームがアイコンを隠している間も、最後に使ったもの（コントローラー、またはキーボードとマウス）に合わせて切り替わります。コントローラーのボタンだけを設定している場合は常にそれを表示します。これまでは空欄でした。",
      "**タマゴ争奪大作戦：12月10日以降の試合とシーズン順位がシーズン2に記録されるように：** これまでシーズン1として扱われていました。"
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "수정",
     "items": [
      "**플러그인 업데이트가 재시작 없이 표시됩니다:** 플러그인을 업데이트해도 aLogs를 다시 시작할 때까지 이전 페이지와 이전 설정 탭이 계속 보였습니다. 이제 새 페이지와 설정이 바로 표시됩니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**플러그인이 두 탭으로:** 일반 설정 › 플러그인에 내가 가진 플러그인의 켜기/끄기, 설정, 업데이트를 모은 **내 플러그인**과, AniiLogs가 승인한 모든 플러그인을 **설치**할 수 있는 **승인된 플러그인**이 생겼습니다.",
      "**내 플러그인의 스위치는 플러그인을 완전히 끕니다:** 거기서 다시 켤 때까지 실행되지 않고 사이드바에서도 사라집니다. 사이드바의 스위치, 게임 위 버튼과 단축키는 켜진 플러그인을 일시 중지할 뿐입니다.",
      "**플러그인이 체크리스트와 동기화됩니다:** 로그인하면 플러그인에서 수집 완료로 표시한 핀이 웹사이트의 체크리스트에도 체크되고, 반대도 마찬가지입니다. 지금 있는 월드의 실시간 지도인 Overworld Map(승인된 플러그인)이 처음으로 사용합니다.",
      "**aLogs 켜기/끄기 단축키가 바로 반응합니다:** 게임 위의 새 알림이 떠 있는 알림 바로 아래에 즉시 나타나고, 그 알림이 사라지면 위로 올라갑니다. 단축키 알림은 절대 기다리지 않습니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**aLogs 켜기/끄기 단축키가 모두 되돌립니다:** 몇 번 누르면 단축키로 끈 플러그인이 계속 꺼져 있을 수 있었습니다(Aniimo Outings가 그랬습니다).",
      "**Interlink: 누가 일찍 나가도 수치는 맞는 플레이어에게:** 이때 전투 데이터의 카드 수가 팀 인원보다 적어, aLogs가 다른 플레이어에게 배정했습니다. 이제 각 카드의 이름을 따릅니다.",
      "**내 프로필:** 페이지가 나타나는 동안 이름이 아직 보이지 않으면 aLogs가 그 순간 읽던 내용을 모두 버렸습니다. 이제 다시 한번 읽습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "수정",
     "items": [
      "**Interlink: 팀장이 일찍 끝낸 도전을 더 이상 보스 처치로 처리하지 않습니다:** 같은 순간 다른 메시지가 떠 있으면 aLogs가 게임의 알림을 놓쳐 처치로 전송되었습니다.",
      "**Interlink: 내 수치는 내 이름 그대로:** 결과 화면의 이름을 아직 읽지 못하면 aLogs가 편성 화면의 이름으로 채웠는데, 두 화면의 플레이어 순서가 다를 수 있습니다. 이제 다시 확인하고, 순서가 다르면 추측하지 않고 이름을 비워 둡니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**내 언어로 쓰는 aLogs:** 앱 자체, 게임 위에 표시하는 모든 것, Sanctum Helper의 지도와 알림, 트레이, 업데이트 창, 설치 프로그램, 그리고 이 패치 노트까지 게임의 13개 언어를 모두 지원합니다. **게임 언어 사용**(일반 설정 › 일반, 기본값 켜짐)은 Aniimo에서 선택한 언어를 따르며, 게임에서 언어를 바꾸면 함께 바뀝니다. 끄면 언어를 직접 고를 수 있습니다. 로그인한 상태라면 그것이 AniiLogs 계정의 언어가 되며 웹사이트의 언어와 같으므로, 어느 쪽에서 바꾸든 둘 다 바뀝니다. 게임 속 이름은 해당 언어의 게임 표기를 따릅니다.",
      "**모든 언어로 게임 화면 읽기:** Aniimo를 13개 언어 중 어느 언어로 설정해도 aLogs가 그 언어 그대로 화면(보스 바, 결과 화면, 전투 데이터, 홀로그램 훈련, 알 쟁탈, 프로필)을 게임 자체의 단어로 읽습니다. 어떤 언어로 플레이하든 플레이가 기록되고 전송됩니다. 설치할 것은 없습니다. Windows에 그 언어의 문자 인식이 없으면(태국어, 또는 Windows OCR이 없는 중국어·일본어·한국어·러시아어) aLogs에 내장된 문자 인식으로 읽습니다. 플레이어 이름도 이제 중국어, 일본어, 태국어 문자로 읽습니다.",
      "**게임이 관리자 권한으로 실행 중이면** 대시보드와 Sanctum Helper 페이지에서 알려 줍니다. 이때 Windows가 Sanctum Helper의 누르고 있기 키와 컨트롤러 버튼, aLogs의 자동 입력이 게임에 닿지 못하게 막습니다. 게임을 일반 권한으로 실행하거나 **aLogs가 게임을 조작할 수 있게 하기**를 누르세요. Windows 관리자 권한 요청을 한 번 승인하면 게임을 닫을 때까지 미터와 Sanctum Helper가 관리자 권한으로 실행됩니다(aLogs 창은 그렇지 않습니다). aLogs 자체를 관리자 권한으로 실행하면 모든 부분이 이미 게임에 닿으므로 아무것도 묻지 않습니다.",
      "**일반 설정 › 계정:** AniiLogs 계정을 한곳에서: 로그인과 로그아웃, 연결된 캐릭터, 내 프로필을 볼 수 있는 사람(공개, 사용자 지정, 비공개), 사이트에 표시되는 이름, 내 플레이를 볼 수 있는 사람, 표시 이름이나 검색 엔진으로 찾을 수 있는지, 온라인 상태 표시. 계정에 저장되므로 웹사이트의 프로필 편집과 aLogs가 항상 같습니다. (전에는 리더보드 › 계정과 웹사이트에만 있었습니다.)",
      "**플러그인:** 이제 aLogs 밖에서 만든 플러그인도 AniiLogs가 검토하고 승인하면 실행할 수 있습니다. 일반 설정 › 플러그인에 승인된 플러그인이 모두 나오고, **설치**를 한 번 클릭하면 추가됩니다. 각각 사이드바에 자체 스위치와 페이지가 있는 자리가 생기고, 이름 아래에 버전이 표시됩니다. 제작자가 새 버전을 릴리스하면 약 15분 안에 그곳에 **업데이트 있음**이 표시됩니다(aLogs가 최소화되었거나 트레이에 있을 때도, 업데이트를 확인하면 바로). 한 번 클릭하면 aLogs를 다시 시작하지 않고 설치됩니다. AniiLogs가 철회한 버전은 더 이상 실행되지 않습니다. 일반 설정 › 플러그인에서는 설치 여부와 관계없이 각 플러그인이 한 줄로 표시되며, 이름 바로 옆에 **설치** 또는 **업데이트**가 있습니다.",
      "**Sanctum Helper가 이제 플러그인입니다:** 자체 릴리스(github.com/AniiLogs/SanctumHelper)에서 오며, 새 Sanctum 지도를 포함해 aLogs 업데이트와 별도로 스스로 업데이트됩니다.",
      "**플러그인 제작자를 위한 개발자 모드:** `--dev-plugins`로 aLogs를 시작하면 `%LOCALAPPDATA%\\aLogs\\plugins-dev`에 있는 서명되지 않은 자신의 플러그인도 실행하고, 일반 설정 › 플러그인에서 플러그인 폴더를 열고, 어떤 플러그인이든 다시 켤 때까지 완전히 끌 수 있습니다. 켜져 있는 동안 배너가 표시되며, aLogs를 다시 정상적으로 시작할 때까지 순위표에는 아무것도 전송되지 않습니다.",
      "**사이드바의 aLogs 이름 옆에 버전 표시:** \"v0.1.40\", 베타에서는 베타 번호와 함께 호박색으로 표시됩니다(\"v0.1.40 B14\").",
      "**새 플러그인 Aniimo Outings가 aLogs와 함께 설치되고 켜져 있습니다:** Aniimo가 외출에서 돌아올 때 보상 화면을 읽고, 가져온 것을 드롭 표를 위해 AniiLogs로 보냅니다. 사이드바에는 표시되지 않습니다. 원하지 않으면 일반 설정 › 플러그인에서 끄세요. 꺼진 상태로 유지됩니다.",
      "**이 PC에 저장된 게임 데이터 읽기:** 일반 설정 › 계정의 새 스위치. 게임이 실행되는 동안 aLogs는 플레이 중인 캐릭터에 대해 게임이 이 PC에 저장한 내용을 읽어, 플러그인이 화면에서 읽은 내용을 확인할 수 있게 합니다(Aniimo Outings는 나들이에서 가져온 것에 사용합니다). 이 데이터는 이 PC를 떠나지 않으며, 게임을 닫으면 삭제됩니다.",
      "**플러그인이 스스로 업데이트할 수 있습니다:** 일반 설정 › 플러그인에서 플러그인 줄의 **자동 업데이트**를 체크하면, aLogs가 승인된 새 버전을 직접 설치하고 플러그인을 다시 시작합니다. 플레이와 플레이 사이에만 하고, 플레이 도중에는 하지 않습니다 (aLogs가 최소화되었거나 트레이에 있어도 됩니다). 끝나면 알림이 뜹니다. 체크하지 않으면 꺼져 있습니다.",
      "**브라우저에서 보는 Sanctum Helper 실시간 지도:** Sanctum Helper 페이지의 **실시간 지도 열기**로 내 위치가 표시된 지하 궁전 전체 지도를 브라우저에서 볼 수 있어 다른 모니터에 띄울 수 있습니다. 확대, 이동, 전체 보기, 나 따라가기를 지원합니다. Sanctum Helper › 일반의 **내 네트워크의 다른 기기**를 켜면 같은 네트워크의 휴대폰이나 태블릿에서도 복사할 수 있는 비공개 주소로 열 수 있습니다. 열린 페이지가 없으면 아무것도 그리지 않습니다.",
      "**aLogs가 Holo-Battle Sim을 위해 내 Aniimo를 익힙니다:** Sim 훈련의 훈련 상세 화면이 열려 있는 동안 aLogs는 팀의 초상화를 게임이 이 PC에 저장한 팀과 맞춰 보고, 각각이 내 어느 Aniimo인지 기억합니다. 어느 Aniimo가 어느 것인지는 이 PC에만 남습니다. 순위표로 보내기가 켜져 있으면 Sim 팀이 종 이름으로 내 AniiLogs 계정에 전송되어, 웹사이트 팀 빌더의 **게임에서 가져오기**에 쓰입니다.",
      "**내 플레이 링크 복사:** 리더보드 › 전송에서 켜면(기본값은 꺼짐) 내 플레이가 리더보드에 오를 때마다 링크가 클립보드에 복사되어 Discord에 바로 붙여넣을 수 있습니다. 플레이 알림에 **링크 복사됨**이라고 표시됩니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**프로필로 팀원 인정:** 게임에서 다른 플레이어의 프로필을 열면(채팅, 친구 목록, 인사하기에서) aLogs가 표시된 이름과 UID를 AniiLogs로 보내, 내 런에서 그 플레이어의 자리가 그 사람의 계정으로 연결될 수 있게 합니다. 캐릭터가 연결된 경우에만 보내며, 파일에서는 아무것도 보내지 않습니다.",
      "**Sanctum Helper의 진단 이미지가 문제 신고와 함께 전송됩니다:** **일치에 실패하면 스크린샷 저장**이 켜져 있으면(Sanctum Helper › 감지 › 문제 해결) 최신 이미지가 신고에 포함됩니다. 전송 후 이미지는 삭제되고, ZIP은 선택한 기간(7~90일 또는 계속) 동안 aLogs 폴더에 보관됩니다.",
      "**…플레이어 카드로도:** 플레이어에게 인사하거나 클릭할 때 열리는 카드도 인식되므로 더 이상 프로필을 열 필요가 없습니다. 오픈 월드에서만 동작하며, 끝이 잘린 UID는 보내지 않습니다.",
      "**Aniimo 시즌 2 업데이트(12월 10일) 대응:** 미터와 순위표가 새 보스와 바뀐 보스를 알고, Interlink 주간은 1월 18일까지 이어지며, Sanctum Helper에 새 Sanctum 배치의 지도가 있습니다.",
      "**Sanctum 지도를 바로 보기 위한 팁:** 게임의 설정 › 표시 설정 › 베이크된 전역 조명이 꺼져 있으면 Sanctum Helper 페이지에서 켜도록 권합니다. 그러면 게임이 불러오는 Sanctum을 알려 주어, Sanctum Helper가 미니맵을 알아볼 때까지 기다리지 않고 바로 지도를 보여 줍니다.",
      "**Sanctum Helper가 비슷한 Sanctum을 더 안전하게 구별합니다:** 미니맵에서 두 배치가 비슷해 보이면 지도가 다른 부분을 비교하고, 탐색한 곳에 두 배치가 모두 맞는 동안에는 추측하지 않고 기다립니다.",
      "**문제 신고에 게임이 지역을 불러온 줄이 게임 자체 로그에서 함께 전송됩니다:** 잘못 인식된 Sanctum을 게임이 불러온 것과 비교할 수 있습니다.",
      "**aLogs가 화면을 캡처하는 즉시 조작이 돌아옵니다:** 알 쟁탈, 협동전, 홀로그램 훈련에서 aLogs는 화면을 읽고 스크린샷을 저장할 때까지만 조작을 붙잡으며, 전송은 백그라운드에서 이루어집니다. 알 쟁탈 랭킹 화면에서는 최대 15초 후 조작이 돌아오고, 화면은 그래도 읽혀서 전송됩니다.",
      "**aLogs가 보여 주는 모든 것이 이제 내 언어로:** AniiLogs 서버의 메시지(로그인, 프로필 사진, 문제 신고, 대시보드의 리더보드 줄), Sanctum Helper의 지도 라벨, 나침반과 키 이름, 플러그인 설명, 설치 프로그램의 언어 선택 창까지 포함합니다.",
      "**12월 11일 게임 업데이트(빌드 4168523) 반영:** 이름이 바뀐 보스(Alpha Thunderstorm Turbo, Alpha Jartillary)와 게임에 추가된 새 이름을 13개 언어 모두에서 인식하므로, 미터와 순위표가 게임과 똑같이 표시합니다.",
      "**플러그인은 필요할 때만 실행됩니다:** 각 플러그인이 언제 실행될지 스스로 정합니다. 게임과 함께, aLogs에서 해당 페이지가 열려 있는 동안만, 또는 항상. 사용하지 않는 플러그인은 PC에 부담을 주지 않습니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**홀로그램 훈련: 마지막에 결정된 스타일이 표시됩니다:** 승리 화면의 변신 보스를 읽으며, 보스마다 전투 스타일이 하나씩 정해져 있습니다. 이전에는 첫 번째 코어를 기준으로 삼아 다른 스타일로 표시될 수 있었습니다.",
      "**홀로그램 훈련: 마지막에 모든 회로를 읽습니다:** 결과 화면의 회로 목록을 1~2초 만에 멈추지 않고 끝까지 스크롤하므로, 기록이 모든 회로와 함께 전송됩니다. 최종 단계까지 강화한 코어도 제대로 셉니다.",
      "**홀로그램 훈련: 출구의 교환 알림에 직접 답할 수 있습니다:** 아이템을 교환하지 않고 나갈지 게임이 물으면, aLogs가 조작을 8초간 붙잡지 않고 답할 때까지 돌려줍니다.",
      "**Sanctum Helper 배치 브라우저가 게임이 꺼져 있어도 모든 배치를 표시:** Aniimo가 실행 중이 아니면 모든 배치가 깨진 그림으로 보였습니다.",
      "**유럽 서버: Sanctum Helper가 알 쟁탈 플레이를 인식합니다.** 유럽 서버는 게임 서버 이름을 아메리카 및 아시아 태평양과 다르게 붙이기 때문에, aLogs는 그곳에서 매치 중이라는 것을 알지 못했습니다.",
      "**게임에 로그인하기 전에 aLogs를 시작해도 캐릭터 연결이 작동합니다.** 프로필을 읽는 중일 때 앱에 표시됩니다.",
      "**알 쟁탈 경기가 다시 클립을 보냅니다:** 12월 11일 게임 업데이트 이후 일부 미터가 경기 클립을 보내지 않았습니다.",
      "**홀로그램 훈련: 출구 게이트 옆에서 보상 상자를 열어도 더 이상 입력이 8초 동안 막히지 않습니다.**",
      "**홀로그램 훈련: 시즌 2 이후 회로 화면이 다시 모든 회로를 읽습니다** (일부만 읽고 있었습니다).",
      "**홀로그램 훈련: aLogs가 회로 화면을 읽는 동안 컨트롤러 입력이 더 이상 게임에 전달되지 않습니다.**",
      "**Interlink 기록에 편성 화면 사진이 다시 함께 갑니다.** (시즌 2부터 편성 화면의 제목이 바뀌었습니다.)",
      "**홀로그램 훈련: 회로 화면의 제목이 잠깐 잘못 읽혀도 회로를 하나도 읽지 못한 채 기록이 전송되지 않습니다.** 또한 조작이 돌아온 뒤에 \"회로를 읽는 중\" 알림이 더 이상 뜨지 않습니다.",
      "**컨트롤러로 플레이할 때 게임 위 버튼에 컨트롤러 버튼이 표시됩니다:** 게임이 아이콘을 숨기는 동안에도 마지막으로 사용한 장치(컨트롤러 또는 키보드와 마우스)를 따르며, 컨트롤러 버튼만 설정한 경우에는 항상 그것을 표시합니다. 전에는 비어 있었습니다.",
      "**알 쟁탈전: 12월 10일 이후의 경기와 시즌 순위가 시즌 2로 집계됩니다:** aLogs가 여전히 시즌 1로 기록하고 있었습니다."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Correções",
     "items": [
      "**As atualizações de plug-ins aparecem sem reiniciar:** depois de um plug-in ser atualizado, o aLogs continuava a mostrar a página e o separador de definições antigos até o aLogs ser reiniciado. Agora os novos aparecem logo."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Plug-ins em dois separadores:** Definições gerais › Plug-ins tem agora **Os teus plug-ins**, todos os que tens com o seu interruptor, as suas definições e as suas atualizações, e **Plug-ins aprovados**, todos os que a AniiLogs aprovou, com **Instalar** para os adicionar ao teu aLogs.",
      "**O interruptor em Os teus plug-ins desliga um plug-in por completo:** não é executado e desaparece da barra lateral até o voltares a ligar ali. Os interruptores da barra lateral, o botão sobre o jogo e o seu atalho apenas põem em pausa os plug-ins ligados.",
      "**Os plug-ins podem sincronizar a tua lista:** com a sessão iniciada, um ponto que marcas como recolhido num plug-in fica marcado na tua lista no site, e vice-versa. O Overworld Map, um mapa em direto do mundo onde estás (Plug-ins aprovados), é o primeiro a usá-lo.",
      "**O atalho para ligar/desligar o aLogs responde de imediato:** um novo aviso sobre o jogo aparece logo por baixo do que ainda está visível, e sobe quando esse desaparece. O aviso do atalho nunca espera."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**O atalho para ligar/desligar o aLogs repõe tudo:** um plug-in que tinha desligado podia ficar desligado para sempre após algumas vezes (acontecia com o Aniimo Outings).",
      "**Interlink: os números ficam com o jogador certo quando alguém sai mais cedo:** os dados de combate mostram então menos cartões do que jogadores na equipa, e o aLogs atribuía-os aos jogadores errados. Agora guia-se pelo nome em cada cartão.",
      "**O teu perfil:** se o teu nome ainda não aparecia enquanto a página abria, o aLogs descartava tudo o que estava a ler nesse momento. Agora volta simplesmente a ver."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Correções",
     "items": [
      "**Interlink: uma partida terminada mais cedo pelo líder já não conta como boss derrotado:** se houvesse outra mensagem no ecrã nesse momento, o aLogs não via o aviso do jogo e a partida era enviada como vitória.",
      "**Interlink: os teus números ficam com o teu nome:** quando um nome no ecrã de resultados ainda não se conseguia ler, o aLogs usava o do ecrã da equipa, que pode mostrar os jogadores por outra ordem. Agora volta a ver e, se a ordem for diferente, deixa o nome vazio em vez de adivinhar."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**O aLogs no seu idioma:** a aplicação, tudo o que mostra sobre o jogo, os mapas e avisos do Sanctum Helper, a área de notificação, as janelas de atualização, o instalador e estas notas de atualização, nos 13 idiomas do jogo. **Usar o idioma do jogo** (Definições gerais › Geral, ativado por predefinição) segue o idioma que escolheu no Aniimo, e muda com ele quando o altera lá. Desative-o para escolher um idioma; com sessão iniciada, esse é o idioma da sua conta AniiLogs, o mesmo do site, por isso alterá-lo num dos dois altera ambos. Os nomes próprios do jogo usam os termos do jogo nesse idioma.",
      "**Os ecrãs do jogo são lidos em todos os idiomas:** com o Aniimo em qualquer um dos seus 13 idiomas, o aLogs passa a ler os seus ecrãs (barra do chefe, ecrãs de resultados, Dados de batalha, Simulador de Holobatalha, Roubo dos Ovos, o seu Perfil) nesse idioma, com as próprias palavras do jogo, por isso as suas partidas são registadas e enviadas seja qual for o idioma em que joga. Nada para instalar: quando o Windows não tem reconhecimento de texto para o idioma (tailandês, ou chinês, japonês, coreano e russo sem o seu OCR do Windows), o aLogs lê-o com o seu próprio leitor de texto incorporado. Os nomes dos jogadores também passam a ser lidos em caracteres chineses, japoneses e tailandeses.",
      "**Quando o jogo está a ser executado como administrador,** o Painel e a página do Sanctum Helper indicam-no: o Windows impede então que a tecla de manter e o botão do comando do Sanctum Helper e os toques automáticos do aLogs cheguem ao jogo. Inicie o jogo normalmente ou prima **Deixar o aLogs chegar ao jogo**: após um pedido de administrador do Windows, o medidor e o Sanctum Helper são executados como administrador até o jogo fechar (a janela do aLogs nunca). Com o próprio aLogs executado como administrador, tudo nele já chega ao jogo, por isso nada é perguntado.",
      "**Definições gerais › Conta:** a tua conta AniiLogs num só sítio: iniciar e terminar sessão, a tua personagem ligada, quem pode ver o teu perfil (Público, Personalizado ou Privado), o nome com que o site te mostra, quem pode ver As minhas partidas, ser encontrado pelo nome de apresentação ou em motores de busca, e Mostrar o meu estado online. Ficam guardadas na tua conta, por isso Editar perfil no site e o aLogs coincidem sempre. (Antes estavam em Classificações › Conta e só no site.)",
      "**Plug-ins:** o aLogs já pode executar plug-ins criados fora do aLogs, depois de a AniiLogs os analisar e aprovar. Definições gerais › Plug-ins mostra todos os plug-ins aprovados, e **Instalar** acrescenta um com um clique. Cada um tem o seu lugar na barra lateral, com interruptor, página e a versão por baixo do nome. Quando o criador publica uma versão nova, aparece aí **Atualização disponível** em cerca de 15 minutos (também com o aLogs minimizado ou na área de notificação, e logo quando procuras atualizações); um clique instala-a, sem reiniciar o aLogs. Uma versão que a AniiLogs retire deixa de correr. Em Definições gerais › Plug-ins, cada plug-in, instalado ou não, é uma linha, com **Instalar** ou **Atualizar** mesmo ao lado do nome.",
      "**O Sanctum Helper é agora um plug-in:** vem das suas próprias versões (github.com/AniiLogs/SanctumHelper) e atualiza-se sozinho, incluindo novos mapas do Sanctum, entre atualizações do aLogs.",
      "**Modo de programador, para criadores de plug-ins:** inicia o aLogs com `--dev-plugins` para executar também o teu próprio plug-in sem assinatura a partir de `%LOCALAPPDATA%\\aLogs\\plugins-dev`, abrir a pasta de plug-ins em Definições gerais › Plug-ins e desligar por completo qualquer plug-in até o voltares a ligar. Uma faixa indica que está ativo, e nada é enviado para as classificações até o aLogs voltar a iniciar normalmente.",
      "**A versão do aLogs ao lado do nome na barra lateral:** «v0.1.40», ou com o número da beta em âmbar numa beta («v0.1.40 B14»).",
      "**Aniimo Outings, um plug-in novo, vem com o aLogs e está ligado:** lê o ecrã de recompensas quando os teus Aniimo voltam de uma saída e envia o que trouxeram para o AniiLogs, para as tabelas de saque. Não tem lugar na barra lateral: se não o quiseres, desliga-o em Definições gerais › Plug-ins; fica desligado.",
      "**Ler os dados guardados do jogo neste PC:** um novo interruptor em Definições gerais › Conta. Enquanto o jogo está aberto, o aLogs lê o que o jogo guarda neste PC para a personagem com que jogas, para que os plug-ins possam confirmar o que leem do ecrã (o Aniimo Outings usa-o para o que as tuas saídas trouxeram). Nunca sai deste PC e é apagado quando o jogo fecha.",
      "**Os plug-ins podem atualizar-se sozinhos:** marca **Atualizar automaticamente** na linha de um plug-in em Definições gerais › Plug-ins, e o aLogs instala sozinho cada versão aprovada nova e reinicia o plug-in, só entre partidas, nunca a meio de uma (também com o aLogs minimizado ou na área de notificação). Um aviso diz quando terminou. Fica desligado se não o marcares.",
      "**O mapa ao vivo do Sanctum Helper no navegador:** **Abrir o mapa ao vivo** na página do Sanctum Helper mostra o mapa completo do Santuário contigo nele no teu navegador, para pores noutro monitor; aproxima, desloca, ajusta ou deixa-o seguir-te. Em Sanctum Helper › Geral, **Outros dispositivos da minha rede** deixa um telemóvel ou tablet na mesma rede abri-lo também, com um endereço privado para copiar. Não desenha nada enquanto nenhuma página estiver aberta.",
      "**O aLogs aprende os seus Aniimo para o Holo-Battle Sim:** enquanto o ecrã de detalhes do treino de uma prova do Sim está aberto, o aLogs compara os retratos da equipa com a equipa que o jogo guarda neste PC e memoriza qual dos seus Aniimo é cada um. Qual Aniimo é qual fica neste PC. Com o envio para as classificações ligado, as suas equipas do Sim vão para a sua conta AniiLogs como espécies, para **Importar do jogo** no criador de equipas do site.",
      "**Copiar a ligação da minha partida:** ative em Classificações › Envio (desativado por predefinição) e, sempre que uma das suas partidas estiver nas classificações, a ligação dela fica na área de transferência, pronta a colar no Discord. O aviso da partida diz **Ligação copiada**."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**Os colegas de equipa são reconhecidos pelo Perfil:** quando abres o Perfil de outro jogador no jogo (no chat, na lista de amigos ou em Cumprimentar), o aLogs envia ao AniiLogs o nome e o UID mostrados, para que o lugar desse jogador nas tuas corridas possa ir para a conta dele. Só com a tua personagem associada; nada é enviado a partir de ficheiros.",
      "**As imagens de diagnóstico do Sanctum Helper vão com «Comunicar um problema»:** com **Guardar capturas de ecrã quando a correspondência falha** ligado (Sanctum Helper › Deteção › Resolução de problemas), o relatório leva as mais recentes. Depois de enviado, são apagadas e um ZIP fica na pasta do aLogs durante o tempo que escolheres (7 a 90 dias, ou sempre).",
      "**…e pelo cartão de jogador:** o cartão que abre quando cumprimentas um jogador (ou clicas nele) também conta, por isso já não precisas de abrir o Perfil. Só no mundo aberto, e nunca um UID cujo fim o cartão corta.",
      "**Pronto para a atualização da Temporada 2 de Aniimo (10 dez.):** o medidor e as classificações conhecem os chefes novos e alterados, as semanas de Interlink vão até 18 de janeiro e o Sanctum Helper tem mapas das novas disposições de Sanctum.",
      "**Uma dica para mapas de Sanctum imediatos:** com Configurações › Vídeo › Iluminação Global Pré-calculada desligada no jogo, a página do Sanctum Helper sugere ligá-la. O jogo passa a indicar que Sanctum carrega, e o Sanctum Helper mostra logo o seu mapa em vez de esperar até reconhecer o seu minimapa.",
      "**O Sanctum Helper distingue com mais segurança Sanctums parecidos:** quando dois esquemas parecem iguais no seu minimapa, compara as partes em que os mapas diferem, e espera em vez de adivinhar enquanto ambos ainda corresponderem ao que explorou.",
      "**Comunicar um problema envia as linhas em que o jogo carrega as suas áreas,** do próprio registo do jogo, para que um Sanctum mal identificado possa ser comparado com o que o jogo carregou.",
      "**Os seus controlos voltam assim que o aLogs captura o ecrã:** no Roubo dos Ovos, na Interligação e no Simulador de Holobatalha, o aLogs retém os seus controlos só até o ecrã ser lido e as capturas de ecrã guardadas; o envio é feito em segundo plano. No ecrã de ranque do Roubo dos Ovos, voltam após 15 s no máximo, e o ecrã continua a ser lido e enviado.",
      "**Tudo o que o aLogs mostra está agora no seu idioma,** incluindo as mensagens do servidor do AniiLogs (início de sessão, fotos do perfil, Comunicar um problema, a linha das classificações no Painel), as etiquetas do mapa, a bússola e os nomes das teclas do Sanctum Helper, as descrições dos plug-ins e a janela de idioma do instalador.",
      "**Atualizado com a atualização do jogo de 11 de dez. (build 4168523):** os chefes renomeados (Alpha Thunderstorm Turbo, Alpha Jartillary) e os nomes novos que o jogo acrescentou são conhecidos nas 13 línguas, por isso o medidor e as classificações mostram-nos como o jogo.",
      "**Os plug-ins só correm quando são precisos:** cada plug-in indica quando corre: com o jogo, só enquanto a sua página está aberta no aLogs, ou sempre. Um que não esteja a usar não custa nada ao seu PC."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**Simulador de Holobatalha: o estilo mostrado é aquele com que acabas:** o aLogs lê o teu alfa no ecrã de vitória, e cada alfa pertence a um só estilo. Antes guiava-se pelo teu primeiro núcleo, por isso uma partida podia aparecer com o estilo errado.",
      "**Simulador de Holobatalha: no fim são lidas todas as engenhocas:** o aLogs percorre toda a lista de engenhocas no ecrã de resultados em vez de parar ao fim de um ou dois segundos, por isso a tua partida é enviada com todas. Um núcleo melhorado até ao nível final conta por inteiro.",
      "**Simulador de Holobatalha: és tu que respondes ao aviso de troca na saída:** quando o jogo pergunta se queres sair sem trocar os teus itens, o aLogs devolve-te os controlos até responderes, em vez de os reter 8 segundos.",
      "**O navegador de disposições do Sanctum Helper mostra todas com o jogo fechado:** sem o Aniimo aberto, mostrava uma imagem partida em cada uma.",
      "**Servidor da Europa: o Sanctum Helper vê as suas partidas do Roubo dos Ovos.** O servidor da Europa dá nomes aos servidores de jogo de forma diferente das Américas e da Ásia-Pacífico, por isso o aLogs nunca sabia que estava numa partida lá.",
      "**Associar personagem funciona mesmo que o aLogs tenha arrancado antes de entrares no jogo,** e a app mostra quando o teu Perfil está a ser lido.",
      "**As partidas do Roubo dos Ovos voltam a enviar os clips:** desde a atualização do jogo de 11 de dez., alguns medidores não enviavam clips com uma partida.",
      "**Simulador: abrir um baú de recompensa junto ao portão de saída já não retém as tuas ações durante 8 segundos.**",
      "**Simulador: o ecrã de Engenhocas volta a ler todas as engenhocas desde a Temporada 2** (só lia algumas).",
      "**Simulador: o teu comando já não chega ao jogo enquanto o aLogs lê o ecrã de Engenhocas.**",
      "**As partidas de Interlink voltam a levar a imagem de Formação** (o ecrã de Formação tem um título novo desde a Temporada 2).",
      "**Simulador: uma partida já não é enviada sem nenhuma engenhoca lida** quando o título do ecrã de Engenhocas é mal lido por um instante, e o aviso «A ler as engenhocas» já não aparece depois de recuperares os controlos.",
      "**O botão sobre o jogo mostra o botão do comando sempre que jogas com comando:** segue o que usaste por último, comando ou teclado e rato, também enquanto o jogo esconde os ícones, e se só tiveres um botão do comando definido, mostra-o sempre. Antes ficava em branco.",
      "**Operação: Roubo dos Ovos: partidas e classificações desde 10 de dezembro contam para a Temporada 2:** o aLogs ainda as guardava na Temporada 1."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Исправлено",
     "items": [
      "**Обновления плагинов видны без перезапуска:** после обновления плагина aLogs показывал его старую страницу и старую вкладку настроек, пока вы не перезапустите aLogs. Теперь новые появляются сразу."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Плагины в двух вкладках:** в разделе «Общие настройки › Плагины» теперь есть **Ваши плагины** — все ваши плагины с переключателем, настройками и обновлениями — и **Одобренные плагины** — все, что одобрил AniiLogs, с кнопкой **Установить**.",
      "**Переключатель в «Ваших плагинах» выключает плагин полностью:** он не работает и исчезает с боковой панели, пока вы не включите его там снова. Переключатели боковой панели, кнопка поверх игры и её горячая клавиша лишь приостанавливают включённые плагины.",
      "**Плагины могут синхронизировать ваш чек-лист:** если вы вошли в аккаунт, метка, отмеченная собранной в плагине, отмечается и в чек-листе на сайте, и наоборот. Первым это использует Overworld Map — живая карта мира, в котором вы находитесь (Одобренные плагины).",
      "**Горячая клавиша включения aLogs отвечает сразу:** новое уведомление поверх игры появляется сразу под тем, что ещё видно, и поднимается, когда то исчезнет. Уведомление горячей клавиши никогда не ждёт."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Горячая клавиша включения aLogs возвращает всё:** после нескольких нажатий выключенный ею плагин мог остаться выключенным навсегда (так было с Aniimo Outings).",
      "**Interlink: цифры остаются у нужного игрока, если кто-то вышел раньше:** в данных боя тогда меньше карточек, чем было игроков, и aLogs отдавал их не тем игрокам. Теперь он смотрит на имя на каждой карточке.",
      "**Ваш профиль:** если имя ещё не появилось, пока открывалась страница, aLogs терял всё, что читал в этот момент. Теперь он просто смотрит ещё раз."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Исправлено",
     "items": [
      "**Interlink: забег, который лидер завершил досрочно, больше не считается победой над боссом:** если в этот момент на экране было другое сообщение, aLogs пропускал уведомление игры, и забег отправлялся как победа.",
      "**Interlink: ваши цифры остаются с вашим именем:** если имя на экране результатов ещё не читалось, aLogs брал его с экрана команды, где порядок игроков может быть другим. Теперь он смотрит ещё раз, а если порядок отличается, оставляет имя пустым, а не угадывает."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**aLogs на вашем языке:** приложение, всё, что оно показывает поверх игры, карты и уведомления Sanctum Helper, значок в трее, окна обновления, установщик и эти примечания к обновлению — на всех 13 языках игры. **Использовать язык игры** (Общие настройки › Общие, включено по умолчанию) следует за языком, выбранным вами в Aniimo, и меняется вместе с ним, когда вы меняете его там. Выключите, чтобы выбрать язык самостоятельно; если вы вошли в аккаунт, это язык вашего аккаунта AniiLogs, тот же, что и на сайте, поэтому его изменение в одном месте меняет его в обоих. Игровые названия используют формулировки игры на этом языке.",
      "**Экраны игры читаются на любом языке:** если в Aniimo выбран любой из 13 языков, aLogs теперь читает её экраны (полоса босса, экраны результатов, «О бое», Голосимулятор боя, «Кража яиц», ваш профиль) на этом языке, по собственным словам игры, поэтому ваши забеги записываются и отправляются, на каком бы языке вы ни играли. Ничего устанавливать не нужно: если у Windows нет распознавания текста для этого языка (тайский, а также китайский, японский, корейский и русский без их OCR Windows), aLogs читает его своим встроенным распознаванием текста. Имена игроков теперь читаются и китайскими, японскими и тайскими буквами.",
      "**Если игра запущена от имени администратора,** панель и страница Sanctum Helper сообщают об этом: Windows тогда не пропускает к игре клавишу удержания и кнопку контроллера Sanctum Helper и автоматические нажатия aLogs. Запустите игру обычным образом или нажмите **Дать aLogs доступ к игре**: после одного запроса администратора Windows счетчик и Sanctum Helper работают от имени администратора, пока игра не закроется (окно aLogs — никогда). Если сам aLogs запущен от имени администратора, всё в нём уже достаёт до игры, и ничего не спрашивается.",
      "**Общие настройки › Учётная запись:** ваша учётная запись AniiLogs в одном месте: вход и выход, привязанный персонаж, кто видит ваш профиль (публичный, выборочный или закрытый), имя, под которым вас показывает сайт, кто видит «Мои забеги», можно ли найти вас по отображаемому имени или в поисковиках, и показ статуса в сети. Всё хранится в учётной записи, поэтому «Редактировать профиль» на сайте и aLogs всегда совпадают. (Раньше это было в Таблицы лидеров › Учётная запись и только на сайте.)",
      "**Плагины:** теперь aLogs может запускать плагины, созданные вне aLogs, после того как AniiLogs их проверит и одобрит. В Общих настройках › Плагины перечислены все одобренные плагины, а **Установить** добавляет любой одним щелчком. У каждого своё место на боковой панели со своим переключателем, страницей и версией под названием. Когда автор выпускает новую версию, там примерно в течение 15 минут появляется **Есть обновление** (даже когда aLogs свёрнут или в трее, и сразу, когда вы проверяете обновления); один щелчок — и она установлена, без перезапуска aLogs. Версия, отозванная AniiLogs, больше не запускается. В разделе Общие настройки › Плагины каждый плагин, установленный или нет, занимает одну строку, а **Установить** или **Обновить** — прямо рядом с его названием.",
      "**Sanctum Helper теперь плагин:** он приходит из собственных релизов (github.com/AniiLogs/SanctumHelper) и обновляется сам, включая новые карты Sanctum, между обновлениями aLogs.",
      "**Режим разработчика для авторов плагинов:** запустите aLogs с `--dev-plugins`, чтобы также запускать свой неподписанный плагин из `%LOCALAPPDATA%\\aLogs\\plugins-dev`, открывать папку плагинов из Общих настроек › Плагины и полностью отключать любой плагин, пока не включите его снова. Баннер показывает, что режим включён, и в таблицы лидеров ничего не отправляется, пока aLogs снова не запустится обычным образом.",
      "**Версия aLogs рядом с его названием на боковой панели:** «v0.1.40», а в бета-версии — с номером беты янтарным цветом («v0.1.40 B14»).",
      "**Новый плагин Aniimo Outings входит в aLogs и включён:** он читает экран наград, когда ваши Aniimo возвращаются с прогулки, и отправляет принесённое в AniiLogs для таблиц добычи. В боковой панели его нет: если он вам не нужен, выключите его в разделе Общие настройки › Плагины — он останется выключенным.",
      "**Чтение сохранённых данных игры на этом ПК:** новый переключатель в разделе Общие настройки › Аккаунт. Пока игра запущена, aLogs читает то, что игра сохраняет на этом ПК для персонажа, за которого вы играете, чтобы плагины могли проверить то, что они считывают с экрана (Aniimo Outings использует это для того, что принесли ваши вылазки). Данные никогда не покидают этот ПК и удаляются, когда игра закрывается.",
      "**Плагины могут обновляться сами:** отметьте **Автообновление** в строке плагина в Общие настройки › Плагины, и aLogs сам установит каждую новую одобренную версию и перезапустит плагин — только между забегами, никогда посреди забега (и когда aLogs свёрнут или в трее). Об окончании сообщит уведомление. Без отметки это выключено.",
      "**Живая карта Sanctum Helper в браузере:** кнопка **Открыть живую карту** на странице Sanctum Helper показывает всю карту Святилища с вами на ней в браузере, чтобы вывести её на другой монитор; приближайте, двигайте, вписывайте её или включите слежение за вами. В Sanctum Helper › Общие переключатель **Другие устройства в моей сети** позволяет открыть её и с телефона или планшета в той же сети, по личному адресу, который можно скопировать. Пока ни одна страница не открыта, она ничего не рисует.",
      "**aLogs запоминает ваших Aniimo для Holo-Battle Sim:** пока открыт экран с деталями тренировки испытания Sim, aLogs сопоставляет портреты команды с командой, которую игра хранит на этом ПК, и запоминает, кто из ваших Aniimo каждый из них. Какой Aniimo какой, остаётся на этом ПК. Если отправка в рейтинги включена, ваши команды Sim уходят в ваш аккаунт AniiLogs в виде видов, для **Импорта из игры** в конструкторе команд на сайте.",
      "**Копировать ссылку на мой забег:** включите в разделе «Таблицы лидеров › Отправка» (по умолчанию выключено), и каждый раз, когда ваш забег появляется в таблицах лидеров, ссылка на него копируется в буфер обмена: её можно сразу вставить в Discord. В уведомлении о забеге написано **Ссылка скопирована**."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**Напарники засчитываются по их профилю:** когда вы открываете в игре профиль другого игрока (из чата, списка друзей или через «Поздороваться»), aLogs отправляет в AniiLogs показанные имя и UID, чтобы его место в ваших забегах могло перейти к его аккаунту. Только при привязанном персонаже; из файлов ничего не отправляется.",
      "**Диагностические снимки Sanctum Helper уходят с «Сообщить о проблеме»:** при включённом **Сохранять скриншоты, когда совпадение не найдено** (Sanctum Helper › Распознавание › Устранение неполадок) отчёт берёт самые свежие из них. После отправки они удаляются, а ZIP с ними хранится в папке aLogs столько, сколько вы выберете (от 7 до 90 дней или всегда).",
      "**…и по карточке игрока:** карточка, которая открывается, когда вы приветствуете игрока (или нажимаете на него), тоже учитывается, так что открывать его профиль больше не нужно. Только в открытом мире, и никогда UID с обрезанным концом.",
      "**Готов к обновлению 2-го сезона Aniimo (10 дек.):** счётчик и таблицы лидеров знают новых и изменённых боссов, недели Interlink расписаны до 18 января, а у Sanctum Helper есть карты новых раскладок Sanctum.",
      "**Совет для мгновенных карт Sanctum:** если в игре выключено Настройки › Изображение › Предварительно рассчитанное глобальное освещение, страница Sanctum Helper предлагает его включить. Тогда игра сообщает, какой Sanctum загружает, и Sanctum Helper сразу показывает его карту, не дожидаясь, пока узнает вашу мини-карту.",
      "**Sanctum Helper надежнее различает похожие Sanctum:** когда две раскладки выглядят одинаково на вашей мини-карте, он сравнивает места, где их карты различаются, и ждет вместо догадки, пока обе еще подходят к тому, что вы исследовали.",
      "**«Сообщить о проблеме» отправляет строки, в которых игра загружает свои зоны,** из ее собственного журнала, чтобы неверно определенный Sanctum можно было сверить с тем, что загрузила игра.",
      "**Управление возвращается, как только aLogs захватил экран:** в «Краже яиц», командном бою и голосимуляторе боя aLogs удерживает управление только до тех пор, пока экран не прочитан и его скриншоты не сохранены; отправка идет в фоне. На экране ранга «Кражи яиц» управление возвращается не позже чем через 15 с, а экран все равно читается и отправляется.",
      "**Всё, что показывает aLogs, теперь на вашем языке,** включая сообщения сервера AniiLogs (вход, фото профиля, «Сообщить о проблеме», строка таблиц лидеров на Панели), подписи на карте, компас и названия клавиш Sanctum Helper, описания плагинов и окно выбора языка установщика.",
      "**С учётом обновления игры от 11 дек. (сборка 4168523):** переименованные боссы (Alpha Thunderstorm Turbo, Alpha Jartillary) и новые имена, добавленные игрой, известны на всех 13 языках, поэтому измеритель и рейтинги показывают их так же, как игра.",
      "**Плагины работают, только когда нужны:** каждый плагин сам указывает, когда он работает: вместе с игрой, только пока его страница открыта в aLogs, или всегда. Плагин, которым вы сейчас не пользуетесь, не нагружает ваш ПК."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Голосимулятор боя: показывается стиль, с которым вы закончили:** aLogs считывает вашего альфу на экране победы, а каждый альфа относится только к одному стилю. Раньше стиль определялся по первому ядру, и забег мог получить не тот стиль.",
      "**Голосимулятор боя: в конце читаются все гаджеты:** aLogs прокручивает весь список гаджетов на экране результатов, а не останавливается через секунду-другую, поэтому забег отправляется со всеми гаджетами. Ядро, улучшенное до последнего уровня, считается полностью.",
      "**Голосимулятор боя: на вопрос об обмене у выхода отвечаете вы:** когда игра спрашивает, хотите ли вы уйти, не обменяв предметы, aLogs возвращает управление, пока вы не ответите, а не удерживает его 8 секунд.",
      "**Обозреватель раскладок Sanctum Helper показывает все раскладки при закрытой игре:** без запущенной Aniimo вместо каждой была битая картинка.",
      "**Европейский сервер: Sanctum Helper видит ваши забеги в «Краже яиц».** Европейский сервер называет свои игровые серверы иначе, чем Америка и Азиатско-Тихоокеанский регион, поэтому aLogs не знал, что вы там в матче.",
      "**Привязка персонажа работает, даже если aLogs был запущен до входа в игру,** а приложение показывает, когда читается ваш профиль.",
      "**Матчи «Кражи яиц» снова отправляют клипы:** после обновления игры 11 дек. некоторые измерители не отправляли клипы с матчем.",
      "**Голосимулятор: открытие сундука с наградой рядом с выходными вратами больше не задерживает ваш ввод на 8 секунд.**",
      "**Голосимулятор: экран гаджетов снова читает все гаджеты после Сезона 2** (читалась только часть).",
      "**Голосимулятор: ваш контроллер больше не влияет на игру, пока aLogs читает экран гаджетов.**",
      "**Забеги Interlink снова отправляются с картинкой экрана группы** (с 2-го сезона у этого экрана новый заголовок).",
      "**Голосимулятор: забег больше не отправляется без прочитанных гаджетов,** если заголовок экрана гаджетов на миг прочитан неверно, а уведомление «Читаем гаджеты» больше не появляется после возврата управления.",
      "**Кнопка поверх игры показывает кнопку геймпада, когда вы играете с геймпадом:** она следует за тем, чем вы пользовались последним, геймпадом или клавиатурой и мышью, даже пока игра скрывает свои значки, а если задана только кнопка геймпада, показывает её всегда. Раньше там было пусто.",
      "**Операция «Кража яиц»: матчи и сезонные места с 10 декабря идут в 2-й сезон:** aLogs всё ещё записывал их в 1-й."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "แก้ไข",
     "items": [
      "**อัปเดตปลั๊กอินแล้วเห็นผลโดยไม่ต้องเริ่มใหม่:** ก่อนหน้านี้หลังอัปเดตปลั๊กอิน aLogs ยังแสดงหน้าและแท็บการตั้งค่าเดิมจนกว่าจะเริ่ม aLogs ใหม่ ตอนนี้ของใหม่จะแสดงทันที"
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**ปลั๊กอินแบ่งเป็นสองแท็บ:** การตั้งค่าทั่วไป › ปลั๊กอิน มี **ปลั๊กอินของคุณ** รวมปลั๊กอินที่คุณมีพร้อมสวิตช์ การตั้งค่า และการอัปเดต และ **ปลั๊กอินที่อนุมัติแล้ว** รวมทุกตัวที่ AniiLogs อนุมัติ พร้อมปุ่ม **ติดตั้ง** เพื่อเพิ่มลงใน aLogs ของคุณ",
      "**สวิตช์ในปลั๊กอินของคุณปิดปลั๊กอินอย่างสมบูรณ์:** จะไม่ทำงานและหายไปจากแถบด้านข้าง จนกว่าคุณจะเปิดอีกครั้งที่นั่น ส่วนสวิตช์ในแถบด้านข้าง ปุ่มบนเกม และปุ่มลัด จะแค่หยุดปลั๊กอินที่เปิดอยู่ชั่วคราว",
      "**ปลั๊กอินซิงก์กับเช็กลิสต์ของคุณได้:** เมื่อลงชื่อเข้าใช้ หมุดที่คุณทำเครื่องหมายว่าเก็บแล้วในปลั๊กอินจะถูกติ๊กในเช็กลิสต์บนเว็บไซต์ และในทางกลับกันด้วย Overworld Map แผนที่สดของโลกที่คุณอยู่ (ปลั๊กอินที่อนุมัติแล้ว) เป็นตัวแรกที่ใช้",
      "**ปุ่มลัดเปิด/ปิด aLogs ตอบสนองทันที:** การแจ้งเตือนใหม่บนเกมจะแสดงทันทีใต้อันที่ยังแสดงอยู่ และเลื่อนขึ้นเมื่ออันนั้นหายไป การแจ้งเตือนของปุ่มลัดไม่ต้องรอเลย"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**ปุ่มลัดเปิด/ปิด aLogs นำทุกอย่างกลับมา:** ก่อนหน้านี้หลังกดหลายครั้ง ปลั๊กอินที่ถูกปิดอาจปิดค้างตลอดไป (เกิดกับ Aniimo Outings)",
      "**Interlink: ตัวเลขอยู่กับผู้เล่นที่ถูกต้องเมื่อมีคนออกก่อน:** ข้อมูลการต่อสู้จะแสดงการ์ดน้อยกว่าจำนวนผู้เล่นในทีม และ aLogs เคยให้ตัวเลขผิดคน ตอนนี้ดูจากชื่อบนการ์ดแต่ละใบ",
      "**โปรไฟล์ของคุณ:** ถ้าชื่อยังไม่ขึ้นตอนที่หน้ากำลังเปิด aLogs เคยทิ้งทุกอย่างที่กำลังอ่านอยู่ ตอนนี้จะอ่านใหม่อีกครั้ง"
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "แก้ไข",
     "items": [
      "**Interlink: รอบที่หัวหน้าทีมจบก่อนเวลาไม่ถูกนับเป็นการล้มบอสอีกต่อไป:** ถ้ามีข้อความอื่นขึ้นบนหน้าจอในเวลาเดียวกัน aLogs จะพลาดข้อความแจ้งของเกม และส่งรอบนั้นเป็นการล้มบอส",
      "**Interlink: ตัวเลขของคุณอยู่กับชื่อของคุณ:** เมื่อยังอ่านชื่อบนหน้าผลลัพธ์ไม่ได้ aLogs เคยใช้ชื่อจากหน้าทีมแทน ซึ่งอาจเรียงผู้เล่นต่างกัน ตอนนี้ aLogs จะอ่านอีกครั้ง และถ้าลําดับต่างกันจะเว้นชื่อว่างไว้แทนการเดา"
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**aLogs ในภาษาของคุณ:** ตัวแอป ทุกอย่างที่แสดงบนเกม แผนที่และการแจ้งเตือนของ Sanctum Helper ไอคอนในถาดระบบ หน้าต่างอัปเดต ตัวติดตั้ง และบันทึกแพตช์นี้ มีครบทั้ง 13 ภาษาของเกม **ใช้ภาษาของเกม** (การตั้งค่าทั่วไป › ทั่วไป เปิดอยู่เป็นค่าเริ่มต้น) จะใช้ภาษาที่คุณเลือกไว้ใน Aniimo และเปลี่ยนตามเมื่อคุณเปลี่ยนภาษาในเกม ปิดตัวเลือกนี้เพื่อเลือกภาษาเอง เมื่อเข้าสู่ระบบอยู่ ภาษานั้นคือภาษาของบัญชี AniiLogs ของคุณ ซึ่งเป็นภาษาเดียวกับบนเว็บไซต์ การเปลี่ยนที่ใดที่หนึ่งจึงเปลี่ยนทั้งสองที่ ชื่อต่างๆ ของเกมใช้คำของเกมในภาษานั้น",
      "**อ่านหน้าจอของเกมได้ทุกภาษา:** เมื่อตั้ง Aniimo เป็นภาษาใดก็ได้จาก 13 ภาษา ตอนนี้ aLogs จะอ่านหน้าจอของเกม (แถบบอส หน้าจอผลลัพธ์ ข้อมูลการต่อสู้ จําลองศึกโฮโล ขโมยไข่ และโปรไฟล์ของคุณ) ในภาษานั้นด้วยคำของเกมเอง รอบการเล่นของคุณจึงถูกบันทึกและส่งไม่ว่าคุณจะเล่นภาษาใด ไม่ต้องติดตั้งอะไร: เมื่อ Windows ไม่มีการรู้จำข้อความสำหรับภาษานั้น (ภาษาไทย หรือจีน ญี่ปุ่น เกาหลี และรัสเซียที่ไม่มี OCR ของ Windows) aLogs จะอ่านด้วยตัวอ่านข้อความในตัวของมันเอง ตอนนี้ยังอ่านชื่อผู้เล่นที่เป็นตัวอักษรจีน ญี่ปุ่น และไทยได้ด้วย",
      "**เมื่อเกมทำงานในฐานะผู้ดูแลระบบ** แดชบอร์ดและหน้า Sanctum Helper จะแจ้งให้ทราบ เพราะ Windows จะกันปุ่มกดค้างและปุ่มคอนโทรลเลอร์ของ Sanctum Helper รวมถึงการกดอัตโนมัติของ aLogs ไม่ให้ถึงเกม ให้เปิดเกมตามปกติ หรือกด **ให้ aLogs เข้าถึงเกม** หลังอนุมัติคำขอผู้ดูแลระบบของ Windows หนึ่งครั้ง มิเตอร์และ Sanctum Helper จะทำงานในฐานะผู้ดูแลระบบจนกว่าเกมจะปิด (หน้าต่าง aLogs ไม่เคยเป็น) หากรัน aLogs เองในฐานะผู้ดูแลระบบ ทุกส่วนของ aLogs เข้าถึงเกมได้อยู่แล้ว จึงไม่ถามอะไร",
      "**การตั้งค่าทั่วไป › บัญชี:** บัญชี AniiLogs ของคุณในที่เดียว: ลงชื่อเข้าและออก ตัวละครที่เชื่อมไว้ ใครเห็นโปรไฟล์ของคุณได้ (สาธารณะ กำหนดเอง หรือส่วนตัว) ชื่อที่เว็บไซต์ใช้แสดงคุณ ใครเห็นรอบของฉันได้ การให้ค้นหาคุณด้วยชื่อที่แสดงหรือในเครื่องมือค้นหา และการแสดงสถานะออนไลน์ ทั้งหมดเก็บไว้กับบัญชีของคุณ แก้ไขโปรไฟล์บนเว็บไซต์กับ aLogs จึงตรงกันเสมอ (ก่อนหน้านี้อยู่ที่กระดานจัดอันดับ › บัญชี และบนเว็บไซต์เท่านั้น)",
      "**ปลั๊กอิน:** ตอนนี้ aLogs รันปลั๊กอินที่สร้างนอก aLogs ได้แล้ว เมื่อ AniiLogs ตรวจและอนุมัติแล้ว การตั้งค่าทั่วไป › ปลั๊กอิน แสดงปลั๊กอินที่อนุมัติแล้วทั้งหมด และ **ติดตั้ง** เพิ่มได้ในคลิกเดียว แต่ละตัวมีที่ของตัวเองในแถบด้านข้าง พร้อมสวิตช์ หน้า และเวอร์ชันใต้ชื่อ เมื่อผู้สร้างออกเวอร์ชันใหม่ จะแสดง **มีอัปเดต** ที่นั่นภายในราว 15 นาที (แม้ aLogs ถูกย่อหรืออยู่ในถาด และทันทีเมื่อคุณตรวจหาอัปเดต) คลิกครั้งเดียวเพื่อติดตั้งโดยไม่ต้องรีสตาร์ต aLogs เวอร์ชันที่ AniiLogs ถอนจะหยุดทำงาน ใน การตั้งค่าทั่วไป › ปลั๊กอิน ปลั๊กอินแต่ละตัว ไม่ว่าจะติดตั้งแล้วหรือไม่ อยู่ในแถวเดียว โดยมีปุ่ม **ติดตั้ง** หรือ **อัปเดต** อยู่ข้างชื่อ",
      "**Sanctum Helper เป็นปลั๊กอินแล้ว:** มาจากรีลีสของตัวเอง (github.com/AniiLogs/SanctumHelper) และอัปเดตได้เอง รวมถึงแผนที่ Sanctum ใหม่ ระหว่างอัปเดตของ aLogs",
      "**โหมดนักพัฒนา สำหรับผู้สร้างปลั๊กอิน:** เริ่ม aLogs ด้วย `--dev-plugins` เพื่อรันปลั๊กอินของคุณเองที่ยังไม่ได้ลงลายเซ็นจาก `%LOCALAPPDATA%\\aLogs\\plugins-dev` เปิดโฟลเดอร์ปลั๊กอินจาก การตั้งค่าทั่วไป › ปลั๊กอิน และปิดปลั๊กอินใดก็ได้อย่างสมบูรณ์จนกว่าจะเปิดอีกครั้ง แบนเนอร์จะบอกว่าโหมดนี้เปิดอยู่ และจะไม่ส่งอะไรไปยังลีดเดอร์บอร์ดจนกว่า aLogs จะเริ่มแบบปกติอีกครั้ง",
      "**เวอร์ชันของ aLogs ข้างชื่อในแถบด้านข้าง:** \"v0.1.40\" หรือมีหมายเลขเบต้าเป็นสีอำพันในรุ่นเบต้า (\"v0.1.40 B14\")",
      "**Aniimo Outings ปลั๊กอินใหม่ มาพร้อมกับ aLogs และเปิดอยู่:** จะอ่านหน้าจอรางวัลเมื่อ Aniimo ของคุณกลับจากการออกไปเที่ยว แล้วส่งสิ่งที่พวกมันนำกลับมาให้ AniiLogs เพื่อทำตารางดรอป ไม่มีในแถบด้านข้าง หากไม่ต้องการ ให้ปิดได้ที่ การตั้งค่าทั่วไป › ปลั๊กอิน และจะปิดอยู่อย่างนั้น",
      "**อ่านข้อมูลที่เกมบันทึกไว้บนพีซีเครื่องนี้:** สวิตช์ใหม่ใน การตั้งค่าทั่วไป › บัญชี ขณะที่เกมทำงาน aLogs จะอ่านสิ่งที่เกมบันทึกไว้บนพีซีเครื่องนี้สำหรับตัวละครที่คุณเล่นอยู่ เพื่อให้ปลั๊กอินตรวจสอบสิ่งที่อ่านได้จากหน้าจอ (Aniimo Outings ใช้สำหรับสิ่งที่การออกไปเที่ยวนำกลับมา) ข้อมูลไม่ออกไปจากพีซีเครื่องนี้ และจะถูกลบเมื่อปิดเกม",
      "**ปลั๊กอินอัปเดตตัวเองได้:** ติ๊ก **อัปเดตอัตโนมัติ** ในแถวของปลั๊กอินที่ การตั้งค่าทั่วไป › ปลั๊กอิน แล้ว aLogs จะติดตั้งเวอร์ชันใหม่ที่อนุมัติแล้วให้เองและรีสตาร์ทปลั๊กอิน เฉพาะระหว่างรอบเท่านั้น ไม่ทำระหว่างที่กำลังเล่นรอบอยู่ (ทำงานแม้ aLogs ถูกย่อหรืออยู่ในถาด) จะมีการแจ้งเตือนเมื่อเสร็จ ปิดอยู่จนกว่าคุณจะติ๊ก",
      "**แผนที่สดของ Sanctum Helper ในเบราว์เซอร์:** **เปิดแผนที่สด** ในหน้า Sanctum Helper จะแสดงแผนที่ปูชนียสถานทั้งหมดพร้อมตำแหน่งของคุณในเบราว์เซอร์ วางไว้บนจออีกจอได้ ซูม เลื่อน พอดีจอ หรือให้ติดตามคุณ ใน Sanctum Helper › ทั่วไป **อุปกรณ์อื่นในเครือข่ายของฉัน** ให้โทรศัพท์หรือแท็บเล็ตในเครือข่ายเดียวกันเปิดได้ด้วย โดยใช้ที่อยู่ส่วนตัวที่คัดลอกได้ จะไม่วาดอะไรเลยขณะที่ไม่มีหน้าเปิดอยู่",
      "**aLogs จดจำ Aniimo ของคุณสำหรับ Holo-Battle Sim:** ขณะที่หน้ารายละเอียดการฝึกของการฝึกใน Sim เปิดอยู่ aLogs จะจับคู่ภาพของทีมกับทีมที่เกมเก็บไว้ในพีซีเครื่องนี้ และจดจำว่าแต่ละตัวคือ Aniimo ตัวไหนของคุณ ข้อมูลว่า Aniimo ตัวไหนเป็นตัวไหนอยู่ในพีซีเครื่องนี้เท่านั้น เมื่อเปิดการส่งไปยังกระดานอันดับ ทีม Sim ของคุณจะถูกส่งไปยังบัญชี AniiLogs ของคุณในรูปของสายพันธุ์ เพื่อใช้กับ **นำเข้าจากเกม** ในเครื่องมือจัดทีมบนเว็บไซต์",
      "**คัดลอกลิงก์รอบของฉัน:** เปิดได้ที่ กระดานจัดอันดับ › การส่ง (ปิดไว้เป็นค่าเริ่มต้น) แล้วทุกครั้งที่รอบของคุณขึ้นกระดานจัดอันดับ ลิงก์ของรอบนั้นจะถูกคัดลอกไปยังคลิปบอร์ด พร้อมวางใน Discord การแจ้งเตือนของรอบจะบอกว่า **คัดลอกลิงก์แล้ว**"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**ให้เครดิตเพื่อนร่วมทีมจากโปรไฟล์:** เมื่อคุณเปิดโปรไฟล์ของผู้เล่นอื่นในเกม (จากแชท รายชื่อเพื่อน หรือทักทาย) aLogs จะส่งชื่อและ UID ที่แสดงไปยัง AniiLogs เพื่อให้ตำแหน่งของผู้เล่นนั้นในรันของคุณเชื่อมกับบัญชีของเขาได้ เฉพาะเมื่อเชื่อมตัวละครไว้แล้ว และไม่ส่งอะไรจากไฟล์",
      "**ภาพวินิจฉัยของ Sanctum Helper ส่งไปกับรายงานปัญหา:** เมื่อเปิด **บันทึกภาพหน้าจอเมื่อจับคู่ไม่สำเร็จ** (Sanctum Helper › การตรวจจับ › การแก้ปัญหา) รายงานจะแนบภาพล่าสุดไปด้วย เมื่อส่งแล้วภาพจะถูกลบ และ ZIP ของภาพจะเก็บไว้ในโฟลเดอร์ aLogs ตามเวลาที่คุณเลือก (7 ถึง 90 วัน หรือตลอดไป)",
      "**…และจากการ์ดผู้เล่น:** การ์ดที่เปิดขึ้นเมื่อคุณทักทายผู้เล่น (หรือคลิกที่ผู้เล่น) ก็นับด้วย จึงไม่ต้องเปิดโปรไฟล์อีกต่อไป เฉพาะในโลกเปิด และไม่ส่ง UID ที่ท้ายถูกตัด",
      "**พร้อมสำหรับอัปเดต Season 2 ของ Aniimo (10 ธ.ค.):** มิเตอร์และกระดานอันดับรู้จักบอสใหม่และบอสที่เปลี่ยนไป สัปดาห์ Interlink ต่อไปถึง 18 มกราคม และ Sanctum Helper มีแผนที่ของผัง Sanctum ใหม่",
      "**เคล็ดลับให้แผนที่ Sanctum ขึ้นทันที:** เมื่อปิด การตั้งค่า › การแสดงผล › แสงถาวรทั่วทั้งฉาก ไว้ในเกม หน้า Sanctum Helper จะแนะนำให้เปิด แล้วเกมจะบอกว่ากำลังโหลด Sanctum ใด Sanctum Helper จึงแสดงแผนที่ได้ทันทีโดยไม่ต้องรอจดจำมินิแมปของคุณ",
      "**Sanctum Helper แยก Sanctum ที่หน้าตาคล้ายกันได้ปลอดภัยขึ้น:** เมื่อสองเลย์เอาต์ดูเหมือนกันบนมินิแมปของคุณ จะเปรียบเทียบส่วนที่แผนที่ต่างกัน และรอแทนการเดาตราบที่ทั้งสองยังตรงกับส่วนที่คุณสำรวจแล้ว",
      "**รายงานปัญหาจะส่งบรรทัดที่เกมโหลดพื้นที่ต่าง ๆ** จากบันทึกของเกมเอง เพื่อให้ตรวจ Sanctum ที่ระบุผิดเทียบกับสิ่งที่เกมโหลดได้",
      "**คุณได้การควบคุมคืนทันทีที่ aLogs จับภาพหน้าจอเสร็จ:** ในขโมยไข่ อินเตอร์ลิงก์ และจำลองศึกโฮโล aLogs จะยึดการควบคุมไว้จนกว่าจะอ่านหน้าจอและเก็บภาพหน้าจอไว้เท่านั้น การส่งจะทำเบื้องหลัง บนหน้าจออันดับของขโมยไข่ การควบคุมจะกลับมาภายใน 15 วินาที และหน้าจอยังถูกอ่านและส่งตามปกติ",
      "**ทุกอย่างที่ aLogs แสดงเป็นภาษาของคุณแล้ว:** รวมถึงข้อความจากเซิร์ฟเวอร์ AniiLogs (การลงชื่อเข้าใช้ รูปโปรไฟล์ รายงานปัญหา บรรทัดกระดานจัดอันดับบนแดชบอร์ด) ป้ายบนแผนที่ เข็มทิศ และชื่อปุ่มของ Sanctum Helper คำอธิบายปลั๊กอิน และหน้าต่างเลือกภาษาของตัวติดตั้ง",
      "**อัปเดตตามแพตช์เกมวันที่ 11 ธ.ค. (บิลด์ 4168523):** บอสที่เปลี่ยนชื่อ (Alpha Thunderstorm Turbo, Alpha Jartillary) และชื่อใหม่ที่เกมเพิ่มเข้ามารองรับครบทั้ง 13 ภาษา มิเตอร์และกระดานอันดับจึงแสดงชื่อเหมือนในเกม",
      "**ปลั๊กอินทำงานเฉพาะตอนที่จำเป็น:** ปลั๊กอินแต่ละตัวกำหนดเองว่าจะทำงานเมื่อใด: พร้อมกับเกม, เฉพาะตอนที่เปิดหน้าของมันใน aLogs อยู่ หรือตลอดเวลา ปลั๊กอินที่คุณไม่ได้ใช้อยู่จะไม่กินทรัพยากรพีซีของคุณ"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**จําลองศึกโฮโล: สไตล์ที่แสดงคือสไตล์ที่คุณจบด้วย:** aLogs อ่านอัลฟาของคุณบนหน้าจอชัยชนะ และอัลฟาแต่ละตัวเป็นของสไตล์เดียว ก่อนหน้านี้ดูจากแก่นชิ้นแรก รันจึงอาจแสดงสไตล์ผิด",
      "**จําลองศึกโฮโล: อ่านกิซโมครบทุกชิ้นตอนจบ:** aLogs เลื่อนรายการกิซโมบนหน้าผลลัพธ์จนสุด ไม่หยุดหลังหนึ่งหรือสองวินาทีอีกต่อไป รอบของคุณจึงถูกส่งพร้อมกิซโมทั้งหมด คอร์ที่อัปเกรดถึงขั้นสุดท้ายนับเต็ม",
      "**จําลองศึกโฮโล: คุณตอบคำเตือนเรื่องการแลกที่ประตูทางออกได้เอง:** เมื่อเกมถามว่าจะออกโดยไม่แลกไอเทมหรือไม่ aLogs จะคืนการควบคุมให้จนกว่าคุณจะตอบ แทนที่จะกันไว้ 8 วินาที",
      "**ตัวเรียกดูผังของ Sanctum Helper แสดงทุกผังแม้ปิดเกมอยู่:** ถ้าไม่ได้เปิด Aniimo ทุกผังจะแสดงเป็นภาพเสีย",
      "**เซิร์ฟเวอร์ยุโรป: Sanctum Helper เห็นรอบขโมยไข่ของคุณแล้ว** เซิร์ฟเวอร์ยุโรปตั้งชื่อเซิร์ฟเวอร์เกมต่างจากอเมริกาและเอเชียแปซิฟิก aLogs จึงไม่เคยรู้ว่าคุณอยู่ในแมตช์ที่นั่น",
      "**ลิงก์ตัวละครใช้งานได้แม้ aLogs เริ่มก่อนที่คุณจะล็อกอินเข้าเกม** และแอปจะแสดงเมื่อกำลังอ่านโปรไฟล์ของคุณ",
      "**รอบขโมยไข่ส่งคลิปได้อีกครั้ง:** ตั้งแต่อัปเดตเกมวันที่ 11 ธ.ค. มิเตอร์บางเครื่องไม่ส่งคลิปไปกับแมตช์",
      "**จำลองศึกโฮโล: การเปิดหีบรางวัลข้างประตูทางออกจะไม่กักการกดปุ่มของคุณไว้ 8 วินาทีอีกต่อไป**",
      "**จำลองศึกโฮโล: หน้าจอกิซโมอ่านกิซโมได้ครบทุกชิ้นอีกครั้งหลังซีซัน 2** (ก่อนหน้านี้อ่านได้เพียงบางส่วน)",
      "**จำลองศึกโฮโล: คอนโทรลเลอร์ของคุณจะไม่ส่งถึงเกมอีกต่อไปขณะที่ aLogs อ่านหน้าจอกิซโม**",
      "**รอบ Interlink มีภาพหน้าจอปาร์ตี้แนบไปอีกครั้ง** (หน้าจอปาร์ตี้มีชื่อใหม่ตั้งแต่ซีซัน 2)",
      "**จำลองศึกโฮโล: รอบการเล่นจะไม่ถูกส่งไปโดยไม่ได้อ่านกิซโมเลยอีกต่อไป** เมื่อชื่อหน้าจอกิซโมถูกอ่านผิดชั่วขณะ และข้อความ \"กำลังอ่านกิซโม\" จะไม่แสดงขึ้นหลังจากการควบคุมกลับมาแล้ว",
      "**ปุ่มบนเกมแสดงปุ่มคอนโทรลเลอร์ของคุณเมื่อเล่นด้วยคอนโทรลเลอร์:** จะเปลี่ยนตามสิ่งที่คุณใช้ล่าสุด คอนโทรลเลอร์ หรือคีย์บอร์ดและเมาส์ แม้ในขณะที่เกมซ่อนไอคอน และถ้าตั้งไว้แค่ปุ่มคอนโทรลเลอร์ ก็จะแสดงปุ่มนั้นเสมอ ก่อนหน้านี้แสดงว่างเปล่า",
      "**ปฏิบัติการ: ขโมยไข่: แมตช์และอันดับซีซันตั้งแต่ 10 ธันวาคมนับเป็นซีซัน 2:** ก่อนหน้านี้ aLogs ยังบันทึกเป็นซีซัน 1"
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Bản cập nhật plug-in hiện ra mà không cần khởi động lại:** sau khi một plug-in được cập nhật, aLogs vẫn hiện trang và thẻ cài đặt cũ của nó cho đến khi khởi động lại aLogs. Giờ trang và thẻ mới hiện ngay."
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Plug-in chia thành hai thẻ:** Cài đặt chung › Plug-in nay có **Plug-in của bạn**, mọi plug-in bạn có cùng công tắc, tùy chỉnh và bản cập nhật, và **Plug-in đã duyệt**, mọi plug-in AniiLogs đã duyệt, với nút **Cài đặt** để thêm vào aLogs của bạn.",
      "**Công tắc trong Plug-in của bạn tắt hẳn một plug-in:** nó không chạy và biến mất khỏi thanh bên cho đến khi bạn bật lại ở đó. Công tắc ở thanh bên, nút trên game và phím tắt của nó chỉ tạm dừng những plug-in đang bật.",
      "**Plug-in có thể đồng bộ checklist của bạn:** khi đã đăng nhập, ghim bạn đánh dấu đã nhặt trong plug-in cũng được đánh dấu trong checklist trên trang web, và ngược lại. Overworld Map, bản đồ trực tiếp của thế giới bạn đang ở (Plug-in đã duyệt), là plug-in đầu tiên dùng tính năng này.",
      "**Phím tắt bật/tắt aLogs phản hồi ngay:** thông báo mới trên game hiện ngay bên dưới thông báo còn hiển thị, và trượt lên khi thông báo đó biến mất. Thông báo của phím tắt không bao giờ phải chờ."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Phím tắt bật/tắt aLogs khôi phục mọi thứ:** sau vài lần nhấn, một plug-in bị nó tắt có thể tắt luôn (đã xảy ra với Aniimo Outings).",
      "**Interlink: số liệu ở đúng người chơi khi có người rời sớm:** lúc đó dữ liệu trận đấu hiện ít thẻ hơn số người trong đội, và aLogs đã gán nhầm người. Giờ aLogs dựa vào tên trên từng thẻ.",
      "**Hồ sơ của bạn:** nếu tên bạn chưa hiện khi trang đang mở, aLogs bỏ hết những gì đang đọc lúc đó. Giờ aLogs chỉ cần đọc lại."
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Interlink: lượt chơi bị đội trưởng kết thúc sớm không còn bị tính là hạ boss:** nếu lúc đó có thông báo khác trên màn hình, aLogs bỏ lỡ thông báo của game và lượt chơi được gửi như đã hạ boss.",
      "**Interlink: số liệu của bạn luôn đi với tên của bạn:** khi chưa đọc được một tên trên màn hình kết quả, aLogs lấy tên từ màn hình đội, nơi thứ tự người chơi có thể khác. Giờ aLogs đọc lại, và để trống tên thay vì đoán khi thứ tự khác nhau."
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**aLogs bằng ngôn ngữ của bạn:** ứng dụng, mọi thứ nó hiển thị trên trò chơi, bản đồ và thông báo của Sanctum Helper, biểu tượng khay hệ thống, các cửa sổ cập nhật, trình cài đặt và các ghi chú cập nhật này, bằng cả 13 ngôn ngữ của trò chơi. **Dùng ngôn ngữ của trò chơi** (Cài đặt chung › Chung, bật theo mặc định) đi theo ngôn ngữ bạn đã chọn trong Aniimo, và thay đổi theo khi bạn đổi ngôn ngữ ở đó. Tắt mục này để tự chọn ngôn ngữ; khi đã đăng nhập, đó là ngôn ngữ của tài khoản AniiLogs của bạn, giống với ngôn ngữ của trang web, nên đổi ở một nơi sẽ đổi cả hai. Các tên trong trò chơi dùng đúng cách gọi của trò chơi trong ngôn ngữ đó.",
      "**Màn hình trò chơi được đọc ở mọi ngôn ngữ:** khi Aniimo đặt ở bất kỳ ngôn ngữ nào trong 13 ngôn ngữ của nó, aLogs giờ đọc các màn hình (thanh máu trùm, màn hình kết quả, Dữ Liệu Chiến Đấu, Mô Phỏng Chiến Đấu Holo, Trộm Trứng, Trang Cá Nhân của bạn) bằng chính ngôn ngữ đó, với từ ngữ của trò chơi, nên lượt chơi của bạn được ghi lại và gửi đi dù bạn chơi bằng ngôn ngữ nào. Không cần cài gì: khi Windows không có nhận dạng chữ cho ngôn ngữ đó (tiếng Thái, hoặc tiếng Trung, Nhật, Hàn và Nga khi chưa có OCR của Windows), aLogs đọc bằng bộ đọc chữ có sẵn của riêng nó. Tên người chơi giờ cũng được đọc bằng chữ Trung, Nhật và Thái.",
      "**Khi trò chơi chạy với quyền quản trị,** Bảng điều khiển và trang Sanctum Helper sẽ báo cho bạn: khi đó Windows không cho phím giữ và nút tay cầm của Sanctum Helper cùng các thao tác bấm tự động của aLogs tác động đến trò chơi. Hãy khởi động trò chơi bình thường, hoặc nhấn **Cho aLogs tác động đến trò chơi**: sau một lần Windows hỏi quyền quản trị, bộ đo và Sanctum Helper chạy với quyền quản trị cho đến khi trò chơi đóng (cửa sổ aLogs thì không bao giờ). Khi chính aLogs chạy với quyền quản trị, mọi phần của nó đã tới được trò chơi, nên không hỏi gì cả.",
      "**Cài đặt chung › Tài khoản:** tài khoản AniiLogs của bạn ở một nơi: đăng nhập và đăng xuất, nhân vật đã liên kết, ai có thể xem hồ sơ của bạn (Công khai, Tùy chỉnh hoặc Riêng tư), tên trang web dùng để hiển thị bạn, ai có thể xem Lượt của tôi, cho phép tìm bạn bằng tên hiển thị hay trên công cụ tìm kiếm, và Hiện trạng thái trực tuyến. Tất cả được lưu cùng tài khoản, nên Sửa hồ sơ trên trang web và aLogs luôn khớp nhau. (Trước đây nằm ở Bảng xếp hạng › Tài khoản và chỉ có trên trang web.)",
      "**Plug-in:** aLogs giờ có thể chạy plug-in được làm bên ngoài aLogs, sau khi AniiLogs đã xem xét và duyệt. Cài đặt chung › Plug-in liệt kê mọi plug-in đã duyệt, và **Cài đặt** thêm một plug-in chỉ với một cú nhấp. Mỗi plug-in có chỗ riêng ở thanh bên, với công tắc, trang riêng và phiên bản dưới tên. Khi tác giả phát hành phiên bản mới, **Có bản cập nhật** hiện ở đó trong khoảng 15 phút (cả khi aLogs đang thu nhỏ hoặc ở khay hệ thống, và ngay lập tức khi bạn kiểm tra cập nhật); một cú nhấp để cài, không cần khởi động lại aLogs. Phiên bản bị AniiLogs rút sẽ ngừng chạy. Trong Cài đặt chung › Plug-in, mỗi plug-in, đã cài hay chưa, là một hàng, với **Cài đặt** hoặc **Cập nhật** ngay cạnh tên.",
      "**Sanctum Helper giờ là một plug-in:** nó đến từ các bản phát hành riêng (github.com/AniiLogs/SanctumHelper) và tự cập nhật, kể cả bản đồ Sanctum mới, giữa các lần cập nhật aLogs.",
      "**Chế độ nhà phát triển, cho người làm plug-in:** khởi động aLogs với `--dev-plugins` để chạy cả plug-in chưa ký của bạn từ `%LOCALAPPDATA%\\aLogs\\plugins-dev`, mở thư mục plug-in từ Cài đặt chung › Plug-in, và tắt hẳn bất kỳ plug-in nào cho đến khi bạn bật lại. Một biểu ngữ cho biết chế độ đang bật, và không gì được gửi lên bảng xếp hạng cho đến khi aLogs khởi động bình thường trở lại.",
      "**Phiên bản aLogs cạnh tên ở thanh bên:** \"v0.1.40\", hoặc kèm số beta màu hổ phách trên bản beta (\"v0.1.40 B14\").",
      "**Aniimo Outings, một plug-in mới, đi kèm aLogs và được bật:** nó đọc màn hình phần thưởng khi Aniimo của bạn trở về từ chuyến đi chơi và gửi những gì chúng mang về cho AniiLogs để làm bảng rơi đồ. Nó không có mục ở thanh bên: nếu không muốn, hãy tắt nó trong Cài đặt chung › Plug-in; nó sẽ luôn tắt.",
      "**Đọc dữ liệu game đã lưu trên PC này:** một công tắc mới trong Cài đặt chung › Tài khoản. Khi game đang chạy, aLogs đọc những gì game lưu trên PC này cho nhân vật bạn đang chơi, để plug-in có thể kiểm tra những gì chúng đọc từ màn hình (Aniimo Outings dùng nó cho những gì các chuyến đi mang về). Dữ liệu không bao giờ rời khỏi PC này và bị xóa khi đóng game.",
      "**Plug-in có thể tự cập nhật:** đánh dấu **Tự động cập nhật** ở dòng của một plug-in trong Cài đặt chung › Plug-in, và aLogs sẽ tự cài mỗi phiên bản mới đã được duyệt rồi khởi động lại plug-in, chỉ giữa các lượt chơi, không bao giờ giữa chừng (cả khi aLogs đang thu nhỏ hoặc ở khay hệ thống). Một thông báo cho biết khi xong. Mặc định tắt nếu bạn không đánh dấu.",
      "**Bản đồ trực tiếp của Sanctum Helper trong trình duyệt:** **Mở bản đồ trực tiếp** trên trang Sanctum Helper hiển thị toàn bộ bản đồ Thánh Điện cùng vị trí của bạn trong trình duyệt, để đặt lên màn hình khác; phóng to, kéo, vừa khung hoặc để nó theo bạn. Trong Sanctum Helper › Chung, **Thiết bị khác trong mạng của tôi** cho phép điện thoại hoặc máy tính bảng cùng mạng mở nó, bằng một địa chỉ riêng để sao chép. Khi không có trang nào mở, nó không vẽ gì.",
      "**aLogs ghi nhớ các Aniimo của bạn cho Holo-Battle Sim:** khi màn hình chi tiết huấn luyện của một thử thách Sim đang mở, aLogs đối chiếu chân dung của đội với đội mà trò chơi lưu trên máy tính này, và ghi nhớ mỗi con là Aniimo nào của bạn. Việc Aniimo nào là con nào chỉ ở trên máy tính này. Khi bật gửi lên bảng xếp hạng, các đội Sim của bạn được gửi lên tài khoản AniiLogs của bạn dưới dạng loài, để dùng với **Nhập từ game** trong công cụ xây dựng đội trên trang web.",
      "**Sao chép liên kết lượt chơi của tôi:** bật trong Bảng xếp hạng › Gửi (mặc định tắt), và mỗi khi một lượt chơi của bạn có trên bảng xếp hạng, liên kết của lượt đó được sao chép vào bảng nhớ tạm, sẵn sàng để dán vào Discord. Thông báo của lượt chơi ghi **Đã sao chép liên kết**."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Ghi nhận đồng đội từ Hồ sơ của họ:** khi bạn mở Hồ sơ của người chơi khác trong game (từ trò chuyện, danh sách bạn bè hoặc Chào hỏi), aLogs gửi tên và UID hiển thị đến AniiLogs, để vị trí của người đó trong các lượt chơi của bạn có thể gắn với tài khoản của họ. Chỉ khi nhân vật của bạn đã liên kết; không gửi gì từ tệp.",
      "**Ảnh chẩn đoán của Sanctum Helper được gửi kèm Báo cáo sự cố:** khi bật **Lưu ảnh chụp màn hình khi không khớp được** (Sanctum Helper › Nhận diện › Khắc phục sự cố), báo cáo sẽ kèm các ảnh mới nhất. Sau khi gửi, ảnh bị xóa và tệp ZIP được giữ trong thư mục aLogs trong thời gian bạn chọn (7 đến 90 ngày, hoặc luôn giữ).",
      "**…và từ thẻ người chơi:** thẻ mở ra khi bạn chào một người chơi (hoặc nhấp vào họ) cũng được tính, nên không cần mở Hồ sơ nữa. Chỉ trong thế giới mở, và không bao giờ gửi UID bị cắt mất phần cuối.",
      "**Sẵn sàng cho bản cập nhật Mùa 2 của Aniimo (10/12):** đồng hồ đo và bảng xếp hạng nhận biết các boss mới và đã thay đổi, các tuần Interlink kéo dài đến 18/1, và Sanctum Helper có bản đồ cho các bố cục Sanctum mới.",
      "**Mẹo để bản đồ Sanctum hiện ngay:** khi Cài Đặt › Hiển Thị › Chiếu Sáng Toàn Cục Tính Toán Trước trong trò chơi đang tắt, trang Sanctum Helper gợi ý bật nó. Khi đó trò chơi cho biết Sanctum đang tải, và Sanctum Helper hiện bản đồ ngay thay vì chờ nhận ra bản đồ nhỏ của bạn.",
      "**Sanctum Helper phân biệt các Sanctum trông giống nhau an toàn hơn:** khi hai bố cục trông giống nhau trên bản đồ nhỏ của bạn, nó so sánh những chỗ bản đồ của chúng khác nhau, và chờ thay vì đoán khi cả hai vẫn khớp với những gì bạn đã khám phá.",
      "**Báo cáo sự cố gửi kèm các dòng trò chơi tải khu vực** từ nhật ký của chính trò chơi, để một Sanctum bị nhận sai có thể được đối chiếu với những gì trò chơi đã tải.",
      "**Quyền điều khiển trở lại ngay khi aLogs ghi nhận xong màn hình:** trong Trộm Trứng, Liên Kết và Mô Phỏng Chiến Đấu Holo, aLogs chỉ giữ quyền điều khiển cho đến khi đọc màn hình và giữ lại ảnh chụp màn hình; việc gửi diễn ra ở chế độ nền. Trên màn hình Hạng của Trộm Trứng, quyền điều khiển trở lại sau tối đa 15 giây, và màn hình vẫn được đọc và gửi.",
      "**Mọi thứ aLogs hiển thị giờ đều bằng ngôn ngữ của bạn,** kể cả tin nhắn từ máy chủ AniiLogs (đăng nhập, ảnh hồ sơ, Báo cáo sự cố, dòng bảng xếp hạng trên Bảng điều khiển), nhãn bản đồ, la bàn và tên phím của Sanctum Helper, mô tả plug-in và hộp chọn ngôn ngữ của trình cài đặt.",
      "**Cập nhật theo bản cập nhật game ngày 11/12 (build 4168523):** các boss được đổi tên (Alpha Thunderstorm Turbo, Alpha Jartillary) và các tên mới mà game thêm vào đều được nhận biết ở cả 13 ngôn ngữ, nên đồng hồ đo và bảng xếp hạng hiển thị đúng như trong game.",
      "**Plug-in chỉ chạy khi cần:** mỗi plug-in tự cho biết khi nào nó chạy: cùng với game, chỉ khi trang của nó đang mở trong aLogs, hoặc luôn luôn. Plug-in bạn không dùng sẽ không tốn tài nguyên máy tính của bạn."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Mô Phỏng Chiến Đấu Holo: trường phái hiển thị là trường phái bạn kết thúc:** aLogs đọc Alpha của bạn trên màn hình Chiến Thắng, và mỗi Alpha chỉ thuộc một trường phái. Trước đây aLogs dựa vào lõi đầu tiên nên có thể hiện sai trường phái.",
      "**Mô Phỏng Chiến Đấu Holo: đọc đủ mọi gizmo khi kết thúc:** aLogs cuộn hết danh sách gizmo trên màn hình kết quả thay vì dừng sau một hai giây, nên lượt chơi của bạn được gửi kèm đủ gizmo. Lõi nâng cấp đến bậc cuối được tính đủ.",
      "**Mô Phỏng Chiến Đấu Holo: bạn tự trả lời cảnh báo đổi vật phẩm ở cổng ra:** khi game hỏi bạn có muốn rời đi mà chưa đổi vật phẩm không, aLogs trả lại quyền điều khiển cho đến khi bạn trả lời, thay vì giữ 8 giây.",
      "**Trình xem bố cục của Sanctum Helper hiện mọi bố cục khi đã đóng game:** khi Aniimo không chạy, bố cục nào cũng hiện ảnh lỗi.",
      "**Máy chủ Châu Âu: Sanctum Helper nhận ra các lượt Trộm Trứng của bạn.** Máy chủ Châu Âu đặt tên máy chủ trò chơi khác với Châu Mỹ và Châu Á - Thái Bình Dương, nên aLogs chưa bao giờ biết bạn đang ở trong trận tại đó.",
      "**Liên kết nhân vật hoạt động kể cả khi aLogs khởi động trước khi bạn đăng nhập game,** và ứng dụng cho biết khi đang đọc Hồ sơ của bạn.",
      "**Trận Trộm Trứng gửi lại clip:** từ bản cập nhật game ngày 11/12, một số đồng hồ đo không gửi clip kèm trận Trộm Trứng.",
      "**Mô Phỏng: mở rương phần thưởng cạnh cổng thoát không còn giữ thao tác của bạn trong 8 giây.**",
      "**Mô Phỏng: màn hình Gizmo lại đọc đủ mọi gizmo kể từ Mùa 2** (trước đó chỉ đọc được một phần).",
      "**Mô Phỏng: tay cầm của bạn không còn tác động vào game khi aLogs đang đọc màn hình Gizmo.**",
      "**Lượt Interlink lại có ảnh màn hình Đội Hình** (màn hình Đội Hình có tiêu đề mới từ Mùa 2).",
      "**Mô Phỏng: lượt chơi không còn bị gửi đi mà chưa đọc được gizmo nào** khi tiêu đề màn hình Gizmo bị đọc sai trong chốc lát, và thông báo \"Đang đọc Gizmo\" không còn hiện ra sau khi bạn đã điều khiển lại.",
      "**Nút trên game hiện nút tay cầm của bạn khi bạn chơi bằng tay cầm:** nút đi theo thứ bạn dùng gần nhất, tay cầm hoặc bàn phím và chuột, kể cả khi game ẩn các biểu tượng; nếu chỉ đặt nút tay cầm thì luôn hiện nút đó. Trước đây nó để trống.",
      "**Chiến Dịch Trộm Trứng: trận đấu và thứ hạng mùa từ ngày 10 tháng 12 được tính cho Mùa 2:** trước đây aLogs vẫn ghi vào Mùa 1."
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "修复",
     "items": [
      "**插件更新后无需重启即可显示：**此前插件更新后，aLogs 会一直显示它的旧页面和旧设置标签页，直到重启 aLogs。现在会立即显示新的。"
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**插件分为两个标签页：**常规设置 › 插件现在有**你的插件**，列出你拥有的每个插件及其开关、设置和更新；以及**已批准的插件**，列出 AniiLogs 批准的所有插件，点击**安装**即可添加到你的 aLogs。",
      "**“你的插件”中的开关会完全关闭插件：**它不会运行，并会从侧边栏消失，直到你在那里重新打开。侧边栏的开关、游戏上的按钮及其快捷键只会暂停已打开的插件。",
      "**插件可以同步你的清单：**登录后，你在插件中标记为已收集的图钉会在网站的清单中勾选，反之亦然。Overworld Map（你所在世界的实时地图，见“已批准的插件”）是第一个使用它的插件。",
      "**aLogs 开关快捷键立即响应：**游戏上的新通知会立刻显示在仍可见的通知下方，待其消失后向上滚动。快捷键的通知无需等待。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**aLogs 开关快捷键会恢复所有插件：**此前多按几次后，被它关闭的插件可能一直关着（Aniimo Outings 就是如此）。",
      "**Interlink：有人提前离开时，数据仍归对应的玩家：**这时战斗数据的卡片会少于队伍人数，aLogs 曾把它们分给错误的玩家。现在它会按每张卡片上的名字来判断。",
      "**你的个人资料：**页面打开过程中名字还没显示时，aLogs 会丢掉当时正在读取的所有内容。现在它只会再读一次。"
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "修复",
     "items": [
      "**Interlink：队长提前结束的挑战不再被当作击败首领：**如果当时屏幕上还有别的提示，aLogs 会漏看游戏的通知，把这次挑战当作击败发送。",
      "**Interlink：你的数据始终对应你的名字：**结算画面的名字还没读出来时，aLogs 会用队伍画面的名字补上，但两个画面的玩家顺序可能不同。现在它会再读一次；顺序不同时宁可留空，也不猜测。"
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**aLogs 支持你的语言：** 应用本身、它在游戏上显示的所有内容、Sanctum Helper 的地图和通知、托盘、更新窗口、安装程序以及这些更新说明，现已支持游戏的全部 13 种语言。**使用游戏语言**（常规设置 › 常规，默认开启）会跟随你在 Aniimo 中选择的语言，你在游戏中更改时它也会随之更改。关闭它即可自行选择语言；登录后，这就是你 AniiLogs 账号的语言，与网站的语言相同，因此在任意一处更改都会同时更改两者。游戏中的名称使用游戏在该语言下的用词。",
      "**游戏画面支持所有语言读取：** 无论 Aniimo 设置为 13 种语言中的哪一种，aLogs 现在都会用游戏自己的用词按该语言读取游戏画面（BOSS 血条、结算画面、战斗数据、全息训练、抢蛋、你的个人资料），无论你用哪种语言游玩，对局都会被记录并发送。无需安装任何东西：当 Windows 没有该语言的文字识别时（泰文，或未安装 Windows OCR 的中文、日文、韩文和俄文），aLogs 会用自带的文字识别读取。玩家名称现在也能以中文、日文和泰文字符读取。",
      "**游戏以管理员身份运行时，** 仪表盘和 Sanctum Helper 页面会提示：此时 Windows 会阻止 Sanctum Helper 的按住键和手柄按键以及 aLogs 的自动按键作用于游戏。请正常启动游戏，或点击 **让 aLogs 能操作游戏**：批准一次 Windows 管理员提示后，统计和 Sanctum Helper 会以管理员身份运行，直到游戏关闭（aLogs 窗口始终不会）。 如果 aLogs 本身以管理员身份运行，它的所有部分都已能作用于游戏，因此不会询问。",
      "**常规设置 › 账号：** 你的 AniiLogs 账号设置集中在一处：登录和退出、已关联的角色、谁能查看你的个人主页（公开、自定义或私密）、网站显示你的名字、谁能查看我的对局、能否通过显示名称或搜索引擎找到你，以及显示我的在线状态。它们保存在你的账号中，因此网站的“编辑个人主页”与 aLogs 始终一致。（以前在排行榜 › 账号中，以及仅在网站上。）",
      "**插件：** aLogs 现在可以运行在 aLogs 之外制作、并经 AniiLogs 审核和批准的插件。常规设置 › 插件 列出所有已批准的插件，点 **安装** 即可一键添加。每个插件在侧边栏都有自己的位置、开关和页面，名称下方显示其版本。作者发布新版本后，约 15 分钟内那里会显示 **有可用更新**（aLogs 最小化或在托盘中时也是如此，检查更新时则立即显示）；点一下即可安装，无需重启 aLogs。被 AniiLogs 撤回的版本将停止运行。 在常规设置 › 插件中，每个插件（无论是否已安装）各占一行，名称旁边就是**安装**或**更新**。",
      "**Sanctum Helper 现在是插件：** 它来自自己的发布版本（github.com/AniiLogs/SanctumHelper），并在 aLogs 更新之间自行更新，包括新的 Sanctum 地图。",
      "**开发者模式（面向插件作者）：** 使用 `--dev-plugins` 启动 aLogs，即可同时运行 `%LOCALAPPDATA%\\aLogs\\plugins-dev` 中你自己的未签名插件，从 常规设置 › 插件 打开插件文件夹，并完全关闭任意插件，直到你重新打开它。开启时会显示横幅，在 aLogs 正常重新启动前不会向排行榜发送任何内容。",
      "**侧边栏 aLogs 名称旁显示版本：** “v0.1.40”，测试版则以琥珀色附上测试版编号（“v0.1.40 B14”）。",
      "**新插件 Aniimo Outings 随 aLogs 附带并默认开启：** 在你的 Aniimo 外出归来时读取奖励界面，并把它们带回的东西发送到 AniiLogs，用于掉落统计表。它不在侧边栏中显示；不需要的话，可在 常规设置 › 插件 中关闭，之后会一直保持关闭。",
      "**读取游戏保存在本机的数据：** 常规设置 › 账号中的新开关。游戏运行时，aLogs 会读取游戏在本机为你正在玩的角色保存的内容，让插件可以核对它们从屏幕上读到的内容（Aniimo Outings 用它来核对外出带回的东西）。这些数据从不离开本机，游戏关闭时会删除。",
      "**插件可以自动更新：**在常规设置 › 插件中勾选插件那一行的 **自动更新**，aLogs 会自行安装每个获批的新版本并重启该插件，只在两局之间进行，绝不在一局中途（aLogs 最小化或在托盘中时也会进行）。完成后会有通知。不勾选则保持关闭。",
      "**在浏览器中查看 Sanctum Helper 实时地图：** Sanctum Helper 页面上的 **打开实时地图** 会在浏览器中显示带有你位置的完整地宫地图，可放在另一台显示器上；支持缩放、拖动、适应窗口和跟随你。在 Sanctum Helper › 常规 中打开 **我网络中的其他设备**，同一网络的手机或平板也能通过可复制的私密地址打开。没有页面打开时它不会绘制任何内容。",
      "**aLogs 为 Holo-Battle Sim 认识你的 Aniimo：** 在 Sim 训练的训练详情界面打开时，aLogs 会把队伍的头像与游戏保存在这台电脑上的队伍对照，并记住每一只是你的哪只 Aniimo。哪只 Aniimo 是哪只，只保存在这台电脑上。开启向排行榜发送时，你的 Sim 队伍会以物种的形式发送到你的 AniiLogs 账号，供网站配队工具的**从游戏导入**使用。",
      "**复制我的对局链接：** 在排行榜 › 发送中开启（默认关闭）后，每当你的一场对局登上排行榜，它的链接就会复制到剪贴板，可以直接粘贴到 Discord。对局通知会显示**链接已复制**。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**通过个人资料认定队友：** 在游戏中打开其他玩家的个人资料时（从聊天、好友列表或打招呼进入），aLogs 会把显示的名字和 UID 发送给 AniiLogs，让该玩家在你的记录中的位置能归到其账号。仅在已关联角色时发送；不会从文件发送任何内容。",
      "**Sanctum Helper 的诊断图片会随“报告问题”发送：** 开启**匹配失败时保存截图**（Sanctum Helper › 识别 › 故障排除）后，报告会附带最新的图片。发送后图片会被删除，其 ZIP 会在 aLogs 文件夹中保留你选择的时长（7 到 90 天，或一直保留）。",
      "**…以及玩家名片：** 向玩家打招呼（或点击玩家）时打开的名片也会记录，不必再打开其个人资料。仅在开放世界中生效，末尾被截断的UID不会发送。",
      "**已适配 Aniimo 第二赛季更新（12月10日）：** 伤害统计和排行榜已识别新增和改动的首领，Interlink 周次已排到1月18日，Sanctum Helper 有了新 Sanctum 布局的地图。",
      "**让 Sanctum 地图立刻显示的提示：** 游戏中的 设置 › 显示设置 › 烘焙全局光照 关闭时，Sanctum Helper 页面会建议开启。开启后游戏会说明正在加载哪个 Sanctum，Sanctum Helper 就能立刻显示它的地图，无需等待识别你的小地图。",
      "**Sanctum Helper 更稳妥地区分相似的 Sanctum：** 当两种布局在你的小地图上看起来相同时，它会比较两张地图不同的地方；只要两者仍都符合你已探索的部分，它就等待而不去猜测。",
      "**报告问题会附上游戏自己日志中加载区域的行，** 以便将识别错误的 Sanctum 与游戏实际加载的内容进行核对。",
      "**aLogs 截取完画面后立即交还控制：** 在抢蛋、全息协战和全息训练中，aLogs 只在读取画面并保存截图期间接管控制，发送在后台进行。在抢蛋的排名画面，控制最多 15 秒后交还，画面仍会被读取并发送。",
      "**aLogs 显示的所有内容现在都使用你的语言：** 包括来自 AniiLogs 服务器的消息（登录、个人资料照片、报告问题、仪表盘上的排行榜状态行）、Sanctum Helper 的地图标签、罗盘和按键名称、插件说明，以及安装程序的语言选择框。",
      "**已跟上 12 月 11 日的游戏更新（版本 4168523）：** 改名的首领（Alpha Thunderstorm Turbo、Alpha Jartillary）以及游戏新增的名称在全部 13 种语言中都能识别，计量器和排行榜会与游戏显示一致。",
      "**插件只在需要时运行：** 每个插件自己说明何时运行：随游戏运行、仅在 aLogs 中打开它的页面时运行，或一直运行。你没在用的插件不会占用电脑资源。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**全息训练：显示的是你最终的战斗风格：**aLogs 会读取胜利画面上的变身头目，每个头目只对应一种风格。以前是看你的第一个核心，所以可能显示成别的风格。",
      "**全息训练：结束时读取全部回路：**aLogs 会把结算画面的回路列表滚动到底，不再一两秒就停下，所以你的记录会带着全部回路发送。升到最终级的核心会按全数计算。",
      "**全息训练：出口处的兑换提醒由你来回答：**当游戏询问是否不兑换物品就离开时，aLogs 会把操作交还给你，直到你回答为止，而不是锁住 8 秒。",
      "**Sanctum Helper 的布局浏览器在关闭游戏时也能显示所有布局：** 之前 Aniimo 未运行时，每个布局都显示为损坏的图片。",
      "**欧洲服务器：Sanctum Helper 能识别你的抢蛋对局了。**欧洲服务器给游戏服务器的命名方式与美洲和亚太不同，所以 aLogs 一直不知道你在那里正处于对局中。",
      "**即使 aLogs 在你登录游戏前就已启动，关联角色也能正常使用，** 并且应用会显示正在读取你的个人资料。",
      "**抢蛋对局重新发送片段：** 自 12 月 11 日游戏更新后，部分计量器没有随抢蛋对局发送片段。",
      "**全息训练：在出口门旁打开奖励宝箱时，不会再把你的操作扣住 8 秒。**",
      "**全息训练：第二赛季以来，回路界面重新能读取全部回路**（之前只读到一部分）。",
      "**全息训练：aLogs 读取回路界面时，你的手柄操作不会再传到游戏。**",
      "**Interlink 记录再次附带队伍界面图片。**（第 2 赛季起队伍界面的标题有所变化）",
      "**全息训练：回路界面的标题一时读错时，记录不会再在一个回路都没读到的情况下发出**；操作恢复后，也不会再出现“正在读取回路”的提示。",
      "**用手柄游玩时，游戏上的按钮会显示你的手柄按键：** 它跟随你最后使用的设备（手柄，或键盘和鼠标），游戏隐藏图标时也一样；只设置了手柄按键时，总是显示手柄按键。之前这里是空白的。",
      "**抢蛋大作战：12月10日以来的对局和赛季排名计入第2赛季：** 此前aLogs仍将其记为第1赛季。"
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
   "version": "0.1.43",
   "intro": "",
   "sections": [
    {
     "heading": "修正",
     "items": [
      "**外掛更新後無須重新啟動即可顯示：**先前外掛更新後，aLogs 會一直顯示它的舊頁面和舊設定分頁，直到重新啟動 aLogs。現在會立即顯示新的。"
     ]
    }
   ]
  },
  {
   "version": "0.1.42",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**外掛分為兩個分頁：**一般設定 › 外掛現在有**你的外掛**，列出你擁有的每個外掛及其開關、設定和更新；以及**已核准的外掛**，列出 AniiLogs 核准的所有外掛，點選**安裝**即可加入你的 aLogs。",
      "**「你的外掛」中的開關會完全關閉外掛：**它不會執行，並會從側邊欄消失，直到你在那裡重新開啟。側邊欄的開關、遊戲上的按鈕及其快速鍵只會暫停已開啟的外掛。",
      "**外掛可以同步你的清單：**登入後，你在外掛中標記為已收集的圖釘會在網站的清單中勾選，反之亦然。Overworld Map（你所在世界的即時地圖，見「已核准的外掛」）是第一個使用它的外掛。",
      "**aLogs 開關快速鍵立即回應：**遊戲上的新通知會立刻顯示在仍可見的通知下方，待其消失後向上捲動。快速鍵的通知無需等待。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**aLogs 開關快速鍵會恢復所有外掛：**先前多按幾次後，被它關閉的外掛可能一直關著（Aniimo Outings 就是如此）。",
      "**Interlink：有人提早離開時，數據仍歸對應的玩家：**這時戰鬥數據的卡片會少於隊伍人數，aLogs 曾把它們分給錯誤的玩家。現在它會依每張卡片上的名字來判斷。",
      "**你的個人檔案：**頁面開啟過程中名字還沒顯示時，aLogs 會丟掉當時正在讀取的所有內容。現在它只會再讀一次。"
     ]
    }
   ]
  },
  {
   "version": "0.1.41",
   "intro": "",
   "sections": [
    {
     "heading": "修正",
     "items": [
      "**Interlink：隊長提前結束的挑戰不再被當成擊敗首領：**如果當時畫面上還有別的提示，aLogs 會漏看遊戲的通知，把這次挑戰當成擊敗送出。",
      "**Interlink：你的數據始終對應你的名字：**結算畫面的名字還沒讀出來時，aLogs 會用隊伍畫面的名字補上，但兩個畫面的玩家順序可能不同。現在它會再讀一次；順序不同時寧可留空，也不猜測。"
     ]
    }
   ]
  },
  {
   "version": "0.1.40",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**aLogs 支援你的語言：** 應用程式本身、它在遊戲上顯示的所有內容、Sanctum Helper 的地圖和通知、系統匣、更新視窗、安裝程式以及這些更新說明，現在支援遊戲的全部 13 種語言。**使用遊戲的語言**（一般設定 › 一般，預設開啟）會跟隨你在 Aniimo 中選擇的語言，你在遊戲中更改時它也會跟著改變。關閉它就能自行選擇語言；登入後，這就是你 AniiLogs 帳號的語言，與網站的語言相同，因此在任一處更改都會同時改變兩者。遊戲中的名稱使用遊戲在該語言下的用詞。",
      "**遊戲畫面支援所有語言讀取：** 無論 Aniimo 設定為 13 種語言中的哪一種，aLogs 現在都會用遊戲自己的用語依該語言讀取遊戲畫面（BOSS 血條、結算畫面、戰鬥資訊、全像訓練、搶蛋、你的個人資料），無論你用哪種語言遊玩，對局都會被記錄並傳送。不需要安裝任何東西：當 Windows 沒有該語言的文字辨識時（泰文，或未安裝 Windows OCR 的中文、日文、韓文和俄文），aLogs 會用內建的文字辨識讀取。玩家名稱現在也能以中文、日文和泰文字元讀取。",
      "**遊戲以系統管理員身分執行時，** 儀表板和 Sanctum Helper 頁面會提示：此時 Windows 會阻止 Sanctum Helper 的按住鍵和手把按鍵以及 aLogs 的自動按鍵作用於遊戲。請正常啟動遊戲，或按下 **讓 aLogs 能操作遊戲**：核准一次 Windows 系統管理員提示後，計量器和 Sanctum Helper 會以系統管理員身分執行，直到遊戲關閉（aLogs 視窗永遠不會）。 如果 aLogs 本身以系統管理員身分執行，它的所有部分都已能作用於遊戲，因此不會詢問。",
      "**一般設定 › 帳號：** 你的 AniiLogs 帳號設定集中在一處：登入與登出、已連結的角色、誰能看到你的個人檔案（公開、自訂或私人）、網站顯示你的名字、誰能看到我的對局、能否透過顯示名稱或搜尋引擎找到你，以及顯示我的線上狀態。它們儲存在你的帳號中，因此網站的「編輯個人檔案」與 aLogs 永遠一致。（以前在排行榜 › 帳號中，以及只在網站上。）",
      "**外掛：** aLogs 現在可以執行在 aLogs 之外製作、並經 AniiLogs 審查與核准的外掛。一般設定 › 外掛 列出所有已核准的外掛，點 **安裝** 即可一鍵新增。每個外掛在側邊欄都有自己的位置、開關和頁面，名稱下方顯示其版本。作者發行新版本後，約 15 分鐘內那裡會顯示 **有可用更新**（aLogs 最小化或在系統匣中時也是如此，檢查更新時則立即顯示）；點一下即可安裝，不必重新啟動 aLogs。被 AniiLogs 撤回的版本將停止執行。 在一般設定 › 外掛中，每個外掛（無論是否已安裝）各占一列，名稱旁邊就是**安裝**或**更新**。",
      "**Sanctum Helper 現在是外掛：** 它來自自己的發行版本（github.com/AniiLogs/SanctumHelper），並在 aLogs 更新之間自行更新，包括新的 Sanctum 地圖。",
      "**開發者模式（給外掛作者）：** 使用 `--dev-plugins` 啟動 aLogs，即可同時執行 `%LOCALAPPDATA%\\aLogs\\plugins-dev` 中你自己的未簽署外掛，從 一般設定 › 外掛 開啟外掛資料夾，並完全關閉任何外掛，直到你重新開啟它。開啟時會顯示橫幅，在 aLogs 正常重新啟動前不會向排行榜傳送任何內容。",
      "**側邊欄 aLogs 名稱旁顯示版本：** 「v0.1.40」，測試版則以琥珀色附上測試版編號（「v0.1.40 B14」）。",
      "**新外掛 Aniimo Outings 隨 aLogs 附帶並預設開啟：** 在你的 Aniimo 外出歸來時讀取獎勵畫面，並把牠們帶回的東西傳送到 AniiLogs，用於掉落統計表。它不在側邊欄中顯示；不需要的話，可在 一般設定 › 外掛 中關閉，之後會一直保持關閉。",
      "**讀取遊戲儲存在本機的資料：** 一般設定 › 帳號中的新開關。遊戲執行時，aLogs 會讀取遊戲在本機為你正在玩的角色儲存的內容，讓外掛可以核對它們從畫面上讀到的內容（Aniimo Outings 用它來核對外出帶回的東西）。這些資料從不離開本機，遊戲關閉時會刪除。",
      "**外掛可以自動更新：**在一般設定 › 外掛中勾選外掛那一列的 **自動更新**，aLogs 會自行安裝每個核准的新版本並重新啟動該外掛，只在兩局之間進行，絕不在一局途中（aLogs 最小化或在系統匣中時也會進行）。完成後會有通知。不勾選則保持關閉。",
      "**在瀏覽器中查看 Sanctum Helper 即時地圖：** Sanctum Helper 頁面上的 **開啟即時地圖** 會在瀏覽器中顯示含有你位置的完整地宮地圖，可放在另一台螢幕上；支援縮放、拖曳、符合視窗與跟隨你。在 Sanctum Helper › 一般 中開啟 **我網路中的其他裝置**，同一網路的手機或平板也能透過可複製的私密位址開啟。沒有頁面開啟時不會繪製任何內容。",
      "**aLogs 為 Holo-Battle Sim 認識你的 Aniimo：** 在 Sim 訓練的訓練詳情畫面開啟時，aLogs 會將隊伍的頭像與遊戲儲存在這台電腦上的隊伍比對，並記住每一隻是你的哪隻 Aniimo。哪隻 Aniimo 是哪隻，只保存在這台電腦上。開啟傳送至排行榜時，你的 Sim 隊伍會以物種的形式傳送到你的 AniiLogs 帳號，供網站配隊工具的**從遊戲匯入**使用。",
      "**複製我的對局連結：** 在排行榜 › 傳送中開啟（預設關閉）後，每當你的一場對局登上排行榜，它的連結就會複製到剪貼簿，可以直接貼到 Discord。對局通知會顯示**連結已複製**。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**透過個人資料認定隊友：** 在遊戲中開啟其他玩家的個人資料時（從聊天、好友名單或打招呼進入），aLogs 會把顯示的名字和 UID 傳送給 AniiLogs，讓該玩家在你的紀錄中的位置能歸到其帳號。僅在已連結角色時傳送；不會從檔案傳送任何內容。",
      "**Sanctum Helper 的診斷圖片會隨「回報問題」傳送：** 開啟**比對失敗時儲存螢幕截圖**（Sanctum Helper › 偵測 › 疑難排解）後，回報會附上最新的圖片。傳送後圖片會被刪除，其 ZIP 會在 aLogs 資料夾中保留你選擇的時長（7 到 90 天，或一直保留）。",
      "**…以及玩家名片：** 向玩家打招呼（或點擊玩家）時開啟的名片也會記錄，不必再開啟其個人資料。僅在開放世界中生效，末尾被截斷的UID不會傳送。",
      "**已支援 Aniimo 第二賽季更新（12月10日）：** 傷害統計與排行榜已認得新增與改動的首領，Interlink 週次已排到1月18日，Sanctum Helper 有了新 Sanctum 配置的地圖。",
      "**讓 Sanctum 地圖立刻顯示的提示：** 遊戲中的 設定 › 顯示設定 › 烘焙全局光照 關閉時，Sanctum Helper 頁面會建議開啟。開啟後遊戲會說明正在載入哪個 Sanctum，Sanctum Helper 就能立刻顯示它的地圖，不必等待辨識你的小地圖。",
      "**Sanctum Helper 更穩妥地區分相似的 Sanctum：** 當兩種配置在你的小地圖上看起來相同時，它會比較兩張地圖不同的地方；只要兩者仍都符合你已探索的部分，它就會等待而不去猜測。",
      "**回報問題會附上遊戲自己記錄中載入區域的行，** 以便將辨識錯誤的 Sanctum 與遊戲實際載入的內容進行核對。",
      "**aLogs 擷取完畫面後立即交還控制：** 在搶蛋、全像協戰和全像訓練中，aLogs 只在讀取畫面並保存截圖期間接手控制，傳送在背景進行。在搶蛋的排名畫面，控制最多 15 秒後交還，畫面仍會被讀取並傳送。",
      "**aLogs 顯示的所有內容現在都使用你的語言：** 包括來自 AniiLogs 伺服器的訊息（登入、個人檔案照片、回報問題、儀表板上的排行榜狀態列）、Sanctum Helper 的地圖標籤、羅盤和按鍵名稱、外掛說明，以及安裝程式的語言選擇框。",
      "**已跟上 12 月 11 日的遊戲更新（版本 4168523）：** 改名的首領（Alpha Thunderstorm Turbo、Alpha Jartillary）以及遊戲新增的名稱在全部 13 種語言中都能辨識，計量器和排行榜會與遊戲顯示一致。",
      "**外掛只在需要時執行：** 每個外掛自己說明何時執行：隨遊戲執行、僅在 aLogs 中開啟它的頁面時執行，或一直執行。你沒在用的外掛不會占用電腦資源。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**全像訓練：顯示的是你最終的戰鬥風格：**aLogs 會讀取勝利畫面上的變身頭目，每個頭目只對應一種風格。以前是看你的第一個核心，所以可能顯示成別的風格。",
      "**全像訓練：結束時讀取全部迴路：**aLogs 會把結算畫面的迴路清單捲動到底，不再一兩秒就停下，所以你的紀錄會帶著全部迴路送出。升到最終級的核心會按全數計算。",
      "**全像訓練：出口處的兌換提醒由你來回答：**當遊戲詢問是否不兌換物品就離開時，aLogs 會把操作交還給你，直到你回答為止，而不是鎖住 8 秒。",
      "**Sanctum Helper 的配置瀏覽器在關閉遊戲時也能顯示所有配置：** 之前 Aniimo 未執行時，每個配置都顯示為損壞的圖片。",
      "**歐洲伺服器：Sanctum Helper 能辨識你的搶蛋對局了。**歐洲伺服器為遊戲伺服器命名的方式與美洲和亞太不同，因此 aLogs 一直不知道你在那裡正處於對局中。",
      "**即使 aLogs 在你登入遊戲前就已啟動，連結角色也能正常使用，** 並且應用程式會顯示正在讀取你的個人資料。",
      "**搶蛋對局重新傳送片段：** 自 12 月 11 日遊戲更新後，部分計量器沒有隨搶蛋對局傳送片段。",
      "**全像訓練：在出口門旁打開獎勵寶箱時，不會再把你的操作扣住 8 秒。**",
      "**全像訓練：第二賽季以來，迴路畫面重新能讀取全部迴路**（之前只讀到一部分）。",
      "**全像訓練：aLogs 讀取迴路畫面時，你的控制器操作不會再傳到遊戲。**",
      "**Interlink 紀錄再次附帶隊伍畫面圖片。**（第 2 賽季起隊伍畫面的標題有所變動）",
      "**全像訓練：迴路畫面的標題一時讀錯時，紀錄不會再在一個迴路都沒讀到的情況下送出**；操作恢復後，也不會再出現「正在讀取迴路」的提示。",
      "**用手把遊玩時，遊戲上的按鈕會顯示你的手把按鍵：** 它會跟隨你最後使用的裝置（手把，或鍵盤和滑鼠），遊戲隱藏圖示時也一樣；只設定了手把按鍵時，一律顯示手把按鍵。之前這裡是空白的。",
      "**搶蛋大作戰：12月10日以來的對局和賽季排名計入第2賽季：** 先前aLogs仍將其記為第1賽季。"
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
