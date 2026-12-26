// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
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
     "**Your title, avatar frame and badges on your AniiLogs profile:** open your Profile in the game for a few seconds, and aLogs reads the title you wear, your avatar frame and the four badges you show. Anything it isn't sure of is left out. If your title has a friend's name in it, the name is never sent.",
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
 },
 {
  "version": "0.1.46",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**A Git Source link for each plug-in** in General Settings › Plug-ins, next to its version. **Details** (it was Settings) now says what the plug-in does and what it can do, above its options."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**A plug-in's page has aLogs' own background,** in every theme, so its cards stand out instead of blending in."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**CP on the Party screen in Russian, Spanish and Portuguese:** the game's December 24 update put invisible marks into its texts, and aLogs could no longer find those languages' word for \"CP:\".",
     "**BREAK of Interlink and Sanctum bosses:** aLogs still used the gauge sizes from before Season 2."
    ]
   }
  ]
 },
 {
  "version": "0.1.45",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Sanctum Helper's maps from your own game, at the press of a button:** Sanctum Helper › General has **Build maps**. It has Sanctum Helper read every Lost Sanctum and the island from the game installed on your PC, at full speed, and stops when it's done. A line under it says how far it is, and then what was built; the button is **Rebuild maps** from then on. Sanctum Helper also does this by itself, in the background, after a game update. Needs Sanctum Helper 1.0.24 or newer."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**aLogs uses the whole window:** in a big window or full screen, the cards on every page sit side by side instead of in one narrow column, and text, buttons and pictures grow with the window.",
     "**A Dashboard that shows every plug-in:** what each one does and whether it's on. Click one to open it.",
     "**A shorter About page:** **Check for updates** and the last three patch notes come first. The long explanation of Windows 10's screen capture opens only when you want it.",
     "**A plug-in's own page follows your theme,** if the plug-in supports it. It fills the window and has one scroll bar instead of two.",
     "**Sanctum Helper leaves the sidebar when your aLogs doesn't have it,** instead of saying \"Not in this build\"."
    ]
   }
  ]
 },
 {
  "version": "0.1.44",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**New AniiLogs plug-ins show up by themselves:** a plug-in AniiLogs publishes now appears in General Settings › Plug-ins › **Approved plug-ins** as soon as it's out, ready to install, and updates like the others.",
     "**Patch notes for each plug-in:** press **Patch notes** on a plug-in's row in General Settings › Plug-ins to see what changed in each version. When an update is out, its notes are there before you install it.",
     "**Sharing a PC? Each game account now has its own sign-in:** when someone else logs in to Aniimo on your PC, aLogs switches to their name and Discord sign-in by itself, and back again for you. Runs, ranks and photos only ever go to the account that was played. Nothing is sent for a game account until you choose a sign-in for it, in General Settings › **Account**, where you can also sign everyone out or remove an account from the PC. If aLogs has seen several game accounts on your PC, choose a sign-in for each one once after this update. You can also look at another account on the PC by hand, or turn the automatic switch off. And when the game shows a new name for you, aLogs asks whether you changed it."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**The controller hotkey leaves other combinations alone:** with the aLogs on/off hotkey set to one button, such as Xbox, pressing it while you hold LB, RB, LT or RT no longer switches aLogs, so a plug-in can use LB + Xbox. A hotkey that includes one of them works as before.",
     "**Controller hotkeys show the buttons' icons:** the aLogs on/off hotkey now shows as button icons under its button over the game and in General Settings, instead of names like RB+Xbox. The icons come from Steam on your PC; without Steam you see the names as before.",
     "**LB + Xbox can't be chosen as the controller hotkey:** it opens Steam's menu. If it's your hotkey now, it stays until you choose another.",
     "**Less memory while you play:** the pictures aLogs takes of the game could take up several hundred MB at 4K. It now keeps only the few it needs, and frees them when nothing is reading the screen.",
     "**Lines between options:** in every card with more than one option, a line now separates them, so it's easier to see which text and buttons belong together."
    ]
   }
  ]
 }
];
// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.
window.PATCH_NOTES_I18N = {
 "de-DE": [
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
      "**Dein Titel, Avatar-Rahmen und deine Abzeichen in deinem AniiLogs-Profil:** Öffne im Spiel ein paar Sekunden lang dein Profil, und aLogs liest deinen Titel, deinen Avatar-Rahmen und die vier Abzeichen, die du zeigst. Was nicht sicher erkannt wird, bleibt weg. Steht der Name eines Freundes in deinem Titel, wird er nie gesendet.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Ein Link „Git-Quellcode“ für jedes Plug-in** unter Allgemeine Einstellungen › Plug-ins, neben der Version. **Details** (früher Einstellungen) sagt jetzt über den Optionen, was das Plug-in macht und kann."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Die Seite eines Plug-ins hat den Hintergrund von aLogs,** in jedem Design. So heben sich ihre Karten ab, statt darin zu verschwinden."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**CP auf dem Team-Bildschirm auf Russisch, Spanisch und Portugiesisch:** Das Spiel-Update vom 24. Dezember hat unsichtbare Zeichen in die Texte gesetzt. aLogs fand dadurch das Wort dieser Sprachen für „CP:“ nicht mehr.",
      "**BREAK der Bosse in Interlink und Sanctum:** aLogs rechnete noch mit den Balkengrößen von vor Saison 2."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Sanctum Helpers Karten aus deinem eigenen Spiel, per Knopfdruck:** Unter Sanctum Helper › Allgemein gibt es **Karten erstellen**. Damit liest Sanctum Helper jedes Verlorene Heiligtum und die Insel aus dem auf deinem PC installierten Spiel, mit voller Geschwindigkeit, und hört auf, wenn er fertig ist. Eine Zeile darunter zeigt, wie weit er ist, und danach, was erstellt wurde; die Schaltfläche heißt von da an **Karten neu erstellen**. Nach einem Spiel-Update macht Sanctum Helper das auch von selbst im Hintergrund. Benötigt Sanctum Helper 1.0.24 oder neuer."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**aLogs nutzt das ganze Fenster:** In einem großen Fenster oder im Vollbild stehen die Karten auf jeder Seite nebeneinander statt in einer schmalen Spalte, und Text, Schaltflächen und Bilder wachsen mit dem Fenster.",
      "**Eine Übersicht mit allen Plug-ins:** was jedes macht und ob es an ist. Klicke eines an, um es zu öffnen.",
      "**Eine kürzere Info-Seite:** **Nach Updates suchen** und die letzten drei Patchnotes stehen zuerst. Die lange Erklärung zur Bildschirmaufnahme von Windows 10 öffnet sich nur, wenn du sie lesen willst.",
      "**Die eigene Seite eines Plug-ins folgt deinem Design,** wenn das Plug-in es unterstützt. Sie füllt das Fenster und hat nur noch eine Bildlaufleiste statt zwei.",
      "**Sanctum Helper verschwindet aus der Seitenleiste, wenn dein aLogs ihn nicht enthält,** statt „Nicht in diesem Build“ anzuzeigen."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Neue AniiLogs-Plug-ins erscheinen von selbst:** Ein Plug-in, das AniiLogs veröffentlicht, steht jetzt sofort unter Allgemeine Einstellungen › Plug-ins › **Freigegebene Plug-ins** zum Installieren bereit und wird wie die anderen aktualisiert.",
      "**Patchnotes für jedes Plug-in:** Drücke in Allgemeine Einstellungen › Plug-ins neben dem Namen eines Plug-ins auf **Patchnotes**, um zu sehen, was sich in jeder Version geändert hat. Gibt es ein Update, stehen seine Notizen schon da, bevor du es installierst.",
      "**Ein PC für mehrere? Jedes Spielkonto hat jetzt seine eigene Anmeldung:** Meldet sich jemand anderes auf deinem PC in Aniimo an, wechselt aLogs von selbst zu dessen Namen und Discord-Anmeldung und bei dir wieder zurück. Läufe, Ränge und Fotos gehen nur an das Konto, das gespielt wurde. Für ein Spielkonto wird nichts gesendet, bis du unter Allgemeine Einstellungen › **Konto** eine Anmeldung dafür auswählst. Dort kannst du auch alle abmelden oder ein Konto vom PC entfernen. Hat aLogs auf deinem PC mehrere Spielkonten gesehen, wähle nach diesem Update einmal für jedes eine Anmeldung. Du kannst auch von Hand ein anderes Konto auf dem PC ansehen oder den automatischen Wechsel ausschalten. Und wenn das Spiel einen neuen Namen für dich zeigt, fragt aLogs, ob du ihn geändert hast."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Das Controller-Tastenkürzel lässt andere Kombinationen in Ruhe:** Liegt aLogs an/aus auf einer einzelnen Taste wie Xbox, schaltet sie aLogs nicht mehr um, während du LB, RB, LT oder RT hältst. So kann ein Plug-in LB + Xbox nutzen. Ein Tastenkürzel, das eine davon enthält, funktioniert wie bisher.",
      "**Controller-Tastenkürzel zeigen die Tastensymbole:** Das Kürzel für aLogs an/aus erscheint unter seiner Schaltfläche über dem Spiel und unter „Allgemeine Einstellungen“ jetzt mit Tastensymbolen statt mit Namen wie RB+Xbox. Die Symbole stammen von Steam auf deinem PC; ohne Steam siehst du wie bisher die Namen.",
      "**LB + Xbox lässt sich nicht mehr als Controller-Hotkey wählen:** Damit öffnet sich das Steam-Menü. Ist das gerade dein Hotkey, bleibt er, bis du einen anderen wählst.",
      "**Weniger Arbeitsspeicher beim Spielen:** Die Bilder, die aLogs vom Spiel macht, konnten in 4K mehrere hundert MB belegen. Jetzt behält es nur die wenigen, die es braucht, und gibt sie frei, sobald nichts den Bildschirm liest.",
      "**Linien zwischen den Optionen:** In jeder Karte mit mehreren Optionen trennt sie jetzt eine Linie. So siehst du leichter, welcher Text und welche Tasten zusammengehören."
     ]
    }
   ]
  }
 ],
 "es-ES": [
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
      "**Tu título, tu marco de avatar y tus medallas en tu perfil de AniiLogs:** abre tu Perfil en el juego unos segundos y aLogs lee el título que llevas, tu marco de avatar y las cuatro medallas que muestras. Lo que no reconoce con seguridad se omite. Si tu título incluye el nombre de un amigo, ese nombre nunca se envía.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Un enlace «Código fuente (Git)» para cada plug-in** en Ajustes generales › Plug-ins, junto a su versión. **Detalles** (antes Ajustes) explica ahora qué hace el plug-in y qué ofrece, encima de sus opciones."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**La página de un plug-in tiene el mismo fondo que aLogs,** en todos los temas, así que sus tarjetas destacan en vez de confundirse con él."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**PC en la pantalla de Alineación en ruso, español y portugués:** la actualización del juego del 24 de diciembre añadió marcas invisibles a sus textos, y aLogs ya no encontraba la palabra de esos idiomas para «CP:».",
      "**BREAK de los jefes de Interlink y del Sanctum:** aLogs aún usaba los tamaños de barra anteriores a la temporada 2."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Los mapas de Sanctum Helper a partir de tu propio juego, con un botón:** en Sanctum Helper › General está **Crear mapas**. Hace que Sanctum Helper lea todos los Santuarios Perdidos y la isla del juego instalado en tu PC, a toda velocidad, y se detiene al terminar. Una línea debajo indica cuánto lleva y, después, qué se ha creado; a partir de entonces el botón es **Volver a crear mapas**. Sanctum Helper también lo hace por sí solo, en segundo plano, después de una actualización del juego. Requiere Sanctum Helper 1.0.24 o posterior."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**aLogs aprovecha toda la ventana:** en una ventana grande o a pantalla completa, las tarjetas de cada página se colocan una al lado de otra en vez de en una sola columna estrecha, y el texto, los botones y las imágenes crecen con la ventana.",
      "**Un Panel con todos los plug-ins:** qué hace cada uno y si está activado. Haz clic en uno para abrirlo.",
      "**Una página Acerca de más corta:** **Buscar actualizaciones** y las tres últimas notas de la versión aparecen primero. La explicación larga sobre la captura de pantalla de Windows 10 solo se abre cuando quieres.",
      "**La página propia de un plug-in sigue tu tema,** si el plug-in lo admite. Ocupa toda la ventana y tiene una sola barra de desplazamiento en vez de dos.",
      "**Sanctum Helper desaparece de la barra lateral si tu aLogs no lo incluye,** en vez de mostrar «No incluido en esta versión»."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Los nuevos plug-ins de AniiLogs aparecen solos:** un plug-in que publica AniiLogs aparece ahora en Ajustes generales › Plug-ins › **Plug-ins aprobados** en cuanto sale, listo para instalar, y se actualiza como los demás.",
      "**Notas de la versión de cada plug-in:** pulsa **Notas de la versión** junto al nombre de un plug-in en Ajustes generales › Plug-ins para ver qué cambió en cada versión. Cuando hay una actualización, sus notas aparecen antes de instalarla.",
      "**¿Compartes PC? Cada cuenta del juego tiene ahora su propia sesión:** cuando otra persona entra en Aniimo en tu PC, aLogs cambia solo a su nombre y su sesión de Discord, y vuelve a los tuyos contigo. Las partidas, los rangos y las fotos solo van a la cuenta con la que se jugó. No se envía nada de una cuenta del juego hasta que elijas una sesión para ella en Ajustes generales › **Cuenta**, donde también puedes cerrar la sesión de todos o quitar una cuenta del PC. Si aLogs ha visto varias cuentas del juego en tu PC, elige una sesión para cada una después de esta actualización. También puedes ver a mano otra cuenta del PC o desactivar el cambio automático. Y cuando el juego muestra un nombre nuevo para ti, aLogs pregunta si lo has cambiado."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**El atajo del mando ya no interfiere con otras combinaciones:** si enciendes o apagas aLogs con un solo botón, como Xbox, pulsarlo mientras mantienes LB, RB, LT o RT ya no cambia aLogs, así que un plug-in puede usar LB + Xbox. Un atajo que incluya uno de ellos funciona como antes.",
      "**Los atajos del mando muestran los iconos de los botones:** el atajo para activar o desactivar aLogs aparece ahora con iconos bajo su botón sobre el juego y en Ajustes generales, en lugar de nombres como RB+Xbox. Los iconos vienen de Steam en tu PC; sin Steam verás los nombres, como antes.",
      "**LB + Xbox ya no se puede elegir como atajo del mando:** abre el menú de Steam. Si es tu atajo actual, se mantiene hasta que elijas otro.",
      "**Menos memoria mientras juegas:** las imágenes que aLogs toma del juego podían ocupar varios cientos de MB en 4K. Ahora guarda solo las pocas que necesita y las libera cuando nada está leyendo la pantalla.",
      "**Líneas entre las opciones:** en cada tarjeta con más de una opción, ahora las separa una línea, para que se vea mejor qué texto y qué botones van juntos."
     ]
    }
   ]
  }
 ],
 "fr-FR": [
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
      "**Votre titre, votre cadre d’avatar et vos badges sur votre profil AniiLogs :** ouvrez votre Profil dans le jeu quelques secondes, et aLogs lit le titre que vous portez, votre cadre d’avatar et les quatre badges que vous affichez. Ce qui n’est pas reconnu avec certitude est laissé de côté. Si votre titre contient le nom d’un ami, ce nom n’est jamais envoyé.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Un lien « Code source (Git) » pour chaque plug-in** dans Paramètres généraux › Plug-ins, à côté de sa version. **Détails** (auparavant Paramètres) explique maintenant ce que fait le plug-in et ce qu’il propose, au-dessus de ses options."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**La page d'un plug-in a le même fond qu'aLogs,** dans tous les thèmes : ses cartes ressortent au lieu de s'y fondre."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**CP sur l’écran de Composition en russe, en espagnol et en portugais :** la mise à jour du jeu du 24 décembre a ajouté des marques invisibles à ses textes, et aLogs ne trouvait plus le mot de ces langues pour « CP: ».",
      "**BREAK des boss d’Interlink et du Sanctum :** aLogs utilisait encore les tailles de jauge d’avant la saison 2."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Les cartes de Sanctum Helper à partir de votre propre jeu, d'un simple bouton :** Sanctum Helper › Général propose **Créer les cartes**. Sanctum Helper lit alors chaque Sanctuaire perdu et l'île dans le jeu installé sur votre PC, à pleine vitesse, et s'arrête quand c'est fini. Une ligne en dessous indique où il en est, puis ce qui a été créé ; le bouton devient ensuite **Recréer les cartes**. Sanctum Helper le fait aussi tout seul, en arrière-plan, après une mise à jour du jeu. Nécessite Sanctum Helper 1.0.24 ou plus récent."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**aLogs utilise toute la fenêtre :** dans une grande fenêtre ou en plein écran, les cartes de chaque page se placent côte à côte au lieu d'une seule colonne étroite, et le texte, les boutons et les images grandissent avec la fenêtre.",
      "**Un Tableau de bord avec tous les plug-ins :** ce que fait chacun et s'il est activé. Cliquez sur l'un d'eux pour l'ouvrir.",
      "**Une page À propos plus courte :** **Rechercher des mises à jour** et les trois dernières notes de version viennent en premier. La longue explication sur la capture d'écran de Windows 10 ne s'ouvre que si vous le voulez.",
      "**La page propre à un plug-in suit votre thème,** si le plug-in le permet. Elle remplit la fenêtre et n'a plus qu'une barre de défilement au lieu de deux.",
      "**Sanctum Helper quitte la barre latérale quand votre aLogs ne l'inclut pas,** au lieu d'afficher « Absent de cette version »."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Les nouveaux plug-ins d'AniiLogs apparaissent d'eux-mêmes :** un plug-in publié par AniiLogs apparaît maintenant dans Paramètres généraux › Plug-ins › **Plug-ins approuvés** dès sa sortie, prêt à installer, et se met à jour comme les autres.",
      "**Des notes de version pour chaque plug-in :** appuie sur **Notes de version** à côté du nom d'un plug-in dans Paramètres généraux › Plug-ins pour voir ce qui a changé à chaque version. Quand une mise à jour sort, ses notes sont là avant que tu l'installes.",
      "**Un PC partagé ? Chaque compte de jeu a maintenant sa propre connexion :** quand quelqu'un d'autre se connecte à Aniimo sur votre PC, aLogs passe tout seul à son nom et à sa connexion Discord, puis revient aux vôtres. Les parties, les rangs et les photos ne vont qu'au compte utilisé pour jouer. Rien n'est envoyé pour un compte de jeu tant que vous n'avez pas choisi sa connexion dans Paramètres généraux › **Compte**, où vous pouvez aussi déconnecter tout le monde ou retirer un compte du PC. Si aLogs a vu plusieurs comptes de jeu sur votre PC, choisissez une connexion pour chacun après cette mise à jour. Vous pouvez aussi afficher vous-même un autre compte du PC, ou désactiver le changement automatique. Et quand le jeu affiche un nouveau nom pour vous, aLogs demande si vous en avez changé."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**Le raccourci manette laisse les autres combinaisons tranquilles :** si le raccourci marche/arrêt d'aLogs est un seul bouton, comme Xbox, appuyer dessus en maintenant LB, RB, LT ou RT ne bascule plus aLogs : un plug-in peut donc utiliser LB + Xbox. Un raccourci qui comprend l'un d'eux fonctionne comme avant.",
      "**Les raccourcis manette affichent les icônes des boutons :** le raccourci marche/arrêt d'aLogs s'affiche maintenant avec des icônes sous son bouton par-dessus le jeu et dans les Paramètres généraux, au lieu de noms comme RB+Xbox. Les icônes viennent de Steam sur ton PC ; sans Steam, tu vois les noms comme avant.",
      "**LB + Xbox ne peut plus être choisi comme raccourci de manette :** cela ouvre le menu de Steam. Si c'est ton raccourci actuel, il reste jusqu'à ce que tu en choisisses un autre.",
      "**Moins de mémoire pendant que vous jouez :** les images du jeu prises par aLogs pouvaient occuper plusieurs centaines de Mo en 4K. Il ne garde plus que les quelques images nécessaires et les libère quand rien ne lit l'écran.",
      "**Des lignes entre les options :** dans chaque carte qui contient plusieurs options, une ligne les sépare maintenant. On voit mieux quels textes et quels boutons vont ensemble."
     ]
    }
   ]
  }
 ],
 "id-ID": [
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
      "**Gelar, bingkai avatar, dan lencanamu di profil AniiLogs:** buka Profilmu di game selama beberapa detik, lalu aLogs membaca gelar yang kamu pakai, bingkai avatarmu, dan empat lencana yang kamu tampilkan. Yang tidak dikenali dengan pasti dilewati. Jika gelarmu memuat nama teman, nama itu tidak pernah dikirim.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Tautan “Kode sumber Git” untuk setiap plug-in** di Pengaturan Umum › Plug-in, di samping versinya. **Detail** (dulu Pengaturan) kini menjelaskan apa yang dilakukan plug-in dan apa saja fiturnya, di atas opsinya."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Halaman plug-in memakai latar belakang aLogs sendiri,** di setiap tema, sehingga kartunya terlihat jelas dan tidak menyatu dengan latar."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**CP di layar Roster dalam bahasa Rusia, Spanyol, dan Portugis:** pembaruan game 24 Desember menambahkan tanda tak terlihat ke teksnya, sehingga aLogs tidak lagi menemukan kata bahasa-bahasa itu untuk “CP:”.",
      "**BREAK bos Interlink dan Sanctum:** aLogs masih memakai ukuran bar dari sebelum Musim 2."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Peta Sanctum Helper dari game-mu sendiri, cukup dengan satu tombol:** di Sanctum Helper › Umum ada **Buat peta**. Tombol ini membuat Sanctum Helper membaca setiap Suaka yang Hilang dan pulaunya dari game yang terpasang di PC-mu, dengan kecepatan penuh, lalu berhenti setelah selesai. Baris di bawahnya menunjukkan sudah sejauh mana, lalu apa saja yang dibuat; setelah itu tombolnya menjadi **Buat ulang peta**. Sanctum Helper juga melakukannya sendiri di latar belakang setelah game diperbarui. Memerlukan Sanctum Helper 1.0.24 atau yang lebih baru."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**aLogs memakai seluruh jendela:** di jendela besar atau layar penuh, kartu di setiap halaman tersusun berdampingan, bukan lagi dalam satu kolom sempit, dan teks, tombol serta gambar ikut membesar bersama jendela.",
      "**Dasbor yang menampilkan semua plug-in:** apa fungsi masing-masing dan apakah sedang aktif. Klik salah satu untuk membukanya.",
      "**Halaman Tentang yang lebih singkat:** **Periksa pembaruan** dan tiga catatan patch terakhir tampil lebih dulu. Penjelasan panjang tentang tangkapan layar Windows 10 hanya terbuka kalau kamu mau.",
      "**Halaman milik plug-in mengikuti temamu,** jika plug-in itu mendukungnya. Halamannya memenuhi jendela dan hanya punya satu bilah gulir, bukan dua.",
      "**Sanctum Helper hilang dari bilah samping kalau aLogs-mu tidak menyertakannya,** bukan lagi menampilkan “Tidak ada di build ini”."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Plug-in baru AniiLogs muncul sendiri:** plug-in yang diterbitkan AniiLogs kini langsung muncul di Pengaturan Umum › Plug-in › **Plug-in yang disetujui** begitu dirilis, siap dipasang, dan diperbarui seperti yang lain.",
      "**Catatan patch untuk tiap plug-in:** tekan **Catatan patch** di samping nama plug-in di Pengaturan Umum › Plug-in untuk melihat apa yang berubah di tiap versi. Saat ada pembaruan, catatannya sudah tampil sebelum kamu memasangnya.",
      "**PC dipakai bersama? Setiap akun game kini punya login sendiri:** saat orang lain masuk ke Aniimo di PC-mu, aLogs otomatis beralih ke nama dan login Discord-nya, lalu kembali lagi untukmu. Run, peringkat, dan foto hanya masuk ke akun yang dimainkan. Tidak ada yang dikirim untuk sebuah akun game sampai kamu memilih login untuknya di Pengaturan Umum › **Akun**. Di sana kamu juga bisa mengeluarkan semua orang atau menghapus akun dari PC. Jika aLogs pernah melihat beberapa akun game di PC-mu, pilih login untuk masing-masing sekali setelah pembaruan ini. Kamu juga bisa melihat akun lain di PC secara manual, atau mematikan peralihan otomatis. Dan saat game menampilkan nama baru untukmu, aLogs bertanya apakah kamu menggantinya."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Pintasan controller tidak lagi mengganggu kombinasi lain:** jika pintasan nyala/mati aLogs hanya satu tombol, misalnya Xbox, menekannya sambil menahan LB, RB, LT, atau RT tidak lagi mengubah aLogs, jadi plug-in bisa memakai LB + Xbox. Pintasan yang memuat salah satunya tetap bekerja seperti sebelumnya.",
      "**Pintasan controller menampilkan ikon tombolnya:** pintasan nyala/mati aLogs kini tampil sebagai ikon tombol di bawah tombolnya di atas game dan di Pengaturan Umum, bukan nama seperti RB+Xbox. Ikonnya berasal dari Steam di PC-mu; tanpa Steam, namanya tampil seperti sebelumnya.",
      "**LB + Xbox tidak bisa dipilih sebagai hotkey controller:** kombinasi itu membuka menu Steam. Jika itu hotkey kamu sekarang, hotkey tetap berlaku sampai kamu memilih yang lain.",
      "**Lebih hemat memori saat kamu bermain:** gambar game yang diambil aLogs bisa memakan beberapa ratus MB di 4K. Kini aLogs hanya menyimpan sedikit yang dibutuhkan, dan melepasnya saat tidak ada yang membaca layar.",
      "**Garis di antara opsi:** di setiap kartu yang berisi lebih dari satu opsi, kini ada garis pemisah, jadi lebih mudah melihat teks dan tombol mana yang saling berkaitan."
     ]
    }
   ]
  }
 ],
 "ja": [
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
      "**肩書き、アイコンフレーム、バッジを AniiLogs のプロフィールに：** ゲームで自分のプロフィールを数秒開くと、付けている肩書き、アイコンフレーム、表示中の4つのバッジを aLogs が読み取ります。確実に読み取れないものは送信しません。肩書きにフレンドの名前が入っていても、その名前が送信されることはありません。",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**各プラグインに「Git ソース」リンク：** 一般設定 › プラグインのバージョンの横にあります。**詳細**（以前は設定）では、オプションの上に、プラグインの働きと機能が表示されます。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**プラグインのページの背景が aLogs と同じになりました。**どのテーマでも、カードが背景に溶け込まず見やすくなります。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**ロシア語・スペイン語・ポルトガル語でのチーム画面の CP：** 12月24日のゲーム更新でテキストに見えない文字が入り、aLogs がこれらの言語の「CP:」にあたる言葉を見つけられなくなっていました。",
      "**Interlink と Sanctum のボスの BREAK：** シーズン2より前のゲージの大きさを使い続けていました。"
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**Sanctum Helper のマップを自分のゲームから、ボタンひとつで：**Sanctum Helper › 一般 に**マップを作成**があります。押すと、Sanctum Helper がPCにインストールされたゲームからすべてのまぼろし宮殿と島を全速力で読み取り、終わると止まります。その下の行に進み具合が表示され、完了後は作成された内容が表示されます。以降、ボタンは**マップを作り直す**になります。ゲームのアップデート後は、Sanctum Helper がバックグラウンドで自動的に同じことを行います。Sanctum Helper 1.0.24 以降が必要です。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**aLogs がウィンドウ全体を使うように：**大きなウィンドウや全画面では、各ページのカードが狭い1列ではなく横に並び、文字、ボタン、画像もウィンドウに合わせて大きくなります。",
      "**すべてのプラグインが見えるダッシュボード：**それぞれの役割と、オンかどうかが表示されます。クリックすると開きます。",
      "**短くなった情報ページ：**「アップデートを確認」と最新3件のパッチノートが最初に表示されます。Windows 10 の画面キャプチャについての長い説明は、必要なときだけ開きます。",
      "**プラグイン独自のページがテーマに合わせて表示：**プラグインが対応している場合に限ります。ページはウィンドウいっぱいに表示され、スクロールバーは2本から1本になりました。",
      "**お使いの aLogs に Sanctum Helper が含まれていない場合、サイドバーに表示されなくなりました。**「このビルドには含まれていません」とは表示されません。"
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**AniiLogs の新しいプラグインが自動で表示されるように：**AniiLogs が公開したプラグインは、公開されるとすぐに一般設定 › プラグイン › **承認済みプラグイン**に表示され、インストールでき、ほかのプラグインと同じように更新されます。",
      "**プラグインごとのパッチノート：** 一般設定 › プラグインで、プラグイン名の横の**パッチノート**を押すと、各バージョンの変更点が見られます。アップデートがあるときは、インストールする前にその内容を確認できます。",
      "**PCを共有していますか？ゲームアカウントごとにログインを持てるように：**ほかの人があなたのPCでAniimoにログインすると、aLogsは自動でその人の名前とDiscordログインに切り替わり、あなたが戻ると元に戻ります。記録、ランク、写真は、プレイしたアカウントにだけ送られます。一般設定 › **アカウント**でログインを選ぶまで、そのゲームアカウントの記録は何も送信されません。全員のログアウトや、PCからのアカウントの削除もそこでできます。このPCで複数のゲームアカウントが見つかっている場合は、この更新のあとに、それぞれのログインを一度選んでください。PCの別のアカウントを手動で表示したり、自動切り替えをオフにしたりもできます。ゲームに新しい名前が表示されたときは、名前を変更したかどうかをaLogsが確認します。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**コントローラーのホットキーがほかの組み合わせに反応しないように：** aLogs のオン／オフを Xbox などのボタン1つに設定している場合、LB、RB、LT、RT を押しながらそのボタンを押しても aLogs は切り替わりません。プラグインで LB + Xbox を使えます。これらのボタンを含むホットキーはこれまでどおり動作します。",
      "**コントローラーのホットキーをボタンのアイコンで表示：**aLogs のオン／オフのホットキーが、ゲーム上のボタンの下と一般設定で、RB+Xbox のような名前ではなくボタンのアイコンで表示されます。アイコンはお使いの PC の Steam のものです。Steam がない場合は、これまでどおり名前で表示されます。",
      "**LB + Xboxはコントローラーのホットキーに選べなくなりました：**Steamのメニューが開くためです。現在のホットキーがこの組み合わせの場合は、別のものを選ぶまでそのまま使えます。",
      "**プレイ中のメモリ使用量を削減：** aLogsが撮るゲーム画面の画像は、4Kでは数百MBを使うことがありました。今後は必要な数枚だけを保持し、画面を読み取るものがないときは解放します。",
      "**オプションの間に区切り線:** 複数のオプションがあるカードでは、オプションの間に線が入るようになりました。どの説明とボタンがセットなのか、わかりやすくなります。"
     ]
    }
   ]
  }
 ],
 "ko": [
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
      "**타이틀, 프로필 프레임, 배지를 AniiLogs 프로필에:** 게임에서 내 프로필을 몇 초 동안 열어 두면 aLogs가 착용한 타이틀, 프로필 프레임, 표시한 배지 4개를 읽습니다. 확실하지 않은 것은 보내지 않습니다. 타이틀에 친구 이름이 들어 있어도 그 이름은 절대 전송되지 않습니다.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**플러그인마다 ‘Git 소스’ 링크:** 일반 설정 › 플러그인에서 버전 옆에 있습니다. **자세히**(이전의 설정)에서는 이제 옵션 위에 플러그인이 하는 일과 기능이 나옵니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**플러그인 페이지의 배경이 aLogs와 같아졌습니다.** 어떤 테마에서든 카드가 배경에 묻히지 않고 잘 보입니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**러시아어·스페인어·포르투갈어의 편성 화면 CP:** 12월 24일 게임 업데이트로 텍스트에 보이지 않는 문자가 들어가, aLogs가 이 언어들의 ‘CP:’에 해당하는 말을 찾지 못했습니다.",
      "**Interlink와 Sanctum 보스의 BREAK:** 시즌 2 이전의 게이지 크기를 계속 쓰고 있었습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**버튼 하나로 내 게임에서 만드는 Sanctum Helper 지도:** Sanctum Helper › 일반에 **지도 만들기**가 있습니다. 누르면 Sanctum Helper가 PC에 설치된 게임에서 모든 소실된 지하 궁전과 섬을 최대 속도로 읽고, 끝나면 멈춥니다. 그 아래 줄에 진행 상황이 표시되고, 끝난 뒤에는 무엇을 만들었는지 표시됩니다. 그때부터 버튼은 **지도 다시 만들기**가 됩니다. 게임 업데이트 후에는 Sanctum Helper가 백그라운드에서 알아서 같은 작업을 합니다. Sanctum Helper 1.0.24 이상이 필요합니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**aLogs가 창 전체를 사용합니다:** 큰 창이나 전체 화면에서는 모든 페이지의 카드가 좁은 한 줄 대신 나란히 놓이고, 글자, 버튼, 그림도 창 크기에 맞춰 커집니다.",
      "**모든 플러그인을 보여 주는 대시보드:** 각각 무엇을 하는지, 켜져 있는지 보여 줍니다. 클릭하면 열립니다.",
      "**더 짧아진 정보 페이지:** **업데이트 확인**과 최근 패치 노트 3개가 먼저 나옵니다. Windows 10 화면 캡처에 대한 긴 설명은 원할 때만 열립니다.",
      "**플러그인 자체 페이지가 내 테마를 따릅니다.** 플러그인이 지원하는 경우에 한합니다. 페이지가 창을 가득 채우고 스크롤 막대가 두 개에서 하나로 줄었습니다.",
      "**aLogs에 Sanctum Helper가 없으면 사이드바에서 사라집니다.** 이제 “이 빌드에 포함되지 않음”이라고 표시하지 않습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**AniiLogs의 새 플러그인이 자동으로 표시됩니다:** AniiLogs가 공개한 플러그인은 나오는 즉시 일반 설정 › 플러그인 › **승인된 플러그인**에 표시되어 설치할 수 있고, 다른 플러그인처럼 업데이트됩니다.",
      "**플러그인별 패치 노트:** 일반 설정 › 플러그인에서 플러그인 이름 옆의 **패치 노트**를 누르면 버전마다 무엇이 바뀌었는지 볼 수 있습니다. 업데이트가 나오면 설치하기 전에 내용을 볼 수 있습니다.",
      "**PC를 함께 쓰나요? 이제 게임 계정마다 각자의 로그인이 있습니다:** 다른 사람이 내 PC에서 Aniimo에 로그인하면 aLogs가 자동으로 그 사람의 이름과 Discord 로그인으로 바뀌고, 내가 돌아오면 다시 돌아옵니다. 기록, 랭크, 사진은 플레이한 계정으로만 전송됩니다. 일반 설정 › **계정**에서 로그인을 선택하기 전에는 그 게임 계정의 기록이 전송되지 않습니다. 모두 로그아웃하거나 PC에서 계정을 제거하는 것도 여기서 할 수 있습니다. aLogs가 이 PC에서 게임 계정을 여러 개 확인했다면 이 업데이트 후 계정마다 한 번씩 로그인을 선택하세요. PC의 다른 계정을 직접 골라 보거나 자동 전환을 끌 수도 있습니다. 게임에 새 이름이 표시되면 aLogs가 이름을 바꿨는지 물어봅니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**컨트롤러 단축키가 다른 조합에 반응하지 않습니다:** aLogs 켜기/끄기 단축키가 Xbox처럼 버튼 하나일 때, LB, RB, LT, RT를 누른 채로 그 버튼을 눌러도 더 이상 aLogs가 전환되지 않습니다. 그래서 플러그인이 LB + Xbox를 쓸 수 있습니다. 이 버튼이 포함된 단축키는 전과 같이 작동합니다.",
      "**컨트롤러 단축키가 버튼 아이콘으로 표시됩니다:** aLogs 켜기/끄기 단축키가 게임 위 버튼 아래와 일반 설정에서 RB+Xbox 같은 이름 대신 버튼 아이콘으로 표시됩니다. 아이콘은 PC에 설치된 Steam의 것을 사용하며, Steam이 없으면 이전처럼 이름이 표시됩니다.",
      "**LB + Xbox는 컨트롤러 단축키로 선택할 수 없습니다:** Steam 메뉴가 열리기 때문입니다. 지금 이 조합을 쓰고 있다면 다른 단축키를 선택할 때까지 그대로 유지됩니다.",
      "**플레이 중 메모리 사용량 감소:** aLogs가 찍는 게임 화면 이미지가 4K에서 수백 MB를 차지할 수 있었습니다. 이제 필요한 몇 장만 보관하고, 화면을 읽는 기능이 없을 때는 메모리를 비웁니다.",
      "**옵션 사이의 구분선:** 옵션이 여러 개인 모든 카드에서 이제 옵션 사이에 선이 표시되어, 어떤 설명과 버튼이 함께 묶이는지 알아보기 쉽습니다."
     ]
    }
   ]
  }
 ],
 "pt-PT": [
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
      "**O seu título, a moldura de avatar e as insígnias no seu perfil do AniiLogs:** abra o seu perfil no jogo durante alguns segundos e o aLogs lê o título que usa, a sua moldura de avatar e as quatro insígnias que mostra. O que não for reconhecido com certeza fica de fora. Se o seu título tiver o nome de um amigo, esse nome nunca é enviado.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Uma ligação “Código-fonte (Git)” para cada plug-in** em Definições gerais › Plug-ins, ao lado da versão. **Detalhes** (antes Definições) explica agora o que o plug-in faz e o que oferece, por cima das opções."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**A página de um plug-in tem o mesmo fundo do aLogs,** em todos os temas, por isso os seus cartões destacam-se em vez de se confundirem com ele."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**PC no ecrã de Formação em russo, espanhol e português:** a atualização do jogo de 24 de dezembro pôs marcas invisíveis nos textos, e o aLogs deixou de encontrar a palavra desses idiomas para “CP:”.",
      "**BREAK dos chefes do Interlink e do Sanctum:** o aLogs ainda usava os tamanhos de barra de antes da temporada 2."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Os mapas do Sanctum Helper a partir do seu próprio jogo, com um botão:** em Sanctum Helper › Geral há **Criar mapas**. Faz com que o Sanctum Helper leia todos os Santuários Perdidos e a ilha a partir do jogo instalado no seu PC, à velocidade máxima, e para quando termina. Uma linha por baixo indica em que ponto vai e, depois, o que foi criado; a partir daí o botão passa a ser **Criar mapas de novo**. O Sanctum Helper também o faz sozinho, em segundo plano, depois de uma atualização do jogo. Requer o Sanctum Helper 1.0.24 ou mais recente."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**O aLogs usa a janela toda:** numa janela grande ou em ecrã inteiro, os cartões de cada página ficam lado a lado em vez de numa só coluna estreita, e o texto, os botões e as imagens crescem com a janela.",
      "**Um Painel com todos os plug-ins:** o que cada um faz e se está ligado. Clique num para o abrir.",
      "**Uma página Acerca de mais curta:** **Procurar atualizações** e as três últimas notas de atualização aparecem primeiro. A explicação longa sobre a captura de ecrã do Windows 10 só abre quando quiser.",
      "**A página própria de um plug-in segue o seu tema,** se o plug-in o permitir. Ocupa a janela toda e tem uma só barra de deslocamento em vez de duas.",
      "**O Sanctum Helper sai da barra lateral quando o seu aLogs não o inclui,** em vez de mostrar «Não incluído nesta versão»."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Os novos plug-ins da AniiLogs aparecem sozinhos:** um plug-in que a AniiLogs publica aparece agora em Definições gerais › Plug-ins › **Plug-ins aprovados** assim que sai, pronto a instalar, e atualiza-se como os outros.",
      "**Notas de atualização para cada plug-in:** prime **Notas de atualização** ao lado do nome de um plug-in em Definições gerais › Plug-ins para veres o que mudou em cada versão. Quando há uma atualização, as notas aparecem antes de a instalares.",
      "**Partilha o PC? Cada conta do jogo tem agora a sua própria sessão:** quando outra pessoa entra no Aniimo no seu PC, o aLogs muda sozinho para o nome e a sessão do Discord dela, e volta aos seus quando regressa. As partidas, as classificações e as fotos só vão para a conta que jogou. Nada é enviado de uma conta do jogo até escolher uma sessão para ela em Definições gerais › **Conta**, onde também pode terminar a sessão de todos ou remover uma conta do PC. Se o aLogs já viu várias contas do jogo no seu PC, escolha uma sessão para cada uma depois desta atualização. Também pode ver à mão outra conta do PC ou desligar a mudança automática. E quando o jogo mostra um nome novo para si, o aLogs pergunta se o mudou."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**O atalho do comando já não interfere com outras combinações:** se o atalho para ligar/desligar o aLogs for um só botão, como Xbox, premi-lo enquanto manténs LB, RB, LT ou RT já não muda o aLogs, por isso um plug-in pode usar LB + Xbox. Um atalho que inclua um deles funciona como antes.",
      "**Os atalhos do comando mostram os ícones dos botões:** o atalho para ligar ou desligar o aLogs aparece agora com ícones por baixo do seu botão sobre o jogo e nas Definições gerais, em vez de nomes como RB+Xbox. Os ícones vêm do Steam no teu PC; sem o Steam, vês os nomes como antes.",
      "**LB + Xbox já não pode ser escolhido como atalho do comando:** abre o menu do Steam. Se for o teu atalho atual, mantém-se até escolheres outro.",
      "**Menos memória enquanto jogas:** as imagens que o aLogs tira do jogo podiam ocupar várias centenas de MB em 4K. Agora guarda apenas as poucas de que precisa e liberta-as quando nada está a ler o ecrã.",
      "**Linhas entre as opções:** em cada cartão com mais de uma opção, há agora uma linha a separá-las, para se ver melhor que texto e que botões pertencem juntos."
     ]
    }
   ]
  }
 ],
 "ru-RU": [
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
      "**Ваше звание, рамка аватара и значки в профиле AniiLogs:** откройте в игре свой профиль на несколько секунд, и aLogs прочитает ваше звание, рамку аватара и четыре выставленных значка. Всё, что распознано неуверенно, пропускается. Если в звании есть имя друга, оно никогда не отправляется.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Ссылка «Исходный код (Git)» у каждого плагина** в разделе «Общие настройки › Плагины», рядом с версией. **Подробнее** (раньше «Настройки») теперь рассказывает над параметрами, что плагин делает и умеет."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**У страницы плагина теперь фон самого aLogs** в любой теме: её карточки выделяются, а не сливаются с ним."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**БС на экране группы на русском, испанском и португальском:** обновление игры от 24 декабря добавило в тексты невидимые знаки, и aLogs не находил, как в этих языках пишется «CP:».",
      "**BREAK боссов Interlink и Sanctum:** aLogs всё ещё использовал размеры шкалы до 2-го сезона."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Карты Sanctum Helper из вашей собственной игры, одной кнопкой:** в разделе «Sanctum Helper › Общие» появилась кнопка **Создать карты**. По ней Sanctum Helper читает каждое Забытое святилище и остров из игры, установленной на вашем ПК, на полной скорости, и останавливается, когда все готово. Строка под кнопкой показывает, сколько сделано, а затем что создано; после этого кнопка называется **Создать карты заново**. После обновления игры Sanctum Helper делает это и сам, в фоне. Нужен Sanctum Helper 1.0.24 или новее."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**aLogs использует все окно:** в большом окне или на весь экран карточки на каждой странице стоят рядом, а не в одном узком столбце, а текст, кнопки и картинки растут вместе с окном.",
      "**Панель со всеми плагинами:** что делает каждый и включен ли он. Нажмите на плагин, чтобы открыть его.",
      "**Страница «О программе» стала короче:** сначала идут **Проверить обновления** и три последних списка изменений. Длинное объяснение про захват экрана в Windows 10 открывается, только если оно вам нужно.",
      "**Собственная страница плагина следует вашей теме,** если плагин это поддерживает. Она занимает все окно, и полоса прокрутки теперь одна вместо двух.",
      "**Sanctum Helper исчезает из боковой панели, если его нет в вашем aLogs,** а не показывает «Нет в этой сборке»."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Новые плагины AniiLogs появляются сами:** плагин, который выпускает AniiLogs, теперь сразу после выхода появляется в разделе «Общие настройки › Плагины › **Одобренные плагины**», готовый к установке, и обновляется так же, как остальные.",
      "**Список изменений для каждого плагина:** нажми **Список изменений** рядом с названием плагина в разделе «Общие настройки › Плагины», чтобы увидеть, что изменилось в каждой версии. Когда выходит обновление, его изменения видны ещё до установки.",
      "**Один ПК на нескольких? Теперь у каждого игрового аккаунта свой вход:** когда на вашем ПК в Aniimo входит кто-то другой, aLogs сам переключается на его имя и вход Discord, а потом обратно на ваши. Забеги, ранги и фото уходят только тому аккаунту, на котором играли. Для игрового аккаунта ничего не отправляется, пока вы не выберете для него вход в разделе «Общие настройки › **Аккаунт**». Там же можно выйти из всех аккаунтов или убрать аккаунт с ПК. Если aLogs видел на вашем ПК несколько игровых аккаунтов, после этого обновления один раз выберите вход для каждого. Можно и вручную открыть другой аккаунт на этом ПК или выключить автоматическое переключение. А когда игра показывает для вас новое имя, aLogs спрашивает, сменили ли вы его."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**Горячая клавиша геймпада не мешает другим сочетаниям:** если aLogs включается и выключается одной кнопкой, например Xbox, её нажатие при удерживаемой LB, RB, LT или RT больше не переключает aLogs, и плагин может использовать LB + Xbox. Сочетание, в которое входит одна из них, работает как раньше.",
      "**Горячая клавиша геймпада показана значками кнопок:** горячая клавиша включения и выключения aLogs теперь показана значками под его кнопкой поверх игры и в разделе «Общие настройки», а не названиями вроде RB+Xbox. Значки берутся из Steam на вашем ПК; без Steam, как и раньше, видны названия.",
      "**LB + Xbox больше нельзя выбрать для геймпада:** это сочетание открывает меню Steam. Если оно назначено сейчас, оно останется, пока вы не выберете другое.",
      "**Меньше памяти во время игры:** снимки игры, которые делает aLogs, могли занимать несколько сотен МБ в 4K. Теперь он хранит только несколько нужных и освобождает их, когда экран никто не читает.",
      "**Линии между параметрами:** в каждой карточке, где параметров несколько, их теперь разделяет линия. Так проще понять, какой текст и какие кнопки относятся друг к другу."
     ]
    }
   ]
  }
 ],
 "th-TH": [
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
      "**ตำแหน่ง กรอบอวาตาร์ และเหรียญตราของคุณในโปรไฟล์ AniiLogs:** เปิดโปรไฟล์ของคุณในเกมสักครู่ แล้ว aLogs จะอ่านตำแหน่งที่ใช้อยู่ กรอบอวาตาร์ และเหรียญตราทั้งสี่ที่คุณแสดง สิ่งที่อ่านได้ไม่แน่ชัดจะถูกข้ามไป หากตำแหน่งของคุณมีชื่อเพื่อนอยู่ ชื่อนั้นจะไม่ถูกส่งเด็ดขาด",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**ลิงก์ “ซอร์สโค้ด Git” ของปลั๊กอินแต่ละตัว** ใน การตั้งค่าทั่วไป › ปลั๊กอิน ข้างหมายเลขเวอร์ชัน และ **รายละเอียด** (เดิมคือการตั้งค่า) บอกเหนือตัวเลือกว่าปลั๊กอินทำอะไรและมีอะไรบ้าง"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**หน้าของปลั๊กอินใช้พื้นหลังเดียวกับ aLogs** ในทุกธีม การ์ดจึงเห็นได้ชัดและไม่กลืนไปกับพื้นหลัง"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**CP บนหน้าปาร์ตี้ในภาษารัสเซีย สเปน และโปรตุเกส:** อัปเดตเกมวันที่ 24 ธันวาคมใส่เครื่องหมายที่มองไม่เห็นลงในข้อความ ทำให้ aLogs หาคำของภาษาเหล่านั้นสำหรับ “CP:” ไม่พบ",
      "**BREAK ของบอสใน Interlink และ Sanctum:** aLogs ยังใช้ขนาดเกจจากก่อนซีซัน 2"
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**แผนที่ของ Sanctum Helper จากเกมของคุณเอง ด้วยปุ่มเดียว:** ใน Sanctum Helper › ทั่วไป มีปุ่ม **สร้างแผนที่** เมื่อกด Sanctum Helper จะอ่านปูชนียสถานที่สาบสูญทุกแห่งและเกาะจากเกมที่ติดตั้งใน PC ของคุณด้วยความเร็วเต็มที่ และหยุดเมื่อเสร็จ บรรทัดด้านล่างจะบอกว่าทำไปถึงไหนแล้ว และเมื่อเสร็จจะบอกว่าสร้างอะไรไว้ หลังจากนั้นปุ่มจะเป็น **สร้างแผนที่ใหม่** หลังเกมอัปเดต Sanctum Helper จะทำแบบเดียวกันเองในเบื้องหลังด้วย ต้องใช้ Sanctum Helper 1.0.24 ขึ้นไป"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**aLogs ใช้พื้นที่เต็มหน้าต่าง:** ในหน้าต่างขนาดใหญ่หรือเต็มหน้าจอ การ์ดในทุกหน้าจะเรียงข้างกันแทนที่จะอยู่ในคอลัมน์แคบ ๆ คอลัมน์เดียว และข้อความ ปุ่ม กับรูปภาพจะใหญ่ขึ้นตามหน้าต่าง",
      "**แดชบอร์ดที่แสดงปลั๊กอินทุกตัว:** แต่ละตัวทำอะไรและเปิดอยู่หรือไม่ คลิกเพื่อเปิดดู",
      "**หน้าเกี่ยวกับที่สั้นลง:** **ตรวจหาอัปเดต** และบันทึกแพตช์สามรายการล่าสุดอยู่ด้านบน คำอธิบายยาว ๆ เรื่องการจับภาพหน้าจอของ Windows 10 จะเปิดเมื่อคุณต้องการเท่านั้น",
      "**หน้าของปลั๊กอินเองเปลี่ยนตามธีมของคุณ** หากปลั๊กอินรองรับ หน้านั้นจะเต็มหน้าต่างและมีแถบเลื่อนเพียงแถบเดียวแทนที่จะเป็นสองแถบ",
      "**Sanctum Helper จะหายไปจากแถบด้านข้างเมื่อ aLogs ของคุณไม่มีมาด้วย** แทนที่จะแสดงว่า “ไม่มีในบิลด์นี้”"
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**ปลั๊กอินใหม่ของ AniiLogs ขึ้นมาเอง:** ปลั๊กอินที่ AniiLogs เผยแพร่จะแสดงใน การตั้งค่าทั่วไป › ปลั๊กอิน › **ปลั๊กอินที่อนุมัติแล้ว** ทันทีที่ออก พร้อมติดตั้ง และอัปเดตเหมือนปลั๊กอินอื่น",
      "**บันทึกแพตช์ของแต่ละปลั๊กอิน:** กด **บันทึกแพตช์** ข้างชื่อปลั๊กอินใน การตั้งค่าทั่วไป › ปลั๊กอิน เพื่อดูว่าแต่ละเวอร์ชันมีอะไรเปลี่ยนไป เมื่อมีอัปเดต คุณจะอ่านบันทึกได้ก่อนติดตั้ง",
      "**ใช้พีซีร่วมกันหรือเปล่า? ตอนนี้บัญชีเกมแต่ละบัญชีมีการเข้าสู่ระบบของตัวเอง:** เมื่อคนอื่นเข้าสู่ Aniimo บนพีซีของคุณ aLogs จะสลับไปใช้ชื่อและการเข้าสู่ระบบ Discord ของเขาเอง และสลับกลับเมื่อคุณกลับมา ผลการเล่น แรงก์ และรูปภาพจะไปยังบัญชีที่เล่นเท่านั้น จะไม่มีการส่งอะไรให้บัญชีเกมใดจนกว่าคุณจะเลือกการเข้าสู่ระบบให้บัญชีนั้นใน การตั้งค่าทั่วไป › **บัญชี** ซึ่งคุณยังออกจากระบบทุกคนหรือลบบัญชีออกจากพีซีได้ด้วย หาก aLogs เคยพบหลายบัญชีเกมบนพีซีของคุณ ให้เลือกการเข้าสู่ระบบให้แต่ละบัญชีหนึ่งครั้งหลังอัปเดตนี้ คุณยังเลือกดูบัญชีอื่นในพีซีเอง หรือปิดการสลับอัตโนมัติได้ และเมื่อเกมแสดงชื่อใหม่ของคุณ aLogs จะถามว่าคุณเปลี่ยนชื่อหรือไม่"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**ปุ่มลัดบนคอนโทรลเลอร์ไม่รบกวนปุ่มผสมอื่นแล้ว:** หากตั้งปุ่มลัดเปิด/ปิด aLogs เป็นปุ่มเดียว เช่น Xbox การกดปุ่มนั้นขณะกด LB, RB, LT หรือ RT ค้างไว้จะไม่สลับ aLogs อีกต่อไป ปลั๊กอินจึงใช้ LB + Xbox ได้ ปุ่มลัดที่มีปุ่มเหล่านี้รวมอยู่ยังทำงานเหมือนเดิม",
      "**ปุ่มลัดของคอนโทรลเลอร์แสดงเป็นไอคอนปุ่ม:** ปุ่มลัดเปิด/ปิด aLogs แสดงเป็นไอคอนปุ่มใต้ปุ่มของ aLogs บนหน้าจอเกมและในการตั้งค่าทั่วไป แทนชื่ออย่าง RB+Xbox ไอคอนมาจาก Steam ในพีซีของคุณ หากไม่มี Steam จะเห็นเป็นชื่อเหมือนเดิม",
      "**เลือก LB + Xbox เป็นปุ่มลัดของคอนโทรลเลอร์ไม่ได้แล้ว:** เพราะจะเปิดเมนูของ Steam หากคุณใช้ปุ่มนี้อยู่ ปุ่มจะยังใช้ได้จนกว่าคุณจะเลือกปุ่มอื่น",
      "**ใช้หน่วยความจำน้อยลงขณะเล่น:** ภาพเกมที่ aLogs ถ่ายอาจใช้หน่วยความจำหลายร้อย MB ที่ความละเอียด 4K ตอนนี้จะเก็บไว้เฉพาะไม่กี่ภาพที่จำเป็น และคืนหน่วยความจำเมื่อไม่มีอะไรอ่านหน้าจออยู่",
      "**เส้นคั่นระหว่างตัวเลือก:** ทุกการ์ดที่มีมากกว่าหนึ่งตัวเลือกจะมีเส้นคั่นแล้ว จึงดูง่ายขึ้นว่าข้อความและปุ่มไหนอยู่ด้วยกัน"
     ]
    }
   ]
  }
 ],
 "vi-VN": [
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
      "**Danh hiệu, khung hình đại diện và huy hiệu trên hồ sơ AniiLogs của bạn:** mở Trang Cá Nhân của bạn trong game vài giây, aLogs sẽ đọc danh hiệu bạn đang dùng, khung hình đại diện và bốn huy hiệu bạn trưng bày. Những gì không nhận ra chắc chắn sẽ được bỏ qua. Nếu danh hiệu có tên một người bạn, tên đó không bao giờ được gửi đi.",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Liên kết “Mã nguồn Git” cho từng plug-in** trong Cài đặt chung › Plug-in, cạnh số phiên bản. **Chi tiết** (trước là Cài đặt) giờ cho biết plug-in làm gì và có những gì, phía trên các tùy chọn."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Trang của plug-in dùng chính nền của aLogs** ở mọi giao diện, nên các thẻ nổi bật thay vì lẫn vào nền."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**CP trên màn hình Đội Hình tiếng Nga, Tây Ban Nha và Bồ Đào Nha:** bản cập nhật game ngày 24 tháng 12 thêm các dấu vô hình vào văn bản, khiến aLogs không còn tìm thấy từ của các ngôn ngữ đó cho “CP:”.",
      "**BREAK của trùm Interlink và Sanctum:** aLogs vẫn dùng kích thước thanh từ trước Mùa 2."
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Bản đồ của Sanctum Helper từ chính trò chơi của bạn, chỉ bằng một nút:** trong Sanctum Helper › Chung có nút **Tạo bản đồ**. Nút này để Sanctum Helper đọc mọi Thánh Điện Thất Lạc và hòn đảo từ trò chơi cài trên PC của bạn, ở tốc độ tối đa, và dừng khi xong. Dòng bên dưới cho biết đã làm đến đâu, rồi cho biết đã tạo những gì; từ đó nút trở thành **Tạo lại bản đồ**. Sau khi trò chơi cập nhật, Sanctum Helper cũng tự làm việc này ở chế độ nền. Cần Sanctum Helper 1.0.24 trở lên."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**aLogs dùng toàn bộ cửa sổ:** trong cửa sổ lớn hoặc toàn màn hình, các thẻ trên mọi trang nằm cạnh nhau thay vì trong một cột hẹp, và chữ, nút cùng hình ảnh lớn theo cửa sổ.",
      "**Bảng điều khiển hiện mọi plug-in:** mỗi plug-in làm gì và có đang bật không. Nhấp vào một plug-in để mở.",
      "**Trang Giới thiệu ngắn gọn hơn:** **Kiểm tra cập nhật** và ba ghi chú cập nhật gần nhất hiện lên đầu. Phần giải thích dài về chụp màn hình của Windows 10 chỉ mở khi bạn muốn.",
      "**Trang riêng của plug-in theo giao diện của bạn,** nếu plug-in hỗ trợ. Trang lấp đầy cửa sổ và chỉ còn một thanh cuộn thay vì hai.",
      "**Sanctum Helper rời khỏi thanh bên khi aLogs của bạn không có nó,** thay vì hiện “Không có trong bản này”."
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Plug-in mới của AniiLogs tự hiện ra:** plug-in do AniiLogs phát hành giờ hiện trong Cài đặt chung › Plug-in › **Plug-in đã duyệt** ngay khi ra mắt, sẵn sàng để cài, và được cập nhật như các plug-in khác.",
      "**Ghi chú cập nhật cho từng plug-in:** nhấn **Ghi chú cập nhật** cạnh tên plug-in trong Cài đặt chung › Plug-in để xem mỗi phiên bản thay đổi những gì. Khi có bản cập nhật, ghi chú của nó hiện ra trước khi bạn cài.",
      "**Dùng chung PC? Giờ mỗi tài khoản game có đăng nhập riêng:** khi người khác đăng nhập Aniimo trên PC của bạn, aLogs tự chuyển sang tên và đăng nhập Discord của họ, rồi chuyển lại khi bạn quay về. Lượt chơi, hạng và ảnh chỉ được gửi cho tài khoản đã chơi. Không có gì được gửi cho một tài khoản game cho đến khi bạn chọn đăng nhập cho nó trong Cài đặt chung › **Tài khoản**. Ở đó bạn cũng có thể đăng xuất tất cả hoặc gỡ một tài khoản khỏi PC. Nếu aLogs đã thấy nhiều tài khoản game trên PC của bạn, hãy chọn đăng nhập cho từng tài khoản một lần sau bản cập nhật này. Bạn cũng có thể tự xem một tài khoản khác trên PC hoặc tắt chuyển tự động. Và khi game hiển thị tên mới của bạn, aLogs sẽ hỏi bạn có đổi tên không."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Phím tắt trên tay cầm không còn ảnh hưởng tổ hợp khác:** nếu phím tắt bật/tắt aLogs chỉ là một nút, như Xbox, nhấn nút đó khi đang giữ LB, RB, LT hoặc RT sẽ không còn bật/tắt aLogs, nên plug-in có thể dùng LB + Xbox. Phím tắt có chứa một trong các nút này vẫn hoạt động như trước.",
      "**Phím tắt tay cầm hiện biểu tượng nút:** phím tắt bật/tắt aLogs giờ hiện bằng biểu tượng nút bên dưới nút của nó trên màn hình game và trong Cài đặt chung, thay cho tên như RB+Xbox. Biểu tượng lấy từ Steam trên PC của bạn; không có Steam thì vẫn hiện tên như trước.",
      "**Không thể chọn LB + Xbox làm phím tắt trên tay cầm:** tổ hợp này mở menu của Steam. Nếu bạn đang dùng nó, phím tắt vẫn giữ nguyên cho đến khi bạn chọn tổ hợp khác.",
      "**Ít tốn bộ nhớ hơn khi bạn chơi:** các ảnh aLogs chụp từ game có thể chiếm vài trăm MB ở 4K. Giờ aLogs chỉ giữ vài ảnh cần dùng và giải phóng chúng khi không có gì đọc màn hình.",
      "**Đường kẻ giữa các tùy chọn:** trong mỗi thẻ có nhiều tùy chọn, giờ có đường kẻ ngăn cách chúng, để dễ thấy chữ và nút nào đi cùng nhau."
     ]
    }
   ]
  }
 ],
 "zh-CN": [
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
      "**头衔、头像框和徽章显示在你的 AniiLogs 个人主页：** 在游戏中打开自己的个人主页几秒钟，aLogs 就会读取你佩戴的头衔、头像框和展示的四枚徽章。无法确定的内容会略过。如果头衔中带有好友的名字，该名字绝不会被发送。",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**每个插件都有“Git 源代码”链接，** 位于常规设置 › 插件中的版本号旁。**详情**（原为设置）现在会在选项上方说明插件的作用和功能。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**插件页面现在使用 aLogs 自己的背景，**在每个主题中卡片都更清晰，不再与背景混在一起。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**俄语、西班牙语和葡萄牙语的队伍界面 CP：** 12 月 24 日的游戏更新在文本中加入了不可见字符，aLogs 找不到这些语言中“CP:”对应的词。",
      "**Interlink 和 Sanctum 首领的 BREAK：** aLogs 之前仍在使用第 2 赛季之前的条长。"
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**一键根据你自己的游戏生成 Sanctum Helper 的地图：**Sanctum Helper › 常规 中新增了**构建地图**。点击后，Sanctum Helper 会以全速从你电脑上安装的游戏中读取每一座失落地宫和岛屿，完成后停止。按钮下方的一行会显示进度，完成后显示构建了什么；此后按钮变为**重新构建地图**。游戏更新后，Sanctum Helper 也会在后台自动完成这件事。需要 Sanctum Helper 1.0.24 或更高版本。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**aLogs 会用满整个窗口：**在大窗口或全屏下，每个页面的卡片会并排显示，不再挤在一列窄栏里，文字、按钮和图片也会随窗口变大。",
      "**仪表盘显示所有插件：**每个插件的用途以及是否已开启。点击即可打开。",
      "**更简短的关于页面：**“检查更新”和最近三次更新说明排在最前面。关于 Windows 10 屏幕捕获的长篇说明只在你想看时才展开。",
      "**插件自己的页面会跟随你的主题，**前提是插件支持。页面会填满窗口，滚动条也从两个变为一个。",
      "**如果你的 aLogs 不含 Sanctum Helper，它会从侧边栏中消失，**不再显示“此版本未包含”。"
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**AniiLogs 的新插件会自动出现：**AniiLogs 发布的插件一推出就会出现在常规设置 › 插件 › **已批准的插件**中，可直接安装，并像其他插件一样更新。",
      "**每个插件都有更新说明：** 在常规设置 › 插件中，点击插件名称旁的**更新说明**，即可查看每个版本的变化。有更新时，安装前就能看到它的说明。",
      "**多人共用一台电脑？现在每个游戏账号都有自己的登录：**当别人在你的电脑上登录 Aniimo 时，aLogs 会自动切换到对方的名字和 Discord 登录，你回来时再切换回来。记录、段位和照片只会发送到实际游玩的账号。在常规设置 › **账号**中为某个游戏账号选择登录之前，不会为它发送任何内容；你也可以在那里让所有人退出登录，或从电脑移除某个账号。如果 aLogs 在你的电脑上发现过多个游戏账号，请在这次更新后为每个账号选择一次登录。你也可以手动查看电脑上的其他账号，或关闭自动切换。当游戏显示你的新名字时，aLogs 会问你是否改了名。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**手柄快捷键不再干扰其他组合键：** 如果 aLogs 开关快捷键只设为一个按键（例如 Xbox），按住 LB、RB、LT 或 RT 时再按它，不会再切换 aLogs，因此插件可以使用 LB + Xbox。包含这些按键的快捷键照常有效。",
      "**手柄快捷键显示按键图标：**aLogs 开关快捷键现在会在游戏上的按钮下方和常规设置中显示为按键图标，而不是 RB+Xbox 这样的名称。图标来自你电脑上的 Steam；没有 Steam 时，仍像以前一样显示名称。",
      "**手柄快捷键不能再选择 LB + Xbox：**它会打开 Steam 菜单。如果您现在使用的就是它，在选择其他快捷键之前会保持不变。",
      "**游戏时占用的内存更少：** aLogs 截取的游戏画面在 4K 下可能占用数百 MB。现在只保留需要的几张，没有功能读取屏幕时就会释放。",
      "**选项之间有分隔线：**每张包含多个选项的卡片，现在都会用一条线把选项隔开，更容易看出哪些文字和按钮属于同一项。"
     ]
    }
   ]
  }
 ],
 "zh-TW": [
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
      "**頭銜、頭像框和徽章顯示在你的 AniiLogs 個人檔案：** 在遊戲中開啟自己的個人資訊幾秒鐘，aLogs 就會讀取你配戴的頭銜、頭像框和展示的四枚徽章。無法確定的內容會略過。如果頭銜中帶有好友的名字，該名字絕不會被傳送。",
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
  },
  {
   "version": "0.1.46",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**每個外掛都有「Git 原始碼」連結，** 位於一般設定 › 外掛中的版本號旁。**詳情**（原為設定）現在會在選項上方說明外掛的作用和功能。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**外掛頁面現在使用 aLogs 自己的背景，**在每個主題中卡片都更清晰，不再與背景混在一起。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**俄文、西班牙文和葡萄牙文的隊伍畫面 CP：** 12 月 24 日的遊戲更新在文字中加入了看不見的字元，aLogs 找不到這些語言中「CP:」對應的詞。",
      "**Interlink 和 Sanctum 首領的 BREAK：** aLogs 先前仍在使用第 2 賽季之前的條長。"
     ]
    }
   ]
  },
  {
   "version": "0.1.45",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**一鍵根據你自己的遊戲建立 Sanctum Helper 的地圖：**Sanctum Helper › 一般 中新增了**建立地圖**。按下後，Sanctum Helper 會以全速從你電腦上安裝的遊戲讀取每一座失落地宮和島嶼，完成後停止。按鈕下方的一行會顯示進度，完成後顯示建立了什麼；此後按鈕變為**重新建立地圖**。遊戲更新後，Sanctum Helper 也會在背景自動完成這件事。需要 Sanctum Helper 1.0.24 或更新版本。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**aLogs 會用滿整個視窗：**在大視窗或全螢幕下，每個頁面的卡片會並排顯示，不再擠在一欄窄欄裡，文字、按鈕和圖片也會隨視窗變大。",
      "**儀表板顯示所有外掛：**每個外掛的用途以及是否已開啟。點擊即可開啟。",
      "**更簡短的關於頁面：**「檢查更新」和最近三次更新說明排在最前面。關於 Windows 10 螢幕擷取的長篇說明只在你想看時才展開。",
      "**外掛自己的頁面會跟隨你的主題，**前提是外掛支援。頁面會填滿視窗，捲軸也從兩條變為一條。",
      "**如果你的 aLogs 不含 Sanctum Helper，它會從側邊欄中消失，**不再顯示「此版本未包含」。"
     ]
    }
   ]
  },
  {
   "version": "0.1.44",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**AniiLogs 的新外掛會自動出現：**AniiLogs 發布的外掛一推出就會出現在一般設定 › 外掛 › **已核准的外掛**中，可直接安裝，並像其他外掛一樣更新。",
      "**每個外掛都有更新說明：** 在一般設定 › 外掛中，按下外掛名稱旁的**更新說明**，即可查看每個版本的變化。有更新時，安裝前就能看到它的說明。",
      "**多人共用一台電腦？現在每個遊戲帳號都有自己的登入：**當別人在你的電腦上登入 Aniimo 時，aLogs 會自動切換到對方的名字和 Discord 登入，你回來時再切換回來。紀錄、牌位和照片只會傳送到實際遊玩的帳號。在一般設定 › **帳號**中為某個遊戲帳號選擇登入之前，不會為它傳送任何內容；你也可以在那裡讓所有人登出，或從電腦移除某個帳號。如果 aLogs 在你的電腦上發現過多個遊戲帳號，請在這次更新後為每個帳號選擇一次登入。你也可以手動查看電腦上的其他帳號，或關閉自動切換。當遊戲顯示你的新名字時，aLogs 會問你是否改了名。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**手把快速鍵不再干擾其他組合鍵：** 如果 aLogs 開關快速鍵只設為一個按鍵（例如 Xbox），按住 LB、RB、LT 或 RT 時再按它，不會再切換 aLogs，因此外掛可以使用 LB + Xbox。包含這些按鍵的快速鍵照常有效。",
      "**手把快速鍵顯示按鍵圖示：**aLogs 開關快速鍵現在會在遊戲上的按鈕下方和一般設定中顯示為按鍵圖示，而不是 RB+Xbox 這樣的名稱。圖示來自你電腦上的 Steam；沒有 Steam 時，仍像以前一樣顯示名稱。",
      "**控制器快速鍵不能再選擇 LB + Xbox：**它會開啟 Steam 選單。如果你現在使用的就是它，在選擇其他快速鍵之前會維持不變。",
      "**遊戲時佔用的記憶體更少：** aLogs 擷取的遊戲畫面在 4K 下可能佔用數百 MB。現在只保留需要的幾張，沒有功能讀取螢幕時就會釋放。",
      "**選項之間有分隔線：**每張包含多個選項的卡片，現在都會用一條線把選項隔開，更容易看出哪些文字和按鈕屬於同一項。"
     ]
    }
   ]
  }
 ]
};
