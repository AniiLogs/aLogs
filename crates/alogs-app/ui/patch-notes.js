// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
 {
  "version": "0.1.55",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Your Journey Journal ticks your checklist:** on My Collections, open “Journal”, press “Go through my Journal” and switch to the game. aLogs opens the Journal, reads Writings, Landscapes and Curio, and ticks every page you have found.",
     "**Last Strike in Interlink:** aLogs reads who landed the last hit and sends it with your run, and the leaderboards show it beside that player. In a run with two bosses, it can be two players."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**My Aniimo is now called My Collections** and has tabs at the top: Battle Parties, Aniilog, Journal and Sim Teams.",
     "**Bosses in the open world:** when aLogs doesn't hear the kill sound, it now works out the end of the fight half a second more precisely."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**The picture of Battle Data** shows the whole Last Strike stamp. Its top used to be cut off."
    ]
   }
  ]
 },
 {
  "version": "0.1.54",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Diagnostic mode for plug-ins** (General Settings › Performance › Diagnostics): with it on, “Report a problem” also sends the AniiLogs plug-ins' logs and settings and a few pictures of what they saw, so that a problem with a plug-in can be found. It's off at first. Sanctum Helper's log used to go with every report; now it only does with this on."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Skills are read by their names.** aLogs used to go by their pictures, and some Aniimo have two skills that look alike: one of those stayed empty in the Team Builder. (In Chinese, Japanese, Korean and Thai, the picture and the element's sign under it decide.)",
     "**My Aniimo and the Team Builder say the same** about what hasn't been read yet, “Update my Battle Parties” opens those Aniimo again, and one that isn't “Perfect” no longer counts as not read.",
     "**Two of the same Aniimo both stay in the list,** even with almost the same CP. Until now, the one you looked at last could take the place of the other."
    ]
   }
  ]
 },
 {
  "version": "0.1.53",
  "intro": "",
  "sections": [
   {
    "heading": "New",
    "items": [
     "**Your Battle Parties fill the Team Builder by themselves:** on My Aniimo, press “Go through my Battle Parties” and switch to the game. aLogs opens each of your parties and clicks every Aniimo in them, so the Team Builder on AniiLogs can import all your builds. At the end, the party you had before is deployed again. After that, the button says “Update my Battle Parties” and only opens the ones where an Aniimo or its CP changed. It uses your mouse, and stops as soon as you move it."
    ]
   },
   {
    "heading": "Improved",
    "items": [
     "**Any Aniimo from your storage can go there too:** choose it in the game and open its first tab (stats) and its second tab (skills), in any order. aLogs adds it, or updates it if you trained it or changed a skill or its held item since.",
     "**On another PC,** aLogs gets your Battle Parties and Aniimo from your account and goes on from there. Before, the first list from a new PC replaced the other one.",
     "**The buttons on My Aniimo that use your mouse** only work while the game is running.",
     "**Sparkling goes by its type:** aLogs ticks Sparkling on your checklist as soon as it knows one of the Aniimo’s types. An Aniilog picture only tells Dazzling and Shadow; “Go through my Aniilogs” reads every type. The rows under “Aniilog pictures” now count those too."
    ]
   },
   {
    "heading": "Fixed",
    "items": [
     "**Interlink with the game in a language other than English:** AI teammates no longer count as players. A solo run used to stand among the teams of four."
    ]
   }
  ]
 },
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
 }
];
// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.
window.PATCH_NOTES_I18N = {
 "de-DE": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Dein Reisetagebuch hakt deine Checkliste ab:** Öffne unter „Meine Sammlungen“ den Tab „Reisetagebuch“, drücke „Mein Reisetagebuch durchgehen“ und wechsle ins Spiel. aLogs öffnet das Reisetagebuch, liest Schriften, Landschaften und Kuriosität und hakt jede Seite ab, die du gefunden hast.",
      "**Letzter Treffer im Interlink:** aLogs liest, wer den letzten Treffer gelandet hat, und schickt es mit deinem Durchlauf mit. Die Bestenlisten zeigen es neben diesem Spieler. In einem Durchlauf mit zwei Bossen können es zwei Spieler sein."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**„Meine Aniimo“ heißt jetzt „Meine Sammlungen“** und hat oben Tabs: Kampfteams, Aniibuch, Reisetagebuch und Sim-Teams.",
      "**Bosse in der offenen Welt:** Wenn aLogs das Geräusch beim Bosskill nicht hört, berechnet es das Kampfende jetzt eine halbe Sekunde genauer."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Das Bild der Kampfdaten** zeigt den Stempel „Letzter Treffer“ jetzt ganz. Bisher war er oben abgeschnitten."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Diagnosemodus für Plug-ins** (Allgemeine Einstellungen › Leistung › Diagnose): Ist er an, sendet „Problem melden“ auch die Logs und Einstellungen der AniiLogs-Plug-ins und ein paar Bilder davon, was sie gesehen haben, damit sich ein Problem mit einem Plug-in finden lässt. Anfangs ist er aus. Das Log von Sanctum Helper ging bisher mit jeder Meldung mit, jetzt nur noch, wenn er an ist."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Fähigkeiten werden an ihrem Namen erkannt.** Bisher ging aLogs nach den Bildern, und manche Aniimo haben zwei Fähigkeiten, die gleich aussehen: Eine davon blieb im Teamplaner leer. (Auf Chinesisch, Japanisch, Koreanisch und Thailändisch entscheiden das Bild und das Elementzeichen darunter.)",
      "**„Meine Aniimo“ und der Teamplaner sagen dasselbe** darüber, was noch nicht gelesen ist, die Aktualisierung deiner Kampfteams öffnet diese Aniimo noch einmal, und eines, das nicht „Perfekt“ ist, gilt nicht mehr als ungelesen.",
      "**Zwei gleiche Aniimo bleiben beide in der Liste,** auch wenn ihre CP fast gleich sind. Bisher konnte das zuletzt angesehene den Platz des anderen einnehmen."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Neu",
     "items": [
      "**Deine Kampfteams füllen den Teamplaner von selbst:** Drück auf der Seite „Meine Aniimo“ auf „Meine Kampfteams durchgehen“ und wechsle zum Spiel. aLogs öffnet deine Kampfteams nacheinander und klickt jedes Aniimo darin an, und der Teamplaner auf AniiLogs kann alle deine Builds übernehmen. Am Ende ist wieder das Team im Einsatz, das du vorher hattest. Danach heißt der Knopf „Meine Kampfteams aktualisieren“ und öffnet nur noch die Teams, in denen sich ein Aniimo oder seine CP geändert haben. Dabei bewegt aLogs deine Maus und hört auf, sobald du sie selbst bewegst."
     ]
    },
    {
     "heading": "Verbessert",
     "items": [
      "**Jedes Aniimo aus deinem Lager kann auch dorthin:** Wähl es im Spiel aus und öffne seinen ersten Reiter (Werte) und seinen zweiten Reiter (Fähigkeiten), in beliebiger Reihenfolge. aLogs fügt es hinzu oder aktualisiert es, wenn du es seitdem trainiert oder eine Fähigkeit oder seinen getragenen Gegenstand gewechselt hast.",
      "**Auf einem anderen PC** holt sich aLogs deine Kampfteams und Aniimo aus deinem Konto und macht von dort aus weiter. Bisher hat die erste Liste eines neuen PCs die andere ersetzt.",
      "**Die Knöpfe auf der Seite „Meine Aniimo“, die deine Maus benutzen,** funktionieren nur, während das Spiel läuft.",
      "**Funkelnd richtet sich nach dem Typ:** aLogs hakt Funkelnd auf deiner Checkliste ab, sobald es einen Typ des Aniimo kennt. Ein Aniibuch-Bild verrät nur Zauberfunkeln und Schattenfunkeln; „Meine Aniibücher durchgehen“ liest jeden Typ. Die Zeilen unter „Aniibuch-Bilder“ zählen diese jetzt mit."
     ]
    },
    {
     "heading": "Behoben",
     "items": [
      "**Interlink mit dem Spiel in einer anderen Sprache als Englisch:** KI-Teammitglieder zählen nicht mehr als Spieler. Ein Solo-Kampf stand bisher unter den Viererteams."
     ]
    }
   ]
  },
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
  }
 ],
 "es-ES": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Tu Diario de viaje marca tu lista de control:** en «Mis colecciones», abre «Diario de viaje», pulsa «Recorrer mi Diario de viaje» y cambia al juego. aLogs abre el Diario de viaje, lee Escritos, Paisajes y Rareza y marca cada página que has encontrado.",
      "**Último golpe en Interconexión:** aLogs lee quién dio el último golpe y lo envía con tu partida. Las clasificaciones lo muestran junto a ese jugador. En una partida con dos jefes pueden ser dos jugadores."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**«Mis Aniimo» ahora se llama «Mis colecciones»** y tiene pestañas arriba: Alineaciones de combate, Aniirregistro, Diario de viaje y Equipos del simulador.",
      "**Jefes en el mundo abierto:** cuando aLogs no oye el sonido de jefe derrotado, ahora calcula el final del combate con medio segundo más de precisión."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**La imagen de Datos de batalla** muestra entero el sello «Último golpe». Antes se cortaba por arriba."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Modo de diagnóstico para complementos** (Ajustes generales › Rendimiento › Diagnóstico): si está activado, «Informar de un problema» envía también los registros y ajustes de los complementos de AniiLogs y algunas imágenes de lo que vieron, para poder encontrar un problema de un complemento. Al principio está desactivado. El registro de Sanctum Helper iba antes con todos los informes; ahora solo va con este modo activado."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Las habilidades se leen por su nombre.** Antes aLogs se guiaba por las imágenes, y algunos Aniimo tienen dos habilidades que se parecen: una de ellas quedaba vacía en el Creador de equipos. (En chino, japonés, coreano y tailandés deciden la imagen y el símbolo del elemento que lleva debajo.)",
      "**«Mis Aniimo» y el Creador de equipos dicen lo mismo** sobre lo que falta por leer, al actualizar tus alineaciones se vuelven a abrir esos Aniimo, y uno que no es «Perfecto» ya no cuenta como no leído.",
      "**Dos Aniimo iguales se quedan los dos en la lista,** aunque sus CP sean casi los mismos. Hasta ahora, el último que se miraba podía ocupar el lugar del otro."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Novedades",
     "items": [
      "**Tus alineaciones de combate llenan solas el Creador de equipos:** en Mis Aniimo, pulsa «Recorrer mis alineaciones de combate» y cambia al juego. aLogs abre tus alineaciones una a una y hace clic en cada Aniimo, y así el Creador de equipos de AniiLogs puede importar todas tus builds. Al final vuelve a quedar activa la alineación que tenías antes. Después, el botón dice «Actualizar mis alineaciones de combate» y solo abre aquellas en las que ha cambiado un Aniimo o su CP. Usa tu ratón y se detiene en cuanto lo mueves."
     ]
    },
    {
     "heading": "Mejoras",
     "items": [
      "**Cualquier Aniimo de tu almacenamiento también puede entrar:** elígelo en el juego y abre su primera pestaña (estadísticas) y su segunda pestaña (habilidades), en cualquier orden. aLogs lo añade, o lo actualiza si desde entonces lo has entrenado o le has cambiado una habilidad o el objeto transportado.",
      "**En otro PC,** aLogs toma tus alineaciones de combate y tus Aniimo de tu cuenta y sigue desde ahí. Antes, la primera lista de un PC nuevo sustituía a la otra.",
      "**Los botones de Mis Aniimo que usan tu ratón** solo funcionan con el juego abierto.",
      "**Brillante depende de su tipo:** aLogs marca Brillante en tu lista de control en cuanto conoce uno de los tipos del Aniimo. Una imagen del Aniirregistro solo revela el reluciente y el sombrío; «Recorrer mis Aniirregistros» lee todos los tipos. Las filas de «Imágenes del Aniirregistro» ahora también los cuentan."
     ]
    },
    {
     "heading": "Correcciones",
     "items": [
      "**Interconexión con el juego en un idioma que no sea inglés:** los compañeros de IA ya no cuentan como jugadores. Antes, una partida en solitario aparecía entre los equipos de cuatro."
     ]
    }
   ]
  },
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
  }
 ],
 "fr-FR": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Votre Journal de voyage coche votre liste de contrôle :** dans « Mes collections », ouvrez « Journal de voyage », appuyez sur « Parcourir mon Journal de voyage » et passez au jeu. aLogs ouvre le Journal de voyage, lit Écrits, Paysages et Curiosités et coche chaque page que vous avez trouvée.",
      "**Dernière frappe dans le Nexus :** aLogs lit qui a porté le dernier coup et l’envoie avec votre partie. Les classements l’affichent à côté de ce joueur. Dans une partie avec deux boss, il peut y avoir deux joueurs."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**« Mes Aniimo » s’appelle maintenant « Mes collections »** et a des onglets en haut : Compositions de combat, Aniimopédia, Journal de voyage et Équipes du simulateur.",
      "**Boss du monde ouvert :** quand aLogs n’entend pas le son de la mise à mort du boss, il calcule maintenant la fin du combat avec une demi-seconde de précision en plus."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**L’image des Données de combat** montre le tampon « Dernière frappe » en entier. Jusqu’ici, le haut était coupé."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Mode diagnostic des plug-ins** (Paramètres généraux › Performances › Diagnostic) : une fois activé, « Signaler un problème » envoie aussi les journaux et réglages des plug-ins AniiLogs et quelques images de ce qu’ils ont vu, pour pouvoir trouver un problème de plug-in. Il est désactivé au départ. Le journal de Sanctum Helper partait auparavant avec chaque signalement ; désormais, il ne part que si ce mode est activé."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Les compétences sont lues par leur nom.** Jusqu’ici, aLogs se fiait aux images, et certains Aniimo ont deux compétences qui se ressemblent : l’une d’elles restait vide dans le Créateur d’équipe. (En chinois, japonais, coréen et thaï, c’est l’image et le symbole de l’élément en dessous qui décident.)",
      "**« Mes Aniimo » et le Créateur d’équipe disent la même chose** sur ce qui n’a pas encore été lu, la mise à jour de vos compositions rouvre ces Aniimo, et un Aniimo qui n’est pas « Parfait » ne compte plus comme non lu.",
      "**Deux Aniimo identiques restent tous les deux dans la liste,** même si leurs CP sont presque les mêmes. Jusqu’ici, le dernier regardé pouvait prendre la place de l’autre."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Nouveautés",
     "items": [
      "**Vos compositions de combat remplissent d’elles-mêmes le Créateur d’équipe :** dans Mes Aniimo, appuyez sur « Parcourir mes compositions de combat » et passez au jeu. aLogs ouvre vos compositions une à une et clique sur chaque Aniimo, et le Créateur d’équipe d’AniiLogs peut importer tous vos builds. À la fin, la composition que vous aviez avant est de nouveau déployée. Ensuite, le bouton s’appelle « Mettre à jour mes compositions de combat » et n’ouvre que celles où un Aniimo ou sa CP a changé. aLogs utilise votre souris et s’arrête dès que vous la bougez."
     ]
    },
    {
     "heading": "Améliorations",
     "items": [
      "**N’importe quel Aniimo de votre stockage peut aussi y aller :** choisissez-le dans le jeu et ouvrez son premier onglet (stats) et son deuxième onglet (compétences), dans n’importe quel ordre. aLogs l’ajoute, ou le met à jour si vous l’avez entraîné depuis ou si vous avez changé une compétence ou son objet porté.",
      "**Sur un autre PC,** aLogs récupère vos compositions de combat et vos Aniimo depuis votre compte et continue à partir de là. Avant, la première liste d’un nouveau PC remplaçait l’autre.",
      "**Les boutons de Mes Aniimo qui utilisent votre souris** ne marchent que pendant que le jeu tourne.",
      "**Étincelant dépend de son type :** aLogs coche Étincelant dans votre liste de contrôle dès qu’il connaît un des types de l’Aniimo. Une image de l’Aniimopédia ne révèle que l’Éclat étincelant et l’Ombre étincelante ; « Parcourir mes Aniimopédias » lit tous les types. Les lignes de « Images de l’Aniimopédia » les comptent maintenant aussi."
     ]
    },
    {
     "heading": "Corrections",
     "items": [
      "**Nexus avec le jeu dans une autre langue que l’anglais :** les coéquipiers IA ne comptent plus comme des joueurs. Avant, une partie en solo apparaissait parmi les équipes de quatre."
     ]
    }
   ]
  },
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
  }
 ],
 "id-ID": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Jurnal Perjalanan-mu mencentang daftar periksamu:** di “Koleksiku”, buka “Jurnal Perjalanan”, tekan “Periksa Jurnal Perjalanan-ku”, lalu beralih ke game. aLogs membuka Jurnal Perjalanan, membaca Tulisan, Lanskap, dan Barang Antik, lalu mencentang setiap halaman yang sudah kamu temukan.",
      "**Hantam Terakhir di Interlink:** aLogs membaca siapa yang mendaratkan serangan terakhir dan mengirimnya bersama run-mu. Papan peringkat menampilkannya di samping pemain itu. Dalam run dengan dua bos, bisa jadi ada dua pemain."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**“Aniimo-ku” sekarang bernama “Koleksiku”** dan punya tab di bagian atas: Roster Tempur, Aniilog, Jurnal Perjalanan, dan Tim Sim.",
      "**Bos di dunia terbuka:** jika aLogs tidak mendengar suara bos dikalahkan, akhir pertarungan kini dihitung setengah detik lebih tepat."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Gambar Data Pertempuran** kini menampilkan cap “Hantam Terakhir” secara utuh. Sebelumnya bagian atasnya terpotong."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Mode diagnostik untuk plug-in** (Pengaturan Umum › Performa › Diagnostik): jika menyala, “Laporkan masalah” juga mengirim log dan pengaturan plug-in AniiLogs serta beberapa gambar dari apa yang mereka lihat, agar masalah pada plug-in bisa ditemukan. Awalnya mati. Log Sanctum Helper dulu ikut di setiap laporan; sekarang hanya jika mode ini menyala."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Skill dibaca dari namanya.** Sebelumnya aLogs melihat gambarnya, padahal beberapa Aniimo punya dua skill yang mirip: salah satunya tetap kosong di Penyusun tim. (Dalam bahasa Tionghoa, Jepang, Korea, dan Thai, yang menentukan adalah gambar dan tanda elemen di bawahnya.)",
      "**“Aniimo-ku” dan Penyusun tim kini sama** soal apa yang belum terbaca, pembaruan Roster Tempur membuka lagi Aniimo itu, dan yang bukan “Sempurna” tidak lagi dianggap belum terbaca.",
      "**Dua Aniimo yang sama kini tetap ada di daftar,** walaupun CP-nya hampir sama. Sebelumnya, yang terakhir dilihat bisa menggantikan yang satunya."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Baru",
     "items": [
      "**Roster Tempur-mu mengisi Penyusun tim dengan sendirinya:** di Aniimo-ku, tekan \"Periksa semua Roster Tempur-ku\" lalu beralih ke game. aLogs membuka roster-mu satu per satu dan mengklik setiap Aniimo di dalamnya, sehingga Penyusun tim di AniiLogs bisa mengimpor semua build-mu. Di akhir, roster yang kamu pakai sebelumnya dipakai lagi. Setelah itu, tombolnya menjadi \"Perbarui Roster Tempur-ku\" dan hanya membuka roster yang Aniimo atau CP-nya berubah. aLogs memakai mouse-mu dan berhenti begitu kamu menggerakkannya."
     ]
    },
    {
     "heading": "Peningkatan",
     "items": [
      "**Aniimo mana pun dari penyimpananmu juga bisa masuk:** pilih di game, lalu buka tab pertamanya (statistik) dan tab keduanya (skill), urutannya bebas. aLogs menambahkannya, atau memperbaruinya jika sejak itu kamu melatihnya atau mengganti skill atau item bawaannya.",
      "**Di PC lain,** aLogs mengambil Roster Tempur dan Aniimo-mu dari akunmu dan melanjutkan dari sana. Sebelumnya, daftar pertama dari PC baru menggantikan daftar yang lain.",
      "**Tombol di Aniimo-ku yang memakai mouse-mu** hanya berfungsi saat game berjalan.",
      "**Sparkling mengikuti tipenya:** aLogs mencentang Sparkling di daftar periksamu begitu salah satu tipe Aniimo itu diketahui. Gambar Aniilog hanya menunjukkan Sparkling Memukau dan Sparkling Bayangan; “Periksa semua Aniilog-ku” membaca setiap tipe. Baris di “Gambar Aniilog” kini ikut menghitungnya."
     ]
    },
    {
     "heading": "Perbaikan",
     "items": [
      "**Interlink saat game memakai bahasa selain Inggris:** rekan setim AI tidak lagi dihitung sebagai pemain. Sebelumnya, run solo muncul di antara tim berempat."
     ]
    }
   ]
  },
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
  }
 ],
 "ja": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**旅路メモからチェックリストにチェック：** 「マイコレクション」の「旅路メモ」で「旅路メモを順に確認」を押し、ゲームに切り替えてください。aLogsが旅路メモを開き、書物、絵画、珍品を読み取って、見つけたページすべてにチェックを入れます。",
      "**協力バトルの「とどめの一撃」：** 最後の一撃を決めたプレイヤーをaLogsが読み取り、記録と一緒に送信します。リーダーボードではそのプレイヤーの横に表示されます。BOSSが2体のときは、2人になることもあります。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**「マイアニモ」は「マイコレクション」になりました。** 上にタブがあります：出撃編成、アニモ図鑑、旅路メモ、訓練チーム。",
      "**フィールドのBOSS：** BOSS撃破の効果音が聞き取れなかったときも、戦闘の終了時刻を0.5秒ほど正確に割り出すようになりました。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**戦闘データの画像**に「とどめの一撃」のマークが全部写るようになりました。これまでは上が切れていました。"
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**プラグインの診断モード**（一般設定 › パフォーマンス › 診断）：オンにすると、「問題を報告」でAniiLogsプラグインのログと設定、プラグインが見た画面の画像数枚も送られ、プラグインの問題を見つけやすくなります。最初はオフです。Sanctum Helperのログはこれまですべての報告に含まれていましたが、今後はオンのときだけ含まれます。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**スキルを名前で読み取るようになりました。** これまでは画像で判断していたため、よく似たスキルを2つ持つアニモでは、片方がチームビルダーで空欄のままになることがありました。（日本語・中国語・韓国語・タイ語では、画像とその下の属性マークで判断します。）",
      "**「マイアニモ」とチームビルダーで、まだ読み取れていない項目の表示が同じになりました。** 出撃編成の更新ではそのアニモをもう一度開きます。また、最高評価でないアニモが未読扱いになることもなくなりました。",
      "**同じアニモが2体いても、両方が一覧に残ります。** CPがほとんど同じでも大丈夫です。これまでは、最後に見たほうがもう一方と入れ替わることがありました。"
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "新機能",
     "items": [
      "**出撃編成がチームビルダーに自動で入ります：** マイアニモで「出撃編成を順に確認」を押して、ゲームに切り替えてください。aLogs が編成を1つずつ開いて中のアニモをすべてクリックするので、AniiLogs のチームビルダーにすべてのビルドをインポートできます。最後に、元の編成が再び出撃中になります。2回目からはボタンが「出撃編成を更新」になり、アニモかそのCPが変わった編成だけを開きます。マウスは aLogs が操作し、自分で動かすとすぐに止まります。"
     ]
    },
    {
     "heading": "改善",
     "items": [
      "**ボックスのどのアニモも追加できます：** ゲームで選んで、最初のタブ（ステータス）と2番目のタブ（スキル）を開いてください。順番は自由です。aLogs が追加し、その後に育成したり、スキルや携帯アイテムを替えたりした場合は更新します。",
      "**別のPCでは、** aLogs がアカウントから出撃編成とアニモを読み込んで、その続きから始めます。これまでは、新しいPCの最初のリストがもう一方のリストを置き換えていました。",
      "**マウスを使うマイアニモのボタンは、** ゲームの起動中だけ使えます。",
      "**シャイニーは型で決まります：** アニモの型が1つでも分かると、aLogs がチェックリストのシャイニーにチェックを入れます。図鑑の画像から分かるのは光シャイニーと影シャイニーだけで、「アニモ図鑑を順に確認」ならすべての型を読み取ります。「アニモ図鑑の画像」の行にも、その分が数えられるようになりました。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**協力バトル（ゲームの言語が英語以外のとき）：** AIメンバーがプレイヤーとして数えられなくなりました。これまでは、ソロのプレイが4人チームとして表示されていました。"
     ]
    }
   ]
  },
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
  }
 ],
 "ko": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**여정 기록으로 체크리스트 체크:** ‘내 컬렉션’에서 ‘여정 기록’을 열고 ‘내 여정 기록 살펴보기’를 누른 다음 게임으로 전환하세요. aLogs가 여정 기록을 열고 문헌, 풍경, 비보를 읽어 찾은 페이지를 모두 체크합니다.",
      "**협동전의 마지막 일격:** aLogs가 마지막 일격을 넣은 플레이어를 읽어 기록과 함께 보냅니다. 리더보드에서는 그 플레이어 옆에 표시됩니다. 보스가 둘인 판에서는 두 명일 수도 있습니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**‘내 애니모’가 ‘내 컬렉션’으로 바뀌었고** 위쪽에 탭이 생겼습니다: 출전 편성, 애니모 도감, 여정 기록, 훈련 팀.",
      "**필드 보스:** 보스 처치 소리를 듣지 못했을 때도 전투가 끝난 시점을 0.5초 더 정확하게 계산합니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**전투 데이터 이미지**에 ‘마지막 일격’ 도장이 전부 나옵니다. 이전에는 위쪽이 잘렸습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**플러그인 진단 모드**(일반 설정 › 성능 › 진단): 켜면 “문제 신고”가 AniiLogs 플러그인의 로그와 설정, 플러그인이 본 화면의 이미지 몇 장도 함께 보내서 플러그인 문제를 찾을 수 있습니다. 처음에는 꺼져 있습니다. 지금까지는 Sanctum Helper 로그가 모든 신고에 포함되었지만, 이제는 이 모드를 켰을 때만 포함됩니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**스킬을 이름으로 읽습니다.** 지금까지는 그림으로 판단해서, 비슷하게 생긴 스킬이 두 개인 애니모는 그중 하나가 팀 빌더에서 비어 있었습니다. (한국어, 중국어, 일본어, 태국어에서는 그림과 그 아래 속성 표시로 판단합니다.)",
      "**“내 애니모” 페이지와 팀 빌더가 아직 읽지 못한 부분을 똑같이 표시합니다.** 출전 편성을 업데이트하면 그 애니모를 다시 열고, 최고 등급이 아닌 애니모도 더는 읽지 못한 것으로 세지 않습니다.",
      "**같은 애니모가 둘이면 둘 다 목록에 남습니다.** CP가 거의 같아도 마찬가지입니다. 지금까지는 마지막에 본 쪽이 다른 쪽의 자리를 차지할 수 있었습니다."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "새 기능",
     "items": [
      "**출전 편성이 팀 빌더에 저절로 채워집니다:** 내 애니모에서 \"내 출전 편성 살펴보기\"를 누르고 게임으로 전환하세요. aLogs가 편성을 하나씩 열고 그 안의 애니모를 모두 클릭하므로, AniiLogs의 팀 빌더에서 모든 빌드를 가져올 수 있습니다. 끝나면 원래 쓰던 편성이 다시 출전합니다. 그 뒤에는 버튼이 \"내 출전 편성 업데이트\"로 바뀌고, 애니모나 CP가 바뀐 편성만 엽니다. aLogs가 마우스를 사용하며, 직접 마우스를 움직이면 바로 멈춥니다."
     ]
    },
    {
     "heading": "개선",
     "items": [
      "**박스에 있는 애니모도 추가할 수 있습니다:** 게임에서 애니모를 선택하고 첫 번째 탭(능력치)과 두 번째 탭(스킬)을 순서에 상관없이 여세요. aLogs가 추가하고, 그 뒤에 육성했거나 스킬 또는 장착 아이템을 바꿨다면 업데이트합니다.",
      "**다른 PC에서는** aLogs가 계정에서 출전 편성과 애니모를 가져와 이어서 진행합니다. 전에는 새 PC의 첫 목록이 다른 목록을 대체했습니다.",
      "**마우스를 사용하는 내 애니모의 버튼은** 게임이 실행 중일 때만 작동합니다.",
      "**스파클은 유형으로 정해집니다:** 애니모의 유형을 하나라도 알게 되면 aLogs가 체크리스트의 스파클을 체크합니다. 도감 이미지로는 찬란한 스파클과 그림자 스파클만 알 수 있고, ‘내 애니모 도감 살펴보기’ 버튼은 모든 유형을 읽습니다. 이제 ‘애니모 도감 이미지’ 줄에도 함께 집계됩니다."
     ]
    },
    {
     "heading": "수정",
     "items": [
      "**협동전(게임 언어가 영어가 아닐 때):** AI 파티원이 더 이상 플레이어로 집계되지 않습니다. 전에는 솔로 플레이가 4인 팀으로 표시되었습니다."
     ]
    }
   ]
  },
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
  }
 ],
 "pt-PT": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**O seu Diário da Jornada marca a sua lista de verificação:** em “As minhas coleções”, abra “Diário da Jornada”, prima “Percorrer o meu Diário da Jornada” e mude para o jogo. O aLogs abre o Diário da Jornada, lê Escritos, Paisagens e Curiosidade e marca cada página que encontrou.",
      "**Último golpe na Interligação:** o aLogs lê quem deu o último golpe e envia-o com a sua partida. As classificações mostram-no ao lado desse jogador. Numa partida com dois chefes, podem ser dois jogadores."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**“Os meus Aniimo” chama-se agora “As minhas coleções”** e tem separadores no topo: Formações de batalha, Registro Anii, Diário da Jornada e Equipas do simulador.",
      "**Chefes no mundo aberto:** quando o aLogs não ouve o som da derrota do chefe, calcula agora o fim do combate com mais meio segundo de precisão."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**A imagem dos Dados de batalha** mostra o carimbo «Último golpe» por inteiro. Antes, a parte de cima ficava cortada."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**Modo de diagnóstico dos plug-ins** (Definições gerais › Desempenho › Diagnóstico): ligado, «Comunicar um problema» envia também os registos e definições dos plug-ins da AniiLogs e algumas imagens do que viram, para se poder encontrar um problema de um plug-in. No início está desligado. O registo do Sanctum Helper seguia antes com todas as comunicações; agora só segue com este modo ligado."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**As habilidades são lidas pelo nome.** Até agora, o aLogs guiava-se pelas imagens, e alguns Aniimo têm duas habilidades parecidas: uma delas ficava vazia no Criador de equipa. (Em chinês, japonês, coreano e tailandês, decidem a imagem e o símbolo do elemento por baixo dela.)",
      "**«Os meus Aniimo» e o Criador de equipa dizem o mesmo** sobre o que ainda não foi lido, a atualização das suas formações volta a abrir esses Aniimo, e um que não seja «Perfeito» já não conta como não lido.",
      "**Dois Aniimo iguais ficam ambos na lista,** mesmo com CP quase iguais. Até agora, o último a ser visto podia tomar o lugar do outro."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Novidades",
     "items": [
      "**As suas formações de batalha preenchem sozinhas o Criador de equipa:** em Os meus Aniimo, prima «Percorrer as minhas formações de batalha» e mude para o jogo. O aLogs abre as suas formações uma a uma e clica em cada Aniimo, e assim o Criador de equipa do AniiLogs pode importar todas as suas builds. No fim, a formação que tinha antes volta a estar posicionada. Depois disso, o botão diz «Atualizar as minhas formações de batalha» e só abre aquelas em que um Aniimo ou a sua CP mudou. Usa o seu rato e para assim que o mover."
     ]
    },
    {
     "heading": "Melhorias",
     "items": [
      "**Qualquer Aniimo do seu armazenamento também pode entrar:** escolha-o no jogo e abra o primeiro separador (atributos) e o segundo separador (habilidades), por qualquer ordem. O aLogs adiciona-o, ou atualiza-o se entretanto o treinou ou lhe trocou uma habilidade ou o item transportado.",
      "**Noutro PC,** o aLogs vai buscar as suas formações de batalha e os seus Aniimo à sua conta e continua a partir daí. Antes, a primeira lista de um PC novo substituía a outra.",
      "**Os botões de Os meus Aniimo que usam o seu rato** só funcionam com o jogo aberto.",
      "**Cintilante depende do tipo:** o aLogs marca Cintilante na sua lista de verificação assim que conhece um dos tipos do Aniimo. Uma imagem do Registro Anii só revela o Deslumbrante e o Sombrio; “Percorrer os meus Registros Anii” lê todos os tipos. As linhas em “Imagens do Registro Anii” agora também os contam."
     ]
    },
    {
     "heading": "Correções",
     "items": [
      "**Interligação com o jogo noutra língua que não o inglês:** os aliados de IA já não contam como jogadores. Antes, uma partida a solo aparecia entre as equipas de quatro."
     ]
    }
   ]
  },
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
  }
 ],
 "ru-RU": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Дневник путешествий отмечает ваш список:** откройте «Мои коллекции» › «Дневник путешествий», нажмите «Просмотреть мой Дневник путешествий» и переключитесь в игру. aLogs откроет Дневник, прочитает разделы «Записи», «Пейзажи» и «Любопытная вещица» и отметит каждую найденную вами страницу.",
      "**Последний удар в Командном бою:** aLogs считывает, кто нанес последний удар, и отправляет это вместе с вашим забегом. В таблицах лидеров это видно рядом с игроком. В забеге с двумя боссами таких игроков может быть двое."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**«Мои Анимо» теперь называются «Мои коллекции»,** и вверху есть вкладки: «Боевые составы», «Анилог», «Дневник путешествий» и «Команды симулятора».",
      "**Боссы в открытом мире:** если aLogs не услышал звук убийства босса, конец боя теперь вычисляется на полсекунды точнее."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**На снимке «О бое»** отметка «Последний удар» видна целиком. Раньше ее верх был обрезан."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Режим диагностики плагинов** (Общие настройки › Производительность › Диагностика): когда он включен, «Сообщить о проблеме» отправляет и логи и настройки плагинов AniiLogs и несколько изображений того, что они видели, чтобы проблему с плагином можно было найти. Сначала он выключен. Раньше лог Sanctum Helper отправлялся с каждым отчетом, теперь только при включенном режиме."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Навыки читаются по названиям.** Раньше aLogs смотрел на картинки, а у некоторых Анимо есть два похожих навыка: один из них оставался пустым в Сборщике команды. (На китайском, японском, корейском и тайском все решают картинка и знак стихии под ней.)",
      "**«Мои Анимо» и Сборщик команды говорят одно и то же** о том, что еще не прочитано, обновление боевых составов снова открывает этих Анимо, а Анимо без оценки «Идеально» больше не считается непрочитанным.",
      "**Два одинаковых Анимо остаются в списке оба,** даже если их CP почти равны. Раньше тот, на которого смотрели последним, мог занять место другого."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Новое",
     "items": [
      "**Ваши боевые составы сами попадают в Сборщик команды:** на странице «Мои Анимо» нажмите «Просмотреть мои боевые составы» и переключитесь на игру. aLogs по очереди откроет ваши составы и нажмёт на каждого Анимо в них, и Сборщик команды на AniiLogs сможет перенести все ваши сборки. В конце снова будет задействован состав, который был у вас до этого. После этого кнопка называется «Обновить мои боевые составы» и открывает только те составы, где изменился Анимо или его CP. aLogs управляет вашей мышью и остановится, как только вы ею двинете."
     ]
    },
    {
     "heading": "Улучшено",
     "items": [
      "**Туда может попасть и любой Анимо из хранилища:** выберите его в игре и откройте его первую вкладку (параметры) и вторую вкладку (навыки) в любом порядке. aLogs добавит его или обновит, если с тех пор вы его тренировали, сменили навык или артефакт.",
      "**На другом ПК** aLogs берёт ваши боевые составы и Анимо из вашего аккаунта и продолжает с этого места. Раньше первый список с нового ПК заменял прежний.",
      "**Кнопки на странице «Мои Анимо», которые управляют мышью,** работают, только пока игра открыта.",
      "**Искристость определяется типом:** aLogs отмечает искристого в вашем списке, как только знает хотя бы один его тип. По картинке из Анилога видны только сверкающая и теневая искристость, а кнопка «Просмотреть мои Анилоги» считывает все типы. Строки в разделе «Картинки из Анилога» теперь учитывают и их."
     ]
    },
    {
     "heading": "Исправлено",
     "items": [
      "**Командный бой, если игра не на английском:** ИИ-союзники больше не считаются игроками. Раньше одиночный забег стоял среди команд из четырёх человек."
     ]
    }
   ]
  },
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
  }
 ],
 "th-TH": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**บันทึกการเดินทางติ๊กรายการตรวจสอบให้คุณ:** ที่ “คอลเลกชันของฉัน” เปิด “บันทึกการเดินทาง” กด “ไล่ดูบันทึกการเดินทางของฉัน” แล้วสลับไปที่เกม aLogs จะเปิดบันทึกการเดินทาง อ่านงานเขียน ทิวทัศน์ และของโบราณ แล้วติ๊กทุกหน้าที่คุณพบแล้ว",
      "**โจมตีครั้งสุดท้ายในอินเตอร์ลิงก์:** aLogs จะอ่านว่าใครเป็นคนโจมตีครั้งสุดท้าย แล้วส่งไปพร้อมรอบของคุณ กระดานจัดอันดับจะแสดงไว้ข้างผู้เล่นคนนั้น ในรอบที่มีบอสสองตัวอาจมีผู้เล่นได้สองคน"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**“แอนีโมของฉัน” เปลี่ยนชื่อเป็น “คอลเลกชันของฉัน”** และมีแท็บด้านบน: ปาร์ตี้ต่อสู้ แอนีล็อก บันทึกการเดินทาง และทีมจำลองศึก",
      "**บอสในโลกภายนอก:** เมื่อ aLogs ไม่ได้ยินเสียงตอนกำจัดบอส จะคำนวณเวลาจบการต่อสู้ได้แม่นยำขึ้นครึ่งวินาที"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**ภาพข้อมูลการต่อสู้** แสดงตรา “โจมตีครั้งสุดท้าย” เต็มดวงแล้ว ก่อนหน้านี้ด้านบนถูกตัดออก"
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**โหมดวินิจฉัยสำหรับปลั๊กอิน** (การตั้งค่าทั่วไป › ประสิทธิภาพ › การวินิจฉัย): เมื่อเปิดไว้ “รายงานปัญหา” จะส่งล็อกและการตั้งค่าของปลั๊กอิน AniiLogs พร้อมภาพบางส่วนของสิ่งที่ปลั๊กอินเห็นไปด้วย เพื่อให้หาปัญหาของปลั๊กอินได้ ตอนแรกปิดไว้ เมื่อก่อนล็อกของ Sanctum Helper ไปกับทุกรายงาน ตอนนี้จะไปด้วยเฉพาะเมื่อเปิดโหมดนี้"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**อ่านสกิลจากชื่อ** เดิม aLogs ดูจากรูป แต่แอนีโมบางตัวมีสองสกิลที่หน้าตาคล้ายกัน ทำให้สกิลหนึ่งว่างอยู่ในหน้าจัดทีม (ในภาษาไทย จีน ญี่ปุ่น และเกาหลี จะดูจากรูปและเครื่องหมายธาตุที่อยู่ใต้รูป)",
      "**หน้า “แอนีโมของฉัน” กับหน้าจัดทีมแสดงตรงกัน** ว่ายังอ่านอะไรไม่ได้ การอัปเดตปาร์ตี้ต่อสู้จะเปิดตัวเหล่านั้นอีกครั้ง และตัวที่ไม่ใช่ระดับ “สมบูรณ์แบบ” จะไม่นับว่ายังไม่ได้อ่านอีกต่อไป",
      "**แอนีโมชนิดเดียวกันสองตัวจะอยู่ในรายการทั้งคู่** แม้ CP จะเกือบเท่ากัน ก่อนหน้านี้ตัวที่ดูล่าสุดอาจไปแทนที่อีกตัว"
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "ใหม่",
     "items": [
      "**ปาร์ตี้ต่อสู้ของคุณเข้าหน้าจัดทีมได้เอง:** ที่หน้าแอนีโมของฉัน กด \"ไล่ดูปาร์ตี้ต่อสู้ของฉัน\" แล้วสลับไปที่เกม aLogs จะเปิดปาร์ตี้ของคุณทีละปาร์ตี้และคลิกแอนีโมทุกตัวในนั้น แล้วหน้าจัดทีมบน AniiLogs ก็นำเข้าบิลด์ทั้งหมดของคุณได้ ตอนท้ายจะกลับไปใช้ปาร์ตี้เดิมของคุณ หลังจากนั้นปุ่มจะเปลี่ยนเป็น \"อัปเดตปาร์ตี้ต่อสู้ของฉัน\" และเปิดเฉพาะปาร์ตี้ที่แอนีโมหรือ CP เปลี่ยนไป aLogs จะใช้เมาส์ของคุณ และหยุดทันทีที่คุณขยับเมาส์"
     ]
    },
    {
     "heading": "ปรับปรุง",
     "items": [
      "**แอนีโมตัวไหนในที่เก็บก็เพิ่มได้เช่นกัน:** เลือกแอนีโมในเกม แล้วเปิดแท็บแรก (ค่าสถานะ) และแท็บที่สอง (สกิล) จะเปิดแท็บไหนก่อนก็ได้ aLogs จะเพิ่มให้ หรืออัปเดตให้ถ้าหลังจากนั้นคุณฝึกมัน หรือเปลี่ยนสกิลหรือไอเทมพกติดตัว",
      "**บนพีซีเครื่องอื่น** aLogs จะดึงปาร์ตี้ต่อสู้และแอนีโมของคุณจากบัญชีแล้วทำต่อจากนั้น ก่อนหน้านี้รายการแรกจากพีซีเครื่องใหม่จะเข้าไปแทนที่รายการเดิม",
      "**ปุ่มในหน้าแอนีโมของฉันที่ใช้เมาส์ของคุณ** ใช้ได้เฉพาะตอนที่เกมกำลังทำงาน",
      "**ส่องประกายดูจากประเภท:** aLogs จะติ๊กส่องประกายในรายการตรวจสอบของคุณทันทีที่รู้ประเภทใดประเภทหนึ่งของแอนีโมตัวนั้น ภาพแอนีล็อกบอกได้แค่ส่องประกายตระการตาและส่องประกายเงามืด ส่วนปุ่ม “ไล่ดูแอนีล็อกของฉัน” จะอ่านทุกประเภท แถวใน “ภาพแอนีล็อก” นับรวมส่วนนี้ด้วยแล้ว"
     ]
    },
    {
     "heading": "แก้ไข",
     "items": [
      "**อินเตอร์ลิงก์เมื่อเกมใช้ภาษาอื่นที่ไม่ใช่ภาษาอังกฤษ:** เพื่อนร่วมทีม AI จะไม่ถูกนับเป็นผู้เล่นอีกต่อไป ก่อนหน้านี้รอบที่เล่นคนเดียวไปแสดงอยู่ในกลุ่มทีมสี่คน"
     ]
    }
   ]
  },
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
  }
 ],
 "vi-VN": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Nhật Ký Hành Trình đánh dấu danh sách kiểm tra cho bạn:** trong “Bộ sưu tập của tôi”, mở “Nhật Ký Hành Trình”, nhấn “Xem qua Nhật Ký Hành Trình của tôi” rồi chuyển sang game. aLogs mở Nhật Ký Hành Trình, đọc Bài Viết, Phong Cảnh và Bảo Vật rồi đánh dấu mọi trang bạn đã tìm thấy.",
      "**Đòn Kết Liễu trong Liên Kết:** aLogs đọc xem ai tung đòn cuối và gửi kèm lượt chơi của bạn. Bảng xếp hạng hiển thị điều đó bên cạnh người chơi ấy. Trong lượt có hai trùm, có thể là hai người chơi."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**“Aniimo của tôi” nay là “Bộ sưu tập của tôi”** và có các thẻ ở trên cùng: Đội Hình Chiến Đấu, Toàn Thư Aniimo, Nhật Ký Hành Trình và Đội Mô Phỏng.",
      "**Trùm ngoài thế giới:** khi aLogs không nghe được âm thanh hạ trùm, thời điểm kết thúc trận nay được tính chính xác hơn nửa giây."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Ảnh Dữ Liệu Chiến Đấu** nay hiện trọn con dấu “Đòn Kết Liễu”. Trước đây phần trên bị cắt mất."
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Chế độ chẩn đoán cho plug-in** (Cài đặt chung › Hiệu năng › Chẩn đoán): khi bật, “Báo cáo sự cố” gửi cả nhật ký và cài đặt của các plug-in AniiLogs cùng vài hình ảnh những gì chúng thấy, để tìm được sự cố của plug-in. Ban đầu chế độ này tắt. Trước đây nhật ký của Sanctum Helper đi kèm mọi báo cáo; giờ chỉ đi kèm khi bật chế độ này."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Kỹ năng được đọc theo tên.** Trước đây aLogs dựa vào hình, mà một số Aniimo có hai kỹ năng trông giống nhau: một trong hai bị bỏ trống trong trang Xây dựng đội. (Với tiếng Trung, Nhật, Hàn và Thái, aLogs dựa vào hình và ký hiệu nguyên tố bên dưới.)",
      "**“Aniimo của tôi” và trang Xây dựng đội hiển thị giống nhau** về những gì chưa đọc được, việc cập nhật Đội Hình Chiến Đấu sẽ mở lại các Aniimo đó, và Aniimo không phải “Hoàn Hảo” không còn bị tính là chưa đọc.",
      "**Hai Aniimo giống nhau đều ở lại trong danh sách,** dù CP gần bằng nhau. Trước đây, con được xem sau cùng có thể chiếm chỗ của con kia."
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "Mới",
     "items": [
      "**Các Đội Hình Chiến Đấu tự vào trang Xây dựng đội:** ở Aniimo của tôi, nhấn \"Xem qua các Đội Hình Chiến Đấu của tôi\" rồi chuyển sang game. aLogs lần lượt mở các đội hình của bạn và nhấp vào từng Aniimo, nhờ đó trang Xây dựng đội trên AniiLogs có thể nhập mọi build của bạn. Cuối cùng, đội hình bạn dùng trước đó được triển khai lại. Sau đó, nút này ghi \"Cập nhật các Đội Hình Chiến Đấu của tôi\" và chỉ mở những đội hình có Aniimo hoặc CP thay đổi. aLogs dùng chuột của bạn và dừng ngay khi bạn di chuyển chuột."
     ]
    },
    {
     "heading": "Cải thiện",
     "items": [
      "**Aniimo nào trong kho cũng thêm được:** chọn nó trong game rồi mở thẻ đầu tiên (chỉ số) và thẻ thứ hai (kỹ năng), thứ tự nào cũng được. aLogs sẽ thêm nó, hoặc cập nhật nếu từ đó bạn đã huấn luyện nó, đổi kỹ năng hay hành trang.",
      "**Trên một PC khác,** aLogs lấy các Đội Hình Chiến Đấu và Aniimo của bạn từ tài khoản rồi tiếp tục từ đó. Trước đây, danh sách đầu tiên từ PC mới sẽ thay thế danh sách kia.",
      "**Các nút ở Aniimo của tôi có dùng chuột của bạn** chỉ hoạt động khi game đang chạy.",
      "**Lấp Lánh tính theo loại:** aLogs đánh dấu Lấp Lánh trong danh sách kiểm tra của bạn ngay khi biết một loại của Aniimo đó. Ảnh Toàn Thư Aniimo chỉ cho biết Chói Lóa và Tối Tăm; “Xem qua các Toàn Thư Aniimo của tôi” đọc mọi loại. Các dòng ở “Ảnh Toàn Thư Aniimo” nay cũng tính cả chúng."
     ]
    },
    {
     "heading": "Sửa lỗi",
     "items": [
      "**Liên Kết khi trò chơi dùng ngôn ngữ khác tiếng Anh:** đồng đội AI không còn bị tính là người chơi. Trước đây, một lượt chơi đơn lại nằm trong các đội bốn người."
     ]
    }
   ]
  },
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
  }
 ],
 "zh-CN": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**旅途札记自动勾选清单：** 在“我的收藏”中打开“旅途札记”，点击“逐一查看我的旅途札记”，然后切换到游戏。aLogs 会打开旅途札记，读取书文、绘景和奇物，并勾选你找到的每一页。",
      "**全息协战的“最后一击”：**aLogs 会读取是谁打出了最后一击，并随你的对局一起发送，排行榜会在该玩家旁边显示。在有两个 BOSS 的对局中，可能会有两名玩家。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**“我的伊莫”现在叫“我的收藏”，** 顶部有标签页：出战编队、宠物图鉴、旅途札记和训练队伍。",
      "**野外 BOSS：**没有听到 BOSS 击杀音效时，战斗结束时间的推算现在精确了半秒。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**战斗数据的图片**现在会完整显示“最后一击”印章，以前上半部分会被截掉。"
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**插件诊断模式**（常规设置 › 性能 › 诊断）：打开后，“报告问题”会一并发送 AniiLogs 插件的日志和设置，以及几张它们所见画面的图片，以便找出插件的问题。默认关闭。以前每份报告都带有 Sanctum Helper 的日志，现在只有打开此模式才会附带。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**改为按名称读取技能。**以前 aLogs 看的是图标，而有些伊莫有两个外观相似的技能，其中一个在队伍构建器中会是空的。（游戏语言为中文、日语、韩语和泰语时，看图标和它下方的属性标志。）",
      "**“我的伊莫”和队伍构建器对哪些内容尚未读取的显示一致了，**更新出战编队时会重新打开这些伊莫，不是最高评价的伊莫也不再算作未读取。",
      "**两只相同的伊莫都会留在列表中，**即使 CP 几乎相同。以前，最后查看的那只可能会取代另一只。"
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**出战编队自动填入队伍构建器：**在“我的伊莫”中点击“逐一查看我的出战编队”，然后切换到游戏。aLogs 会逐一打开你的编队并点击其中的每只伊莫，这样 AniiLogs 的队伍构建器就能导入你的所有配置。结束后会重新使用你原来的编队。之后按钮会变为“更新我的出战编队”，只打开伊莫或其 CP 有变化的编队。期间会使用你的鼠标，你一移动鼠标就会停止。"
     ]
    },
    {
     "heading": "改进",
     "items": [
      "**盒子里的任何伊莫也能加入：**在游戏中选择它，打开它的第一个标签页（属性）和第二个标签页（技能），先后顺序不限。aLogs 会添加它；如果之后你培养过它，或更换了技能或携带物，就会更新它。",
      "**在另一台电脑上，**aLogs 会从你的账号获取你的出战编队和伊莫，并从那里继续。以前，新电脑的第一份列表会取代另一份。",
      "**“我的伊莫”中会使用鼠标的按钮，**只有游戏运行时才能使用。",
      "**闪耀以类型为准：**只要知道伊莫的任一闪耀类型，aLogs 就会在你的清单上勾选闪耀。宠物图鉴图片只能看出炫之闪耀和影之闪耀；“逐一查看我的宠物图鉴”会读取所有类型。“宠物图鉴图片”中的各行现在也会计入这些。"
     ]
    },
    {
     "heading": "修复",
     "items": [
      "**游戏语言不是英语时的全息协战：**AI队友不再算作玩家。以前单人对局会被列为四人队伍。"
     ]
    }
   ]
  },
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
  }
 ],
 "zh-TW": [
  {
   "version": "0.1.55",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**旅途札記自動勾選檢查清單：** 在「我的收藏」中開啟「旅途札記」，點擊「逐一查看我的旅途札記」，然後切換到遊戲。aLogs 會開啟旅途札記，讀取書文、繪景和奇物，並勾選你找到的每一頁。",
      "**全像協戰的「終結一擊」：**aLogs 會讀取是誰打出了最後一擊，並隨你的對局一起送出，排行榜會在該玩家旁邊顯示。在有兩個 BOSS 的對局中，可能會有兩名玩家。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**「我的伊莫」現在叫「我的收藏」，** 頂部有分頁：出戰隊伍、伊莫圖鑑、旅途札記和訓練隊伍。",
      "**大世界的 BOSS：**沒有聽到 BOSS 擊殺音效時，戰鬥結束時間的推算現在精確了半秒。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**戰鬥資訊的圖片**現在會完整顯示「終結一擊」印章，以前上半部分會被截掉。"
     ]
    }
   ]
  },
  {
   "version": "0.1.54",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**外掛診斷模式**（一般設定 › 效能 › 診斷）：開啟後，「回報問題」會一併送出 AniiLogs 外掛的記錄檔和設定，以及幾張它們所見畫面的圖片，以便找出外掛的問題。預設為關閉。以前每份回報都附有 Sanctum Helper 的記錄檔，現在只有開啟此模式才會附上。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**改為依名稱讀取技能。**以前 aLogs 看的是圖示，而有些伊莫有兩個外觀相似的技能，其中一個在隊伍建立器中會是空的。（遊戲語言為中文、日文、韓文和泰文時，看圖示和它下方的屬性標誌。）",
      "**「我的伊莫」和隊伍建立器對哪些內容尚未讀取的顯示一致了，**更新出戰隊伍時會重新開啟這些伊莫，不是最高評價的伊莫也不再算作未讀取。",
      "**兩隻相同的伊莫都會留在清單中，**即使 CP 幾乎相同。以前，最後查看的那隻可能會取代另一隻。"
     ]
    }
   ]
  },
  {
   "version": "0.1.53",
   "intro": "",
   "sections": [
    {
     "heading": "新增",
     "items": [
      "**出戰隊伍自動填入隊伍建立器：**在「我的伊莫」中點擊「逐一查看我的出戰隊伍」，然後切換到遊戲。aLogs 會逐一開啟你的隊伍並點擊其中的每隻伊莫，這樣 AniiLogs 的隊伍建立器就能匯入你的所有配置。結束後會重新使用你原來的隊伍。之後按鈕會變為「更新我的出戰隊伍」，只開啟伊莫或其 CP 有變化的隊伍。期間會使用你的滑鼠，你一移動滑鼠就會停止。"
     ]
    },
    {
     "heading": "改進",
     "items": [
      "**盒子裡的任何伊莫也能加入：**在遊戲中選擇它，開啟它的第一個分頁（屬性）和第二個分頁（技能），先後順序不限。aLogs 會加入它；如果之後你培養過它，或更換了技能或攜帶物，就會更新它。",
      "**在另一台電腦上，**aLogs 會從你的帳號取得你的出戰隊伍和伊莫，並從那裡繼續。以前，新電腦的第一份清單會取代另一份。",
      "**「我的伊莫」中會使用滑鼠的按鈕，**只有遊戲執行時才能使用。",
      "**閃耀以類型為準：**只要知道伊莫的任一閃耀類型，aLogs 就會在你的檢查清單上勾選閃耀。伊莫圖鑑圖片只能看出炫之閃耀和影之閃耀；「逐一查看我的伊莫圖鑑」會讀取所有類型。「伊莫圖鑑圖片」中的各行現在也會計入這些。"
     ]
    },
    {
     "heading": "修正",
     "items": [
      "**遊戲語言不是英語時的全像協戰：**AI隊友不再算作玩家。以前單人對局會被列為四人隊伍。"
     ]
    }
   ]
  },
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
  }
 ]
};
