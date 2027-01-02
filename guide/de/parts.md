<!-- src: 816509a38483 -->
# Die Stückliste

<!-- src: 71d881f1b3e2 -->
Der Arbeitsbereich “Stückliste” führt alle Teile auf, die im Modell platziert sind, mit Material,
Maßen und Anzahl der Instanzen. Das ist der erste Schritt zu einer Zuschnittliste.

<!-- src: 76897de0b6e3 -->
1. Auf die erste Schaltfläche des Menübands klicken. Sie ist mit dem Namen des aktuellen
   Arbeitsbereichs beschriftet und öffnet die Liste der Arbeitsbereiche. Dort “Stückliste” wählen.

<!-- src: 39a9760b8a85 -->
   ![“Stückliste” im Menü der Arbeitsbereiche](../images/de/parts-01-switch.png)

<!-- src: 7b6e171fce87 -->
2. Links erscheint die Tabelle, rechts die 3D-Ansicht. Um einer der beiden Seiten mehr Platz zu
   geben, die Trennlinie verschieben. Ein Doppelklick setzt sie wieder in die Mitte.

<!-- src: 56922084d526 -->
   ![Ein kleines Regal: zwei Seiten, drei Böden, eine Deckplatte](../images/de/parts-02-list.png)

<!-- src: df9b37870df1 -->
## Was die Tabelle zählt

<!-- src: 5fe434862d65 -->
Jedes Teil hat eine Zeile, egal wie viele Kopien es davon gibt. Die beiden Seiten eines Regals
stehen also in einer einzigen Zeile, mit einer 2 in der Spalte “Anz.”. Die Tabelle hat folgende
Spalten:

<!-- src: 57ccc8707aa6 -->
- “Name”: der Name des Teils.
- “Anz.”: wie oft das Teil im Modell platziert ist. Ausgeblendete Teile werden nicht mitgezählt. Bei
  einem Teil [aus mehreren Lagen](glued-layers.md) ist es die Anzahl der
  Stücke, die zuzuschneiden sind.
- “Länge”, “Breite”, “Dicke”: die Maße des Teils entlang seiner roten, grünen und blauen Achse.
- “Roh” und “Fertig” stehen über den Maßen, sobald ein Teil der Gruppe ein
  [Übermaß](allowance.md) hat. “Roh” sind die Maße für den Zuschnitt
  einschließlich Übermaß, “Fertig” die Maße des fertigen Teils. Ein Rohmaß ist fett gedruckt, wenn
  es vom Maß des fertigen Teils abweicht.

<!-- src: c6aae3d66050 -->
Wie ein Teil oder ein Modul gezählt wird, hängt von seiner “Herkunft” ab. Sie lässt sich in [seinem
Dialog](edit-part.md) oder in den “Elementinfos” angeben:

<!-- src: 45ac623e0b64 -->
- “Gefertigt”: Ein Teil erhält eine eigene Zeile. Ein Modul erhält keine, dafür aber jedes Teil, das
  es enthält.
- “Gekauft”: Der Artikel erhält eine einzige Zeile unter “Zu kaufende Artikel”, ohne dass sein
  Inhalt aufgeschlüsselt wird. Ein Schubladenauszug zum Beispiel zählt als ein Artikel. Auch ein
  gekauftes Teil steht dort und nicht in der Gruppe seines Materials. In den Schnittplänen dieser
  Gruppe fehlt es ebenfalls.
- “Vorhanden”: Es gibt keine Zeile, zum Beispiel für eine Wand oder ein Gerät, das schon da ist.

<!-- src: 1c91ef3c841d -->
Ein Teil, das mit der “Symmetrie” von [Entlang Linie kopieren](copy-line.md) oder mit
[Spiegeln](flip.md) gespiegelt wurde, gilt als anderes Teil. Die linke Seite eines Korpus lässt sich
nämlich nicht mehr als rechte verwenden, sobald sie eine Nut oder nur an einer Kante ein Kantenband
hat. Die gespiegelten Instanzen erhalten deshalb eine eigene Zeile mit eigener Nummer. Der Name
bleibt derselbe, ein blaues Symbol dahinter kennzeichnet sie. Ist ein Teil mit seinem Spiegelbild
identisch, in [seinem Dialog](edit-part.md) “Symmetrisch” ankreuzen, sodass alle Instanzen in
einer einzigen Zeile stehen. Dasselbe gilt für gekaufte Artikel.

<!-- src: 0444e8316f46 -->
![Eine Korpusseite und ihre gespiegelte Kopie in zwei Zeilen, die zweite mit Symbol gekennzeichnet](../images/de/parts-09-mirrored.png)

<!-- src: b35549cdb125 -->
## Liste einer Auswahl

<!-- src: 9debbdbd8e1a -->
Ist in der Ansicht etwas ausgewählt, zeigt die Liste nur die zugehörigen Teile. Zeilen, Mengen,
Gruppen und Schnittpläne berücksichtigen dann nur die ausgewählten Instanzen. Darauf weist eine
Zeile am Anfang der Liste hin. Ist nichts ausgewählt, umfasst die Liste das ganze Modell.

<!-- src: 745061e5e92c -->
![In der Ansicht sind die drei Böden ausgewählt, und die Liste zählt nur sie](../images/de/parts-04-selection.png)

<!-- src: d77b22e23132 -->
Umgekehrt gilt: Bewegen Sie den Mauszeiger auf eine Zeile, werden in der Ansicht alle Instanzen
dieses Teils hervorgehoben.

<!-- src: b4e3d9d5ccf2 -->
## Ein Teil suchen

<!-- src: 0a0d3780db55 -->
Das Suchfeld oben in der Liste beschränkt die Anzeige auf Teile, deren Name oder Material jedes
eingegebene Wort enthält. Groß- und Kleinschreibung sowie Akzente spielen dabei keine Rolle. "eiche
seit" findet zum Beispiel die Seiten aus Eiche. Wie eine Auswahl wirkt sich die Suche auf die ganze
Liste aus: Die “Übersicht”, die Summen, der Druck und die Schnittpläne berücksichtigen nur die
gefundenen Teile. Darauf weist eine Zeile am Anfang der Liste hin. Esc oder das Kreuz am Ende des
Feldes löscht die Suche.

<!-- src: 4e57c4151009 -->
Auch bei einer Auswahl oder einer Suche behält jedes Teil die Nummer, die es in der Liste des ganzen
Modells hat. In den Schnittplänen stehen also dieselben Nummern wie in der vollständigen Liste.

<!-- src: abc6cda7242e -->
![Die Suche nach "Teil#2": Die Liste zeigt nur noch dieses Teil, weiterhin mit der Nummer B](../images/de/parts-11-search.png)

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 37736b662a59 -->
- [Gruppen](parts-groups.md): nach Material und Maß, mit der “Übersicht”.
- [Ein Teil ändern](edit-part.md): Name, Material und Herkunft.
- [Einen Schnittplan erstellen](cutting-diagram.md): eine Gruppe aus Platten oder Stangen zuschneiden.
- [Zeichnung erstellen](lay-out.md): ein Blatt mit Ansichten und Maßen.
