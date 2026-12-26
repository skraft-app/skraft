<!-- src: b360064f49eb -->
# Die Bibliothek

<!-- src: 4ba5e3a10460 -->
Das Bedienfeld “Bibliothek” zeigt die Teile und Module des Dokuments, jeweils mit der Anzahl ihrer
Instanzen im Modell. Anfangs ist es ausgeblendet. Zum Einblenden in der
[“Befehlspalette”](palette.md) den Befehl “Bedienfeld „Bibliothek“” wählen. Auf einem Blatt der
[Zeichnung](annotate.md#kompositionen) zeigt dasselbe Bedienfeld die Kompositionen.

<!-- src: 07fa740d1c29 -->
Das Bedienfeld hat zwei Registerkarten, “Teile” und “Module”. Auf beiden ist angegeben, wie viele
Einträge sie enthalten. Unter “Im Modell” steht jeweils, was im Modell platziert ist, unter
“Unbenutzt”, was nicht mehr verwendet wird. Ein gelöschtes oder ersetztes Teil bleibt also in der
Bibliothek und lässt sich jederzeit wieder platzieren.

<!-- src: 19f0c90fd570 -->
![Die Bibliothek mit zwei Teilen im Modell](../images/de/library-01-panel.png)

<!-- src: 77cee49c372f -->
Das Feld “Suchen” beschränkt die Anzeige auf Namen, die den eingegebenen Text enthalten. Groß- und
Kleinschreibung sowie Akzente spielen dabei keine Rolle: `etag` findet "Étagère". Rechts neben dem
Feld lässt sich die Darstellung umschalten: “Miniaturbilder” zeigt jedes Teil als Bild, “Liste”
zeigt eine Zeile pro Teil.

<!-- src: 7be3e1b69aac -->
## Ein Teil platzieren

<!-- src: 37190506cbf6 -->
Um eine weitere Instanz eines Teils oder Moduls zu platzieren, das Teil oder Modul aus der
Bibliothek in die Ansicht ziehen. Die Instanz hängt mit dem Ursprung ihrer Achsen am Mauszeiger und
rastet an denselben Fangpunkten ein wie bei [“Verschieben”](move.md). Ein Klick setzt sie ab, Esc
bricht ab. Ist ein Modul geöffnet, wird sie in diesem Modul platziert, sonst im Modell.

<!-- src: b9e60afa64b5 -->
![Eine weitere Instanz des großen Blocks, aus der Bibliothek gezogen](../images/de/library-02-placed.png)

<!-- src: 0390b0fc5d07 -->
## Teile verwalten

<!-- src: dc5fd41ec9be -->
Ein Klick auf ein Teil wählt es aus. Die “Elementinfos” zeigen dann seinen Namen, sein Material und
seine Maße, die sich dort auch ändern lassen. Ein Doppelklick oder “Bearbeiten” im Kontextmenü
(Rechtsklick) öffnet [den Dialog des Teils](parts.md#ein-teil-ändern) mit Name, Material, Herkunft
und Beschreibung.

<!-- src: 111e43ebf672 -->
Das Kontextmenü enthält außerdem folgende Befehle:

<!-- src: d92e57e9bfd1 -->
- “Instanzen auswählen”: wählt in der Ansicht alle Instanzen des Teils aus.
- “Auswahl ersetzen”: ersetzt die in der Ansicht ausgewählten Instanzen durch Instanzen dieses
  Teils, jede an ihrem Platz.
- “Umbenennen”, oder F2 bei ausgewähltem Teil: benennt das Teil direkt in der Bibliothek um.
- “Löschen”: löscht das Teil und alle seine Instanzen.

<!-- src: d60943740870 -->
![Nach “Auswahl ersetzen”: Der große Block hat den kleinen ersetzt, der nun unbenutzt ist](../images/de/library-03-replaced.png)

<!-- src: d75e6407db70 -->
“Bereinigen” oben im Abschnitt “Unbenutzt” entfernt alles aus dem Dokument, was nicht mehr verwendet
wird. Dasselbe bewirkt “Unbenutzte bereinigen” in der “Befehlspalette”.

<!-- src: 2bbe0e112703 -->
![Die Bibliothek nach dem Bereinigen](../images/de/library-04-purged.png)

<!-- src: 82bad205bd4e -->
Solange ein Teil geöffnet ist, ist die Bibliothek ausgegraut. Um Teile zu platzieren oder zu
verwalten, das Teil schließen. Ausgegraut sind auch das geöffnete Modul und die Module, die es
enthalten, denn ein Modul lässt sich nicht in sich selbst platzieren.
