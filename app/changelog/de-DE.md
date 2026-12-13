# aLogs — Patchnotes (Deutsch)

## 0.1.40

### Neu
- **aLogs in deiner Sprache:** die App, alles, was sie über dem Spiel zeigt, die Karten und Hinweise von Sanctum Helper, das Tray, die Update-Fenster, das Installationsprogramm und diese Patchnotes, in allen 13 Sprachen des Spiels. **Sprache des Spiels verwenden** (Allgemeine Einstellungen › Allgemein, standardmäßig an) folgt der Sprache, die du in Aniimo gewählt hast, und wechselt mit, wenn du sie dort änderst. Schalte es aus, um selbst eine Sprache zu wählen; wenn du angemeldet bist, ist das die Sprache deines AniiLogs-Kontos, dieselbe wie auf der Website, sodass eine Änderung an einer Stelle beide ändert. Die Namen aus dem Spiel stehen im Wortlaut des Spiels in dieser Sprache.
- **Die Bildschirme des Spiels werden in jeder Sprache gelesen:** Ist Aniimo auf eine seiner 13 Sprachen eingestellt, liest aLogs jetzt seine Bildschirme (Bossleiste, Ergebnisbildschirme, Kampfdaten, Holo-Kampfsimulation, Eierraub, dein Profil) in dieser Sprache, mit den eigenen Worten des Spiels, sodass deine Durchläufe aufgezeichnet und gesendet werden, egal in welcher Sprache du spielst. Nichts zu installieren: Wo Windows keine Texterkennung für die Sprache hat (Thai, oder Chinesisch, Japanisch, Koreanisch und Russisch ohne ihre Windows-OCR), liest aLogs sie mit seiner eigenen eingebauten Texterkennung. Spielernamen werden jetzt auch in chinesischen, japanischen und thailändischen Schriftzeichen gelesen.
- **Wenn das Spiel als Administrator läuft,** sagen das Dashboard und die Sanctum-Helper-Seite das: Windows lässt dann die Haltetaste und Controllertaste von Sanctum Helper und die automatischen Eingaben von aLogs nicht an das Spiel heran. Starte das Spiel normal oder drücke **aLogs an das Spiel heranlassen**: Nach einer Administratoranfrage von Windows laufen das Meter und Sanctum Helper als Administrator, bis das Spiel geschlossen wird (das aLogs-Fenster nie).
- **Allgemeine Einstellungen › Konto:** dein AniiLogs-Konto an einem Ort: An- und Abmelden, dein verknüpfter Charakter, wer dein Profil sehen kann (Öffentlich, Individuell oder Privat), unter welchem Namen dich die Website zeigt, wer „Meine Durchläufe“ sehen kann, ob man dich über deinen Anzeigenamen oder in Suchmaschinen findet, und „Meinen Online-Status zeigen“. Alles wird bei deinem Konto gespeichert, sodass „Profil bearbeiten“ auf der Website und aLogs immer übereinstimmen. (Bisher unter Bestenlisten › Konto und nur auf der Website.)
- **Beta Menu › Formulas** (Tester): die Prüfungen des Formel-Guides, die noch im Spiel getestet werden müssen, je eine Karte: welche Fähigkeit welches Aniimo den Effekt auslöst, was du ausprobieren sollst, dazu ein Antwort- und ein Kommentarfeld. Die Antworten aller erscheinen sofort, so siehst du, was noch zu testen ist.
- **Plug-ins von anderen:** aLogs kann jetzt Plug-ins installieren, die außerhalb von aLogs entstanden sind, sobald AniiLogs sie geprüft und signiert hat. Jedes bekommt einen eigenen Platz in der Seitenleiste mit eigenem Schalter und eigener Seite, und wenn eine neuere freigegebene Version da ist, steht **Update verfügbar** unter seinem Namen: Ein Klick installiert es, ohne aLogs neu zu starten. Allgemeine Einstellungen › Plug-ins listet sie auf. Sanctum Helper ist das erste: Seine Updates, auch neue Sanctum-Karten, können jetzt eigenständig kommen, zwischen den aLogs-Updates.
- **Entwicklermodus für Plug-in-Macher:** Starte aLogs mit `--dev-plugins`, um zusätzlich dein eigenes unsigniertes Plug-in aus `%LOCALAPPDATA%\aLogs\plugins-dev` laufen zu lassen. Ein Banner zeigt, dass er an ist, und nichts wird an die Bestenlisten gesendet, bis aLogs wieder normal startet.
- **Sanctum Helper aktualisiert sich selbst:** Es kommt jetzt aus seinen eigenen Releases (github.com/AniiLogs/SanctumHelper) und liegt wie jedes Plug-in im Plug-in-Ordner von aLogs. Hat AniiLogs ein neues Release freigegeben, steht **Update verfügbar** unter seinem Namen.
- **Der Entwicklermodus bringt Allgemeine Einstellungen › Plug-ins:** Mit `--dev-plugins` öffnest du den Plug-in-Ordner und schaltest jedes Plug-in ganz ab (kein Platz in der Seitenleiste, nichts über dem Spiel), bis du es wieder einschaltest.
- **Freigegebene Plug-ins selbst installieren:** Allgemeine Einstellungen › Plug-ins listet die Plug-ins, die AniiLogs freigegeben hat. **Installieren** fügt eines mit einem Klick hinzu; es bekommt einen eigenen Platz in der Seitenleiste und aktualisiert sich genauso. (Der Entwicklermodus bringt weiterhin den Plug-in-Ordner und die Schalter, die ein Plug-in ganz abschalten.)
- **Freigegebene Plug-ins aktualisieren sich, sobald ihre Macher ein Release veröffentlichen:** AniiLogs gibt ein Plug-in einmal frei, und jedes neue Release in seinem eigenen Repository zeigt **Update verfügbar** unter seinem Namen, geprüft gegen GitHubs eigenen Fingerabdruck der Datei. Eine Version, die AniiLogs zurückzieht, läuft bis zur nächsten nicht mehr.
- **Plug-in-Updates erscheinen nach etwa 15 Minuten:** aLogs sieht alle 15 Minuten nach, auch minimiert oder im Infobereich, und immer wenn du Allgemeine Einstellungen › Plug-ins oder die Seite eines Plug-ins öffnest.
- **Die Version jedes Plug-ins auf einen Blick:** Sie steht unter dem Namen des Plug-ins in der Seitenleiste („v1.0.2“). Gibt es ein Update, steht dort stattdessen der Update-Hinweis.
- **Die Version von aLogs neben seinem Namen in der Seitenleiste:** „v0.1.40“, in einer Beta mit der Beta-Nummer in Bernstein („v0.1.40 B14“).
- **Info › Nach Updates suchen prüft auch jedes Plug-in,** sodass das Update eines Plug-ins gleichzeitig mit dem von aLogs unter seinem Namen erscheint.
- **Aniimo Outings, ein neues Plug-in, kommt mit aLogs und ist eingeschaltet:** Es liest den Belohnungsbildschirm, wenn deine Aniimo von einem Ausflug zurückkommen, und sendet, was sie mitgebracht haben, für Beute-Tabellen an AniiLogs. Es hat keinen Platz in der Seitenleiste: Willst du es nicht, schalte es unter Allgemeine Einstellungen › Plug-ins aus; es bleibt aus.

