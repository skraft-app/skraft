<!-- src: 48280d707cc1 -->
# Die Zeichnung

<!-- src: 949e60295f87 -->
Im Arbeitsbereich “Zeichnung” wird das Modell auf Blättern zum Drucken dargestellt: in Ansichten von
vorn, von oben und von der Seite, mit Maßen und einem Schriftfeld. Am Modell selbst ändert sich
dabei nichts. Eine Ansicht zeigt es so, wie es ist, und wird aktualisiert, wenn sich das Modell
ändert.

<!-- src: 8fc18122479c -->
## Zur Zeichnung wechseln

<!-- src: f14a13cf20f1 -->
Die erste Schaltfläche des Menübands ist mit dem Namen des Arbeitsbereichs beschriftet und öffnet
die Liste der Arbeitsbereiche. Dort “Zeichnung” wählen.

<!-- src: 5b56732cffae -->
![Die Liste der Arbeitsbereiche](../images/de/drawing-01-workspace.png)

<!-- src: cb18e51e90ad -->
Das Menüband hat nun nur noch eine Registerkarte, “Blatt”. Statt der 3D-Ansicht erscheint der
Zeichentisch, auf dem alle Blätter liegen.

<!-- src: 5378b3192728 -->
![Das Menüband der Zeichnung](../images/de/drawing-02-ribbon.png)

<!-- src: 7a6ae4fd755a -->
## Präsentationen und Blätter

<!-- src: 057d1325f0fa -->
Die Blätter sind in Präsentationen geordnet. Eine Präsentation ist ein Satz Blätter für einen
bestimmten Empfänger, zum Beispiel die Werkstatt oder einen Kunden, mit eigener Nummerierung. “Neue
Präsentation” erstellt eine Präsentation mit einem A4-Blatt im Querformat. “Neues Blatt” fügt der
angezeigten Präsentation ein Blatt im Format ihres letzten Blatts hinzu. In den Elementinfos eines
Blatts lassen sich “Format”, “Ausrichtung”, “Raster” und “Rahmen” (mit “Rand” und “Linie”)
einstellen. In den Elementinfos einer Präsentation legt “Projektion” fest, auf welcher Seite
projizierte Ansichten liegen: Bei “Europäisch” liegt die Draufsicht unter der Vorderansicht, bei
“Amerikanisch” darüber.

<!-- src: 462f715c5ffc -->
Es ist immer nur ein Blatt aktiv, nämlich das Blatt, das Sie gerade bearbeiten. Ein Klick auf ein
anderes Blatt macht dieses aktiv, ein Doppelklick passt es zusätzlich in das Fenster ein. Ein
Doppelklick auf eine leere Stelle des aktiven Blatts passt dieses Blatt ein, ein Doppelklick neben
die Blätter den ganzen Zeichentisch.

<!-- src: 333e6883d983 -->
Um sich auf dem Zeichentisch zu bewegen, mit der mittleren oder der rechten Maustaste ziehen. Das
Mausrad zoomt zum Mauszeiger hin. Auf einem Trackpad verschiebt das Streichen mit zwei Fingern den
Zeichentisch in alle Richtungen. Zum Zoomen zwei Finger zusammen- oder auseinanderziehen oder bei
gedrückter Taste ⌘ (sonst Strg) mit zwei Fingern streichen.

<!-- src: 2d937a7c4809 -->
## Navigator

<!-- src: b884a33be284 -->
Der “Navigator” listet das Dokument, seine Präsentationen, deren Blätter und alle Elemente darauf
auf. Ein Klick auf ein Blatt macht es aktiv. Ein Klick auf ein Element wählt es aus und öffnet dabei
die Kompositionen, in denen es enthalten ist. Wie bei der Modellierung markiert eine farbige Linie
am linken Rand den aktiven Pfad: das Dokument, die aktive Präsentation, das aktive Blatt und die
geöffneten Kompositionen. Mit einem Doppelklick oder mit F2 lässt sich eine Präsentation, ein Blatt
oder eine Ansicht umbenennen.

<!-- src: 3239b9a5e8b9 -->
- Um ein Blatt zu verschieben, seine Zeile an eine andere Stelle oder in eine andere Präsentation
  ziehen. Bei gedrückter Kopiertaste (Option auf dem Mac, sonst Strg) wird stattdessen eine Kopie
  dort eingefügt.
- Um ein Element auf ein anderes Blatt zu verschieben, es auf die Zeile dieses Blatts ziehen. Die
  Position auf dem Papier bleibt gleich.
- Wenn Sie beim Ziehen einer Zeile in die Nähe des oberen oder unteren Rands der Liste kommen,
  scrollt die Liste. Wenn Sie kurz auf einer eingeklappten Zeile verweilen, wird diese aufgeklappt.
