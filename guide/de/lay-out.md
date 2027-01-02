<!-- src: 6f79c05f89b7 -->
# Zeichnung erstellen

<!-- src: a75c6be4b86d -->
Das Blattsymbol in der Titelleiste der Liste bereitet ein Blatt mit den Teilen der Liste vor. Die
Schaltfläche “Zeichnung erstellen” einer Gruppe, neben ihrem “Schnittplan”, berücksichtigt nur diese
Gruppe.

<!-- src: e159aef22085 -->
![Die Einstellungen der Zeichnung](../images/de/layout-01-box.png)

<!-- src: d043faf88805 -->
- “Teile”: “Das ganze Modell”, die angezeigten Teile oder die markierten Teile. Diese Wahl erscheint
  nur, wenn die Liste nicht alle Teile zeigt oder wenn Teile markiert sind.
- “Ansichten”: “Isometrisch”, “Drei Ansichten” oder “Drei Ansichten und isometrisch”.
- “Maße”, bei drei Ansichten: “Gesamtmaße”, “Gesamtmaße und Bearbeitungen” (siehe
  [Bearbeitungen bemaßen](dimension-machinings.md)) oder “Keine”. Die isometrische Ansicht wird nicht bemaßt.
- “Positionsnummern”: “An jeder Instanz”, “Eine pro Teil” oder “Keine”.
- “Stückliste”: “Eine Tabelle”, “Eine Tabelle pro Gruppe” oder “Keine”.

<!-- src: 963f0ba5f8f7 -->
Unter “Blatt”:

<!-- src: 92c67e9428be -->
- “Blätter”: “Nur eines” oder [eines pro Teil](#ein-blatt-pro-teil).
- “Titel”: der Name des Blatts, der oben auf dem Blatt steht. Für ein Blatt ohne Titel das Feld
  leeren.
- “Präsentation”, wenn das Dokument schon eine hat: die Präsentation, zu der das Blatt hinzukommt,
  oder “Neue Präsentation”.
- “Format” und “Ausrichtung”: das Papier.

<!-- src: a914bf95e311 -->
Der Dialog merkt sich die letzten Einstellungen, auch das Papier. Die Einstellungen für ein Blatt
mit mehreren Teilen und für ein Blatt mit nur einem Teil bleiben getrennt gespeichert. Oben unter
“Voreinstellungen” lassen sich weitere unter einem Namen speichern.

<!-- src: 9d0b9b9e1a51 -->
“Zeichnung erstellen” erzeugt das Blatt und öffnet es im Arbeitsbereich “Zeichnung”. Die Ansichten
sind so groß wie möglich und haben einen genormten Maßstab. Die Nummern sind die der Liste.

<!-- src: 58069a57ed37 -->
![Das fertige Blatt mit Titel, Ansicht, Positionsnummern und Stückliste](../images/de/layout-02-sheet.png)

<!-- src: a6504e3b255b -->
Danach lässt sich alles wie auf jedem anderen Blatt ändern: [die Ansicht
drehen](view-settings.md), [ihre Teile
auseinanderziehen](explode-view.md), eine Positionsnummer oder ein Maß verschieben,
die Spalten wählen.

<!-- src: e0b8d45f9f3d -->
Das Blatt einer ganzen Gruppe folgt dem Modell: Ein Teil, das zur Gruppe hinzukommt, erscheint auch
auf dem Blatt. Sind Teile der Gruppe markiert oder zeigt die Liste nur einen Teil der Gruppe, etwa
bei einer Auswahl in der Ansicht oder einer Suche, enthält das Blatt nur diese Teile, und es kommen
keine weiteren hinzu. Der Dialog weist darauf hin.

<!-- src: 37319c8917d0 -->
## Ein Blatt pro Teil

<!-- src: cf177f847d93 -->
Für die Werkstatt unter “Blätter” die Option “Eines pro Teil” wählen. Jedes Teil erhält ein eigenes
Blatt mit seinem Namen. Es zeigt das Teil von oben, von der Seite und von vorne sowie isometrisch,
mit Länge, Breite und Dicke. Dazu kommt die Zeile der Stückliste mit der herzustellenden Anzahl.

<!-- src: 5cddec03daea -->
![Das Blatt der Deckplatte: drei bemaßte Ansichten und eine isometrische Ansicht](../images/de/layout-05-part.png)

<!-- src: a71e7d3c5142 -->
Die Blätter folgen der Reihenfolge der Liste und lassen sich in einem einzigen Schritt rückgängig
machen. Gekaufte Artikel erhalten kein Blatt.

<!-- src: 04cdf7c16d90 -->
Ist nur ein Teil markiert oder in der Ansicht ausgewählt, entsteht dasselbe Blatt, ohne dass etwas
einzustellen ist.

<!-- src: fc46819cba50 -->
Die Maße verhalten sich wie von Hand gesetzte Maße. Sie lassen sich verschieben oder löschen und
werden aktualisiert, wenn sich das Teil ändert. Hat eine Form an ihrem äußersten Punkt weder einen
Eckpunkt noch eine kreisförmige Kante, wie eine Kugel, wird dieses Maß nicht gesetzt.