### Verbessert
- **Bereit für Aniimos Season-2-Update (10. Dez.):** die neuen und geänderten Bosse sind dem Meter und den Ranglisten bekannt, die Interlink-Wochen reichen bis zum 18. Januar, und Sanctum Helper hat Karten für die neuen Sanctum-Layouts.
- **Ein Tipp für sofortige Sanctum-Karten:** Ist im Spiel Einstellungen › Anzeige › Globale Beleuchtung (Statisch) aus, schlägt die Sanctum-Helper-Seite vor, sie einzuschalten. Das Spiel sagt dann, welches Sanctum es lädt, und Sanctum Helper zeigt dessen Karte sofort, statt zu warten, bis es deine Minikarte erkennt.
- **Sanctum Helper unterscheidet ähnliche Sanctums sicherer:** Wo zwei Layouts auf deiner Minikarte gleich aussehen, vergleicht es die Stellen, an denen sich ihre Karten unterscheiden, und wartet, statt zu raten, solange noch zwei zu dem passen, was du erkundet hast.
- **„Problem melden“ sendet die Zeilen, in denen das Spiel seine Gebiete lädt,** aus seinem Log mit, damit ein falsch erkanntes Sanctum mit dem verglichen werden kann, was das Spiel geladen hat.
- **Deine Steuerung kommt zurück, sobald aLogs den Bildschirm erfasst hat:** In Eierraub, Interlink und der Holo-Kampfsimulation hält aLogs deine Steuerung nur, bis der Bildschirm gelesen ist und seine Screenshots aufgenommen sind; gesendet wird im Hintergrund. Auf dem Rang-Bildschirm von Eierraub kommt sie nach höchstens 15 s zurück, und der Bildschirm wird trotzdem gelesen und gesendet.
- **Alles, was aLogs zeigt, ist jetzt in deiner Sprache,** auch die Meldungen des AniiLogs-Servers (Anmeldung, Profilfotos, „Problem melden“, die Bestenlisten-Zeile in der Übersicht), die Kartenbeschriftungen, der Kompass und die Tastennamen von Sanctum Helper, die Beschreibungen der Plug-ins und das Sprachfenster des Installationsprogramms.
- **Auf dem Stand des Spiel-Updates vom 11. Dez. (Build 4168523):** Die umbenannten Bosse (Alpha Thunderstorm Turbo, Alpha Jartillary) und die neuen Namen, die das Spiel hinzugefügt hat, sind in allen 13 Sprachen bekannt, sodass das Meter und die Bestenlisten sie so zeigen wie das Spiel.