- Am Ende der Zeile eines Elements blendet das Auge das Element aus. Das Schloss sperrt es
  (“Sperren”), sodass es sich nicht mehr auswählen lässt. Die Pfeile setzen es über oder unter das
  nächste Element.
- Ein Rechtsklick auf eine Präsentation öffnet ein Menü mit “Als Vorlage speichern” und
  “Präsentation löschen”, ein Rechtsklick auf ein Blatt ein Menü mit “Blatt löschen”.
- Das “+” am Ende der Dokumentzeile erstellt eine Präsentation, entweder leer (“Leere Präsentation”)
  oder aus einer [Vorlage](annotate.md#blattvorlagen). Das “+” einer Präsentation fügt ihr ein
  Blatt hinzu.

<!-- src: 8a26da7f737f -->
## Eine Ansicht platzieren

<!-- src: eedd5240b1a2 -->
1. “Neue Ansicht” in der Gruppe “Ansicht” wählen und festlegen, was die Ansicht zeigen soll: das
   gesamte Modell (“Das Modell”) oder die Teile, die in der Liste angekreuzt werden. Teile, die in
   der 3D-Ansicht ausgewählt sind, sind bereits angekreuzt.

<!-- src: 27cce4a2cbd1 -->
   ![Auswahl des Inhalts der neuen Ansicht](../images/de/drawing-03-picker.png)

<!-- src: c24d955029de -->
2. Auf “Platzieren” klicken. Der Rahmen der Ansicht folgt dem Mauszeiger auf dem Blatt. Skraft wählt
   den größten genormten Maßstab, bei dem die Ansicht in die Hälfte des Papiers passt.

<!-- src: c3f376a78c4e -->
   ![Die Ansicht folgt dem Mauszeiger](../images/de/drawing-04-place.png)

<!-- src: 235eea3c079e -->
3. Klicken, um die Ansicht zu platzieren. Sie zeigt das Modell von vorn. Richtung, Maßstab und Name
   lassen sich in den Elementinfos ändern.

<!-- src: 7e3b1d68599a -->
Auf dem Blatt ist von einer Ansicht nur die Zeichnung zu sehen. Wenn Sie den Mauszeiger mit dem
Werkzeug “Auswählen” auf die Ansicht bewegen, erscheinen ihr Name und ein gestrichelter Rahmen. Ist
die Ansicht ausgewählt, ist der Rahmen durchgezogen und zeigt Name und Maßstab. Eine leere Ansicht
hat immer einen blassen, gestrichelten Rahmen, damit sie auffindbar bleibt.

<!-- src: c2b9923053a4 -->
## Projizierte Ansichten

<!-- src: 6c3cdb9beaab -->
Eine Grundansicht in Parallelprojektion auswählen, dann “Projizierte Ansicht” wählen. Den Mauszeiger
auf eine Seite der Ansicht bewegen. Gestrichelt erscheint die Ansicht, die zu dieser Seite hin
projiziert wird, an der Grundansicht ausgerichtet. Klicken, um sie zu platzieren. Mit weiteren
Klicks lassen sich weitere Ansichten platzieren, die Leertaste beendet das Werkzeug.

<!-- src: b07de69ebf65 -->
![Die Draufsicht unter der Vorderansicht](../images/de/drawing-05-project.png)

<!-- src: 5d9b073839ac -->
Eine projizierte Ansicht bleibt an ihrer Grundansicht ausgerichtet. Wenn Sie die Grundansicht
verschieben, bewegt sie sich mit. Sie selbst lässt sich nur in ihrer Projektionsrichtung
verschieben. Sie übernimmt den Stil der Grundansicht. Verdeckte Kanten sind grau gestrichelt.

<!-- src: a58bdcd9ff96 -->
![Drei Ansichten des durchbohrten Blocks](../images/de/drawing-06-views.png)

<!-- src: 9bf827a6fdcf -->
## Stil einer Ansicht

<!-- src: 72d43a1aa577 -->
Mit der Gruppe “Stil” wird die Darstellung der ausgewählten Ansichten geändert:

<!-- src: f9fdd8056674 -->
- “Sichtbare und verdeckte Kanten”: Es werden nur Kanten gezeichnet, die verdeckten gestrichelt.
- “Sichtbare Kanten”: Es werden nur die sichtbaren Kanten gezeichnet. Die Teile verdecken, was
  hinter ihnen liegt.
- “Gerendert”: Die Teile erscheinen als Bild, wie in der 3D-Ansicht.
- “Hybrid”: Über das Bild werden zusätzlich die Kanten gezeichnet.

<!-- src: cbdba1f0e0e9 -->
![Die Draufsicht im Stil “Hybrid”](../images/de/drawing-07-hybrid.png)

<!-- src: 746fe92f3371 -->
![Die Ansicht von links im Stil “Sichtbare Kanten”: Die Bohrung ist nicht mehr zu sehen](../images/de/drawing-07-visible-edges.png)

<!-- src: b5db9901f389 -->
Eine Ansicht hat einen papierweißen Hintergrund und verdeckt damit, was unter ihr liegt. Soll ein
Rahmen, eine Linie oder eine andere Ansicht darunter sichtbar bleiben, in den Elementinfos der
Ansicht “Transparenter Hintergrund” ankreuzen. Eine neue projizierte Ansicht übernimmt den
Hintergrund ihrer Grundansicht.

<!-- src: 48cecd9acb96 -->
**Tangentiale Kanten** liegen zwischen einer Abrundung und den angrenzenden Flächen. Sie werden als
dünne graue Linien gezeichnet, damit sie nicht wie scharfe Kanten wirken. Eine tangentiale Kante,
die genau von der Seite zu sehen ist, gehört dagegen zur Kontur und wird mit kräftiger Linie
gezeichnet. In den Elementinfos der Ansicht lässt sich “Tangentiale Kanten” auf “Sichtbar” (wie die
anderen Kanten, auch die verdeckten), “Abgeschwächt” (Standard: dünne Linien, ohne die verdeckten)
oder “Ausgeblendet” stellen. Eine neue projizierte Ansicht übernimmt die Einstellung ihrer
Grundansicht.

<!-- src: c4869e5797d2 -->
![Die Vorderansicht eines Blocks mit abgerundeten senkrechten Kanten; die tangentialen Kanten sind dünn gezeichnet](../images/de/drawing-13-tangent-edges.png)

<!-- src: 76c787ebd9ea -->
## Den Ausschnitt einer Ansicht anpassen

<!-- src: d5216a5a5958 -->
“Ansichtsausschnitt anpassen” oder ein Doppelklick auf eine Ansicht zeigt, was hinter dem Rahmen der
Ansicht liegt. Der Rahmen selbst bewegt sich nicht. Ziehen dreht das Bild, das Mausrad zoomt. Ziehen
mit der rechten Maustaste oder mit zwei Fingern auf dem Trackpad verschiebt das Bild, Ziehen bei
gedrückter Umschalttaste bewegt den Blickpunkt. Über die Leiste unten lässt sich wieder eine
genormte Richtung einstellen, parallel oder perspektivisch. “Alles zeigen” passt den Maßstab an den
Inhalt an, “Rahmen anpassen” den Rahmen. “Bestätigen” oder die Eingabetaste übernimmt die
Änderungen, “Abbrechen” oder Esc lässt die Ansicht, wie sie war. Bei einer projizierten Ansicht
öffnet “Ansichtsausschnitt anpassen” die Grundansicht.

<!-- src: b913725f65bb -->
Eine ausgewählte Ansicht hat Griffe an den Ecken ihres Rahmens. Durch Ziehen an einem Griff ändert
sich der Ausschnitt, während das Bild an seinem Platz bleibt. Bei gedrückter Umschalttaste ändert
sich stattdessen der Maßstab. Er springt auf den nächstliegenden genormten Wert.

<!-- src: 8b7006621e8c -->
![Die Vorderansicht, in “Ansichtsausschnitt anpassen” gedreht](../images/de/drawing-08-frame.png)

<!-- src: 532ff67f4d70 -->
## Drucken

<!-- src: 1d4d0a37a534 -->
“Als PDF exportieren” speichert die angezeigte Präsentation als PDF-Datei mit einer Seite pro Blatt.
Die Datei ist maßstabsgetreu: Bei einem Ausdruck mit 100 % ist eine Ansicht im Maßstab 1:2 halb so
groß wie das Original.

<!-- src: a03ad18923e3 -->
“Drucken” befindet sich daneben und im Menü Datei (Tastenkürzel Cmd+P auf dem Mac, sonst Strg+P).
Der Befehl druckt dieselbe PDF-Datei. Dazu öffnet sich der Druckdialog des Systems mit einer
Vorschau. Dort lassen sich der Drucker, die Anzahl der Kopien und die Seiten wählen. Ein Blatt, das
größer ist als das Papier des Druckers, wird passend verkleinert. Alle anderen Blätter werden in
Originalgröße und damit maßstabsgetreu gedruckt. Im Browser öffnet sich der Druckdialog des
Browsers. Unter Linux öffnet sich die PDF-Datei im PDF-Betrachter, von dem aus Sie sie drucken.
