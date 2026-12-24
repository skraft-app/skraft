<!-- src: 39091ec87721 -->
# Dateien und Dokumente

<!-- src: c486e5c1ee07 -->
## Die Startseite

<!-- src: c956aeedb776 -->
Beim Start bietet die Startseite “Neues Dokument”, “Datei öffnen” und
“STEP- oder SKP-Datei importieren” an und listet “Zuletzt benutzte Dateien” auf. Zurück zu ihr
führt ein Klick auf das Skraft-Logo, oben links in der Titelleiste, oder “Startseite” in der
[“Befehlspalette”](palette.md).

<!-- src: 409cde4e85ba -->
![Die Startseite](../images/de/files-01-start.png)

<!-- src: 6664e27b510b -->
## Das Menü “Datei”

<!-- src: ec068d16be2e -->
![Das Menü “Datei”](../images/de/files-02-menu.png)

<!-- src: 0b80b4b83e8e -->
- “Neu” öffnet ein leeres Dokument in einem neuen Tab.
- “Öffnen” öffnet eine Skraft-Datei (`.skraft`).
- “Importieren” öffnet eine STEP-Datei, wie CAD-Programme sie lesen, oder eine SketchUp-Datei
  (`.skp`) mit ihren Modulen. Was in SketchUp ausgeblendet ist, direkt oder über seinen Tag, kommt
  ausgeblendet an: Es lässt sich im “Navigator” einblenden ([Die Ansicht](view.md)) und zählt
  nicht in der “Stückliste”, solange es ausgeblendet bleibt.
- “Speichern” und “Speichern unter” schreiben das Dokument in eine `.skraft`-Datei.
- “Tab schließen” schließt das Dokument; hat es nicht gespeicherte Änderungen, bietet Skraft an,
  sie zu speichern.
- “Über Skraft” nennt die Version und die Lizenz, und “Benutzerhandbuch” öffnet dieses Handbuch.
- “Beenden” schließt Skraft.

<!-- src: 06da0df1953d -->
Das Menü listet auch die zuletzt geöffneten Dateien auf, die sich mit einem Klick wieder öffnen
lassen.

<!-- src: f555d6d5c280 -->
Ihre Tastenkürzel (⌘ auf dem Mac, sonst Strg):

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
## Die automatische Sicherung

<!-- src: 0505b1b61304 -->
Skraft sichert geänderte Dokumente von selbst, wenige Sekunden nach jeder Änderung, und zwar
getrennt: In die Datei des Dokuments schreibt nur “Speichern”. Wird Skraft geschlossen, ohne dass
diese Dokumente gespeichert sind — ein Abbruch durch einen Fehler, der Computer ausgeschaltet, der
Tab des Browsers geschlossen —, bietet es sie beim nächsten Start unter
“Nicht gespeicherte Arbeit wiederherstellen” an: die Liste der Dokumente und den Zeitpunkt ihrer
letzten Sicherung.

<!-- src: b834c26cbdc3 -->
- “Wiederherstellen” öffnet sie wieder, mit ihren nicht gespeicherten Änderungen, die danach zu
  speichern sind.
- “Ignorieren” verwirft sie.
- Ein Klick neben den Dialog verschiebt die Frage auf den nächsten Start.

<!-- src: c5d00f13308f -->
Nach einem Abbruch durch einen Fehler nennt der Dialog dessen Ursache, und “Fehler melden” kopiert
den Bericht dazu und öffnet eine vorausgefüllte Meldung auf GitHub, die Sie selbst ergänzen und
absenden (ein GitHub-Konto ist erforderlich). Diese Meldung ist öffentlich: Ihr Name und die Namen
Ihrer Dateien werden aus dem Bericht entfernt, lesen Sie ihn vor dem Absenden aber noch einmal
durch. Die allerletzten Sekunden der Arbeit vor dem Abbruch können fehlen.

<!-- src: 546e3a1bbf9c -->
## Exportieren

<!-- src: f5f8c0a62d08 -->
“Exportieren” schreibt das Modell oder einen Teil davon für ein anderes Programm: als STEP, mit den
exakten Volumenkörpern; als SKP für SketchUp; als STL oder 3MF für den 3D-Druck. Die drei letzten
zerlegen gekrümmte Flächen in Facetten, je nach “Facetten” mehr oder weniger fein.

<!-- src: fb2e95bf3f2f -->
Für den 3D-Druck ist 3MF am vollständigsten: Jedes Teil ist darin ein Objekt an seinem Platz, mit
seiner Farbe, das die Druckvorbereitung (der Slicer) einzeln verschiebt oder ausrichtet; die Maße
sind in Millimetern angegeben. STL fasst alles in einem einzigen Netz ohne Farbe zusammen; die
Slicer lesen es in Millimetern.

<!-- src: b1a30f26908f -->
Der Dialog öffnet sich wieder mit dem Format des letzten Exports. Das Menü “Voreinstellungen”
bewahrt benannte Formate auf ("STL für den Drucker", "SKP für den Kunden"), die sich mit einem
Klick übernehmen lassen, und “Meine Standardwerte”.

<!-- src: e74644913a1e -->
![Der Dialog “Exportieren”](../images/de/files-03-export.png)

<!-- src: 5d555dcfa23e -->
## Die Tabs

<!-- src: f645ff25ecae -->
Jedes geöffnete Dokument hat seinen Tab in der Titelleiste; ein Punkt hinter dem Namen weist auf
nicht gespeicherte Änderungen hin. Das `+` öffnet ein neues Dokument. “Nächster Tab” und
“Vorheriger Tab” wechseln vom einen zum anderen, auf der Tastatur Strg+Tab und Strg+Umschalt+Tab,
auch auf dem Mac.

<!-- src: 822e41c0accd -->
![Zwei geöffnete Dokumente](../images/de/files-04-tabs.png)

<!-- src: b25f423d967d -->
“Nach Updates suchen” zeigt, ob eine neuere Version erschienen ist.