### Behoben
- **Der Layout-Browser von Sanctum Helper zeigt jedes Layout auch bei geschlossenem Spiel:** ohne laufendes Aniimo zeigte er für jedes ein defektes Bild.
- **Europa-Server: Sanctum Helper erkennt deine Eierraub-Runden.** Der Europa-Server benennt seine Spielserver anders als Amerika und Asien-Pazifik, daher wusste aLogs dort nie, dass du in einem Match warst.
- **„Charakter verknüpfen“ funktioniert auch, wenn aLogs vor deiner Anmeldung im Spiel gestartet wurde,** und die App zeigt, wenn dein Profil gerade gelesen wird.
- **Eierraub-Matches senden wieder ihre Clips:** Seit dem Spiel-Update vom 11. Dez. schickten manche Meter keine Clips mit einem Eierraub-Match.
- **Plug-ins: „Jetzt prüfen“ lässt sich nach der ersten Prüfung wieder anklicken.**
- **Ein Plug-in-Update, während das Spiel als Administrator läuft, macht das Plug-in nicht mehr bis zu einem Neustart kaputt** (Sanctum Helper verlor seine Karte).
- **Holo-Kampfsimulation: Eine Belohnungstruhe neben dem Ausgangstor zu öffnen, hält deine Eingaben nicht mehr 8 Sekunden lang zurück.**
- **Holo-Kampfsimulation: Der Apparat-Bildschirm liest seit Season 2 wieder jeden Apparat** (er las nur einen Teil davon).
- **Holo-Kampfsimulation: Dein Controller erreicht das Spiel nicht mehr, während aLogs den Apparat-Bildschirm liest.**
- **Interlink-Durchläufe haben wieder ihr Team-Bild** (der Team-Bildschirm hat seit Staffel 2 einen neuen Titel).
- **Holo-Kampfsimulation: Ein verbesserter Kern-Apparat (Final) zählt wieder 3 Wahlen,** sodass jeder Apparat gelesen wird.

