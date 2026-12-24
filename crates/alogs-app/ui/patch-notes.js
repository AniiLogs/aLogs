// Generated from CHANGELOG.md by `cargo xtask notes` - edit the changelog, not this file.
window.PATCH_NOTES = [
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
 },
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
 }
];
// The same notes in aLogs' other languages (app/changelog/<language>.md), where translated.
window.PATCH_NOTES_I18N = {
 "de-DE": [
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
  },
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
  }
 ],
 "es-ES": [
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
  },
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
  }
 ],
 "fr-FR": [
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
  },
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
  }
 ],
 "id-ID": [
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
  },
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
  }
 ],
 "ja": [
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
  },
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
  }
 ],
 "ko": [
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
  },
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
  }
 ],
 "pt-PT": [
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
  },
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
  }
 ],
 "ru-RU": [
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
  },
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
  }
 ],
 "th-TH": [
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
  },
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
  }
 ],
 "vi-VN": [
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
  },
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
  }
 ],
 "zh-CN": [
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
  },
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
  }
 ],
 "zh-TW": [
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
  },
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
  }
 ]
};
