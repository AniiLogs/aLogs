// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
 {
  "version": "0.1.52",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Your Sparkling types tick your checklist:** on My Aniimo, press “Go through my Aniilogs” and switch to the game. aLogs opens your Aniilogs, goes through every Aniimo you have caught and ticks each Sparkling type you own: Type I to X, Dazzling and Shadow. It uses your mouse, and stops as soon as you move it. It only adds ticks and never takes one away.",
     "**My Aniimo,** a page of its own in the sidebar: aLogs reads your Battle Parties and your Aniimo's builds while you look at them in the game, and the Team Builder on AniiLogs can import them with their stats, potential, personality, skills and held items. Only you can see them there. What aLogs isn't sure of stays blank. The page says what to open in the game, and you can turn the sending off there.",
     "**Your Aniilog ticks your checklist:** in the game, go to Aniilog › Overview › Form Mode and press the share button at the bottom right, once for each Aniilog. aLogs finds the picture, also one you shared before, and ticks the forms you have caught on your AniiLogs checklist. It never takes a tick away, and the picture stays on your PC."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**The bottom of the sidebar always shows:** with many plug-ins their list scrolls, and the update notice, the status line and your account stay in sight.",
     "**Moving avatar frames** show on your AniiLogs profile now too. Open your Profile in the game for a few seconds."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Holo-Battle Sim: a lost run no longer counts as a win** when aLogs couldn't read the title on the end screen.",
     "**Style Points on your AniiLogs profile** no longer lose their last digit.",
     "**Egg Heist matches always count for the season they were played in.** Many were sent without one and were missing from that season's boards.",
     "**Every Egg Heist match keeps how it ended,** also when one of the game's messages covers the end screen's title.",
     "**Interlink: a run the leader ended early no longer counts as a clear** when aLogs missed the game's short message about it.",
     "**With the game in a language other than English:** one misread letter no longer puts a Holo-Battle Sim run on another element's board, a rank read only in part no longer makes you an Egg Heist Master, and times and egg counts of 100 or more no longer get lost."
    ]
   }
  ]
 },
 {
  "version": "0.1.50",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Run History,** a page of its own in the sidebar: aLogs keeps your Interlink fights and Holo-Battle Sim runs on your PC, cleared or not, with the time, the numbers, your team and pictures of the results. It works without a sign-in and with the leaderboards off, and nothing in it is ever sent. Runs aLogs still has from before are added. Under **Options** you choose what is kept, in which folder, and for how long (always, unless you choose a number of days).",
     "**Get your runs from AniiLogs:** Run History can copy your runs and their pictures from your AniiLogs account to your PC: all of them, or only those since the season began, of the last days or between two dates. It asks the first time you open the page; later you find it under **Options**.",
     "**Your own order in the sidebar:** drag its entries to where you want them, in General Settings › Themes › Sidebar. The plug-ins on the Dashboard follow.",
     "**Plug-ins that open an app of their own** can fill the whole page now, and a light in the sidebar shows whether that app is running."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**aLogs' settings no longer get lost:** if their file couldn't be read for a moment, the next change could replace all of it with that one setting. Now the file stays as it is.",
     "**A setting changed twice in a row keeps the second choice:** while the first change was still being saved, the second was forgotten and the first came back.",
     "**Interlink: the highlight \"Least Hits Taken\"** was read as \"Most Hits Taken\", its opposite. Now it's right in every language of the game."
    ]
   }
  ]
 },
 {
  "version": "0.1.49",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Choose how notices move,** in General Settings › Notifications: how they come in and how they go, such as fading or sliding from or to any side, how long that takes and how long they stay. It goes for every plug-in's notices, and a small preview plays what you picked."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Checklists and Guides are tabs on the AniiLogs page now.** The tabs come from the site itself, so a section added there shows up without an update of aLogs.",
     "**Nothing covers the AniiLogs page any more:** the bell, **Open in browser**, the language and Settings are at the end of the tabs. They used to float over the page's own buttons."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**AniiLogs stays on the page you had open** when your theme, language or character changes. It used to go back to the tab you last clicked, and a new theme only showed with the next tab."
    ]
   }
  ]
 },
 {
  "version": "0.1.48",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**A switch for the Tide Pearl Altars** on Sanctum Helper's maps, in Sanctum Helper › Markers › Objectives. Needs Sanctum Helper 1.0.32 or newer."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Automation is on in a new install:** once you send your records to the leaderboards, aLogs collects their proof by itself, such as an Interlink run's Battle Data. You can turn it off in Leaderboards › Automation. If you already have aLogs, your setting stays as it is.",
     "**Your avatar frame and badges on your AniiLogs profile:** open your Profile in the game for a few seconds, and aLogs reads your avatar frame and the four badges you show. Anything it isn't sure of is left out.",
     "**Holo-Battle Sim teams keep each Aniimo's form:** **Import from game** in the Team Builder now brings in a Regional Form or Prismana Form as what it is, not as the Basic Form."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Windows 10: overlays stay out of recordings and screenshots when you switch them off there:** the setting had no effect on Windows 10. The HP labels follow it now too.",
     "**Level and EXP on your AniiLogs profile:** aLogs didn't recognize the game's EXP card with the game in German, Spanish, French, Portuguese, Russian, Japanese, Korean or Chinese, so the two were never updated there. Now they are.",
     "**Photos: one the site turns down no longer stops the others:** if you upload several and one can't go up, for example because its character is linked to another account, the rest still do.",
     "**Run clips with the game on a second screen:** aLogs took the screen's place on the desktop for part of the game's size, so a 4K clip could have four times the pixels it needs and a smaller one half its sharpness. Now the size is right on every screen.",
     "**\"You're being attacked\" in windows taller than 16:9,** such as 1920 x 1200 and 2560 x 1600: aLogs looked for your HP bar a little too high there, so the alert most likely never came.",
     "**Interlink: the boss is recognized on the screen before the fight again:** Season 2 changed that screen and aLogs couldn't read it, so a fight could start a little late.",
     "**Interlink: a player's main Aniimo no longer goes missing:** after a garbled name or a blank last look at your party, a run could be sent without one player's main Aniimo."
    ]
   }
  ]
 },
 {
  "version": "0.1.47",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**A switch for the Lucky Pouchwisp's possible spots** on Sanctum Helper's maps, in Sanctum Helper › Markers › Objectives. Needs Sanctum Helper 1.0.27 or newer."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**An official update shows just its version,** such as \"aLogs 0.1.47\", without an internal build number after it. A beta still says which beta it is."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Holo-Battle Sim: the level on the Training Details screen is read again:** the game writes it differently since Season 2, so the Team Builder's **Import from game** got no teams and runs went without the level picked.",
     "**Needless processor use with some game windows:** with one wider than 3840 or taller than 2160 pixels, or on Windows 10 one hanging over the edge of the screen, aLogs could keep most of a processor core busy for nothing.",
     "**Game windows bigger than 4K:** with one wider than 3840 or taller than 2160 pixels, such as 5120 x 1440, aLogs and its plug-ins saw nothing of the game. Now they do.",
     "**Ultrawide screens (21:9):** at 2560 x 1080 and 3440 x 1440, aLogs missed what the game shows at the left and right edges of the screen: Profiles and player cards, your Party before a battle, Egg Heist's end screen and Rank Info, the Sim's Training Details, and your team's portraits and skills in a fight. It now reads them there too, and the aLogs button shows beside the game's Chat icon. On even wider screens, such as 32:9, it may still miss some of this.",
     "**The \"You're being attacked\" alert:** after it had shown once, an invisible window as big as the game stayed over it until aLogs closed. Now it goes away with the alert.",
     "**Interlink: fights with two bosses start on time even after a long wait:** if the team stayed more than three minutes on the screen before the fight, which names both bosses, aLogs didn't recognize it and started the fight a little late.",
     "**Interlink: Alpha Jartillary's DPS and HP:** from 9 stars on this boss splits in two, and aLogs didn't count its twin's part of the damage, then took the boss for one with more HP. Now the DPS comes close to the game's own, and the HP on the boss bar is right.",
     "**Interlink: Alpha Blazen's and Alpha Rookey's DPS and HP:** the game's files still list these two with their old, much lower HP, so aLogs showed less than half of the team's real DPS. Now both numbers are close to the game's own.",
     "**\"You're being attacked\" only when you are:** most of these alerts came from a misread HP number, such as 15,395 read as 1,595. Now the length of your HP bar has to agree with the number. You can also turn the alert off: DPS meter › Overlay › \"You're being attacked\" alert.",
     "**DPS meter: menus and scenery are no longer taken for a boss bar:** the meter now looks for the bar only at the height where the game shows it, which also makes each search about three times faster."
    ]
   }
  ]
 }
];
// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.
window.PATCH_NOTES_I18N = {
 "de-DE": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Deine funkelnden Typen haken deine Checkliste ab:** Drück auf der Seite „Meine Aniimo“ auf „Meine Aniibücher durchgehen“ und wechsle zum Spiel. aLogs öffnet deine Aniibücher, geht alle Aniimo durch, die du gefangen hast, und hakt jeden funkelnden Typ ab, den du besitzt: Typ I bis X, Zauberfunkeln und Schattenfunkeln. Dabei bewegt aLogs deine Maus und hört auf, sobald du sie selbst bewegst. Es kommen nur Häkchen dazu, und nie wird eines entfernt.",
      "**Meine Aniimo,** eine eigene Seite in der Seitenleiste: aLogs liest deine Kampfteams und die Builds deiner Aniimo, während du sie im Spiel ansiehst, und der Teamplaner auf AniiLogs kann sie mit Werten, Potenzial, Persönlichkeit, Fähigkeiten und getragenen Gegenständen übernehmen. Dort siehst nur du sie. Was aLogs nicht sicher erkennt, bleibt leer. Die Seite sagt dir, was du im Spiel öffnen musst, und dort kannst du das Senden auch ausschalten.",
      "**Dein Aniibuch hakt deine Checkliste ab:** Geh im Spiel auf Aniibuch › Übersicht › Formmodus und drück den Teilen-Knopf unten rechts, einmal für jedes Aniibuch. aLogs findet das Bild, auch ein früher geteiltes, und hakt die gefangenen Formen auf deiner AniiLogs-Checkliste ab. Ein Häkchen wird nie entfernt, und das Bild bleibt auf deinem PC."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Der untere Teil der Seitenleiste ist immer zu sehen:** Bei vielen Plug-ins scrollt deren Liste, und der Update-Hinweis, die Statuszeile und dein Konto bleiben sichtbar.",
      "**Bewegte Avatar-Rahmen** erscheinen jetzt auch in deinem AniiLogs-Profil. Öffne dafür im Spiel ein paar Sekunden lang dein Profil."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Holo-Kampfsimulation: Ein verlorener Durchlauf zählt nicht mehr als Sieg,** wenn aLogs den Titel auf dem Endbildschirm nicht lesen konnte.",
      "**Die Stilpunkte in deinem AniiLogs-Profil** verlieren ihre letzte Ziffer nicht mehr.",
      "**Eierraub-Runden zählen immer für die Saison, in der sie gespielt wurden.** Viele wurden ohne Saison gesendet und fehlten in den Bestenlisten dieser Saison.",
      "**Zu jeder Eierraub-Runde steht jetzt, wie sie ausging,** auch wenn eine Meldung des Spiels den Titel des Endbildschirms verdeckt.",
      "**Interlink: Ein Kampf, den der Anführer vorzeitig beendet hat, zählt nicht mehr als geschafft,** wenn aLogs die kurze Meldung des Spiels dazu verpasst hat.",
      "**Mit dem Spiel in einer anderen Sprache als Englisch:** Ein falsch gelesener Buchstabe bringt einen Durchlauf der Holo-Kampfsimulation nicht mehr in die Bestenliste eines anderen Elements, ein nur teilweise gelesener Rang macht dich nicht mehr zum Eierraub-Meister, und Zeiten und Eierzahlen ab 100 gehen nicht mehr verloren."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Durchlauf-Chronik,** eine eigene Seite in der Seitenleiste: aLogs bewahrt deine Interlink-Kämpfe und deine Durchläufe der Holo-Kampfsimulation auf deinem PC auf, geschafft oder nicht, mit der Zeit, den Werten, deinem Team und Bildern der Ergebnisse. Das geht ohne Anmeldung und auch mit ausgeschalteten Bestenlisten, und nichts davon wird je gesendet. Frühere Durchläufe, die aLogs noch hat, kommen dazu. Unter **Optionen** wählst du, was aufbewahrt wird, in welchem Ordner und wie lange (immer, solange du keine Anzahl Tage wählst).",
      "**Hol dir deine Durchläufe von AniiLogs:** Die Durchlauf-Chronik kann deine Durchläufe und ihre Bilder von deinem AniiLogs-Konto auf deinen PC kopieren: alle oder nur die seit Saisonbeginn, aus den letzten Tagen oder aus der Zeit zwischen zwei Daten. Sie fragt dich, wenn du die Seite zum ersten Mal öffnest; später findest du das unter **Optionen**.",
      "**Deine eigene Reihenfolge in der Seitenleiste:** Zieh die Einträge dorthin, wo du sie haben willst, unter Allgemeine Einstellungen › Designs › Seitenleiste. Die Plug-ins in der Übersicht richten sich danach.",
      "**Plug-ins, die eine eigene App öffnen,** können jetzt die ganze Seite ausfüllen, und ein Lämpchen in der Seitenleiste zeigt, ob diese App läuft."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Die Einstellungen von aLogs gehen nicht mehr verloren:** Ließ sich ihre Datei einen Moment lang nicht lesen, konnte die nächste Änderung alles darin durch diese eine Einstellung ersetzen. Jetzt bleibt die Datei, wie sie ist.",
      "**Änderst du eine Einstellung zweimal kurz hintereinander, bleibt die zweite Wahl:** Während die erste Änderung noch gespeichert wurde, ging die zweite verloren, und die erste kam zurück.",
      "**Interlink: Das Highlight „Wenigste erlittene Treffer“** wurde als „Meiste erlittene Treffer“ gelesen, also als das Gegenteil. Jetzt stimmt es in jeder Sprache des Spiels."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Wähle, wie sich die Hinweise bewegen,** unter Allgemeine Einstellungen › Benachrichtigungen: wie sie erscheinen und wie sie verschwinden, zum Beispiel durch Ein- und Ausblenden oder indem sie an einer beliebigen Seite herein- oder hinausgleiten, wie lange das dauert und wie lange sie bleiben. Das gilt für die Hinweise aller Plug-ins, und eine kleine Vorschau spielt deine Auswahl ab."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Checkliste und Guides sind jetzt Tabs auf der Seite AniiLogs.** Die Tabs kommen nun von der Website selbst: Kommt dort ein Bereich dazu, erscheint er ohne Update von aLogs.",
      "**Auf der Seite AniiLogs wird nichts mehr verdeckt:** Die Glocke, **Im Browser öffnen**, die Sprache und die Einstellungen stehen am Ende der Tabs. Vorher schwebten sie über den Schaltflächen der Seite."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**AniiLogs bleibt auf der Seite, die du offen hattest,** wenn sich dein Design, deine Sprache oder dein Charakter ändert. Vorher ging es zurück zum zuletzt angeklickten Tab, und ein neues Design war erst mit dem nächsten Tab zu sehen."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Ein Schalter für die Altäre der Gezeitenperle** auf den Karten von Sanctum Helper, unter Sanctum Helper › Markierungen › Ziele. Benötigt Sanctum Helper 1.0.32 oder neuer."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Die Automatik ist in einer neuen Installation an:** Sobald du deine Rekorde an die Bestenlisten sendest, sammelt aLogs die Nachweise dafür selbst, zum Beispiel die Kampfdaten eines Interlink-Durchlaufs. Ausschalten kannst du sie unter Bestenlisten › Automatik. Wenn du aLogs schon hast, bleibt deine Einstellung, wie sie ist.",
      "**Dein Avatar-Rahmen und deine Abzeichen in deinem AniiLogs-Profil:** Öffne im Spiel ein paar Sekunden lang dein Profil, und aLogs liest deinen Avatar-Rahmen und die vier Abzeichen, die du zeigst. Was nicht sicher erkannt wird, bleibt weg.",
      "**Teams der Holo-Kampfsimulation behalten die Form jedes Aniimo:** **Aus dem Spiel importieren** im Teamplaner übernimmt eine Regionale Form oder eine Prismana-Form jetzt als solche und nicht als Basisform."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Windows 10: Overlays bleiben aus Aufnahmen und Screenshots heraus, wenn du sie dort ausschaltest:** Die Einstellung hatte unter Windows 10 keine Wirkung. Auch die HP-Angaben richten sich jetzt danach.",
      "**Level und EXP in deinem AniiLogs-Profil:** War das Spiel auf Deutsch, Spanisch, Französisch, Portugiesisch, Russisch, Japanisch, Koreanisch oder Chinesisch, erkannte aLogs die EXP-Karte des Spiels nicht, und beides wurde dort nie aktualisiert. Jetzt schon.",
      "**Fotos: Eines, das die Website ablehnt, hält die anderen nicht mehr auf:** Lädst du mehrere hoch und eines geht nicht, zum Beispiel weil sein Charakter mit einem anderen Konto verknüpft ist, werden die übrigen trotzdem hochgeladen.",
      "**Clips deiner Durchläufe, wenn das Spiel auf einem zweiten Bildschirm läuft:** aLogs rechnete die Lage des Bildschirms auf dem Desktop in die Größe des Spiels ein. So konnte ein 4K-Clip viermal so viele Pixel haben wie nötig und ein kleinerer nur halb so scharf sein. Jetzt stimmt die Größe auf jedem Bildschirm.",
      "**„Du wirst angegriffen“ in Fenstern, die höher als 16:9 sind,** etwa 1920 x 1200 und 2560 x 1600: aLogs suchte deine HP-Leiste dort etwas zu weit oben, sodass die Warnung höchstwahrscheinlich nie kam.",
      "**Interlink: Der Boss wird auf dem Bildschirm vor dem Kampf wieder erkannt:** Saison 2 hat diesen Bildschirm verändert, und aLogs konnte ihn nicht lesen. So konnte ein Kampf etwas zu spät starten.",
      "**Interlink: Das Haupt-Aniimo fehlt bei keinem Spieler mehr:** Nach einem verstümmelten Namen oder einem leeren letzten Blick auf dein Team konnte ein Durchlauf ohne das Haupt-Aniimo eines Spielers gesendet werden."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Ein Schalter für die möglichen Plätze des Glücks-Beutelirrwischs** auf den Karten von Sanctum Helper, unter Sanctum Helper › Markierungen › Ziele. Benötigt Sanctum Helper 1.0.27 oder neuer."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Ein offizielles Update zeigt nur noch seine Version,** zum Beispiel „aLogs 0.1.47“, ohne interne Build-Nummer dahinter. Bei einer Beta steht weiterhin dabei, welche es ist."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Holo-Kampfsimulation: Die Stufe auf dem Trainingsdetails-Bildschirm wird wieder gelesen:** Das Spiel schreibt sie seit Saison 2 anders. Deshalb bekam der Teamplaner über **Aus dem Spiel importieren** keine Teams, und Durchläufe wurden ohne die gewählte Stufe gesendet.",
      "**Unnötige Prozessorlast bei manchen Spielfenstern:** War das Fenster breiter als 3840 oder höher als 2160 Pixel oder ragte es unter Windows 10 über den Bildschirmrand hinaus, konnte aLogs grundlos den Großteil eines Prozessorkerns belegen.",
      "**Spielfenster größer als 4K:** War das Fenster breiter als 3840 oder höher als 2160 Pixel, zum Beispiel 5120 x 1440, sahen aLogs und seine Plug-ins nichts vom Spiel. Jetzt sehen sie es.",
      "**Ultrawide-Bildschirme (21:9):** Bei 2560 x 1080 und 3440 x 1440 entging aLogs, was das Spiel am linken und rechten Bildschirmrand zeigt: Profile und Spielerkarten, dein Team vor einem Kampf, den Endbildschirm und die Ranginfo von Eierraub, die Trainingsdetails der Holo-Kampfsimulation sowie die Porträts und Fähigkeiten deines Teams im Kampf. Jetzt liest aLogs all das auch dort, und der aLogs-Knopf erscheint neben dem Plaudern-Symbol des Spiels. Auf noch breiteren Bildschirmen, etwa 32:9, kann aLogs davon weiterhin etwas entgehen.",
      "**Die Warnung „Du wirst in Aniimo angegriffen“:** Nachdem sie einmal erschienen war, blieb ein unsichtbares Fenster in der Größe des Spiels darüber liegen, bis aLogs geschlossen wurde. Jetzt verschwindet es mit der Warnung.",
      "**Interlink: Kämpfe mit zwei Bossen starten auch nach langem Warten pünktlich:** Blieb das Team vor dem Kampf länger als drei Minuten auf dem Bildschirm, der beide Bosse nennt, erkannte aLogs ihn nicht und startete den Kampf etwas zu spät.",
      "**Interlink: DPS und HP von Alpha-Krugtillerie:** Ab 9 Sternen teilt sich dieser Boss in zwei. aLogs zählte den Schadensanteil des Zwillings nicht mit und schrieb dem Boss danach zu viel HP zu. Jetzt liegt die DPS nah an der des Spiels, und die HP an der Bossleiste stimmen.",
      "**Interlink: DPS und HP von Alpha Wolschock und Alpha-Turmon:** In den Spieldateien stehen diese beiden noch mit ihren alten, viel niedrigeren HP, daher zeigte aLogs weniger als die Hälfte der echten Team-DPS. Jetzt liegen beide Werte nah an denen des Spiels.",
      "**„Du wirst angegriffen“ nur, wenn es stimmt:** Die meisten dieser Warnungen kamen von einer falsch gelesenen HP-Zahl, etwa 1.595 statt 15.395. Jetzt muss die Länge deiner HP-Leiste zur Zahl passen. Du kannst die Warnung auch ausschalten, unter DPS-Meter › Overlay › Warnung „Du wirst angegriffen“.",
      "**DPS-Meter: Menüs und Landschaft werden nicht mehr für eine Bossleiste gehalten:** Das Meter sucht die Leiste jetzt nur noch auf der Höhe, auf der das Spiel sie zeigt. Dadurch ist jede Suche auch etwa dreimal so schnell."
     ]
    }
   ]
  }
 ],
 "es-ES": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Tus tipos de Brillante marcan tu lista de control:** en Mis Aniimo, pulsa «Recorrer mis Aniirregistros» y cambia al juego. aLogs abre tus Aniirregistros, recorre todos los Aniimo que has capturado y marca cada tipo de Brillante que tienes: del Tipo I al X, Brillante reluciente y Brillante sombrío. Usa tu ratón y se detiene en cuanto lo mueves. Solo añade marcas y nunca quita ninguna.",
      "**Mis Aniimo,** una página propia en la barra lateral: aLogs lee tus alineaciones de combate y las builds de tus Aniimo mientras las miras en el juego, y el Creador de equipos de AniiLogs puede importarlas con sus estadísticas, potencial, personalidad, habilidades y objetos transportados. Allí solo las ves tú. Lo que aLogs no lee con seguridad se queda en blanco. La página te dice qué abrir en el juego, y allí también puedes desactivar el envío.",
      "**Tu Aniirregistro marca tu lista de control:** en el juego, ve a Aniirregistro › Vista general › Modo de formas y pulsa el botón de compartir abajo a la derecha, una vez por cada Aniirregistro. aLogs encuentra la imagen, también una que hayas compartido antes, y marca en tu lista de control de AniiLogs las formas que has capturado. Nunca quita una marca, y la imagen se queda en tu PC."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**La parte de abajo de la barra lateral siempre se ve:** con muchos plug-ins, su lista se desplaza, y el aviso de actualización, la línea de estado y tu cuenta siguen a la vista.",
      "**Los marcos de avatar con movimiento** ahora también aparecen en tu perfil de AniiLogs. Abre tu Perfil en el juego unos segundos."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Holosimulador de batalla: una partida perdida ya no cuenta como victoria** cuando aLogs no podía leer el título de la pantalla final.",
      "**Los Puntos de estilo de tu perfil de AniiLogs** ya no pierden la última cifra.",
      "**Las partidas de Robo de huevos siempre cuentan para la temporada en la que se jugaron.** Muchas se enviaban sin temporada y faltaban en las clasificaciones de esa temporada.",
      "**Cada partida de Robo de huevos conserva su resultado,** también cuando un aviso del juego tapa el título de la pantalla final.",
      "**Interconexión: una partida que el líder terminó antes de tiempo ya no cuenta como superada** cuando aLogs no llegaba a leer el breve aviso del juego.",
      "**Con el juego en un idioma que no sea inglés:** una letra mal leída ya no lleva una partida del Holosimulador de batalla a la clasificación de otro elemento, un rango leído solo en parte ya no te convierte en Especialista en robo de huevos, y los tiempos y recuentos de huevos a partir de 100 ya no se pierden."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Historial de partidas,** una página propia en la barra lateral: aLogs guarda en tu PC tus combates de Interconexión y tus partidas del Holosimulador de batalla, superados o no, con el tiempo, los números, tu equipo e imágenes de los resultados. Funciona sin iniciar sesión y con las clasificaciones desactivadas, y nada de lo que contiene se envía nunca. Se añaden las partidas anteriores que aLogs aún conserva. En **Opciones** eliges qué se guarda, en qué carpeta y durante cuánto tiempo (siempre, salvo que elijas un número de días).",
      "**Trae tus partidas de AniiLogs:** el Historial de partidas puede copiar tus partidas y sus imágenes de tu cuenta de AniiLogs a tu PC: todas, o solo las jugadas desde que empezó la temporada, en los últimos días o entre dos fechas. Te lo pregunta la primera vez que abres la página; después lo encuentras en **Opciones**.",
      "**Tu propio orden en la barra lateral:** arrastra sus entradas adonde quieras, en Ajustes generales › Temas › Barra lateral. Los plug-ins del Panel siguen el mismo orden.",
      "**Los plug-ins que abren su propia aplicación** ahora pueden ocupar toda la página, y una luz en la barra lateral indica si esa aplicación está en marcha."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Los ajustes de aLogs ya no se pierden:** si su archivo no se podía leer por un momento, el siguiente cambio podía sustituir todo su contenido por ese único ajuste. Ahora el archivo se queda como está.",
      "**Un ajuste cambiado dos veces seguidas conserva la segunda elección:** mientras el primer cambio aún se estaba guardando, el segundo se olvidaba y volvía el primero.",
      "**Interconexión: el destacado «Menor cantidad de golpes recibidos»** se leía como «Mayor cantidad de golpes recibidos», justo lo contrario. Ahora se lee bien en todos los idiomas del juego."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Elige cómo se mueven los avisos,** en Ajustes generales › Notificaciones: cómo entran y cómo se van, por ejemplo apareciendo gradualmente o deslizándose desde o hacia cualquier lado, cuánto dura la animación y cuánto tiempo se quedan. Vale para los avisos de todos los plug-ins, y una pequeña vista previa muestra lo que has elegido."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**Lista de control y Guías ya son pestañas de la página AniiLogs.** Ahora las pestañas vienen del propio sitio, así que una sección nueva aparece sin actualizar aLogs.",
      "**Ya nada tapa la página AniiLogs:** la campana, **Abrir en el navegador**, el idioma y los ajustes están al final de las pestañas. Antes flotaban sobre los botones de la página."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**AniiLogs se queda en la página que tenías abierta** cuando cambia tu tema, tu idioma o tu personaje. Antes volvía a la última pestaña en la que habías hecho clic, y un tema nuevo no se veía hasta abrir otra pestaña."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Un interruptor para los altares de la perla de marea** en los mapas de Sanctum Helper, en Sanctum Helper › Marcadores › Objetivos. Requiere Sanctum Helper 1.0.32 o posterior."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**La automatización viene activada en una instalación nueva:** en cuanto envías tus resultados a las clasificaciones, aLogs reúne las pruebas por sí solo, como los Datos de batalla de una partida de Interconexión. Puedes desactivarla en Clasificaciones › Automatización. Si ya tienes aLogs, tu ajuste se queda como está.",
      "**Tu marco de avatar y tus medallas en tu perfil de AniiLogs:** abre tu Perfil en el juego unos segundos y aLogs lee tu marco de avatar y las cuatro medallas que muestras. Lo que no reconoce con seguridad se omite.",
      "**Los equipos del Holosimulador de batalla conservan la forma de cada Aniimo:** **Importar del juego** en el Creador de equipos trae ahora una forma de la región o una forma de prismana como lo que es, no como la forma básica."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Windows 10: las superposiciones ya no salen en grabaciones ni capturas si las desactivas ahí:** el ajuste no tenía efecto en Windows 10. Ahora las etiquetas de HP también lo siguen.",
      "**Nivel y EXP en tu perfil de AniiLogs:** con el juego en alemán, español, francés, portugués, ruso, japonés, coreano o chino, aLogs no reconocía la tarjeta de EXP del juego y ninguno de los dos se actualizaba. Ahora sí.",
      "**Fotos: una que el sitio rechaza ya no detiene a las demás:** si subes varias y una no se puede subir, por ejemplo porque su personaje está vinculado a otra cuenta, las demás se suben igualmente.",
      "**Clips de tus partidas con el juego en una segunda pantalla:** aLogs contaba la posición de la pantalla en el escritorio como parte del tamaño del juego, así que un clip en 4K podía tener cuatro veces los píxeles necesarios y uno más pequeño, la mitad de nitidez. Ahora el tamaño es el correcto en todas las pantallas.",
      "**«Te están atacando» en ventanas más altas que 16:9,** como 1920 x 1200 y 2560 x 1600: aLogs buscaba tu barra de HP un poco más arriba de donde está, así que lo más probable es que el aviso nunca saliera.",
      "**Interconexión: se vuelve a reconocer al jefe en la pantalla previa al combate:** la temporada 2 cambió esa pantalla y aLogs no podía leerla, así que un combate podía empezar un poco tarde.",
      "**Interconexión: ya no falta el Aniimo principal de ningún jugador:** tras un nombre mal leído o un último vistazo en blanco a tu equipo, una partida podía enviarse sin el Aniimo principal de un jugador."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Un interruptor para las posibles ubicaciones del Pouchwisp de la suerte** en los mapas de Sanctum Helper, en Sanctum Helper › Marcadores › Objetivos. Requiere Sanctum Helper 1.0.27 o posterior."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**Una actualización oficial muestra solo su versión,** como «aLogs 0.1.47», sin un número de compilación interno detrás. Una beta sigue indicando cuál es."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Holosimulador de batalla: se vuelve a leer el nivel en la pantalla de Detalles del entrenamiento:** el juego lo escribe de otra forma desde la temporada 2, así que el botón **Importar del juego** del Creador de equipos no recibía equipos y las partidas se enviaban sin el nivel elegido.",
      "**Uso innecesario del procesador con algunas ventanas del juego:** con una de más de 3840 píxeles de ancho o 2160 de alto, o en Windows 10 con una que sobresalía del borde de la pantalla, aLogs podía ocupar sin motivo la mayor parte de un núcleo del procesador.",
      "**Ventanas del juego más grandes que 4K:** con una de más de 3840 píxeles de ancho o 2160 de alto, como 5120 x 1440, aLogs y sus plug-ins no veían nada del juego. Ahora sí lo ven.",
      "**Pantallas ultraanchas (21:9):** a 2560 x 1080 y 3440 x 1440, a aLogs se le escapaba lo que el juego muestra en los bordes izquierdo y derecho de la pantalla: los Perfiles y las tarjetas de jugador, tu Alineación antes de un combate, la pantalla final y la Información de rango de Robo de huevos, los Detalles del entrenamiento del Holosimulador de batalla, y los retratos y las habilidades de tu equipo en combate. Ahora también los lee ahí, y el botón de aLogs aparece junto al icono Conversar del juego. En pantallas aún más anchas, como las de 32:9, todavía puede escapársele algo de esto.",
      "**El aviso «Te están atacando en Aniimo»:** después de aparecer una vez, una ventana invisible del tamaño del juego se quedaba encima de él hasta cerrar aLogs. Ahora desaparece con el aviso.",
      "**Interconexión: los combates con dos jefes empiezan a tiempo aunque la espera sea larga:** si el equipo pasaba más de tres minutos en la pantalla previa al combate, que nombra a los dos jefes, aLogs no la reconocía e iniciaba el combate un poco tarde.",
      "**Interconexión: DPS y HP de Jartillary alfa:** a partir de 9 estrellas este jefe se divide en dos, y aLogs no contaba la parte del daño de su gemelo y después le atribuía más HP de los que tiene. Ahora los DPS se acercan a los del juego y los HP de la barra del jefe son correctos.",
      "**Interconexión: DPS y HP de Blazen alfa y Rookey alfa:** los archivos del juego aún les asignan sus HP antiguos, mucho más bajos, así que aLogs mostraba menos de la mitad de los DPS reales del equipo. Ahora ambos valores se acercan a los del juego.",
      "**«Te están atacando» solo cuando es verdad:** la mayoría de estos avisos venían de un número de HP mal leído, como 1595 en vez de 15 395. Ahora la longitud de tu barra de HP tiene que coincidir con el número. También puedes desactivar el aviso en Medidor de DPS › Superposición › Aviso «Te están atacando».",
      "**Medidor de DPS: los menús y el paisaje ya no se confunden con la barra de un jefe:** ahora el medidor busca la barra solo a la altura en la que la muestra el juego, y cada búsqueda es además unas tres veces más rápida."
     ]
    }
   ]
  }
 ],
 "fr-FR": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Vos types étincelants cochent votre liste de contrôle :** dans Mes Aniimo, appuyez sur « Parcourir mes Aniimopédias » et passez au jeu. aLogs ouvre vos Aniimopédias, parcourt tous les Aniimo que vous avez capturés et coche chaque type étincelant que vous possédez : Type I à X, Éclat étincelant et Ombre étincelante. aLogs utilise votre souris et s’arrête dès que vous la bougez. Cela ne fait qu’ajouter des coches, aucune n’est jamais retirée.",
      "**Mes Aniimo,** une page à part entière dans la barre latérale : aLogs lit vos compositions de combat et les builds de vos Aniimo pendant que vous les regardez dans le jeu, et le Créateur d’équipe d’AniiLogs peut les importer avec leurs stats, leur potentiel, leur personnalité, leurs compétences et leurs objets portés. Vous seul pouvez les y voir. Ce qu’aLogs ne lit pas avec certitude reste vide. La page indique quoi ouvrir dans le jeu, et vous pouvez y désactiver l’envoi.",
      "**Votre Aniimopédia coche votre liste de contrôle :** dans le jeu, allez dans Aniimopédia › Aperçu › Mode Forme et appuyez sur le bouton de partage en bas à droite, une fois pour chaque Aniimopédia. aLogs trouve l’image, même si vous l’avez partagée plus tôt, et coche les formes capturées sur votre liste de contrôle AniiLogs. Aucune coche n’est jamais retirée, et l’image reste sur votre PC."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Le bas de la barre latérale reste toujours visible :** avec beaucoup de plug-ins, leur liste défile, et l’avis de mise à jour, la ligne d’état et votre compte restent à l’écran.",
      "**Les cadres d’avatar animés** apparaissent désormais aussi sur votre profil AniiLogs. Ouvrez votre Profil dans le jeu quelques secondes."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Simulateur de holo-combat : une partie perdue ne compte plus comme une victoire** quand aLogs n’arrivait pas à lire le titre de l’écran de fin.",
      "**Les Points de style de votre profil AniiLogs** ne perdent plus leur dernier chiffre.",
      "**Les parties de Chasse aux œufs comptent toujours pour la saison où elles ont été jouées.** Beaucoup étaient envoyées sans saison et manquaient aux classements de cette saison.",
      "**Chaque partie de Chasse aux œufs garde son issue,** même quand un message du jeu cache le titre de l'écran de fin.",
      "**Nexus : une partie arrêtée trop tôt par le chef ne compte plus comme réussie** quand aLogs avait manqué le court message du jeu.",
      "**Avec le jeu dans une autre langue que l’anglais :** une lettre mal lue n’envoie plus une partie du Simulateur de holo-combat dans le classement d’un autre élément, un rang lu seulement en partie ne fait plus de vous un Maître de la chasse aux œufs, et les temps et nombres d’œufs à partir de 100 ne se perdent plus."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Historique des parties,** une page à part entière dans la barre latérale : aLogs conserve sur votre PC vos combats du Nexus et vos parties du Simulateur de holo-combat, réussis ou non, avec le temps, les chiffres, votre équipe et des images des résultats. Cela fonctionne sans connexion à un compte et même avec les classements désactivés, et rien de ce qui s’y trouve n’est jamais envoyé. Les parties antérieures qu’aLogs a encore y sont ajoutées. Dans **Options**, vous choisissez ce qui est conservé, dans quel dossier et pendant combien de temps (toujours, sauf si vous choisissez un nombre de jours).",
      "**Récupérez vos parties depuis AniiLogs :** l’Historique des parties peut copier vos parties et leurs images de votre compte AniiLogs sur votre PC : toutes, ou seulement celles jouées depuis le début de la saison, ces derniers jours ou entre deux dates. Il vous le propose à la première ouverture de la page ; ensuite, vous le trouverez dans **Options**.",
      "**Votre propre ordre dans la barre latérale :** faites glisser ses entrées là où vous les voulez, dans Paramètres généraux › Thèmes › Barre latérale. Les plug-ins du Tableau de bord suivent le même ordre.",
      "**Les plug-ins qui ouvrent leur propre application** peuvent désormais occuper toute la page, et un voyant dans la barre latérale indique si cette application est en cours d’exécution."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Les paramètres d’aLogs ne se perdent plus :** si leur fichier était illisible pendant un instant, la modification suivante pouvait remplacer tout son contenu par ce seul réglage. Désormais, le fichier reste tel quel.",
      "**Un réglage modifié deux fois de suite garde le second choix :** pendant que la première modification était encore en cours d’enregistrement, la seconde était oubliée et la première revenait.",
      "**Nexus : le point fort « Moins de coups subis »** était lu comme « Plus de coups subis », son contraire. Il est désormais lu correctement dans toutes les langues du jeu."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Choisissez comment les notifications se déplacent,** dans Paramètres généraux › Notifications : leur apparition et leur disparition, par exemple en fondu ou en glissant depuis ou vers n’importe quel côté, la durée de l’animation et leur durée d’affichage. Cela vaut pour les notifications de tous les plug-ins, et un petit aperçu joue ce que vous avez choisi."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Liste de contrôle et Guides sont désormais des onglets de la page AniiLogs.** Les onglets viennent maintenant du site lui-même : une section qui y est ajoutée apparaît sans mise à jour d’aLogs.",
      "**Plus rien ne recouvre la page AniiLogs :** la cloche, **Ouvrir dans le navigateur**, la langue et les paramètres se trouvent au bout des onglets. Auparavant, ils flottaient sur les boutons de la page."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**AniiLogs reste sur la page que vous aviez ouverte** quand votre thème, votre langue ou votre personnage change. Auparavant, on revenait au dernier onglet cliqué, et un nouveau thème n’apparaissait qu’à l’onglet suivant."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Une option pour les autels de la Perle des marées** sur les cartes de Sanctum Helper, dans Sanctum Helper › Marqueurs › Objectifs. Nécessite Sanctum Helper 1.0.32 ou plus récent."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**L’automatisation est activée dans une nouvelle installation :** dès que vous envoyez vos résultats aux classements, aLogs réunit lui-même les preuves, comme les Données de combat d’une partie du Nexus. Vous pouvez la désactiver dans Classements › Automatisation. Si vous avez déjà aLogs, votre réglage reste tel quel.",
      "**Votre cadre d’avatar et vos badges sur votre profil AniiLogs :** ouvrez votre Profil dans le jeu quelques secondes, et aLogs lit votre cadre d’avatar et les quatre badges que vous affichez. Ce qui n’est pas reconnu avec certitude est laissé de côté.",
      "**Les équipes du Simulateur de holo-combat gardent la forme de chaque Aniimo :** **Importer depuis le jeu** dans le Créateur d’équipe reprend désormais une Forme régionale ou une Forme prismana telle quelle, et non comme la Forme de base."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Windows 10 : les superpositions restent hors des enregistrements et captures d’écran quand vous les y désactivez :** le réglage n’avait aucun effet sous Windows 10. Les étiquettes HP le suivent désormais aussi.",
      "**Niveau et EXP sur votre profil AniiLogs :** avec le jeu en allemand, espagnol, français, portugais, russe, japonais, coréen ou chinois, aLogs ne reconnaissait pas la carte d’EXP du jeu, et les deux n’y étaient jamais mis à jour. C’est désormais le cas.",
      "**Photos : une photo refusée par le site n’arrête plus les autres :** si vous en envoyez plusieurs et que l’une ne passe pas, par exemple parce que son personnage est lié à un autre compte, les autres sont envoyées quand même.",
      "**Clips de vos parties avec le jeu sur un second écran :** aLogs comptait la position de l’écran sur le bureau dans la taille du jeu. Un clip en 4K pouvait donc avoir quatre fois plus de pixels que nécessaire, et un clip plus petit être deux fois moins net. La taille est désormais la bonne sur tous les écrans.",
      "**« Vous êtes attaqué » dans les fenêtres plus hautes que le 16:9,** comme 1920 x 1200 et 2560 x 1600 : aLogs y cherchait votre barre de HP un peu trop haut, et l’alerte n’apparaissait donc très probablement jamais.",
      "**Nexus : le boss est de nouveau reconnu sur l’écran d’avant combat :** la saison 2 a changé cet écran et aLogs n’arrivait pas à le lire, si bien qu’un combat pouvait démarrer un peu tard.",
      "**Nexus : l’Aniimo principal d’un joueur ne manque plus :** après un nom mal lu ou un dernier regard vide sur votre équipe, une partie pouvait être envoyée sans l’Aniimo principal d’un joueur."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Une option pour les emplacements possibles du Farfabourse veinard** sur les cartes de Sanctum Helper, dans Sanctum Helper › Marqueurs › Objectifs. Nécessite Sanctum Helper 1.0.27 ou plus récent."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Une mise à jour officielle n’affiche que sa version,** par exemple « aLogs 0.1.47 », sans numéro de compilation interne à la suite. Une bêta indique toujours laquelle c’est."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Simulateur de holo-combat : le niveau de l’écran Détails de l’entraînement est de nouveau lu :** le jeu l’écrit autrement depuis la saison 2, si bien que le bouton **Importer depuis le jeu** du Créateur d’équipe ne recevait aucune équipe et que les parties étaient envoyées sans le niveau choisi.",
      "**Utilisation inutile du processeur avec certaines fenêtres du jeu :** si la fenêtre faisait plus de 3840 pixels de large ou 2160 de haut, ou si elle débordait de l’écran sous Windows 10, aLogs pouvait occuper pour rien la majeure partie d’un cœur du processeur.",
      "**Fenêtres du jeu plus grandes que la 4K :** si la fenêtre faisait plus de 3840 pixels de large ou 2160 de haut, par exemple 5120 x 1440, aLogs et ses plug-ins ne voyaient rien du jeu. Désormais, ils le voient.",
      "**Écrans ultra-larges (21:9) :** en 2560 x 1080 et en 3440 x 1440, aLogs manquait ce que le jeu affiche aux bords gauche et droit de l’écran : les Profils et les cartes de joueur, votre Composition avant un combat, l’écran de fin et les Infos sur le rang de Chasse aux œufs, les Détails de l’entraînement du Simulateur de holo-combat, ainsi que les portraits et les compétences de votre équipe en combat. Il les lit désormais là aussi, et le bouton aLogs s’affiche à côté de l’icône Chat du jeu. Sur des écrans encore plus larges, comme en 32:9, une partie peut encore lui échapper.",
      "**L’alerte « Vous êtes attaqué dans Aniimo » :** après sa première apparition, une fenêtre invisible de la taille du jeu restait par-dessus jusqu’à la fermeture d’aLogs. Désormais, elle disparaît avec l’alerte.",
      "**Nexus : les combats à deux boss démarrent à temps même après une longue attente :** si l’équipe restait plus de trois minutes sur l’écran d’avant combat, qui nomme les deux boss, aLogs ne le reconnaissait pas et démarrait le combat un peu tard.",
      "**Nexus : DPS et HP de Jarrtillerie Alpha :** à partir de 9 étoiles, ce boss se divise en deux. aLogs ne comptait pas la part de dégâts de son jumeau, puis lui attribuait trop de HP. Désormais, le DPS est proche de celui du jeu et les HP affichés sur la barre du boss sont justes.",
      "**Nexus : DPS et HP de Voltignasse Alpha et de Casquillon Alpha :** les fichiers du jeu leur donnent encore leurs anciens HP, bien plus bas, et aLogs affichait donc moins de la moitié des vrais DPS de l’équipe. Les deux valeurs sont maintenant proches de celles du jeu.",
      "**« Vous êtes attaqué » seulement quand c’est vrai :** la plupart de ces alertes venaient d’un nombre de HP mal lu, comme 1 595 au lieu de 15 395. La longueur de votre barre de HP doit maintenant correspondre au nombre. Vous pouvez aussi désactiver l’alerte dans Compteur de DPS › Superposition › Alerte « Vous êtes attaqué ».",
      "**Compteur de DPS : les menus et le décor ne sont plus pris pour une barre de boss :** le compteur ne cherche plus la barre qu’à la hauteur où le jeu l’affiche, et chaque recherche est aussi environ trois fois plus rapide."
     ]
    }
   ]
  }
 ],
 "id-ID": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Tipe Sparkling-mu mencentang daftar periksamu:** di Aniimo-ku, tekan \"Periksa semua Aniilog-ku\" lalu beralih ke game. aLogs membuka Aniilog-mu, memeriksa semua Aniimo yang sudah kamu tangkap, dan mencentang setiap tipe Sparkling yang kamu punya: Tipe I sampai X, Sparkling Memukau, dan Sparkling Bayangan. aLogs memakai mouse-mu dan berhenti begitu kamu menggerakkannya. Hanya menambah centang, tidak pernah menghapusnya.",
      "**Aniimo-ku,** halaman tersendiri di bilah samping: aLogs membaca Roster Tempur dan build Aniimo-mu saat kamu melihatnya di game, lalu Penyusun tim di AniiLogs bisa mengimpornya lengkap dengan statistik, potensi, kepribadian, skill, dan item bawaan. Di sana hanya kamu yang bisa melihatnya. Yang tidak terbaca dengan pasti dibiarkan kosong. Halaman itu memberi tahu apa yang perlu dibuka di game, dan pengirimannya bisa dimatikan di sana.",
      "**Aniilog-mu mencentang daftar periksamu:** di game, buka Aniilog › Ringkasan › Mode Bentuk lalu tekan tombol bagikan di kanan bawah, sekali untuk tiap Aniilog. aLogs menemukan gambarnya, termasuk yang pernah kamu bagikan, lalu mencentang bentuk yang sudah kamu tangkap di daftar periksa AniiLogs. Centang tidak pernah dihapus, dan gambarnya tetap di PC-mu."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Bagian bawah bilah samping selalu terlihat:** jika plug-in-mu banyak, daftarnya bisa digulir, sementara pemberitahuan pembaruan, baris status, dan akunmu tetap terlihat.",
      "**Bingkai avatar bergerak** kini juga muncul di profil AniiLogs-mu. Buka Profilmu di game selama beberapa detik."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Sim Tempur Holo: run yang kalah tidak lagi dihitung sebagai kemenangan** saat aLogs tidak bisa membaca judul di layar akhir.",
      "**Poin Gaya di profil AniiLogs-mu** tidak lagi kehilangan angka terakhirnya.",
      "**Pertandingan Curi Telur selalu dihitung untuk musim saat dimainkan.** Banyak yang terkirim tanpa musim dan tidak muncul di papan peringkat musim itu.",
      "**Setiap pertandingan Curi Telur menyimpan hasil akhirnya,** juga saat pesan dari game menutupi judul layar akhir.",
      "**Interlink: run yang diakhiri lebih awal oleh ketua tidak lagi dihitung selesai** saat aLogs melewatkan pesan singkat dari game tentang itu.",
      "**Saat game memakai bahasa selain Inggris:** satu huruf yang salah terbaca tidak lagi memasukkan run Sim Tempur Holo ke papan peringkat elemen lain, peringkat yang hanya terbaca sebagian tidak lagi menjadikanmu Master Curi Telur, serta waktu dan jumlah telur mulai dari 100 tidak lagi hilang."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Riwayat Run,** halaman tersendiri di bilah samping: aLogs menyimpan pertarungan Interlink dan run Sim Tempur Holo milikmu di PC-mu, selesai atau tidak, lengkap dengan waktu, angka, timmu, dan gambar hasilnya. Halaman ini berfungsi tanpa masuk akun dan saat papan peringkat dimatikan, dan isinya tidak pernah dikirim. Run lama yang masih dimiliki aLogs ikut ditambahkan. Di **Opsi** kamu memilih apa yang disimpan, di folder mana, dan berapa lama (selalu, kecuali kamu memilih jumlah hari).",
      "**Ambil run kamu dari AniiLogs:** Riwayat Run bisa menyalin run kamu beserta gambarnya dari akun AniiLogs-mu ke PC-mu: semuanya, atau hanya run sejak musim dimulai, dari beberapa hari terakhir, atau di antara dua tanggal. Tawarannya muncul saat kamu pertama kali membuka halaman ini; setelah itu kamu bisa menemukannya di **Opsi**.",
      "**Urutan bilah samping sesuai keinginanmu:** seret entrinya ke tempat yang kamu mau, di Pengaturan Umum › Tema › Bilah samping. Plug-in di Dasbor mengikuti urutan itu.",
      "**Plug-in yang membuka aplikasinya sendiri** kini bisa memenuhi seluruh halaman, dan lampu di bilah samping menunjukkan apakah aplikasi itu sedang berjalan."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Pengaturan aLogs tidak lagi hilang:** jika filenya sesaat tidak bisa dibaca, perubahan berikutnya sebelumnya bisa mengganti seluruh isinya dengan satu pengaturan itu saja. Sekarang file itu tetap seperti semula.",
      "**Pengaturan yang diubah dua kali berturut-turut mempertahankan pilihan kedua:** sebelumnya, saat perubahan pertama masih disimpan, yang kedua terlupakan dan yang pertama kembali.",
      "**Interlink: sorotan \"Pukulan yang Paling Sedikit Diterima\"** terbaca sebagai \"Pukulan yang Paling Banyak Diterima\", kebalikannya. Sekarang sudah benar di semua bahasa game."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Pilih cara notifikasi bergerak** di Pengaturan Umum › Notifikasi: cara muncul dan cara menghilang, misalnya memudar atau bergeser dari atau ke sisi mana pun, lama animasi, dan lama tampil. Ini berlaku untuk notifikasi semua plug-in, dan pratinjau kecil memutar pilihanmu."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Daftar periksa dan Panduan kini menjadi tab di halaman AniiLogs.** Tab-tab itu sekarang berasal dari situsnya sendiri, jadi bagian baru di sana muncul tanpa pembaruan aLogs.",
      "**Tidak ada lagi yang menutupi halaman AniiLogs:** lonceng, **Buka di browser**, bahasa, dan Pengaturan ada di ujung deretan tab. Sebelumnya semuanya melayang di atas tombol halaman."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**AniiLogs tetap di halaman yang kamu buka** saat tema, bahasa, atau karaktermu berubah. Sebelumnya AniiLogs kembali ke tab yang terakhir kamu klik, dan tema baru hanya terlihat di tab berikutnya."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Sakelar untuk Altar Mutiara Ombak** di peta Sanctum Helper, di Sanctum Helper › Penanda › Tujuan. Memerlukan Sanctum Helper 1.0.32 atau yang lebih baru."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Otomatisasi menyala di instalasi baru:** begitu kamu mengirim catatanmu ke papan peringkat, aLogs mengumpulkan buktinya sendiri, misalnya Data Pertempuran dari run Interlink. Kamu bisa mematikannya di Papan Peringkat › Otomatisasi. Jika kamu sudah punya aLogs, pengaturanmu tetap seperti semula.",
      "**Bingkai avatar dan lencanamu di profil AniiLogs:** buka Profilmu di game selama beberapa detik, lalu aLogs membaca bingkai avatarmu dan empat lencana yang kamu tampilkan. Yang tidak dikenali dengan pasti dilewati.",
      "**Tim Sim Tempur Holo menyimpan bentuk setiap Aniimo:** **Impor dari game** di Penyusun tim kini membawa Bentuk Regional atau Bentuk Prismana apa adanya, bukan sebagai Bentuk Dasar."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Windows 10: overlay tidak lagi tampil di rekaman dan tangkapan layar jika kamu mematikannya di sana:** pengaturan ini tidak berpengaruh di Windows 10. Label HP kini juga mengikutinya.",
      "**Level dan EXP di profil AniiLogs-mu:** aLogs tidak mengenali kartu EXP jika game berbahasa Jerman, Spanyol, Prancis, Portugis, Rusia, Jepang, Korea, atau Mandarin, sehingga keduanya tidak pernah diperbarui di sana. Sekarang sudah.",
      "**Foto: satu foto yang ditolak situs tidak lagi menghentikan yang lain:** jika kamu mengunggah beberapa foto dan satu tidak bisa, misalnya karena karakternya tertaut ke akun lain, sisanya tetap terunggah.",
      "**Klip run saat game ada di layar kedua:** aLogs menghitung posisi layar di desktop sebagai bagian dari ukuran game, sehingga klip 4K bisa punya piksel empat kali lebih banyak dari yang diperlukan dan klip yang lebih kecil hanya setengah ketajamannya. Sekarang ukurannya benar di setiap layar.",
      "**\"Kamu sedang diserang\" di jendela yang lebih tinggi dari 16:9,** seperti 1920 x 1200 dan 2560 x 1600: aLogs mencari bar HP-mu sedikit terlalu ke atas, sehingga peringatannya kemungkinan besar tidak pernah muncul.",
      "**Interlink: bos dikenali lagi di layar sebelum pertarungan:** Musim 2 mengubah layar itu dan aLogs tidak bisa membacanya, sehingga pertarungan bisa dimulai sedikit terlambat.",
      "**Interlink: Aniimo utama pemain tidak lagi hilang:** setelah nama yang salah terbaca atau pandangan terakhir ke timmu kosong, run bisa terkirim tanpa Aniimo utama salah satu pemain."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Sakelar untuk kemungkinan lokasi Pouchwisp Beruntung** di peta Sanctum Helper, di Sanctum Helper › Penanda › Tujuan. Memerlukan Sanctum Helper 1.0.27 atau yang lebih baru."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Pembaruan resmi hanya menampilkan versinya,** misalnya \"aLogs 0.1.47\", tanpa nomor build internal di belakangnya. Versi beta tetap menyebutkan beta ke berapa."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Sim Tempur Holo: level di layar Detail Latihan terbaca lagi:** game menuliskannya secara berbeda sejak Musim 2, sehingga tombol **Impor dari game** di Penyusun tim tidak mendapat tim dan run terkirim tanpa level yang dipilih.",
      "**Pemakaian prosesor yang tidak perlu dengan jendela game tertentu:** jika jendelanya lebih lebar dari 3840 atau lebih tinggi dari 2160 piksel, atau di Windows 10 melewati tepi layar, aLogs sebelumnya bisa menyibukkan sebagian besar satu inti prosesor tanpa guna.",
      "**Jendela game yang lebih besar dari 4K:** jika jendelanya lebih lebar dari 3840 atau lebih tinggi dari 2160 piksel, misalnya 5120 x 1440, aLogs dan plug-in-nya sebelumnya tidak melihat apa pun dari game. Sekarang sudah bisa.",
      "**Layar ultrawide (21:9):** pada 2560 x 1080 dan 3440 x 1440, aLogs sebelumnya melewatkan yang ditampilkan game di tepi kiri dan kanan layar: Profil dan kartu pemain, Roster-mu sebelum pertarungan, layar akhir dan Info Peringkat Curi Telur, Detail Latihan Sim Tempur Holo, serta potret dan skill timmu dalam pertarungan. Sekarang semuanya juga terbaca di sana, dan tombol aLogs tampil di samping ikon Chat game. Di layar yang lebih lebar lagi, seperti 32:9, sebagian masih bisa terlewat.",
      "**Peringatan \"Kamu sedang diserang di Aniimo\":** setelah muncul sekali, jendela tak terlihat seukuran game tetap berada di atasnya sampai aLogs ditutup. Sekarang jendela itu hilang bersama peringatannya.",
      "**Interlink: pertarungan dengan dua bos dimulai tepat waktu walau menunggu lama:** jika tim berada lebih dari tiga menit di layar sebelum pertarungan, yang menyebut kedua bos, aLogs tidak mengenalinya dan memulai pertarungan sedikit terlambat.",
      "**Interlink: DPS dan HP Jartillary Alpha:** mulai 9 bintang bos ini terbelah menjadi dua, dan aLogs tidak menghitung bagian damage kembarannya, lalu menganggap HP bos lebih besar dari sebenarnya. Sekarang DPS-nya mendekati angka dari game, dan HP di bar bos sudah benar.",
      "**Interlink: DPS dan HP Blazen Alpha dan Rookey Alpha:** file game masih mencantumkan HP lama keduanya yang jauh lebih rendah, sehingga aLogs menampilkan kurang dari setengah DPS tim yang sebenarnya. Sekarang kedua angka itu mendekati angka dari game.",
      "**\"Kamu sedang diserang\" hanya saat memang diserang:** sebagian besar peringatan ini muncul karena angka HP salah terbaca, misalnya 1.595 padahal 15.395. Sekarang panjang bar HP-mu harus cocok dengan angkanya. Peringatan ini juga bisa dimatikan di Meter DPS › Overlay › Peringatan \"Kamu sedang diserang\".",
      "**Meter DPS: menu dan pemandangan tidak lagi dikira bar bos:** sekarang meter hanya mencari bar di ketinggian tempat game menampilkannya, sehingga setiap pencarian juga sekitar tiga kali lebih cepat."
     ]
    }
   ]
  }
 ],
 "ja": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**シャイニーの型からチェックリストに自動でチェック：** マイアニモで「アニモ図鑑を順に確認」を押して、ゲームに切り替えてください。aLogs がアニモ図鑑を開き、捕まえたアニモをすべて順に確認して、持っているシャイニーの型（Ⅰ型～Ⅹ型、光シャイニー、影シャイニー）にチェックを入れます。マウスは aLogs が操作し、自分で動かすとすぐに止まります。チェックを追加するだけで、外すことはありません。",
      "**マイアニモ：** サイドバーに専用のページができました。ゲームで出撃編成とアニモのビルドを見ている間に aLogs が読み取り、AniiLogs のチームビルダーにステータス、ポテンシャル、性格、スキル、携帯アイテムごとインポートできます。サイトで見られるのは自分だけです。確実に読み取れないものは空欄のままです。ゲームで何を開けばよいかはページに書いてあり、送信もそこでオフにできます。",
      "**アニモ図鑑からチェックリストに自動でチェック：** ゲームでアニモ図鑑 › 一覧 › フォームを開き、右下のシェアボタンを図鑑ごとに1回ずつ押してください。aLogs がその画像（以前シェアしたものも）を見つけ、捕まえたフォームを AniiLogs のチェックリストにチェックします。チェックを外すことはなく、画像が送信されることもありません。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**サイドバーの下の部分がいつも見えるようになりました：** プラグインが多いときはその一覧だけがスクロールし、アップデートのお知らせ、状態の表示、アカウントは常に表示されます。",
      "**動くアイコンフレーム**も AniiLogs のプロフィールに表示されるようになりました。ゲームで自分のプロフィールを数秒開いてください。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**ホログラフィ訓練：負けたプレイが勝ちとして数えられることがなくなりました。** 終了画面のタイトルを aLogs が読み取れなかったときに起きていました。",
      "**AniiLogs のプロフィールのスタイルポイント**で、最後の桁が消えることがなくなりました。",
      "**タマゴ争奪の試合は、必ずプレイしたシーズンで数えられます。** これまでは多くがシーズンなしで送信され、そのシーズンのリーダーボードに出ていませんでした。",
      "**タマゴ争奪の試合は、必ず結果つきで記録されます。** ゲームのメッセージが終了画面のタイトルに重なっていても大丈夫です。",
      "**協力バトル：リーダーが途中で終了したプレイが、クリアとして数えられることがなくなりました。** ゲームの短いお知らせを aLogs が見逃したときに起きていました。",
      "**ゲームの言語が英語以外のとき：** 1 文字の読み間違いで、ホログラフィ訓練のプレイが別の元素のリーダーボードに入ることがなくなりました。ランク名の一部しか読めなかったときに、タマゴハントマスターとして数えられることもありません。100 以上の時間やタマゴの数が失われることもなくなりました。"
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**プレイ履歴：** サイドバーに専用のページができました。協力バトルとホログラフィ訓練のプレイを、クリアできてもできなくても、タイム、数値、チーム、リザルト画像と一緒に aLogs がこの PC に残します。ログインしていなくても、リーダーボードがオフでも使え、ここにあるものが送信されることは決してありません。aLogs に残っている以前のプレイも追加されます。何を残すか、どのフォルダーに保存するか、どのくらいの期間残すか（日数を選ばなければずっと）は**オプション**で選べます。",
      "**AniiLogs から自分のプレイを取得：** プレイ履歴で、AniiLogs アカウントにある自分のプレイとその画像を PC にコピーできます。すべてのプレイのほか、シーズン開始以降、直近の数日間、指定した2つの日付の間のものだけを選ぶこともできます。初めてページを開いたときに確認が表示され、その後は**オプション**から行えます。",
      "**サイドバーを好きな順番に：** 一般設定 › テーマ › サイドバーで、項目を好きな位置にドラッグできます。ダッシュボードのプラグインも同じ順番になります。",
      "**専用のアプリを開くプラグイン**が、ページ全体を使って表示できるようになりました。そのアプリが起動中かどうかは、サイドバーのランプでわかります。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**aLogs の設定が消えなくなりました：** 設定ファイルを一時的に読み込めなかったとき、次に設定を変更すると、ファイルの中身がすべてその1つの設定に置き換わることがありました。今後、ファイルはそのまま残ります。",
      "**設定を続けて2回変更しても、2回目の選択が残ります：** これまでは、1回目の変更を保存している間に行った2回目の変更が失われ、1回目の内容に戻っていました。",
      "**協力バトル：ハイライト「最少被撃回数」**が、正反対の「最大被撃回数」として読み取られていました。ゲームのどの言語でも正しく読み取られるようになりました。"
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**通知の動きを選べるようになりました：** 一般設定 › 通知で、表示のしかたと消え方（フェードや、好きな方向からのスライドなど）、アニメーションの長さ、表示しておく時間を設定できます。すべてのプラグインの通知に適用され、小さなプレビューで動きを確認できます。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**AniiLogs ページに「チェックリスト」と「ガイド」のタブが加わりました：** タブはサイト自体のものになったので、サイトにセクションが増えると、aLogs を更新しなくても表示されます。",
      "**AniiLogs ページに重なるものがなくなりました：** ベル、**ブラウザで開く**、言語、設定は、タブの並びの端に移りました。これまではページのボタンの上に浮いていました。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**テーマ、言語、キャラクターが変わっても、AniiLogs は開いていたページのままです：** これまでは最後にクリックしたタブに戻り、新しいテーマは次のタブを開くまで反映されませんでした。"
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**潮引きのオーブの祭壇の表示切り替え：** Sanctum Helper のマップに表示するかどうかを、Sanctum Helper › マーカー › 目標で選べます。Sanctum Helper 1.0.32 以降が必要です。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**新規インストールでは「自動操作」が最初からオンです：** 記録をリーダーボードに送信すると、協力バトルの戦闘データなどの証拠を aLogs が自動で集めます。リーダーボード › 自動操作でオフにできます。すでに aLogs をお使いの場合、設定はそのままです。",
      "**アイコンフレームとバッジを AniiLogs のプロフィールに：** ゲームで自分のプロフィールを数秒開くと、アイコンフレームと表示中の4つのバッジを aLogs が読み取ります。確実に読み取れないものは送信しません。",
      "**ホログラフィ訓練のチームで、各Aniimoのフォームがそのまま残ります：** チームビルダーの**ゲームからインポート**で、地域フォームや虹色フォームが基本フォームとしてではなく、そのフォームのまま取り込まれます。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**Windows 10：録画とスクリーンショットでオフにしたオーバーレイが、映らなくなりました：** この設定は Windows 10 では効いていませんでした。HP表示もこの設定に従うようになりました。",
      "**AniiLogs プロフィールのレベルと EXP：** ゲームがドイツ語、スペイン語、フランス語、ポルトガル語、ロシア語、日本語、韓国語、中国語のとき、aLogs がゲームの EXP カードを認識できず、どちらも更新されていませんでした。更新されるようになりました。",
      "**写真：サイトに断られた1枚で、残りが止まらなくなりました：** まとめてアップロードするとき、キャラクターが別のアカウントに紐付けられているなどの理由で1枚が送れなくても、残りはアップロードされます。",
      "**ゲームを2台目の画面で遊んでいるときのクリップ：** aLogs がデスクトップ上の画面の位置をゲームの大きさに含めていたため、4K のクリップが必要な4倍の画素数になったり、それより小さいクリップの鮮明さが半分になったりすることがありました。どの画面でも正しい大きさになりました。",
      "**16:9より縦に長いウィンドウでの「攻撃を受けています」**（1920 x 1200 や 2560 x 1600 など）**：** HP バーを少し上で探していたため、警告はおそらく一度も表示されていませんでした。",
      "**協力バトル：戦闘前の画面でボスを再び認識できるようになりました：** シーズン2でこの画面が変わり、aLogs が読み取れなかったため、戦闘の開始が少し遅れることがありました。",
      "**協力バトル：プレイヤーのメインのAniimoが抜けなくなりました：** 名前が乱れて読まれたり、パーティを最後に見たときに何も読めなかったりすると、1人のメインのAniimoがないままプレイが送信されることがありました。"
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**ラッキーゼニマクラの出現候補地点の表示切り替え：** Sanctum Helper のマップに表示するかどうかを、Sanctum Helper › マーカー › 目標で選べます。Sanctum Helper 1.0.27 以降が必要です。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**正式版のアップデートはバージョンだけを表示：**「aLogs 0.1.47」のように表示され、内部のビルド番号は付きません。ベータ版では、これまでどおり何番目のベータかが表示されます。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**ホログラフィ訓練：訓練詳細画面のレベルを再び読み取れるようになりました：** シーズン2から表記が変わったため、チームビルダーの**ゲームからインポート**にチームが届かず、挑戦も選んだレベルなしで送信されていました。",
      "**一部のゲームウィンドウでの無駄なプロセッサー使用：** ウィンドウの幅が3840ピクセルか高さが2160ピクセルを超えるとき、または Windows 10 でウィンドウが画面の端からはみ出しているときに、aLogs がプロセッサーの1コアの大半を無駄に使い続けることがありました。",
      "**4Kより大きいゲームウィンドウ：** ウィンドウの幅が3840ピクセルか高さが2160ピクセルを超えると（5120 x 1440 など）、aLogs とプラグインにはゲームの画面がまったく見えていませんでした。これが見えるようになりました。",
      "**ウルトラワイド画面（21:9）：** 2560 x 1080 と 3440 x 1440 では、ゲームが画面の左右の端に表示するものを aLogs が読み取れていませんでした。プロフィールとプレイヤーカード、戦闘前のチーム、タマゴ争奪の終了画面とランク情報、ホログラフィ訓練の訓練詳細、戦闘中のチームの肖像とスキルです。これらも読み取れるようになり、aLogs のボタンもゲームの雑談アイコンの隣に表示されます。32:9 など、さらに幅の広い画面では、一部をまだ読み取れないことがあります。",
      "**「Aniimoで攻撃を受けています」の警告：** 一度表示されると、ゲームと同じ大きさの見えないウィンドウが aLogs を閉じるまでゲームの上に残っていました。これが警告と一緒に消えるようになりました。",
      "**協力バトル：長く待ったあとでも、ボス2体の戦闘が正しいタイミングで始まります：** 2体のボス名が並ぶ戦闘前の画面に3分より長くいると、aLogs がその画面を認識できず、戦闘の開始が少し遅れていました。",
      "**協力バトル：ツボット・アルファのDPSとHP：** このボスは星9から2体に分裂しますが、aLogs は分身に入ったダメージを数えておらず、その後はボスのHPを実際より多く見積もっていました。DPSがゲームの数値に近くなり、ボスバーのHPも正しくなりました。",
      "**協力バトル：ボルトミンク・エリートとメットガード・アルファの DPS と HP：** ゲームのファイルではこの 2 体の HP が以前のかなり低い値のままで、aLogs はチームの実際の DPS の半分未満しか表示していませんでした。どちらの数値もゲームの値に近くなりました。",
      "**「攻撃を受けています」は本当に攻撃されたときだけ：** この警告の多くは、15,395 を 1,595 と読むような HP の数字の読み間違いが原因でした。今後は HP バーの長さが数字と一致したときだけ表示します。警告は DPSメーター › オーバーレイ › 「攻撃を受けています」の警告でオフにすることもできます。",
      "**DPSメーター：メニューや風景を BOSS バーと間違えなくなりました：** ゲームがバーを表示する高さだけを探すようになり、1 回の検索も約 3 倍速くなりました。"
     ]
    }
   ]
  }
 ],
 "ko": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**스파클 유형으로 체크리스트 자동 체크:** 내 애니모에서 \"내 애니모 도감 살펴보기\"를 누르고 게임으로 전환하세요. aLogs가 애니모 도감을 열고, 잡은 애니모를 모두 살펴보며 가진 스파클 유형을 체크합니다: Ⅰ형~Ⅹ형, 찬란한 스파클, 그림자 스파클. aLogs가 마우스를 사용하며, 직접 마우스를 움직이면 바로 멈춥니다. 체크를 추가하기만 하며, 지우지 않습니다.",
      "**내 애니모:** 사이드바에 전용 페이지가 생겼습니다. 게임에서 출전 편성과 애니모 빌드를 보는 동안 aLogs가 읽고, AniiLogs의 팀 빌더에서 능력치, 잠재력, 성격, 스킬, 장착 아이템까지 함께 가져올 수 있습니다. 사이트에서는 본인만 볼 수 있습니다. 확실하지 않은 것은 빈칸으로 둡니다. 게임에서 무엇을 열면 되는지 페이지에 나와 있고, 보내기도 거기에서 끌 수 있습니다.",
      "**애니모 도감으로 체크리스트 자동 체크:** 게임에서 애니모 도감 › 개요 › 형태 모드를 열고 오른쪽 아래 공유 버튼을 도감마다 한 번씩 누르세요. aLogs가 그 이미지(전에 공유한 것도 포함)를 찾아, 잡은 형태를 AniiLogs 체크리스트에 체크합니다. 체크를 지우는 일은 없으며, 이미지는 보내지 않습니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**사이드바 아래쪽이 항상 보입니다:** 플러그인이 많으면 그 목록만 스크롤되고, 업데이트 알림, 상태 줄, 계정은 계속 보입니다.",
      "**움직이는 프로필 프레임**도 이제 AniiLogs 프로필에 표시됩니다. 게임에서 내 프로필을 몇 초 동안 열어 두세요."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**홀로그램 훈련: 패배한 플레이가 더 이상 승리로 집계되지 않습니다.** aLogs가 종료 화면의 제목을 읽지 못했을 때 일어나던 문제입니다.",
      "**AniiLogs 프로필의 스타일 포인트**가 더 이상 마지막 자리를 잃지 않습니다.",
      "**알 쟁탈 경기는 항상 플레이한 시즌으로 집계됩니다.** 지금까지는 많은 경기가 시즌 없이 전송되어 그 시즌 리더보드에 나오지 않았습니다.",
      "**모든 알 쟁탈 경기에 결과가 남습니다.** 게임 메시지가 종료 화면의 제목을 가려도 마찬가지입니다.",
      "**협동전: 파티장이 일찍 종료한 플레이가 더 이상 클리어로 집계되지 않습니다.** aLogs가 게임의 짧은 알림을 놓쳤을 때 일어나던 문제입니다.",
      "**게임 언어가 영어가 아닐 때:** 글자 하나를 잘못 읽어 홀로그램 훈련 플레이가 다른 원소의 리더보드에 올라가는 일이 없어졌고, 등급 이름을 일부만 읽었을 때 알 쟁탈 마스터로 집계되는 일도 없어졌습니다. 100 이상의 시간과 알 개수도 더 이상 사라지지 않습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**플레이 기록:** 사이드바에 전용 페이지가 생겼습니다. aLogs가 협동전과 홀로그램 훈련 플레이를 클리어 여부와 관계없이 시간, 수치, 내 팀, 결과 이미지와 함께 PC에 보관합니다. 로그인하지 않아도, 리더보드를 꺼 두어도 작동하며, 여기에 있는 것은 절대 전송되지 않습니다. aLogs에 남아 있는 이전 플레이도 추가됩니다. 무엇을 어느 폴더에 얼마 동안 보관할지는(일수를 고르지 않으면 항상 보관) **옵션**에서 고릅니다.",
      "**AniiLogs에서 내 플레이 가져오기:** 플레이 기록에서 AniiLogs 계정에 있는 내 플레이와 이미지를 PC로 복사할 수 있습니다. 전부 가져오거나, 시즌 시작 이후, 최근 며칠 또는 두 날짜 사이의 플레이만 가져올 수 있습니다. 페이지를 처음 열 때 물어보며, 나중에는 **옵션**에서 할 수 있습니다.",
      "**사이드바를 원하는 순서로:** 일반 설정 › 테마 › 사이드바에서 항목을 원하는 자리로 끌어다 놓으세요. 대시보드의 플러그인도 같은 순서를 따릅니다.",
      "**자체 앱을 여는 플러그인**이 이제 페이지 전체를 채울 수 있고, 그 앱이 실행 중인지 사이드바의 표시등으로 알 수 있습니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**aLogs의 설정이 더는 사라지지 않습니다:** 설정 파일을 잠시 읽지 못하면, 다음에 설정을 바꿀 때 파일 전체가 그 설정 하나로 바뀔 수 있었습니다. 이제 파일은 그대로 남습니다.",
      "**설정을 연달아 두 번 바꾸면 두 번째 선택이 유지됩니다:** 전에는 첫 번째 변경이 저장되는 동안 다시 바꾸면 두 번째 선택이 사라지고 첫 번째 선택으로 돌아갔습니다.",
      "**협동전: 하이라이트 \"피격 횟수 최소\"**가 정반대인 \"최대 피격 횟수\"로 읽혔습니다. 이제 게임의 모든 언어에서 올바르게 읽습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**알림의 움직임을 고를 수 있습니다:** 일반 설정 › 알림에서 나타나는 방식과 사라지는 방식(서서히 나타나거나 원하는 쪽에서 밀려 들어오는 등), 애니메이션 시간, 표시 시간을 정할 수 있습니다. 모든 플러그인의 알림에 적용되며, 작은 미리 보기에서 고른 움직임을 확인할 수 있습니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**AniiLogs 페이지에 체크리스트와 가이드 탭이 생겼습니다:** 이제 탭은 사이트의 것을 그대로 쓰므로, 사이트에 새 항목이 추가되면 aLogs를 업데이트하지 않아도 나타납니다.",
      "**이제 AniiLogs 페이지를 가리는 것이 없습니다:** 종, **브라우저에서 열기**, 언어, 설정이 탭 줄 끝에 있습니다. 전에는 페이지의 버튼 위에 떠 있었습니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**테마, 언어, 캐릭터가 바뀌어도 AniiLogs는 열어 둔 페이지에 그대로 있습니다:** 전에는 마지막으로 클릭한 탭으로 돌아갔고, 새 테마는 다음 탭을 열어야 보였습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**물결 구슬 제단 표시 전환:** Sanctum Helper 지도에 표시할지 Sanctum Helper › 마커 › 목표에서 선택할 수 있습니다. Sanctum Helper 1.0.32 이상이 필요합니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**새로 설치하면 자동화가 켜져 있습니다:** 기록을 리더보드로 보내면 협동전의 전투 데이터 같은 증거를 aLogs가 알아서 모읍니다. 리더보드 › 자동화에서 끌 수 있습니다. 이미 aLogs를 쓰고 있다면 설정은 그대로입니다.",
      "**프로필 프레임과 배지를 AniiLogs 프로필에:** 게임에서 내 프로필을 몇 초 동안 열어 두면 aLogs가 프로필 프레임과 표시한 배지 4개를 읽습니다. 확실하지 않은 것은 보내지 않습니다.",
      "**홀로그램 훈련 팀이 각 Aniimo의 형태를 그대로 유지합니다:** 팀 빌더의 **게임에서 가져오기**가 이제 지역 형태나 천휘 형태를 기본 형태가 아니라 그 형태 그대로 가져옵니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**Windows 10: 녹화와 스크린샷에서 끈 오버레이가 이제 나오지 않습니다:** 이 설정이 Windows 10에서는 효과가 없었습니다. HP 표시도 이제 이 설정을 따릅니다.",
      "**AniiLogs 프로필의 레벨과 EXP:** 게임이 독일어, 스페인어, 프랑스어, 포르투갈어, 러시아어, 일본어, 한국어, 중국어일 때 aLogs가 게임의 EXP 카드를 알아보지 못해 둘 다 갱신되지 않았습니다. 이제 갱신됩니다.",
      "**사진: 사이트가 거절한 한 장 때문에 나머지가 멈추지 않습니다:** 여러 장을 올릴 때 캐릭터가 다른 계정에 연결되어 있는 등의 이유로 한 장이 올라가지 않아도 나머지는 그대로 올라갑니다.",
      "**게임이 두 번째 화면에 있을 때의 클립:** aLogs가 바탕 화면에서의 화면 위치를 게임 크기에 포함해, 4K 클립은 필요한 것보다 픽셀이 네 배 많고 더 작은 클립은 선명도가 절반일 수 있었습니다. 이제 어느 화면에서나 크기가 맞습니다.",
      "**16:9보다 세로로 긴 창에서의 \"공격받고 있습니다\"**(1920 x 1200, 2560 x 1600 등)**:** aLogs가 HP 바를 조금 위쪽에서 찾아서 알림이 거의 나오지 않았을 것입니다.",
      "**협동전: 전투 전 화면에서 보스를 다시 알아봅니다:** 시즌 2에서 이 화면이 바뀌어 aLogs가 읽지 못했고, 전투가 조금 늦게 시작될 수 있었습니다.",
      "**협동전: 플레이어의 메인 Aniimo가 더는 빠지지 않습니다:** 이름이 잘못 읽히거나 마지막으로 파티를 봤을 때 아무것도 읽히지 않으면, 한 플레이어의 메인 Aniimo 없이 기록이 전송될 수 있었습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**럭키 코인포켓 후보 위치 표시 전환:** Sanctum Helper 지도에 표시할지 Sanctum Helper › 마커 › 목표에서 선택할 수 있습니다. Sanctum Helper 1.0.27 이상이 필요합니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**정식 업데이트는 버전만 표시됩니다.** \"aLogs 0.1.47\"처럼 표시되며 내부 빌드 번호는 붙지 않습니다. 베타는 지금처럼 몇 번째 베타인지 표시됩니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**홀로그램 훈련: 훈련 상세 화면의 레벨을 다시 읽습니다:** 시즌 2부터 게임의 표기가 달라져 팀 빌더의 **게임에서 가져오기**에 팀이 오지 않았고, 도전 기록도 선택한 레벨 없이 전송되었습니다.",
      "**일부 게임 창에서의 불필요한 프로세서 사용:** 창의 너비가 3840픽셀을 넘거나 높이가 2160픽셀을 넘을 때, 또는 Windows 10에서 창이 화면 가장자리 밖으로 나가 있을 때 aLogs가 프로세서 코어 하나의 대부분을 쓸데없이 차지할 수 있었습니다.",
      "**4K보다 큰 게임 창:** 창의 너비가 3840픽셀을 넘거나 높이가 2160픽셀을 넘으면(예: 5120 x 1440) aLogs와 플러그인이 게임 화면을 전혀 보지 못했습니다. 이제는 볼 수 있습니다.",
      "**울트라와이드 화면(21:9):** 2560 x 1080과 3440 x 1440에서는 게임이 화면의 왼쪽과 오른쪽 가장자리에 표시하는 내용을 aLogs가 읽지 못했습니다. 프로필과 플레이어 카드, 전투 전 편성, 알 쟁탈의 종료 화면과 티어 정보, 홀로그램 훈련의 훈련 상세, 전투 중 팀의 초상화와 스킬입니다. 이제 이것들도 읽으며, aLogs 버튼도 게임의 잡담 아이콘 옆에 표시됩니다. 32:9처럼 더 넓은 화면에서는 일부를 아직 읽지 못할 수 있습니다.",
      "**\"Aniimo에서 공격받고 있습니다\" 알림:** 한 번 표시된 뒤에는 게임 크기만 한 보이지 않는 창이 aLogs를 닫을 때까지 게임 위에 남아 있었습니다. 이제는 알림과 함께 사라집니다.",
      "**협동전: 오래 기다린 뒤에도 보스 둘과의 전투가 제때 시작됩니다:** 두 보스의 이름이 함께 나오는 전투 전 화면에 팀이 3분 넘게 머물면 aLogs가 그 화면을 알아보지 못해 전투를 조금 늦게 시작했습니다.",
      "**협동전: 클레이리온 엘리트의 DPS와 HP:** 이 보스는 별 9개부터 둘로 갈라지는데, aLogs가 분신이 받은 피해를 세지 않았고 그 뒤에는 보스의 HP를 실제보다 높게 잡았습니다. 이제 DPS가 게임의 수치에 가까워지고 보스 바의 HP도 정확합니다.",
      "**협동전: 볼트밍 엘리트와 아머누니 엘리트의 DPS와 HP:** 게임 파일에는 두 보스의 HP가 예전의 훨씬 낮은 값으로 남아 있어 aLogs가 팀의 실제 DPS의 절반도 안 되는 값을 표시했습니다. 이제 두 수치 모두 게임의 값에 가깝습니다.",
      "**\"공격받고 있습니다\"는 실제로 공격받을 때만:** 이 알림의 대부분은 15,395를 1,595로 읽는 것처럼 HP 숫자를 잘못 읽어서 나왔습니다. 이제 HP 바의 길이가 숫자와 맞아야 표시됩니다. 이 알림은 DPS 미터 › 오버레이 › \"공격받고 있습니다\" 알림에서 끌 수도 있습니다.",
      "**DPS 미터: 메뉴나 풍경을 보스 HP 바로 착각하지 않습니다:** 이제 게임이 바를 표시하는 높이에서만 찾으며, 한 번 찾는 속도도 약 3배 빨라졌습니다."
     ]
    }
   ]
  }
 ],
 "pt-PT": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Os seus tipos de Cintilante marcam a sua lista de verificação:** em Os meus Aniimo, prima «Percorrer os meus Registros Anii» e mude para o jogo. O aLogs abre os seus Registros Anii, percorre todos os Aniimo que capturou e marca cada tipo de Cintilante que tem: do Tipo I ao X, Cintilante Deslumbrante e Cintilante Sombrio. Usa o seu rato e para assim que o mover. Só adiciona marcas e nunca retira nenhuma.",
      "**Os meus Aniimo,** uma página própria na barra lateral: o aLogs lê as suas formações de batalha e as builds dos seus Aniimo enquanto as vê no jogo, e o Criador de equipa do AniiLogs pode importá-las com atributos, potencial, personalidade, habilidades e itens transportados. Lá, só você as pode ver. O que o aLogs não ler com certeza fica em branco. A página diz-lhe o que abrir no jogo, e é lá que pode desativar o envio.",
      "**O seu Registro Anii marca a sua lista de verificação:** no jogo, vá a Registro Anii › Visão geral › Modo forma e prima o botão de partilha em baixo à direita, uma vez para cada Registro Anii. O aLogs encontra a imagem, mesmo uma que já tenha partilhado antes, e marca as formas que capturou na sua lista de verificação do AniiLogs. Nunca retira uma marca, e a imagem fica no seu PC."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**A parte de baixo da barra lateral está sempre visível:** com muitos plug-ins, a lista deles desliza, e o aviso de atualização, a linha de estado e a sua conta continuam à vista.",
      "**As molduras de avatar animadas** aparecem agora também no seu perfil do AniiLogs. Abra o seu perfil no jogo durante alguns segundos."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**Simulador de Holobatalha: uma partida perdida já não conta como vitória** quando o aLogs não conseguia ler o título no ecrã final.",
      "**Os Pontos de Estilo no seu perfil do AniiLogs** já não perdem o último algarismo.",
      "**As partidas do Roubo dos Ovos contam sempre para a temporada em que foram jogadas.** Muitas eram enviadas sem temporada e faltavam nas classificações dessa temporada.",
      "**Cada partida do Roubo dos Ovos guarda o seu resultado,** mesmo quando uma mensagem do jogo tapa o título do ecrã final.",
      "**Interligação: uma partida que o líder terminou mais cedo já não conta como concluída** quando o aLogs não apanhava a breve mensagem do jogo.",
      "**Com o jogo noutra língua que não o inglês:** uma letra mal lida já não leva uma partida do Simulador de Holobatalha para a classificação de outro elemento, um nível lido só em parte já não faz de si Mestre do Roubo dos Ovos, e os tempos e contagens de ovos a partir de 100 já não se perdem."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Histórico de partidas,** uma página própria na barra lateral: o aLogs guarda no seu PC os seus combates de Interligação e as suas partidas do Simulador de Holobatalha, concluídos ou não, com o tempo, os números, a sua equipa e imagens dos resultados. Funciona sem iniciar sessão e com as classificações desativadas, e nada do que lá está é enviado, nunca. As partidas anteriores que o aLogs ainda tem são adicionadas. Em **Opções** escolhe o que é guardado, em que pasta e durante quanto tempo (sempre, a não ser que escolha um número de dias).",
      "**Obtenha as suas partidas do AniiLogs:** o Histórico de partidas pode copiar as suas partidas e as respetivas imagens da sua conta AniiLogs para o seu PC: todas, ou só as que jogou desde o início da temporada, nos últimos dias ou entre duas datas. Pergunta-lhe se o quer fazer da primeira vez que abrir a página; mais tarde, encontra essa possibilidade em **Opções**.",
      "**A sua própria ordem na barra lateral:** arraste as entradas para onde quiser, em Definições gerais › Temas › Barra lateral. Os plug-ins no Painel seguem a mesma ordem.",
      "**Os plug-ins que abrem uma aplicação própria** já podem ocupar a página inteira, e uma luz na barra lateral mostra se essa aplicação está em execução."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**As definições do aLogs já não se perdem:** se, por um momento, não fosse possível ler o ficheiro onde estão guardadas, a alteração seguinte podia substituí-lo por completo, deixando lá só essa definição. Agora o ficheiro fica como está.",
      "**Uma definição alterada duas vezes seguidas mantém a segunda escolha:** enquanto a primeira alteração ainda estava a ser guardada, a segunda era esquecida e a primeira voltava.",
      "**Interligação: o destaque «Menor número de golpes sofridos»** era lido como «Maior número de golpes sofridos», o seu oposto. Agora está certo em todos os idiomas do jogo."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Escolha como os avisos se movem,** em Definições gerais › Notificações: como entram e como saem, por exemplo aparecendo gradualmente ou deslizando de ou para qualquer lado, a duração da animação e quanto tempo ficam. Aplica-se aos avisos de todos os plug-ins, e uma pequena pré-visualização mostra o que escolheu."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**Lista de verificação e Guias já são separadores na página AniiLogs.** Os separadores vêm agora do próprio site, por isso uma secção nova aparece sem atualizar o aLogs.",
      "**Já nada tapa a página AniiLogs:** o sino, **Abrir no navegador**, o idioma e as definições estão no fim dos separadores. Antes flutuavam sobre os botões da página."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**O AniiLogs fica na página que tinha aberta** quando muda o seu tema, o seu idioma ou a sua personagem. Antes voltava ao último separador em que tinha clicado, e um tema novo só aparecia no separador seguinte."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Um interruptor para os Altares da Pérola da Maré** nos mapas do Sanctum Helper, em Sanctum Helper › Marcadores › Objetivos. Requer o Sanctum Helper 1.0.32 ou mais recente."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**A automatização vem ativada numa instalação nova:** assim que envia os seus resultados para as classificações, o aLogs reúne as provas sozinho, como os Dados de batalha de uma partida de Interligação. Pode desativá-la em Classificações › Automatização. Se já tem o aLogs, a sua definição fica como está.",
      "**A sua moldura de avatar e as insígnias no seu perfil do AniiLogs:** abra o seu perfil no jogo durante alguns segundos e o aLogs lê a sua moldura de avatar e as quatro insígnias que mostra. O que não for reconhecido com certeza fica de fora.",
      "**As equipas do Simulador de Holobatalha mantêm a forma de cada Aniimo:** **Importar do jogo** no Criador de equipa traz agora uma Forma Regional ou uma Forma Prismana tal como é, e não como a Forma Básica."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**Windows 10: as sobreposições já não aparecem em gravações e capturas de ecrã quando as desativa aí:** a definição não tinha efeito no Windows 10. As etiquetas de HP também a seguem agora.",
      "**Nível e EXP no seu perfil AniiLogs:** com o jogo em alemão, espanhol, francês, português, russo, japonês, coreano ou chinês, o aLogs não reconhecia o cartão de EXP do jogo, e nenhum dos dois era atualizado. Agora são.",
      "**Fotos: uma que o site recusa já não impede as outras:** se carregar várias e uma não puder ser carregada, por exemplo porque a sua personagem está associada a outra conta, as restantes são carregadas na mesma.",
      "**Clipes das partidas com o jogo num segundo ecrã:** o aLogs contava a posição do ecrã no ambiente de trabalho como parte do tamanho do jogo, por isso um clipe em 4K podia ter quatro vezes os píxeis necessários e um mais pequeno metade da nitidez. Agora o tamanho está certo em todos os ecrãs.",
      "**«Está a ser atacado» em janelas mais altas do que 16:9,** como 1920 x 1200 e 2560 x 1600: o aLogs procurava a sua barra de HP um pouco acima do sítio certo, pelo que o alerta muito provavelmente nunca aparecia.",
      "**Interligação: o chefe volta a ser reconhecido no ecrã antes do combate:** a temporada 2 mudou esse ecrã e o aLogs não o conseguia ler, por isso um combate podia começar um pouco tarde.",
      "**Interligação: já não falta o Aniimo principal de nenhum jogador:** depois de um nome mal lido ou de um último olhar em branco para a sua equipa, uma partida podia ser enviada sem o Aniimo principal de um jogador."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Um interruptor para os locais possíveis do Bolsifada Sortudo** nos mapas do Sanctum Helper, em Sanctum Helper › Marcadores › Objetivos. Requer o Sanctum Helper 1.0.27 ou mais recente."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**Uma atualização oficial mostra apenas a sua versão,** como «aLogs 0.1.47», sem um número de compilação interno a seguir. Uma beta continua a indicar qual é."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**Simulador de Holobatalha: o nível no ecrã de Detalhes do treino volta a ser lido:** o jogo escreve-o de outra forma desde a temporada 2, por isso o botão **Importar do jogo** do Criador de equipa não recebia equipas e as partidas eram enviadas sem o nível escolhido.",
      "**Uso desnecessário do processador com algumas janelas do jogo:** com uma de mais de 3840 píxeis de largura ou 2160 de altura, ou no Windows 10 com uma que saía para fora do ecrã, o aLogs podia ocupar sem motivo a maior parte de um núcleo do processador.",
      "**Janelas do jogo maiores do que 4K:** com uma de mais de 3840 píxeis de largura ou 2160 de altura, como 5120 x 1440, o aLogs e os seus plug-ins não viam nada do jogo. Agora já o veem.",
      "**Ecrãs ultralargos (21:9):** a 2560 x 1080 e a 3440 x 1440, escapava ao aLogs o que o jogo mostra nas margens esquerda e direita do ecrã: os Perfis e os cartões de jogador, a sua Formação antes de um combate, o ecrã final e as Informações do ranque do Roubo dos Ovos, os Detalhes do treino do Simulador de Holobatalha, e os retratos e as habilidades da sua equipa em combate. Agora também os lê aí, e o botão do aLogs aparece ao lado do ícone de Bate-papo do jogo. Em ecrãs ainda mais largos, como os de 32:9, ainda lhe pode escapar parte disto.",
      "**O alerta «Está a ser atacado no Aniimo»:** depois de aparecer uma vez, uma janela invisível do tamanho do jogo ficava por cima dele até fechar o aLogs. Agora desaparece com o alerta.",
      "**Interligação: os combates com dois chefes começam a tempo mesmo após uma longa espera:** se a equipa ficasse mais de três minutos no ecrã antes do combate, que mostra o nome dos dois chefes, o aLogs não o reconhecia e iniciava o combate um pouco tarde.",
      "**Interligação: DPS e HP de Guerrivás Alfa:** a partir de 9 estrelas este chefe divide-se em dois, e o aLogs não contava a parte do dano do gémeo e depois atribuía-lhe HP a mais. Agora o DPS fica próximo do do jogo e o HP na barra do chefe está certo.",
      "**Interligação: DPS e HP de Pelirraio Alfa e Guerrônio Alfa:** os ficheiros do jogo ainda lhes dão os HP antigos, muito mais baixos, por isso o aLogs mostrava menos de metade dos DPS reais da equipa. Agora os dois valores ficam perto dos do jogo.",
      "**«Está a ser atacado» só quando é verdade:** a maioria destes alertas vinha de um número de HP mal lido, como 1595 em vez de 15 395. Agora o comprimento da sua barra de HP tem de coincidir com o número. Também pode desligar o alerta em Medidor de DPS › Sobreposição › Alerta «Está a ser atacado».",
      "**Medidor de DPS: os menus e a paisagem já não são confundidos com a barra de um chefe:** o medidor procura agora a barra só à altura a que o jogo a mostra, e cada procura é também cerca de três vezes mais rápida."
     ]
    }
   ]
  }
 ],
 "ru-RU": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Ваши искристые типы отмечают ваш список:** на странице «Мои Анимо» нажмите «Просмотреть мои Анилоги» и переключитесь на игру. aLogs откроет ваши Анилоги, просмотрит всех пойманных Анимо и отметит каждый искристый тип, который у вас есть: типы I–X, сверкающую искристость и теневую искристость. aLogs управляет вашей мышью и остановится, как только вы ею двинете. Отметки только добавляются и никогда не снимаются.",
      "**Мои Анимо,** отдельная страница в боковой панели: aLogs читает ваши боевые составы и сборки ваших Анимо, пока вы смотрите на них в игре, а Сборщик команды на AniiLogs может перенести их вместе с параметрами, потенциалом, характером, навыками и артефактами. Там их видите только вы. То, в чём aLogs не уверен, остаётся пустым. Страница подсказывает, что открыть в игре, и там же можно отключить отправку.",
      "**Ваш Анилог отмечает ваш список:** в игре откройте Анилог › Обзор › Режим форм и нажмите кнопку «Поделиться» справа внизу, по одному разу для каждого Анилога. aLogs найдёт картинку, в том числе ту, которой вы поделились раньше, и отметит пойманные формы в вашем списке на AniiLogs. Отметки никогда не снимаются, а картинка остаётся на вашем ПК."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**Нижняя часть боковой панели всегда видна:** если плагинов много, прокручивается их список, а уведомление об обновлении, строка состояния и ваш аккаунт остаются на виду.",
      "**Анимированные рамки аватара** теперь тоже появляются в вашем профиле AniiLogs. Откройте в игре свой профиль на несколько секунд."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Голосимулятор боя: проигранный забег больше не считается победой,** если aLogs не смог прочитать заголовок на экране завершения.",
      "**Очки стиля в вашем профиле AniiLogs** больше не теряют последнюю цифру.",
      "**Матчи «Кражи яиц» всегда засчитываются за тот сезон, в котором сыграны.** Многие отправлялись без сезона и не попадали в таблицы лидеров этого сезона.",
      "**У каждого матча «Кражи яиц» теперь записан исход,** даже если сообщение игры закрывает заголовок итогового экрана.",
      "**Командный бой: забег, который лидер завершил досрочно, больше не считается победой,** если aLogs пропустил короткое сообщение игры об этом.",
      "**Если игра не на английском:** одна неверно прочитанная буква больше не отправляет забег в Голосимуляторе боя в таблицу другой стихии, прочитанный лишь частично ранг больше не делает вас Мастером «Кражи яиц», а время и количество яиц от 100 и выше больше не теряются."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**История забегов,** отдельная страница в боковой панели: aLogs сохраняет на вашем ПК ваши командные бои и забеги в Голосимуляторе боя, с победой или без, со временем, цифрами, вашей командой и картинками результатов. Она работает без входа в аккаунт и с выключенными таблицами лидеров, и ничего из неё никогда не отправляется. Прежние забеги, которые ещё сохранились у aLogs, тоже добавляются. В разделе **Настройки** на этой странице вы выбираете, что хранить, в какой папке и как долго (всегда, если не выбрать число дней).",
      "**Загрузите свои забеги с AniiLogs:** История забегов может скопировать ваши забеги и их картинки из вашего аккаунта AniiLogs на ваш ПК: все или только забеги с начала сезона, за последние дни или за период между двумя датами. Она предложит это, когда вы впервые откроете страницу; позже это можно сделать там же, в разделе **Настройки**.",
      "**Свой порядок в боковой панели:** перетащите её пункты на нужные места в разделе «Общие настройки › Темы › Боковая панель». Плагины на Панели встанут в том же порядке.",
      "**Плагины, которые открывают собственное приложение,** теперь могут занимать всю страницу, а огонёк в боковой панели показывает, запущено ли это приложение."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Настройки aLogs больше не теряются:** если файл с ними в какой-то момент не удавалось прочитать, следующее изменение могло заменить всё его содержимое одной этой настройкой. Теперь файл остаётся как есть.",
      "**Если изменить настройку два раза подряд, остаётся второй выбор:** пока первое изменение ещё сохранялось, второе терялось, а первое возвращалось.",
      "**Командный бой: отметка «Минимальное число попаданий»** читалась как противоположная, «Максимальное число попаданий». Теперь она читается верно на всех языках игры."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Выберите, как движутся уведомления:** Общие настройки › Уведомления. Можно задать, как они появляются и исчезают, например плавно или выезжая с любой стороны и уезжая в любую сторону, сколько длится анимация и сколько они остаются на экране. Это действует для уведомлений всех плагинов, а небольшой предпросмотр показывает ваш выбор."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**На странице AniiLogs появились вкладки «Список» и «Гайды».** Вкладки теперь берутся с самого сайта, поэтому новый раздел сайта появится без обновления aLogs.",
      "**Страницу AniiLogs больше ничего не закрывает:** колокольчик, **Открыть в браузере**, язык и настройки теперь в конце ряда вкладок. Раньше они висели поверх кнопок страницы."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**AniiLogs остаётся на странице, которую вы открыли,** когда меняется тема, язык или персонаж. Раньше открывалась последняя нажатая вкладка, а новая тема появлялась только на следующей."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Переключатель для алтарей приливной жемчужины** на картах Sanctum Helper: Sanctum Helper › Метки › Цели. Нужен Sanctum Helper 1.0.32 или новее."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**В новой установке автоматизация включена:** как только вы отправляете свои результаты в таблицы лидеров, aLogs сам собирает доказательства, например экран «О бое» после командного боя. Выключить её можно в разделе «Таблицы лидеров › Автоматизация». Если aLogs у вас уже установлен, ваша настройка не изменится.",
      "**Ваша рамка аватара и значки в профиле AniiLogs:** откройте в игре свой профиль на несколько секунд, и aLogs прочитает рамку аватара и четыре выставленных значка. Всё, что распознано неуверенно, пропускается.",
      "**Команды из Голосимулятора боя сохраняют форму каждого Aniimo:** **Импорт из игры** в Сборщике команды теперь переносит эндемичную форму или форму призманы как есть, а не как базовую форму."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Windows 10: оверлеи, отключённые для записей и скриншотов, больше в них не попадают:** в Windows 10 эта настройка не действовала. Подписи HP теперь тоже ей следуют.",
      "**Уровень и EXP в вашем профиле AniiLogs:** если игра была на немецком, испанском, французском, португальском, русском, японском, корейском или китайском, aLogs не распознавал карточку EXP, и оба значения не обновлялись. Теперь обновляются.",
      "**Фото: одно отклонённое сайтом больше не останавливает остальные:** если вы загружаете несколько и одно не проходит, например потому что его персонаж привязан к другому аккаунту, остальные всё равно загрузятся.",
      "**Клипы забегов, когда игра на втором экране:** aLogs учитывал положение экрана на рабочем столе как часть размера игры, поэтому у клипа в 4K могло быть вчетверо больше пикселей, чем нужно, а у клипа поменьше — вдвое меньше чёткости. Теперь размер верный на любом экране.",
      "**«На вас напали» в окнах выше, чем 16:9,** например 1920 x 1200 и 2560 x 1600: aLogs искал вашу полосу HP чуть выше, чем она есть, поэтому предупреждение, скорее всего, никогда не появлялось.",
      "**Командный бой: босс снова распознаётся на экране перед боем:** во 2-м сезоне этот экран изменился, и aLogs не мог его прочитать, поэтому отсчёт боя мог начаться чуть позже.",
      "**Командный бой: главный Aniimo игрока больше не пропадает:** если имя прочиталось с ошибкой или при последнем взгляде на команду ничего не прочиталось, забег мог отправиться без главного Aniimo одного из игроков."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Переключатель возможных мест Везучего кошмарика** на картах Sanctum Helper: Sanctum Helper › Метки › Цели. Нужен Sanctum Helper 1.0.27 или новее."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**У официального обновления указана только версия,** например «aLogs 0.1.47», без внутреннего номера сборки. У бета-версии по-прежнему указан её номер."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Голосимулятор боя: уровень на экране «Детали тренировки» снова читается:** со 2-го сезона игра пишет его иначе, поэтому **Импорт из игры** в Сборщике команды не получал ваших команд, а забеги отправлялись без выбранного уровня.",
      "**Лишняя нагрузка на процессор при некоторых окнах игры:** если окно было шире 3840 или выше 2160 пикселей (а в Windows 10 — и когда оно выходило за край экрана), aLogs мог впустую занимать большую часть ядра процессора.",
      "**Окна игры больше 4K:** если окно было шире 3840 или выше 2160 пикселей, например 5120 x 1440, aLogs и его плагины совсем не видели игру. Теперь видят.",
      "**Сверхширокие экраны (21:9):** при 2560 x 1080 и 3440 x 1440 aLogs пропускал то, что игра показывает у левого и правого края экрана: профили и карточки игроков, вашу группу перед боем, финальный экран и «О ранге» в «Краже яиц», «Детали тренировки» в Голосимуляторе боя, а также портреты и навыки вашей команды в бою. Теперь он читает их и там, а кнопка aLogs появляется рядом со значком «Чат» в игре. На ещё более широких экранах, например 32:9, часть этого он пока может пропускать.",
      "**Предупреждение «На вас напали в Aniimo»:** после первого появления невидимое окно размером с игру оставалось поверх неё до закрытия aLogs. Теперь оно исчезает вместе с предупреждением.",
      "**Командный бой: сражения с двумя боссами начинаются вовремя даже после долгого ожидания:** если команда проводила больше трёх минут на экране перед боем, где указаны оба босса, aLogs не узнавал его и начинал отсчёт боя с небольшим опозданием.",
      "**Командный бой: DPS и HP босса Альфа-керамик:** с 9 звёзд этот босс разделяется надвое, а aLogs не учитывал урон, приходящийся на двойника, и затем приписывал боссу лишние HP. Теперь DPS близок к игровому, а HP на полосе босса верны.",
      "**Командный бой: DPS и HP боссов Альфа-разряд и Альфа-робкут:** в файлах игры у них всё ещё указаны старые, намного меньшие HP, поэтому aLogs показывал меньше половины настоящего DPS команды. Теперь оба значения близки к игровым.",
      "**«На вас напали» только когда это правда:** большинство таких предупреждений появлялось из-за неверно прочитанного числа HP, например 1595 вместо 15 395. Теперь длина вашей полосы HP должна совпадать с числом. Предупреждение также можно отключить: DPS-метр › Оверлей › Предупреждение «На вас напали».",
      "**DPS-метр: меню и пейзаж больше не принимаются за полосу босса:** теперь DPS-метр ищет полосу только на той высоте, где её показывает игра, и каждый поиск идёт примерно втрое быстрее."
     ]
    }
   ]
  }
 ],
 "th-TH": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**ประเภทส่องประกายของคุณติ๊กรายการตรวจสอบให้:** ที่หน้าแอนีโมของฉัน กด \"ไล่ดูแอนีล็อกของฉัน\" แล้วสลับไปที่เกม aLogs จะเปิดแอนีล็อกของคุณ ไล่ดูแอนีโมทุกตัวที่คุณจับได้ แล้วติ๊กประเภทส่องประกายทุกแบบที่คุณมี: ประเภท I ถึง X ส่องประกายตระการตา และส่องประกายเงามืด aLogs จะใช้เมาส์ของคุณ และหยุดทันทีที่คุณขยับเมาส์ เพิ่มเครื่องหมายเท่านั้น ไม่มีการลบออก",
      "**แอนีโมของฉัน** หน้าแยกของตัวเองในแถบด้านข้าง: aLogs จะอ่านปาร์ตี้ต่อสู้และบิลด์ของแอนีโมขณะที่คุณดูในเกม แล้วหน้าจัดทีมบน AniiLogs ก็นำเข้าได้พร้อมค่าสถานะ ศักยภาพ บุคลิกลักษณะ สกิล และไอเทมพกติดตัว บนเว็บไซต์มีเพียงคุณเท่านั้นที่เห็น สิ่งที่อ่านได้ไม่แน่ชัดจะเว้นว่างไว้ หน้านี้บอกว่าต้องเปิดอะไรในเกม และปิดการส่งได้ที่นั่น",
      "**แอนีล็อกของคุณติ๊กรายการตรวจสอบให้:** ในเกม ไปที่แอนีล็อก › ภาพรวม › โหมดรูปแบบ แล้วกดปุ่มแชร์ที่มุมขวาล่าง หนึ่งครั้งต่อแอนีล็อกแต่ละเล่ม aLogs จะหาภาพเอง รวมถึงภาพที่คุณเคยแชร์ไว้ แล้วติ๊กรูปแบบที่คุณจับได้ในรายการตรวจสอบบน AniiLogs ไม่มีการลบเครื่องหมายออก และภาพจะอยู่ในพีซีของคุณเท่านั้น"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**ส่วนล่างของแถบด้านข้างมองเห็นได้เสมอ:** เมื่อมีปลั๊กอินมาก รายการปลั๊กอินจะเลื่อนได้ ส่วนการแจ้งอัปเดต บรรทัดสถานะ และบัญชีของคุณจะแสดงอยู่ตลอด",
      "**กรอบอวาตาร์แบบเคลื่อนไหว** แสดงในโปรไฟล์ AniiLogs ของคุณได้แล้ว เปิดโปรไฟล์ของคุณในเกมสักครู่"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**จำลองศึกโฮโล: รอบที่แพ้จะไม่ถูกนับเป็นชัยชนะอีกต่อไป** เมื่อ aLogs อ่านหัวข้อบนหน้าจอจบไม่ได้",
      "**คะแนนสไตล์ในโปรไฟล์ AniiLogs ของคุณ** ไม่ขาดหลักสุดท้ายอีกแล้ว",
      "**แมตช์ขโมยไข่นับเข้าซีซันที่เล่นเสมอ** ก่อนหน้านี้หลายแมตช์ถูกส่งโดยไม่มีซีซัน จึงไม่อยู่ในกระดานจัดอันดับของซีซันนั้น",
      "**แมตช์ขโมยไข่ทุกแมตช์บันทึกผลไว้เสมอ** แม้ข้อความของเกมจะบังชื่อบนหน้าจอจบเกม",
      "**อินเตอร์ลิงก์: รอบที่หัวหน้าทีมจบก่อนเวลาจะไม่ถูกนับว่าเคลียร์แล้วอีกต่อไป** เมื่อ aLogs พลาดข้อความสั้น ๆ ของเกม",
      "**เมื่อเกมใช้ภาษาอื่นที่ไม่ใช่ภาษาอังกฤษ:** ตัวอักษรที่อ่านผิดเพียงตัวเดียวจะไม่ทำให้รอบจำลองศึกโฮโลไปอยู่ในกระดานจัดอันดับของธาตุอื่นอีก ชื่อแรงก์ที่อ่านได้เพียงบางส่วนจะไม่ทำให้คุณกลายเป็นปรมาจารย์ขโมยไข่ และเวลากับจำนวนไข่ตั้งแต่ 100 ขึ้นไปจะไม่หายไปอีก"
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**ประวัติรอบการเล่น** หน้าแยกของตัวเองในแถบด้านข้าง: aLogs จะเก็บการต่อสู้อินเตอร์ลิงก์และรอบจำลองศึกโฮโลของคุณไว้ในพีซี ไม่ว่าจะเคลียร์ได้หรือไม่ พร้อมเวลา ตัวเลข ทีมของคุณ และรูปผลลัพธ์ ใช้ได้โดยไม่ต้องเข้าสู่ระบบและแม้ปิดกระดานจัดอันดับไว้ และสิ่งที่เก็บไว้ในนั้นจะไม่ถูกส่งไปที่ใดเลย รอบจากก่อนหน้านี้ที่ aLogs ยังมีอยู่จะถูกเพิ่มเข้ามาด้วย ที่ **ตัวเลือก** คุณเลือกได้ว่าจะเก็บอะไร เก็บไว้ในโฟลเดอร์ใด และเก็บไว้นานเท่าไร (ตลอดไป เว้นแต่คุณจะเลือกจำนวนวัน)",
      "**ดึงรอบของคุณจาก AniiLogs:** ประวัติรอบการเล่นคัดลอกรอบของคุณพร้อมรูปภาพจากบัญชี AniiLogs ของคุณมาไว้ในพีซีได้ จะเอาทั้งหมด หรือเฉพาะรอบตั้งแต่เริ่มซีซัน รอบในช่วงไม่กี่วันล่าสุด หรือรอบในช่วงวันที่เริ่มต้นถึงวันที่สิ้นสุดที่กำหนดก็ได้ โดยจะถามเมื่อคุณเปิดหน้านี้ครั้งแรก หลังจากนั้นหาได้ที่ **ตัวเลือก**",
      "**จัดลำดับแถบด้านข้างได้เอง:** ลากรายการไปไว้ตรงที่ต้องการได้ที่การตั้งค่าทั่วไป › ธีม › แถบด้านข้าง ปลั๊กอินบนแดชบอร์ดจะเรียงตามลำดับนี้ด้วย",
      "**ปลั๊กอินที่เปิดแอปของตัวเอง** แสดงเต็มหน้าได้แล้ว และมีไฟในแถบด้านข้างบอกว่าแอปนั้นกำลังทำงานอยู่หรือไม่"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**การตั้งค่าของ aLogs จะไม่หายอีกต่อไป:** ก่อนหน้านี้ หากอ่านไฟล์การตั้งค่าไม่ได้ชั่วขณะ การเปลี่ยนครั้งถัดไปอาจทำให้ทั้งไฟล์เหลือเพียงการตั้งค่านั้นรายการเดียว ตอนนี้ไฟล์จะยังคงเหมือนเดิม",
      "**เปลี่ยนการตั้งค่าเดิมสองครั้งติดกัน ค่าที่เลือกครั้งที่สองจะคงอยู่:** ก่อนหน้านี้ หากครั้งแรกยังบันทึกไม่เสร็จ ครั้งที่สองจะหายไปและค่าจากครั้งแรกจะกลับมา",
      "**อินเตอร์ลิงก์: ไฮไลต์ \"รับการโจมตีน้อยสุด\"** เคยถูกอ่านเป็น \"รับการโจมตีสูงสุด\" ซึ่งตรงกันข้าม ตอนนี้อ่านได้ถูกต้องในทุกภาษาของเกมแล้ว"
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**เลือกได้ว่าการแจ้งเตือนจะเคลื่อนไหวอย่างไร** ที่การตั้งค่าทั่วไป › การแจ้งเตือน: วิธีปรากฏและวิธีหายไป เช่น ค่อยๆ ปรากฏหรือเลื่อนเข้าออกจากด้านใดก็ได้ ระยะเวลาของแอนิเมชัน และระยะเวลาที่แสดงค้างไว้ มีผลกับการแจ้งเตือนของทุกปลั๊กอิน และมีตัวอย่างเล็กๆ แสดงแบบที่คุณเลือก"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**หน้า AniiLogs มีแท็บรายการตรวจสอบและไกด์แล้ว** ตอนนี้แท็บมาจากเว็บไซต์โดยตรง เมื่อเว็บไซต์เพิ่มส่วนใหม่ก็จะแสดงโดยไม่ต้องอัปเดต aLogs",
      "**ไม่มีอะไรบังหน้า AniiLogs อีกแล้ว:** กระดิ่ง **เปิดในเบราว์เซอร์** ภาษา และการตั้งค่าอยู่ท้ายแถวแท็บ ก่อนหน้านี้ลอยทับปุ่มของหน้า"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**AniiLogs จะอยู่ที่หน้าเดิมที่คุณเปิดไว้** เมื่อธีม ภาษา หรือตัวละครของคุณเปลี่ยน ก่อนหน้านี้จะกลับไปที่แท็บที่คลิกล่าสุด และธีมใหม่จะแสดงเมื่อเปิดแท็บถัดไปเท่านั้น"
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**สวิตช์สำหรับแท่นบูชามุกคลื่นทะเล** บนแผนที่ของ Sanctum Helper ที่ Sanctum Helper › เครื่องหมาย › เป้าหมาย ต้องใช้ Sanctum Helper 1.0.32 ขึ้นไป"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**ระบบอัตโนมัติเปิดอยู่เมื่อติดตั้งใหม่:** เมื่อคุณส่งผลการเล่นไปยังกระดานจัดอันดับ aLogs จะเก็บหลักฐานให้เอง เช่น ข้อมูลการต่อสู้ของอินเตอร์ลิงก์ ปิดได้ที่กระดานจัดอันดับ › อัตโนมัติ หากคุณมี aLogs อยู่แล้ว การตั้งค่าของคุณจะไม่เปลี่ยน",
      "**กรอบอวาตาร์และเหรียญตราของคุณในโปรไฟล์ AniiLogs:** เปิดโปรไฟล์ของคุณในเกมสักครู่ แล้ว aLogs จะอ่านกรอบอวาตาร์และเหรียญตราทั้งสี่ที่คุณแสดง สิ่งที่อ่านได้ไม่แน่ชัดจะถูกข้ามไป",
      "**ทีมจำลองศึกโฮโลคงรูปแบบของ Aniimo แต่ละตัวไว้:** **นำเข้าจากเกม** ในหน้าจัดทีมจะนำรูปแบบภูมิภาคหรือรูปแบบพริสมานาเข้ามาตามจริง ไม่ใช่เป็นรูปแบบพื้นฐานอีกต่อไป"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**Windows 10: โอเวอร์เลย์ที่ปิดไว้สำหรับการบันทึกวิดีโอและภาพหน้าจอจะไม่ปรากฏในนั้นแล้ว:** ก่อนหน้านี้การตั้งค่านี้ไม่มีผลบน Windows 10 ตอนนี้ป้าย HP ก็ทำตามการตั้งค่านี้ด้วย",
      "**เลเวลและ EXP ในโปรไฟล์ AniiLogs ของคุณ:** เมื่อเกมเป็นภาษาเยอรมัน สเปน ฝรั่งเศส โปรตุเกส รัสเซีย ญี่ปุ่น เกาหลี หรือจีน aLogs จำการ์ด EXP ของเกมไม่ได้ ทั้งสองค่าจึงไม่เคยอัปเดต ตอนนี้อัปเดตแล้ว",
      "**รูปภาพ: รูปที่เว็บไซต์ไม่รับจะไม่หยุดรูปอื่นอีกต่อไป:** หากอัปโหลดหลายรูปแล้วมีรูปหนึ่งอัปโหลดไม่ได้ เช่น เพราะตัวละครลิงก์กับบัญชีอื่นอยู่ รูปที่เหลือยังอัปโหลดตามปกติ",
      "**คลิปของรอบเมื่อเกมอยู่บนจอที่สอง:** aLogs นับตำแหน่งของจอบนเดสก์ท็อปรวมเข้าไปในขนาดของเกม คลิป 4K จึงอาจมีพิกเซลมากกว่าที่จำเป็นสี่เท่า และคลิปที่เล็กกว่าอาจคมชัดเพียงครึ่งเดียว ตอนนี้ขนาดถูกต้องบนทุกจอ",
      "**\"คุณกำลังถูกโจมตี\" ในหน้าต่างที่สูงกว่า 16:9** เช่น 1920 x 1200 และ 2560 x 1600: aLogs มองหาแถบ HP ของคุณสูงเกินไปเล็กน้อย การแจ้งเตือนจึงน่าจะไม่เคยขึ้นเลย",
      "**อินเตอร์ลิงก์: จำบอสในหน้าจอก่อนการต่อสู้ได้อีกครั้ง:** ซีซัน 2 เปลี่ยนหน้าจอนี้ aLogs จึงอ่านไม่ได้ และการต่อสู้อาจเริ่มช้าไปเล็กน้อย",
      "**อินเตอร์ลิงก์: Aniimo หลักของผู้เล่นไม่หายไปอีก:** เมื่ออ่านชื่อผิดเพี้ยนหรืออ่านทีมครั้งสุดท้ายไม่ได้เลย รอบนั้นอาจถูกส่งไปโดยไม่มี Aniimo หลักของผู้เล่นคนหนึ่ง"
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**สวิตช์สำหรับจุดที่ภูตถุงเหรียญนําโชคอาจปรากฏ** บนแผนที่ของ Sanctum Helper ที่ Sanctum Helper › เครื่องหมาย › เป้าหมาย ต้องใช้ Sanctum Helper 1.0.27 ขึ้นไป"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**อัปเดตอย่างเป็นทางการแสดงเฉพาะเวอร์ชัน** เช่น \"aLogs 0.1.47\" โดยไม่มีหมายเลขบิลด์ภายในต่อท้าย ส่วนเบต้ายังคงบอกว่าเป็นเบต้าลำดับใด"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**จำลองศึกโฮโล: อ่านเลเวลในหน้ารายละเอียดการฝึกฝนได้อีกครั้ง:** เกมเขียนเลเวลต่างไปตั้งแต่ซีซัน 2 ปุ่ม **นำเข้าจากเกม** ในหน้าจัดทีมจึงไม่ได้รับทีม และการเล่นถูกส่งโดยไม่มีเลเวลที่เลือก",
      "**การใช้โปรเซสเซอร์โดยไม่จำเป็นกับหน้าต่างเกมบางแบบ:** เมื่อหน้าต่างกว้างกว่า 3840 หรือสูงกว่า 2160 พิกเซล หรือใน Windows 10 เมื่อหน้าต่างเลยขอบหน้าจอออกไป aLogs อาจใช้กำลังส่วนใหญ่ของโปรเซสเซอร์หนึ่งคอร์ไปโดยเปล่าประโยชน์",
      "**หน้าต่างเกมที่ใหญ่กว่า 4K:** เมื่อหน้าต่างกว้างกว่า 3840 หรือสูงกว่า 2160 พิกเซล เช่น 5120 x 1440 aLogs และปลั๊กอินเคยมองไม่เห็นเกมเลย ตอนนี้มองเห็นแล้ว",
      "**หน้าจออัลตราไวด์ (21:9):** ที่ 2560 x 1080 และ 3440 x 1440 aLogs เคยอ่านสิ่งที่เกมแสดงตรงขอบซ้ายและขวาของหน้าจอไม่ได้ ได้แก่ โปรไฟล์และการ์ดผู้เล่น ปาร์ตี้ของคุณก่อนการต่อสู้ หน้าจบเกมและข้อมูลแรงก์ของขโมยไข่ รายละเอียดการฝึกฝนของจําลองศึกโฮโล รวมถึงภาพและสกิลของทีมคุณระหว่างการต่อสู้ ตอนนี้อ่านได้แล้ว และปุ่ม aLogs จะแสดงข้างไอคอนแชตของเกม ส่วนหน้าจอที่กว้างกว่านั้น เช่น 32:9 อาจยังอ่านบางส่วนไม่ได้",
      "**การแจ้งเตือน \"คุณกำลังถูกโจมตีใน Aniimo\":** หลังจากแสดงขึ้นมาครั้งหนึ่ง หน้าต่างที่มองไม่เห็นขนาดเท่าเกมจะค้างอยู่เหนือเกมจนกว่าจะปิด aLogs ตอนนี้หน้าต่างนั้นจะหายไปพร้อมกับการแจ้งเตือน",
      "**อินเตอร์ลิงก์: การต่อสู้กับบอสสองตัวเริ่มตรงเวลาแม้รอนาน:** หากทีมอยู่ในหน้าจอก่อนการต่อสู้ ซึ่งแสดงชื่อบอสทั้งสองตัว นานกว่าสามนาที aLogs จะจำหน้าจอนั้นไม่ได้และเริ่มการต่อสู้ช้าไปเล็กน้อย",
      "**อินเตอร์ลิงก์: DPS และ HP ของไหหุ่นรบอัลฟา:** ตั้งแต่ 9 ดาวขึ้นไป บอสตัวนี้จะแยกเป็นสองตัว แต่ aLogs ไม่ได้นับดาเมจส่วนของร่างแฝด แล้วยังเข้าใจว่าบอสมี HP มากกว่าความจริง ตอนนี้ DPS ใกล้เคียงกับของเกม และ HP บนแถบบอสถูกต้องแล้ว",
      "**อินเตอร์ลิงก์: DPS และ HP ของเจ้าปุยอัสนีอัลฟาและอัศวินน้องใหม่อัลฟา:** ไฟล์เกมยังระบุ HP เดิมที่ต่ำกว่ามากของบอสสองตัวนี้ aLogs จึงแสดง DPS ของทีมไม่ถึงครึ่งของค่าจริง ตอนนี้ทั้งสองค่าใกล้เคียงกับในเกมแล้ว",
      "**\"คุณกำลังถูกโจมตี\" แจ้งเฉพาะเมื่อถูกโจมตีจริง:** การแจ้งเตือนนี้ส่วนใหญ่เกิดจากการอ่านตัวเลข HP ผิด เช่น อ่าน 15,395 เป็น 1,595 ตอนนี้ความยาวของแถบ HP ต้องตรงกับตัวเลขด้วย และคุณยังปิดการแจ้งเตือนได้ที่ มิเตอร์ DPS › โอเวอร์เลย์ › การแจ้งเตือน \"คุณกำลังถูกโจมตี\"",
      "**มิเตอร์ DPS: ไม่เข้าใจผิดว่าเมนูหรือฉากเป็นแถบบอสอีกแล้ว:** ตอนนี้มิเตอร์มองหาแถบเฉพาะที่ความสูงที่เกมแสดงเท่านั้น การค้นหาแต่ละครั้งจึงเร็วขึ้นราวสามเท่าด้วย"
     ]
    }
   ]
  }
 ],
 "vi-VN": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Các loại Lấp Lánh tự đánh dấu danh sách kiểm tra của bạn:** ở Aniimo của tôi, nhấn \"Xem qua các Toàn Thư Aniimo của tôi\" rồi chuyển sang game. aLogs mở các Toàn Thư Aniimo của bạn, xem qua mọi Aniimo bạn đã bắt và đánh dấu từng loại Lấp Lánh bạn có: Loại I đến X, Lấp Lánh Chói Lóa và Lấp Lánh Tối Tăm. aLogs dùng chuột của bạn và dừng ngay khi bạn di chuyển chuột. Chỉ thêm dấu tích, không bao giờ bỏ đi.",
      "**Aniimo của tôi,** một trang riêng ở thanh bên: aLogs đọc Đội Hình Chiến Đấu và build Aniimo của bạn khi bạn xem chúng trong game, và trang Xây dựng đội trên AniiLogs có thể nhập chúng kèm chỉ số, tiềm năng, tính cách, kỹ năng và hành trang. Ở đó chỉ mình bạn thấy. Những gì aLogs không đọc chắc chắn sẽ để trống. Trang cho biết cần mở gì trong game, và bạn có thể tắt việc gửi ở đó.",
      "**Toàn Thư Aniimo tự đánh dấu danh sách kiểm tra của bạn:** trong game, vào Toàn Thư Aniimo › Tổng Quan › Hình Thái rồi nhấn nút chia sẻ ở góc dưới bên phải, mỗi Toàn Thư một lần. aLogs tìm ảnh đó, kể cả ảnh bạn đã chia sẻ trước đây, và đánh dấu những hình thái bạn đã bắt được trong danh sách kiểm tra trên AniiLogs. Dấu tích không bao giờ bị bỏ, và ảnh vẫn ở trên PC của bạn."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Phần dưới của thanh bên luôn hiển thị:** khi có nhiều plug-in, danh sách của chúng sẽ cuộn, còn thông báo cập nhật, dòng trạng thái và tài khoản của bạn vẫn luôn thấy được.",
      "**Khung hình đại diện động** giờ cũng hiện trên hồ sơ AniiLogs của bạn. Mở Trang Cá Nhân của bạn trong game vài giây."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Mô Phỏng Chiến Đấu Holo: một lượt thua không còn bị tính là thắng** khi aLogs không đọc được tiêu đề trên màn hình kết thúc.",
      "**Điểm Phong Cách trên hồ sơ AniiLogs của bạn** không còn bị mất chữ số cuối.",
      "**Các trận Trộm Trứng luôn được tính cho mùa giải mà bạn đã chơi.** Trước đây nhiều trận được gửi mà không có mùa giải nên không có trong bảng xếp hạng của mùa giải đó.",
      "**Trận Trộm Trứng nào cũng được ghi lại kết quả,** kể cả khi thông báo của trò chơi che tiêu đề màn hình kết thúc.",
      "**Liên Kết: một lượt bị đội trưởng kết thúc sớm không còn bị tính là vượt qua** khi aLogs bỏ lỡ thông báo ngắn của trò chơi.",
      "**Khi trò chơi dùng ngôn ngữ khác tiếng Anh:** một chữ cái đọc sai không còn đưa lượt Mô Phỏng Chiến Đấu Holo vào bảng xếp hạng của nguyên tố khác, bậc hạng chỉ đọc được một phần không còn biến bạn thành Bậc Thầy Trộm Trứng, và thời gian cùng số trứng từ 100 trở lên không còn bị mất."
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Lịch Sử Lượt Chơi,** một trang riêng ở thanh bên: aLogs giữ các trận Liên Kết và lượt Mô Phỏng Chiến Đấu Holo của bạn trên PC, dù vượt qua hay không, kèm thời gian, số liệu, đội của bạn và ảnh kết quả. Trang này hoạt động cả khi bạn không đăng nhập và khi bảng xếp hạng đang tắt, và những gì trong đó không bao giờ được gửi đi. Các lượt trước đây mà aLogs vẫn còn giữ cũng được thêm vào. Trong **Tùy chọn**, bạn chọn những gì được giữ, giữ ở thư mục nào và giữ trong bao lâu (luôn luôn, trừ khi bạn chọn số ngày).",
      "**Lấy các lượt của bạn từ AniiLogs:** Lịch Sử Lượt Chơi có thể sao chép các lượt của bạn cùng ảnh của chúng từ tài khoản AniiLogs về PC: tất cả, hoặc chỉ những lượt từ đầu mùa, trong những ngày gần đây hoặc trong khoảng giữa hai ngày bạn chọn. Trang sẽ hỏi khi bạn mở lần đầu; sau đó bạn có thể tìm thấy tính năng này trong **Tùy chọn**.",
      "**Thứ tự của riêng bạn ở thanh bên:** kéo các mục đến chỗ bạn muốn, trong Cài đặt chung › Chủ đề › Thanh bên. Các plug-in trên Bảng điều khiển cũng theo thứ tự đó.",
      "**Các plug-in mở ứng dụng riêng** giờ có thể chiếm trọn trang, và một đèn báo ở thanh bên cho biết ứng dụng đó có đang chạy hay không."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Cài đặt của aLogs không còn bị mất:** trước đây, nếu có lúc không đọc được tệp cài đặt, lần thay đổi tiếp theo có thể thay toàn bộ tệp bằng đúng một cài đặt đó. Giờ tệp được giữ nguyên.",
      "**Đổi một cài đặt hai lần liên tiếp sẽ giữ lựa chọn thứ hai:** trước đây, khi thay đổi đầu còn đang được lưu, thay đổi thứ hai bị bỏ qua và lựa chọn đầu quay trở lại.",
      "**Liên Kết: điểm nổi bật \"Trúng Đòn Ít Nhất\"** trước đây bị đọc thành \"Trúng Đòn Nhiều Nhất\", tức là ngược lại. Giờ thì đúng trong mọi ngôn ngữ của game."
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Chọn cách thông báo chuyển động** trong Cài đặt chung › Thông báo: cách xuất hiện và cách biến mất, chẳng hạn hiện dần hoặc trượt vào, trượt ra ở bất kỳ phía nào, thời gian chuyển động và thời gian hiển thị. Áp dụng cho thông báo của mọi plug-in, và một bản xem trước nhỏ cho bạn thấy lựa chọn của mình."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Danh sách kiểm tra và Hướng dẫn giờ là các thẻ trên trang AniiLogs.** Các thẻ giờ lấy từ chính trang web, nên mục mới trên đó sẽ hiện ra mà không cần cập nhật aLogs.",
      "**Không còn gì che trang AniiLogs:** chuông, **Mở trong trình duyệt**, ngôn ngữ và cài đặt nằm ở cuối hàng thẻ. Trước đây chúng nổi trên các nút của trang."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**AniiLogs giữ nguyên trang bạn đang mở** khi chủ đề, ngôn ngữ hoặc nhân vật của bạn thay đổi. Trước đây AniiLogs quay về thẻ bạn bấm gần nhất, và chủ đề mới chỉ hiện ở thẻ tiếp theo."
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Công tắc cho Tế Đàn Ngọc Thủy Triều** trên bản đồ của Sanctum Helper, trong Sanctum Helper › Điểm đánh dấu › Mục tiêu. Cần Sanctum Helper 1.0.32 trở lên."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Tự động hóa được bật sẵn khi cài đặt mới:** khi bạn gửi thành tích lên bảng xếp hạng, aLogs tự thu thập bằng chứng, chẳng hạn Dữ Liệu Chiến Đấu của một lượt Liên Kết. Bạn có thể tắt trong Bảng xếp hạng › Tự động hóa. Nếu bạn đã có aLogs, cài đặt của bạn vẫn giữ nguyên.",
      "**Khung hình đại diện và huy hiệu trên hồ sơ AniiLogs của bạn:** mở Trang Cá Nhân của bạn trong game vài giây, aLogs sẽ đọc khung hình đại diện và bốn huy hiệu bạn trưng bày. Những gì không nhận ra chắc chắn sẽ được bỏ qua.",
      "**Đội Mô Phỏng Chiến Đấu Holo giữ đúng hình thái của từng Aniimo:** **Nhập từ game** trong Xây dựng đội giờ đưa Hình Thái Vùng Miền hoặc Hình Thái Prismana vào đúng như vậy, không còn thành Hình Thái Cơ Bản."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Windows 10: lớp phủ không còn hiện trong bản ghi hình và ảnh chụp màn hình khi bạn tắt chúng ở đó:** trước đây cài đặt này không có tác dụng trên Windows 10. Nhãn HP giờ cũng tuân theo cài đặt này.",
      "**Cấp và EXP trên hồ sơ AniiLogs của bạn:** khi trò chơi dùng tiếng Đức, Tây Ban Nha, Pháp, Bồ Đào Nha, Nga, Nhật, Hàn hoặc Trung, aLogs không nhận ra thẻ EXP của trò chơi nên cả hai không bao giờ được cập nhật. Giờ thì có.",
      "**Ảnh: một ảnh bị trang web từ chối không còn làm dừng các ảnh khác:** nếu bạn tải lên nhiều ảnh và một ảnh không tải được, chẳng hạn vì nhân vật của nó đã liên kết với tài khoản khác, các ảnh còn lại vẫn được tải lên.",
      "**Clip của lượt chơi khi trò chơi ở màn hình thứ hai:** aLogs tính cả vị trí của màn hình trên desktop vào kích thước trò chơi, nên một clip 4K có thể có số điểm ảnh gấp bốn lần mức cần thiết, còn clip nhỏ hơn chỉ nét bằng một nửa. Giờ kích thước đúng trên mọi màn hình.",
      "**\"Bạn đang bị tấn công\" trong cửa sổ cao hơn tỉ lệ 16:9,** như 1920 x 1200 và 2560 x 1600: aLogs tìm thanh HP của bạn hơi cao quá, nên rất có thể cảnh báo chưa bao giờ hiện.",
      "**Liên Kết: boss lại được nhận ra trên màn hình trước trận:** Mùa 2 đã đổi màn hình này và aLogs không đọc được, nên trận đấu có thể bắt đầu hơi muộn.",
      "**Liên Kết: không còn thiếu Aniimo chính của người chơi nào:** khi tên bị đọc sai hoặc lần nhìn cuối vào đội không đọc được gì, lượt chơi có thể được gửi mà thiếu Aniimo chính của một người chơi."
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Công tắc cho các vị trí Pouchwisp May Mắn có thể xuất hiện** trên bản đồ của Sanctum Helper, trong Sanctum Helper › Điểm đánh dấu › Mục tiêu. Cần Sanctum Helper 1.0.27 trở lên."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Bản cập nhật chính thức chỉ hiện số phiên bản,** ví dụ \"aLogs 0.1.47\", không kèm số bản dựng nội bộ. Bản beta vẫn cho biết đó là bản beta thứ mấy."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Mô Phỏng Chiến Đấu Holo: cấp độ trên màn hình Chi Tiết Huấn Luyện lại được đọc:** từ Mùa 2 game ghi cấp độ theo cách khác, nên nút **Nhập từ game** trong Xây dựng đội không nhận được đội nào và lượt chơi được gửi mà không có cấp độ đã chọn.",
      "**Dùng bộ xử lý không cần thiết với một số cửa sổ game:** khi cửa sổ rộng hơn 3840 hoặc cao hơn 2160 pixel, hoặc trên Windows 10 khi cửa sổ tràn ra ngoài mép màn hình, aLogs từng có thể chiếm phần lớn một nhân của bộ xử lý một cách vô ích.",
      "**Cửa sổ game lớn hơn 4K:** khi cửa sổ rộng hơn 3840 hoặc cao hơn 2160 pixel, ví dụ 5120 x 1440, aLogs và các plug-in trước đây không thấy gì của game. Giờ thì đã thấy.",
      "**Màn hình siêu rộng (21:9):** ở 2560 x 1080 và 3440 x 1440, aLogs trước đây bỏ sót những gì game hiển thị ở mép trái và mép phải màn hình: Hồ sơ và thẻ người chơi, Đội Hình của bạn trước trận đấu, màn hình kết thúc và Thông Tin Xếp Hạng của Trộm Trứng, Chi Tiết Huấn Luyện của Mô Phỏng Chiến Đấu Holo, cùng chân dung và kỹ năng của đội bạn trong trận. Giờ aLogs đọc được cả những thứ này, và nút aLogs hiện cạnh biểu tượng Trò Chuyện của game. Trên màn hình rộng hơn nữa, chẳng hạn 32:9, aLogs vẫn có thể bỏ sót một phần.",
      "**Cảnh báo \"Bạn đang bị tấn công trong Aniimo\":** sau khi hiện một lần, một cửa sổ vô hình to bằng game vẫn nằm trên game cho đến khi đóng aLogs. Giờ thì nó biến mất cùng với cảnh báo.",
      "**Liên Kết: trận đấu hai boss bắt đầu đúng lúc dù chờ lâu:** nếu đội ở hơn ba phút tại màn hình trước trận, nơi ghi tên cả hai boss, aLogs không nhận ra màn hình đó và bắt đầu trận đấu hơi muộn.",
      "**Liên Kết: DPS và HP của Jartillary Ưu Tú:** từ 9 sao trở đi, boss này tách làm hai, nhưng aLogs không tính phần sát thương lên bản sao, rồi còn cho rằng boss có nhiều HP hơn thực tế. Giờ DPS đã gần với số của game và HP trên thanh boss đã đúng.",
      "**Liên Kết: DPS và HP của Blazen Ưu Tú và Rookey Ưu Tú:** file game vẫn ghi mức HP cũ, thấp hơn nhiều của hai boss này, nên aLogs hiển thị chưa tới một nửa DPS thực của đội. Giờ cả hai số đều gần với số của game.",
      "**\"Bạn đang bị tấn công\" chỉ hiện khi đúng là vậy:** phần lớn cảnh báo này là do đọc sai số HP, chẳng hạn 15.395 thành 1.595. Giờ độ dài thanh HP của bạn phải khớp với con số. Bạn cũng có thể tắt cảnh báo trong Bộ đo DPS › Lớp phủ › Cảnh báo \"Bạn đang bị tấn công\".",
      "**Bộ đo DPS: menu và cảnh vật không còn bị nhầm là thanh boss:** giờ bộ đo chỉ tìm thanh ở độ cao mà game hiển thị, nên mỗi lần tìm cũng nhanh hơn khoảng ba lần."
     ]
    }
   ]
  }
 ],
 "zh-CN": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**用闪耀类型自动勾选清单：**在“我的伊莫”中点击“逐一查看我的宠物图鉴”，然后切换到游戏。aLogs 会打开你的宠物图鉴，逐一查看你捕捉到的所有伊莫，并勾选你拥有的每种闪耀类型：Ⅰ型至Ⅹ型、炫之闪耀和影之闪耀。期间会使用你的鼠标，你一移动鼠标就会停止。只会添加勾选，绝不会取消。",
      "**我的伊莫，**侧边栏中的独立页面：你在游戏中查看出战编队和伊莫的配置时，aLogs 会读取它们，AniiLogs 的队伍构建器就能连同属性、潜力、性格、技能和携带物一起导入。在网站上只有你自己能看到。aLogs 不能确定的内容会留空。页面会告诉你要在游戏中打开什么，也可以在那里关闭发送。",
      "**用宠物图鉴自动勾选清单：**在游戏中打开宠物图鉴 › 总览 › 形态模式，点击右下角的分享按钮，每本图鉴一次。aLogs 会找到图片（以前分享过的也可以），并在 AniiLogs 的清单中勾选你捕捉到的形态。绝不会取消勾选，图片只留在你的电脑上。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**侧边栏底部始终可见：**插件较多时，插件列表可以滚动，而更新提示、状态行和你的账号始终显示。",
      "**动态头像框**现在也会显示在你的 AniiLogs 个人主页上。在游戏中打开自己的个人主页几秒钟即可。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**全息训练：输掉的对局不再算作胜利。**以前 aLogs 没能读出结算画面的标题时会出现这种情况。",
      "**AniiLogs 个人主页上的风尚值**不再丢失最后一位数字。",
      "**抢蛋对局始终计入进行时所在的赛季。**以前很多对局发送时没有赛季，因此没有出现在该赛季的排行榜上。",
      "**每场抢蛋对局都会记录结果，**即使游戏消息挡住了结算画面的标题。",
      "**全息协战：队长提前结束的对局不再算作通关。**以前 aLogs 没看到游戏的简短提示时会出现这种情况。",
      "**游戏语言不是英语时：**读错一个字，不再让全息训练的对局进入其他元素的排行榜；段位名称只读出一部分时，不再被当成抢蛋大师；100 及以上的时间和蛋数也不再丢失。"
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**对局记录，**侧边栏中的独立页面：aLogs 会把你的全息协战战斗和全息训练对局保存在你的电脑上，无论是否通关，包括用时、数据、队伍和结算图片。无需登录，关闭排行榜时也能使用，其中的内容绝不会发送。aLogs 里还留有的早期对局也会添加进来。在**选项**中可以选择保存哪些内容、保存到哪个文件夹，以及保留多久（不选择天数就始终保留）。",
      "**从 AniiLogs 获取你的对局：** 对局记录可以把你 AniiLogs 账号中的对局及其图片复制到你的电脑上：可以复制全部对局，也可以只复制本赛季开始以来、最近几天或两个日期之间的对局。第一次打开该页面时会询问你，之后可以在**选项**中找到。",
      "**自定义侧边栏的顺序：** 在“常规设置 › 主题 › 侧边栏”中，把各项拖到你想要的位置。仪表盘上的插件也会按此顺序排列。",
      "**会打开独立应用的插件**现在可以占满整个页面，侧边栏中的指示灯会显示该应用是否正在运行。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**aLogs 的设置不再丢失：** 以前如果设置文件一时无法读取，下一次更改可能会让整个文件只剩下那一项设置。现在文件会保持原样。",
      "**连续两次更改同一项设置时，会保留第二次的选择：** 以前如果第一次更改还在保存，第二次更改就会丢失，设置又变回第一次的选择。",
      "**全息协战：亮点“被击中次数最少”**以前会被读成意思相反的“被击中次数最多”。现在无论游戏使用哪种语言，都能正确读取。"
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**可以选择通知的动画效果：** 在“常规设置 › 通知”中设置出现方式和消失方式（例如淡入淡出，或从任意一侧滑入滑出）、动画时长和停留时间。对所有插件的通知都有效，还有一个小预览演示你选择的效果。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**AniiLogs 页面新增“清单”和“攻略”页签：** 页签现在直接来自网站，网站新增栏目时，无需更新 aLogs 就会显示。",
      "**AniiLogs 页面不再被遮挡：** 铃铛、**在浏览器中打开**、语言和设置现在位于页签栏末端。以前它们浮在页面自己的按钮上方。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**主题、语言或角色变化时，AniiLogs 会停留在你打开的页面：** 以前会回到你最后点击的页签，而且新主题要到打开下一个页签时才会显示。"
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**海潮珠祭坛的开关：**可以在 Sanctum Helper › 标记 › 目标中选择是否在 Sanctum Helper 的地图上显示。需要 Sanctum Helper 1.0.32 或更高版本。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**新安装时自动化默认开启：** 将记录发送到排行榜后，aLogs 会自行收集凭证，例如全息协战的战斗数据。可在“排行榜 › 自动化”中关闭。如果你已经安装了 aLogs，你的设置保持不变。",
      "**头像框和徽章显示在你的 AniiLogs 个人主页：** 在游戏中打开自己的个人主页几秒钟，aLogs 就会读取你的头像框和展示的四枚徽章。无法确定的内容会略过。",
      "**全息训练队伍会保留每只 Aniimo 的形态：** 队伍构建器的**从游戏导入**现在会按原样带入地区形态或虹光形态，而不再当作基础形态。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**Windows 10：在录制和截图中关闭的叠加层现在不会再出现：** 此设置以前在 Windows 10 上不起作用。HP 标签现在也遵循此设置。",
      "**AniiLogs 个人主页上的等级和经验：** 游戏语言为德语、西班牙语、法语、葡萄牙语、俄语、日语、韩语或中文时，aLogs 无法识别游戏的经验卡片，因此这两项从未更新。现在会更新了。",
      "**照片：被网站拒绝的一张不再中断其余照片：** 一次上传多张时，如果有一张无法上传（例如其角色已关联到另一个账号），其余照片仍会上传。",
      "**游戏在第二块屏幕上时的对局片段：** aLogs 把屏幕在桌面上的位置算进了游戏尺寸，因此 4K 片段的像素可能是所需的四倍，而较小的片段清晰度可能只有一半。现在在任何屏幕上尺寸都正确。",
      "**比 16:9 更高的窗口中的“正遭受攻击”提醒**（如 1920 x 1200 和 2560 x 1600）**：** aLogs 查找 HP 条的位置偏高，因此提醒很可能从未出现过。",
      "**全息协战：又能在战斗前的画面上认出首领了：** 第 2 赛季改动了这个画面，aLogs 读不出来，战斗可能开始得稍晚。",
      "**全息协战：不再缺少某位玩家的主力 Aniimo：** 如果名字读错，或最后一次读取队伍时什么都没读到，挑战记录可能会在缺少一位玩家的主力 Aniimo 的情况下发送。"
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**幸运钱兜兜可能出现位置的开关：**可以在 Sanctum Helper › 标记 › 目标中选择是否在 Sanctum Helper 的地图上显示。需要 Sanctum Helper 1.0.27 或更高版本。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**正式更新只显示版本号，**例如“aLogs 0.1.47”，后面不再带内部编号。测试版仍会显示是第几个测试版。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**全息训练：又能读取训练详情画面上的等级了：** 从第 2 赛季起游戏的写法变了，因此队伍构建器的**从游戏导入**得不到队伍，挑战记录也没有带上所选的等级。",
      "**某些游戏窗口下不必要的处理器占用：** 窗口宽度超过 3840 像素或高度超过 2160 像素时，或在 Windows 10 上窗口超出屏幕边缘时，aLogs 之前可能会白白占用一个处理器核心的大部分性能。",
      "**大于 4K 的游戏窗口：** 窗口宽度超过 3840 像素或高度超过 2160 像素时（例如 5120 x 1440），aLogs 及其插件之前完全看不到游戏画面，现在可以了。",
      "**超宽屏（21:9）：** 在 2560 x 1080 和 3440 x 1440 下，aLogs 之前读不到游戏显示在屏幕左右边缘的内容：个人资料和玩家名片、战斗前的队伍、抢蛋的结束画面和段位信息、全息训练的训练详情，以及战斗中队伍的头像和技能。现在这些也能读取了，aLogs 按钮也会显示在游戏的闲聊图标旁边。在更宽的屏幕（例如 32:9）上，仍可能有部分内容读不到。",
      "**“你在 Aniimo 中正遭受攻击”提醒：** 提醒出现过一次后，会有一个与游戏一样大的隐形窗口一直留在游戏上方，直到关闭 aLogs。现在它会随提醒一起消失。",
      "**全息协战：等待很久后，双首领战斗也能准时开始：** 队伍在战斗前的画面（会同时显示两个首领的名字）停留超过三分钟时，aLogs 之前认不出这个画面，战斗开始得稍晚。",
      "**全息协战：魔陶偶头目的 DPS 和生命值：** 从 9 星开始，该首领会一分为二，而 aLogs 没有计入分身承受的伤害，之后又把首领的生命值算得过高。现在 DPS 接近游戏自身的数值，首领血条上的生命值也正确了。",
      "**全息协战：雷光貂头目和盔卫士头目的 DPS 与 HP：** 游戏文件里这两个首领的 HP 仍是以前低得多的数值，因此 aLogs 显示的队伍 DPS 还不到实际的一半。现在两项数值都接近游戏中的数值。",
      "**只有真的受到攻击时才提醒“正遭受攻击”：** 这类提醒大多是因为读错了 HP 数字，例如把 15,395 读成 1,595。现在 HP 条的长度必须与数字一致。你也可以在 DPS 统计 › 叠加层 › “正遭受攻击”提醒中将其关闭。",
      "**DPS 统计：不再把菜单和景物误认为 BOSS 血条：** DPS 统计现在只在游戏显示血条的高度查找，每次查找的速度也提高到约三倍。"
     ]
    }
   ]
  }
 ],
 "zh-TW": [
  {
   "version": "0.1.52",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**用閃耀類型自動勾選檢查清單：**在「我的伊莫」中點擊「逐一查看我的伊莫圖鑑」，然後切換到遊戲。aLogs 會開啟你的伊莫圖鑑，逐一查看你捕捉到的所有伊莫，並勾選你擁有的每種閃耀類型：Ⅰ型至Ⅹ型、炫之閃耀和影之閃耀。期間會使用你的滑鼠，你一移動滑鼠就會停止。只會加上勾選，絕不會取消。",
      "**我的伊莫，**側邊欄中的獨立頁面：你在遊戲中查看出戰隊伍和伊莫的配置時，aLogs 會讀取它們，AniiLogs 的隊伍建立器就能連同屬性、潛力、性格、技能和攜帶物一起匯入。在網站上只有你自己看得到。aLogs 無法確定的內容會留空。頁面會告訴你要在遊戲中開啟什麼，也可以在那裡關閉傳送。",
      "**用伊莫圖鑑自動勾選檢查清單：**在遊戲中開啟伊莫圖鑑 › 總覽 › 型態模式，點擊右下角的分享按鈕，每本圖鑑一次。aLogs 會找到圖片（以前分享過的也可以），並在 AniiLogs 的檢查清單中勾選你捕捉到的型態。絕不會取消勾選，圖片只留在你的電腦上。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**側邊欄底部始終可見：**外掛較多時，外掛清單可以捲動，而更新提示、狀態列和你的帳號始終顯示。",
      "**動態頭像框**現在也會顯示在你的 AniiLogs 個人檔案上。在遊戲中開啟自己的個人資訊幾秒鐘即可。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**全像訓練：輸掉的對局不再算作勝利。**以前 aLogs 沒能讀出結算畫面的標題時會出現這種情況。",
      "**AniiLogs 個人檔案上的風尚值**不再遺失最後一位數字。",
      "**搶蛋對局始終計入進行時所在的賽季。**以前很多對局傳送時沒有賽季，因此沒有出現在該賽季的排行榜上。",
      "**每場搶蛋對局都會記錄結果，**即使遊戲訊息擋住了結算畫面的標題。",
      "**全像協戰：隊長提前結束的對局不再算作通關。**以前 aLogs 沒看到遊戲的簡短提示時會出現這種情況。",
      "**遊戲語言不是英語時：**讀錯一個字，不再讓全像訓練的對局進入其他元素的排行榜；段位名稱只讀出一部分時，不再被當成搶蛋大師；100 及以上的時間和蛋數也不再遺失。"
     ]
    }
   ]
  },
  {
   "version": "0.1.50",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**對局紀錄，**側邊欄中的獨立頁面：aLogs 會把你的全像協戰戰鬥和全像訓練對局保存在你的電腦上，無論是否通關，包括用時、數據、隊伍和結算圖片。不需登入，關閉排行榜時也能使用，其中的內容絕不會傳送。aLogs 裡還留有的早期對局也會加進來。在**選項**中可以選擇保存哪些內容、保存到哪個資料夾，以及保留多久（不選擇天數就一律保留）。",
      "**從 AniiLogs 取得你的對局：** 對局紀錄可以把你 AniiLogs 帳號中的對局及其圖片複製到你的電腦上：可以複製全部對局，也可以只複製本賽季開始以來、最近幾天或兩個日期之間的對局。第一次開啟該頁面時會詢問你，之後可以在**選項**中找到。",
      "**自訂側邊欄的順序：** 在「一般設定 › 主題 › 側邊欄」中，把各項目拖曳到你想要的位置。儀表板上的外掛也會依此順序排列。",
      "**會開啟獨立應用程式的外掛**現在可以占滿整個頁面，側邊欄中的指示燈會顯示該應用程式是否正在執行。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**aLogs 的設定不再遺失：** 以前如果設定檔一時無法讀取，下一次變更可能會讓整個檔案只剩下那一項設定。現在檔案會保持原樣。",
      "**連續兩次變更同一項設定時，會保留第二次的選擇：** 以前如果第一次變更還在儲存，第二次變更就會遺失，設定又變回第一次的選擇。",
      "**全像協戰：亮點「被擊中次數最少」**以前會被讀成意思相反的「被擊中次數最多」。現在無論遊戲使用哪種語言，都能正確讀取。"
     ]
    }
   ]
  },
  {
   "version": "0.1.49",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**可以選擇通知的動畫效果：** 在「一般設定 › 通知」中設定出現方式和消失方式（例如淡入淡出，或從任一側滑入滑出）、動畫時間和停留時間。適用於所有外掛的通知，還有一個小預覽示範你選擇的效果。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**AniiLogs 頁面新增「檢查清單」和「攻略」分頁：** 分頁現在直接來自網站，網站新增單元時，不必更新 aLogs 就會顯示。",
      "**AniiLogs 頁面不再被遮住：** 鈴鐺、**在瀏覽器中開啟**、語言和設定現在位於分頁列末端。以前它們浮在頁面自己的按鈕上方。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**主題、語言或角色變更時，AniiLogs 會停留在你開啟的頁面：** 以前會回到你最後點選的分頁，而且新主題要到開啟下一個分頁時才會顯示。"
     ]
    }
   ]
  },
  {
   "version": "0.1.48",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**海潮珠祭壇的開關：**可以在 Sanctum Helper › 標記 › 目標中選擇是否在 Sanctum Helper 的地圖上顯示。需要 Sanctum Helper 1.0.32 或更新版本。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**新安裝時自動化預設為開啟：** 將紀錄傳送至排行榜後，aLogs 會自行收集證明，例如全像協戰的戰鬥資訊。可在「排行榜 › 自動化」中關閉。如果你已經安裝 aLogs，你的設定維持不變。",
      "**頭像框和徽章顯示在你的 AniiLogs 個人檔案：** 在遊戲中開啟自己的個人資訊幾秒鐘，aLogs 就會讀取你的頭像框和展示的四枚徽章。無法確定的內容會略過。",
      "**全像訓練隊伍會保留每隻 Aniimo 的型態：** 隊伍建立器的**從遊戲匯入**現在會按原樣帶入地區型態或虹彩型態，而不再當作基礎型態。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**Windows 10：在錄影和螢幕截圖中關閉的覆蓋層現在不會再出現：** 此設定以前在 Windows 10 上沒有作用。HP 標籤現在也會遵循此設定。",
      "**AniiLogs 個人檔案上的等級與經驗值：** 遊戲語言為德文、西班牙文、法文、葡萄牙文、俄文、日文、韓文或中文時，aLogs 無法辨識遊戲的經驗值卡片，因此這兩項從未更新。現在會更新了。",
      "**照片：被網站拒絕的一張不再中斷其他照片：** 一次上傳多張時，如果有一張無法上傳（例如其角色已連結到另一個帳號），其餘照片仍會上傳。",
      "**遊戲在第二個螢幕上時的對局片段：** aLogs 把螢幕在桌面上的位置算進了遊戲尺寸，因此 4K 片段的像素可能是所需的四倍，而較小的片段清晰度可能只有一半。現在在任何螢幕上尺寸都正確。",
      "**比 16:9 更高的視窗中的「正遭受攻擊」提醒**（如 1920 x 1200 和 2560 x 1600）**：** aLogs 尋找 HP 條的位置偏高，因此提醒很可能從未出現過。",
      "**全像協戰：又能在戰鬥前的畫面上認出首領了：** 第 2 賽季改動了這個畫面，aLogs 讀不出來，戰鬥可能開始得稍晚。",
      "**全像協戰：不再缺少某位玩家的主力 Aniimo：** 如果名字讀錯，或最後一次讀取隊伍時什麼都沒讀到，挑戰紀錄可能會在缺少一位玩家的主力 Aniimo 的情況下送出。"
     ]
    }
   ]
  },
  {
   "version": "0.1.47",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**幸運錢兜兜可能出現位置的開關：**可以在 Sanctum Helper › 標記 › 目標中選擇是否在 Sanctum Helper 的地圖上顯示。需要 Sanctum Helper 1.0.27 或更新版本。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**正式更新只顯示版本號，**例如「aLogs 0.1.47」，後面不再帶內部編號。測試版仍會顯示是第幾個測試版。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**全像訓練：又能讀取訓練詳情畫面上的等級了：** 從第 2 賽季起遊戲的寫法變了，因此隊伍建立器的**從遊戲匯入**得不到隊伍，挑戰紀錄也沒有帶上所選的等級。",
      "**某些遊戲視窗下不必要的處理器用量：** 視窗寬度超過 3840 像素或高度超過 2160 像素時，或在 Windows 10 上視窗超出螢幕邊緣時，aLogs 先前可能會白白占用一個處理器核心的大部分效能。",
      "**大於 4K 的遊戲視窗：** 視窗寬度超過 3840 像素或高度超過 2160 像素時（例如 5120 x 1440），aLogs 及其外掛先前完全看不到遊戲畫面，現在可以了。",
      "**超寬螢幕（21:9）：** 在 2560 x 1080 和 3440 x 1440 下，aLogs 先前讀不到遊戲顯示在螢幕左右邊緣的內容：個人檔案和玩家名片、戰鬥前的隊伍、搶蛋的結束畫面和段位資訊、全像訓練的訓練詳情，以及戰鬥中隊伍的頭像和技能。現在這些也能讀取了，aLogs 按鈕也會顯示在遊戲的閒聊圖示旁邊。在更寬的螢幕（例如 32:9）上，仍可能有部分內容讀不到。",
      "**「你在 Aniimo 中正遭受攻擊」提醒：** 提醒出現過一次後，會有一個與遊戲一樣大的隱形視窗一直留在遊戲上方，直到關閉 aLogs。現在它會隨提醒一起消失。",
      "**全像協戰：等待很久後，雙首領戰鬥也能準時開始：** 隊伍在戰鬥前的畫面（會同時顯示兩個首領的名字）停留超過三分鐘時，aLogs 先前認不出這個畫面，戰鬥開始得稍晚。",
      "**全像協戰：頭目級魔陶傀的 DPS 和生命值：** 從 9 星開始，該首領會一分為二，而 aLogs 沒有計入分身承受的傷害，之後又把首領的生命值算得過高。現在 DPS 接近遊戲自身的數值，首領血條上的生命值也正確了。",
      "**全像協戰：頭目級雷光貂和頭目級盔衛士的 DPS 與 HP：** 遊戲檔案裡這兩個首領的 HP 仍是以前低得多的數值，因此 aLogs 顯示的隊伍 DPS 還不到實際的一半。現在兩項數值都接近遊戲中的數值。",
      "**只有真的受到攻擊時才提醒「正遭受攻擊」：** 這類提醒大多是因為讀錯了 HP 數字，例如把 15,395 讀成 1,595。現在 HP 條的長度必須與數字一致。你也可以在 DPS 計量器 › 覆蓋層 › 「正遭受攻擊」提醒中將其關閉。",
      "**DPS 計量器：不再把選單和景物誤認為 BOSS 血條：** 計量器現在只在遊戲顯示血條的高度尋找，每次尋找的速度也提高到約三倍。"
     ]
    }
   ]
  }
 ]
};