## 0.1.39

### Neu
- **Deine Einsätze von Unterstützer-Fähigkeiten werden gezählt:** aLogs zählt, wie oft du in einem Interlink-Kampf die Kernfähigkeiten deiner drei Unterstützer-Aniimo und deine Ultimate einsetzt, und sendet die Zahlen mit dem Durchlauf.
- **Player.log-Ordner öffnen:** eine Schaltfläche in der Übersicht, die den Ordner mit dem eigenen Log des Spiels öffnet.
- **Dein Ping, unter Allgemeine Einstellungen › Netzwerk:** aLogs misst alle paar Sekunden deinen Ping zum Server des Spiels, solange der Tab offen ist, und zeigt, wie lange das Spiel gebraucht hat, um sich mit dem eigenen Server jedes Bereichs zu verbinden (gemeinsame Welt, deine eigene Welt, Dungeons).
- **Dein Ping im Spiel (Netzwerk › Meinen Ping im Spiel zeigen, standardmäßig an):** unten links, so gezeichnet, wie das Spiel deine UID unten rechts zeichnet. Der Tab Netzwerk nennt außerdem die Serverregion und die Server, die angepingt werden.

### Verbessert
- **Durchläufe der Holo-Kampfsimulation zeigen, in welcher Form jedes Aniimo war,** gelesen von seiner Karte auf dem Sieg-Bildschirm.
- **Nur Durchläufe kommen in die Interlink-Bestenlisten:** dein Bestwert aus dem Menü des Spiels bleibt in deinem eigenen Punkteprotokoll und wird nur gesendet, wenn die Website für dein Konto Menüwerte zählt.
- **Schonender für deinen PC während eines Eierraub-Matches:** solange kein Bildschirm offen ist, schaut aLogs auf den oberen Rand des Spielbilds, wo eine Bossleiste und der Titel des Endbildschirms erscheinen, und liest diesen Titel ein paar Mal pro Sekunde. Früher kopierte es bei jedem Blick das ganze Fenster und las jedes Mal jedes Textfeld. Der Endbildschirm wird weiterhin in dem Moment festgehalten, in dem er erscheint, dann gelesen und gesendet.
- **Sanctum Helper schont deinen PC in einem Eierraub-Durchlauf:** es schaut 30-mal pro Sekunde auf die Minikarte (vorher 60) und zeichnet seine Karte bis zu 30-mal pro Sekunde (vorher 60), und herauszufinden, wo du bist, dauert je nach Karte ein Viertel bis etwas mehr als die Hälfte der früheren Zeit (weiterhin etwa 15-mal pro Sekunde). Der Pfeil, der Sichtkegel und die Karte bewegen sich in Schritten von 1/30 s.
- **Die Leistungsoption „Eckkarte beim Bewegen neu zeichnen“ ist weg:** sie änderte nichts, beide Auswahlmöglichkeiten zeichneten die Karte gleich.
- **Eierraub: Die Übersicht nennt ein Match, aus dem du herausgekommen bist, „extrahiert“,** das Wort des Spiels (vorher stand dort „entkommen“).

### Behoben
- **Das Sonderangebot des Anführers wird gelesen, auch während sich die Figuren hinter dem Team-Bildschirm bewegen,** und erneut gelesen, nachdem sich die Plätze geändert haben.
- **Eierraub-Beute ab einer Million wird gelesen (bis 999.999.999):** bei siebenstelliger Beute wurde die letzte Ziffer abgeschnitten, sodass das Match ohne seine Beute gesendet wurde und nicht in der Beute-Bestenliste erschien.
- **Holo-Kampfsimulation: Das MVP fehlt nie mehr im Team,** auch wenn ein anderes Aniimo ihm sehr ähnlich sieht: Die MVP-Karte wird mit dem Team aus dem Bildschirm Trainingsdetails abgeglichen.
