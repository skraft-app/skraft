<!-- src: b360064f49eb -->
# Die Bibliothek

<!-- src: 4ba5e3a10460 -->
Das Bedienfeld “Bibliothek” zeigt die Teile und Module des Dokuments, jeweils mit der Anzahl ihrer
Instanzen im Modell. Anfangs ist es ausgeblendet; angezeigt wird es über die
[“Befehlspalette”](palette.md): “Bedienfeld „Bibliothek“”. Auf einem Blatt der
[Zeichnung](annotate.md#die-kompositionen) zeigt dasselbe Bedienfeld die Kompositionen.

<!-- src: 07fa740d1c29 -->
Zwei Registerkarten, “Teile” und “Module”, jeweils mit der Anzahl dessen, was sie zeigen. In jeder
listet “Im Modell” auf, was platziert ist, und “Unbenutzt”, was es nicht mehr ist: Ein gelöschtes
oder ersetztes Teil bleibt dort, bereit, wieder platziert zu werden.

<!-- src: 19f0c90fd570 -->
![Die Bibliothek: zwei Teile im Modell](../images/de/library-01-panel.png)

<!-- src: 77cee49c372f -->
Das Feld “Suchen” behält nur die Namen, die das Eingegebene enthalten, ohne auf Großschreibung
oder Akzente zu achten: `etag` findet "Étagère". Rechts davon zeigt “Miniaturbilder” jedes Teil
als Bild, “Liste” eine Zeile pro Teil.

<!-- src: 7be3e1b69aac -->
## Ein Teil platzieren

<!-- src: 37190506cbf6 -->
Ein Teil oder Modul aus der Bibliothek in die Ansicht ziehen, um eine weitere Instanz davon zu
platzieren: Sie folgt dem Mauszeiger, am Ursprung ihrer Achsen gehalten, mit den Fangpunkten von
[“Verschieben”](move.md); ein Klick setzt sie ab, Esc bricht ab. Sie wird im geöffneten Modul
platziert, falls es eines gibt, sonst im Modell.

<!-- src: b9e60afa64b5 -->
![Eine weitere Instanz des großen Blocks, aus der Bibliothek gezogen](../images/de/library-02-placed.png)

<!-- src: 0390b0fc5d07 -->
## Die Teile verwalten

<!-- src: dc5fd41ec9be -->
Ein Klick auf ein Teil wählt es: Die “Elementinfos” zeigen seinen Namen, sein Material und seine
Maße, die sich dort ändern lassen. Ein Doppelklick oder “Bearbeiten” in seinem Menü (Rechtsklick)
öffnet [sein Dialogfeld](parts.md#ein-teil-ändern): Name, Material, Herkunft, Beschreibung.

<!-- src: 111e43ebf672 -->
Das Menü bietet außerdem:

<!-- src: d92e57e9bfd1 -->
- “Instanzen auswählen”: wählt in der Ansicht alle Instanzen des Teils aus;
- “Auswahl ersetzen”: Die in der Ansicht ausgewählten Instanzen werden zu Instanzen dieses Teils,
  jede an ihrem Platz;
- “Umbenennen” oder F2 auf dem gewählten Teil: benennt es an Ort und Stelle um;
- “Löschen”: löscht das Teil und alle seine Instanzen.

<!-- src: d60943740870 -->
![“Auswahl ersetzen”: der kleine Block durch den großen ersetzt und nun unbenutzt](../images/de/library-03-replaced.png)

<!-- src: d75e6407db70 -->
“Bereinigen”, oben bei “Unbenutzt”, oder “Unbenutzte bereinigen” in der “Befehlspalette” entfernt
aus dem Dokument alles, was nicht mehr benutzt wird.

<!-- src: 2bbe0e112703 -->
![Nach dem Bereinigen](../images/de/library-04-purged.png)

<!-- src: 82bad205bd4e -->
Solange ein Teil geöffnet ist, ist die Bibliothek ausgegraut: Das Teil schließen, um Teile zu
platzieren oder zu verwalten. Auch das geöffnete Modul und die Module, die es enthalten, sind
ausgegraut: Sie lassen sich nicht in sich selbst platzieren.
