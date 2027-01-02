<!-- src: 39091ec87721 -->
# Dateien und Dokumente

<!-- src: c486e5c1ee07 -->
## Startseite

<!-- src: c956aeedb776 -->
Beim Start von Skraft erscheint die Startseite. Hier können Sie “Neues Dokument”, “Datei öffnen”
oder “STEP- oder SKP-Datei importieren” wählen. Außerdem sind unter “Zuletzt benutzte Dateien” die
letzten Dateien aufgelistet. Um zur Startseite zurückzukehren, oben links in der Titelleiste das
Skraft-Logo anklicken oder in der [“Befehlspalette”](palette.md) “Startseite” wählen.

<!-- src: 409cde4e85ba -->
![Die Startseite](../images/de/files-01-start.png)

<!-- src: 6664e27b510b -->
## Menü “Datei”

<!-- src: ec068d16be2e -->
![Das Menü “Datei”](../images/de/files-02-menu.png)

<!-- src: d5c399a380bb -->
- “Neu” öffnet ein leeres Dokument in einem neuen Tab.
- “Öffnen” öffnet eine Skraft-Datei (`.skraft`) oder die Skraft-Dateien in einem `.zip`-Archiv. Ein
  Modell, das aus einem Archiv geöffnet wurde, hat noch keine eigene Datei. “Speichern” fragt deshalb,
  wo es gespeichert werden soll.
- “Importieren” öffnet eine STEP-Datei, ein Format, das CAD-Programme lesen, oder eine
  SketchUp-Datei (`.skp`) mit ihren Modulen. Was in SketchUp direkt oder über seinen Tag
  ausgeblendet ist, ist auch in Skraft zunächst ausgeblendet. Es lässt sich im “Navigator”
  einblenden (siehe [Die Ansicht](view.md)). Solange es ausgeblendet ist, wird es in der
  “Stückliste” nicht mitgezählt. Übermaße, die Anzahl der Lagen und die Einstellung “Symmetrisch”,
  die ein Teil in OpenCutList erhalten hat, werden übernommen. Wie in OpenCutList wird das größte
  Maß eines Teils zu seiner Länge und das kleinste zu seiner Dicke, außer wenn seine Achsen dort
  gesperrt sind. Mit “Neu ausrichten” lässt sich das danach ändern.
- “Speichern” und “Speichern unter” speichern das Dokument in einer `.skraft`-Datei. Manche Websites,
  darunter GitHub, lehnen diese Dateiendung ab. Um dort ein Modell anzuhängen, komprimieren Sie seine
  Datei zuerst im Finder oder im Datei-Explorer zu einer `.zip`-Datei.
- “Tab schließen” schließt das Dokument. Enthält es nicht gespeicherte Änderungen, bietet Skraft an,
  sie zu speichern.
- “Über Skraft” zeigt die Version und die Lizenz an, “Benutzerhandbuch” öffnet dieses Handbuch.
- “Beenden” schließt Skraft.

<!-- src: 06da0df1953d -->
Das Menü listet außerdem die zuletzt geöffneten Dateien auf. Ein Klick öffnet sie wieder.

<!-- src: f555d6d5c280 -->
Die Tastenkürzel der Befehle (⌘ auf dem Mac, sonst Strg):

<!-- src: d9c4304d30b8 -->
| Befehl | Tastenkürzel |
|---|---|
| “Neu” | ⌘N oder ⌘T |
| “Öffnen” | ⌘O |
| “Importieren” | ⌘I |
| “Exportieren” | ⌘E |
| “Speichern” | ⌘S |
| “Speichern unter” | ⇧⌘S |
| “Tab schließen” | ⌘W |

<!-- src: 7da33bfa7958 -->
## Automatische Sicherung

<!-- src: 0505b1b61304 -->
Skraft sichert geänderte Dokumente automatisch wenige Sekunden nach jeder Änderung. Diese Sicherung
ist von der Datei des Dokuments getrennt, in die nur “Speichern” schreibt. Es kann vorkommen, dass
Skraft geschlossen wird, bevor die Dokumente gespeichert sind, etwa weil ein Fehler aufgetreten ist,
der Computer ausgeschaltet oder der Browsertab geschlossen wurde. Dann erscheint beim nächsten Start
der Dialog “Nicht gespeicherte Arbeit wiederherstellen”. Er listet die Dokumente mit dem Zeitpunkt
ihrer letzten Sicherung auf.

<!-- src: b834c26cbdc3 -->
- “Wiederherstellen” öffnet die Dokumente mit ihren nicht gespeicherten Änderungen. Danach müssen
  sie noch gespeichert werden.
- “Ignorieren” verwirft sie.
- Bei einem Klick neben den Dialog fragt Skraft beim nächsten Start erneut.

<!-- src: c5d00f13308f -->
Nach einem Absturz nennt der Dialog auch die Ursache. “Fehler melden” kopiert den Fehlerbericht und
öffnet auf GitHub eine vorausgefüllte Meldung, die Sie selbst ergänzen und absenden. Dafür ist ein
GitHub-Konto erforderlich. Die Meldung ist öffentlich. Ihr Name und die Namen Ihrer Dateien werden
aus dem Bericht entfernt, lesen Sie ihn vor dem Absenden aber trotzdem noch einmal durch. Die
letzten Sekunden der Arbeit vor dem Absturz können fehlen.

<!-- src: 546e3a1bbf9c -->
## Exportieren

<!-- src: f5f8c0a62d08 -->
“Exportieren” speichert das Modell oder einen Teil davon für ein anderes Programm: als STEP mit den
exakten Volumenkörpern, als SKP für SketchUp oder als STL oder 3MF für den 3D-Druck. Bei SKP, STL
und 3MF werden gekrümmte Flächen in Facetten zerlegt. Wie fein sie sind, legt “Facetten” fest.

<!-- src: fb2e95bf3f2f -->
Für den 3D-Druck ist 3MF das vollständigste Format. Jedes Teil ist darin ein eigenes Objekt an
seinem Platz und mit seiner Farbe, das sich im Slicer (der Software zur Druckvorbereitung) einzeln
verschieben und ausrichten lässt. Die Maße sind in Millimetern angegeben. STL fasst alles in einem
einzigen Netz ohne Farbe zusammen, dessen Maße die Slicer als Millimeter lesen.

<!-- src: b1a30f26908f -->
Beim Öffnen zeigt der Dialog das Format des letzten Exports. Im Menü “Voreinstellungen” lassen sich
Formate unter einem Namen speichern, zum Beispiel "STL für den Drucker" oder "SKP für den Kunden",
und mit einem Klick wieder übernehmen. Dort befindet sich auch “Meine Standardwerte”.

<!-- src: e74644913a1e -->
![Der Dialog “Exportieren”](../images/de/files-03-export.png)

<!-- src: 5d555dcfa23e -->
## Tabs

<!-- src: f645ff25ecae -->
Jedes geöffnete Dokument hat in der Titelleiste einen eigenen Tab. Ein Punkt hinter dem Namen weist
auf nicht gespeicherte Änderungen hin. `+` öffnet ein neues Dokument. “Nächster Tab” und “Vorheriger
Tab” wechseln zwischen den Dokumenten. Die Tastenkürzel dafür sind Strg+Tab und Strg+Umschalt+Tab,
auch auf dem Mac.

<!-- src: 822e41c0accd -->
![Zwei geöffnete Dokumente](../images/de/files-04-tabs.png)

<!-- src: b25f423d967d -->
“Nach Updates suchen” zeigt an, ob eine neuere Version verfügbar ist.
