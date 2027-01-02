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

<!-- src: d492a790800b -->
Statt der 3D-Ansicht erscheint der Zeichentisch, auf dem alle Blätter liegen. Das Menüband hat drei
Registerkarten:

<!-- src: 0a6a6346f607 -->
- “Blatt”: Präsentationen, Ansichten und ihr Stil, Positionsnummern und Stückliste.
- “Beschriften”: [Maße, Texte und Formen](annotate.md).
- “Zusammenstellen”: Elemente gruppieren, um [sie an anderer Stelle zu
  verwenden](annotate.md#kompositionen).

<!-- src: 5378b3192728 -->
![Das Menüband der Zeichnung](../images/de/drawing-02-ribbon.png)

<!-- src: 7a6ae4fd755a -->
## Präsentationen und Blätter

<!-- src: a24f62ef9d56 -->
Die Blätter sind in Präsentationen geordnet. Eine Präsentation ist ein Satz Blätter für einen
bestimmten Empfänger, zum Beispiel die Werkstatt oder einen Kunden, mit eigener Nummerierung. “Neue
Präsentation” erstellt eine Präsentation mit einem A4-Blatt im Querformat. “Neues Blatt” fügt der
angezeigten Präsentation ein Blatt im Format ihres letzten Blatts hinzu. In den Elementinfos eines
Blatts lassen sich “Format”, “Ausrichtung”, “Raster” und “Umrandung” (mit “Rand” und “Linie”)
einstellen. In den Elementinfos einer Präsentation legt “Projektion” fest, auf welcher Seite
projizierte Ansichten liegen: Bei “Europäisch” liegt die Draufsicht unter der Vorderansicht, bei
“Amerikanisch” darüber.

<!-- src: 1ad29ec488bd -->
Wenn sich “Format” oder “Ausrichtung” ändert, behalten die Elemente ihre Größe und ihren Maßstab und
werden auf dem neuen Papier neu angeordnet. Für jedes Element lässt sich [festlegen,
wie](annotate.md#ein-element-positionieren).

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

<!-- src: 67350a47b5e3 -->
1. “Neue Ansicht” in der Gruppe “Ansicht” wählen und festlegen, was die Ansicht zeigen soll. Ist
   nichts angekreuzt, zeigt sie das ganze Modell. Mit den [beiden
   Listen](#festlegen-was-eine-ansicht-zeigt) lässt sich der Inhalt einschränken. Was in der
   3D-Ansicht ausgewählt ist, ist bereits angekreuzt.

<!-- src: 27cce4a2cbd1 -->
   ![Auswahl des Inhalts der neuen Ansicht](../images/de/drawing-03-picker.png)

<!-- src: c24d955029de -->
2. Auf “Platzieren” klicken. Der Rahmen der Ansicht folgt dem Mauszeiger auf dem Blatt. Skraft wählt
   den größten genormten Maßstab, bei dem die Ansicht in die Hälfte des Papiers passt.

<!-- src: c3f376a78c4e -->
   ![Die Ansicht folgt dem Mauszeiger](../images/de/drawing-04-place.png)

<!-- src: c756a644de69 -->
3. Klicken, um die Ansicht zu platzieren. Sie zeigt das Modell von vorn. Die Richtung lässt sich in
   [ihrer Leiste](#eine-ansicht-einstellen) ändern, Maßstab und Name in den Elementinfos.

<!-- src: 7e3b1d68599a -->
Auf dem Blatt ist von einer Ansicht nur die Zeichnung zu sehen. Wenn Sie den Mauszeiger mit dem
Werkzeug “Auswählen” auf die Ansicht bewegen, erscheinen ihr Name und ein gestrichelter Rahmen. Ist
die Ansicht ausgewählt, ist der Rahmen durchgezogen und zeigt Name und Maßstab. Eine leere Ansicht
hat immer einen blassen, gestrichelten Rahmen, damit sie auffindbar bleibt.

<!-- src: db476f8edae0 -->
## Festlegen, was eine Ansicht zeigt

<!-- src: eb2c2ded8962 -->
Der Dialog enthält zwei Listen. Die Ansicht zeigt, was in beiden Listen berücksichtigt ist:

<!-- src: 45f7c9870e0f -->
- “Im Modell”: die Module und Teile, wie im Navigator.
- “Teilegruppen”: die Gruppen der Stückliste, nach Material und Maß. Eine Gruppe lässt sich
  aufklappen, um nur bestimmte Teile daraus anzukreuzen.

<!-- src: 340f5fe0feab -->
Wenn Sie zum Beispiel in der einen Liste den linken Korpus und in der anderen das 18 mm dicke
Sperrholz ankreuzen, zeigt die Ansicht die 18 mm dicken Sperrholzteile des linken Korpus. Eine
Liste, in der nichts angekreuzt ist, schränkt nichts ein. Am Ende einer Zeile gibt zum Beispiel “5
von 11” an, wie viele ihrer Teile die andere Liste zulässt.

<!-- src: 7f4a38795b7c -->
Um ein Modul ohne seine Rückwand zu zeigen, das Modul ankreuzen, es aufklappen und das Kreuz bei der
Rückwand entfernen.

<!-- src: 559d0e6385df -->
Der Satz unter den Listen beschreibt, was die Ansicht zeigen wird. Ein angekreuztes Modul oder eine
angekreuzte Gruppe folgt dem Modell: Ein Teil, das dort hinzukommt, erscheint auch in der Ansicht.
Sind Teile einzeln angekreuzt, zeigt die Ansicht nur diese Teile.

<!-- src: a970831f8a94 -->
Ist nur ein Modul oder nur ein Teil angekreuzt, zeigt “In seinen Achsen” es gerade ausgerichtet. Bei
“An seinem Platz” bleibt es so gedreht wie im Modell.

<!-- src: 716357785271 -->
Um später zu ändern, was eine Ansicht zeigt, in ihren Elementinfos auf “Inhalt” klicken. Der Dialog
öffnet sich dann wieder.

<!-- src: c2b9923053a4 -->
## Projizierte Ansichten

<!-- src: 69a2b5412773 -->
Die Grundansicht auswählen, dann “Projizierte Ansicht” wählen. Den Mauszeiger auf eine Seite der
Ansicht bewegen. Gestrichelt erscheint die Ansicht, die zu dieser Seite hin projiziert wird, an der
Grundansicht ausgerichtet. Klicken, um sie zu platzieren. Mit weiteren Klicks lassen sich weitere
Ansichten platzieren, die Leertaste beendet das Werkzeug.

<!-- src: b07de69ebf65 -->
![Die Draufsicht unter der Vorderansicht](../images/de/drawing-05-project.png)

<!-- src: 5d9b073839ac -->
Eine projizierte Ansicht bleibt an ihrer Grundansicht ausgerichtet. Wenn Sie die Grundansicht
verschieben, bewegt sie sich mit. Sie selbst lässt sich nur in ihrer Projektionsrichtung
verschieben. Sie übernimmt den Stil der Grundansicht. Verdeckte Kanten sind grau gestrichelt.

<!-- src: a58bdcd9ff96 -->
![Drei Ansichten des durchbohrten Blocks](../images/de/drawing-06-views.png)

<!-- src: d39815ff5bf6 -->
Die Grundansicht muss gerade sein, also von vorne, von oben oder von einer anderen Seite. Aus einer
isometrischen, perspektivischen oder von Hand gedrehten Ansicht lässt sich nichts projizieren. Eine
Ansicht, aus der andere projiziert sind, bleibt gerade.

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

<!-- src: 6d810dd94714 -->
Wird ebenfalls in den Elementinfos “Umrandung” angekreuzt, erhält der [Rahmen](#rahmen) der Ansicht
eine Linie. “Linie” legt ihre Stärke fest. Die Umrandung passt sich an, wenn sich die Größe des
Rahmens ändert.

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

<!-- src: bfa40f8be562 -->
### Mittellinien

<!-- src: 4230235468ff -->
“Mittellinien” in den Elementinfos einer Ansicht zeichnet die Achsen ihrer Bohrungen. Eine von vorn
gesehene Bohrung erhält ein Kreuz. Eine von der Seite gesehene Bohrung erhält eine Linie in
Längsrichtung, wenn die Ansicht verdeckte Kanten zeigt. In einer isometrischen oder perspektivischen
Ansicht erscheinen keine Mittellinien.

<!-- src: cbb78ced7854 -->
## Eine Ansicht einstellen

<!-- src: 8c7cd9242d0a -->
Wenn eine Ansicht ausgewählt ist, erscheint ihre Leiste. Die Schaltflächen wirken sofort:

<!-- src: 526261c2df32 -->
- die Richtungen, mit denselben Symbolen wie in der 3D-Ansicht;
- die Wahl zwischen Perspektive und Parallelprojektion;
- “Alles zeigen” und “Rahmen anpassen”, wenn der [Rahmen](#rahmen) frei ist.

<!-- src: 16374395ffaf -->
Sind aus der Ansicht andere projiziert, stehen nur die geraden Richtungen zur Wahl, ohne
Perspektive. Eine projizierte Ansicht hat keine Leiste, denn sie richtet sich nach ihrer
Grundansicht.

<!-- src: 564769f2e331 -->
### Eine Ansicht mit der Maus ausrichten

<!-- src: cbc6ec240774 -->
Mit “Ausrichten” in der Leiste steuert die Maus die Ansicht. Ein Doppelklick auf die Ansicht oder
“Ansicht ausrichten” im Menüband bewirkt dasselbe. Die Ansicht dreht sich an ihrem Platz. Ihre
projizierten Ansichten, Positionsnummern und Maße passen sich an. Der Rest des Blatts wird blass
dargestellt.

<!-- src: 2f5d35df0c72 -->
![Eine auf dem Blatt gedrehte Ansicht mit ihrer Leiste, der Rest des Blatts ist blass](../images/de/drawing-08-frame.png)

<!-- src: 1374138c1a4b -->
- Ziehen auf der Ansicht dreht sie. Sind aus ihr andere Ansichten projiziert, dreht sie sich nicht.
  Ziehen verschiebt dann ihren Inhalt im Rahmen.
- Das Mausrad vergrößert oder verkleinert sie.
- Ziehen mit der rechten Maustaste verschiebt ihren Inhalt im Rahmen.
- Ziehen bei gedrückter Umschalttaste bewegt den Blickpunkt.

<!-- src: 955b3e3cf29d -->
Die übrigen Maustasten und das Trackpad funktionieren wie in der 3D-Ansicht, je nach Navigationsstil
(siehe [Die Ansicht](view.md)). Außerhalb der Ansicht zoomt das Mausrad weiterhin das Blatt.

<!-- src: 0bf0993bad3b -->
Zum Beenden erneut auf “Ausrichten” klicken, die Eingabetaste oder Esc drücken oder neben die
Ansicht klicken. Es gibt nichts zu bestätigen, denn jede Geste lässt sich einzeln rückgängig machen.
Ein Doppelklick auf eine projizierte Ansicht richtet ihre Grundansicht aus.

<!-- src: f13d0250ba36 -->
### Rahmen

<!-- src: 17086d6a9602 -->
Der “Rahmen” einer Ansicht ist in ihren Elementinfos entweder “Automatisch” oder “Frei”.

<!-- src: 08c9930f0c6e -->
- “Automatisch” ist die Einstellung einer neuen Ansicht. Der Rahmen umschließt immer den Inhalt der
  Ansicht und passt sich an, wenn Sie die Ansicht drehen oder vergrößern. “Rand” ist der Abstand
  rundherum, bei einer neuen Ansicht 2 mm.
- “Frei” macht den Rahmen zu einem Fenster, das sich nicht mehr verändert. Der Rahmen wird frei,
  sobald Sie an einem Griff an seinen Ecken ziehen oder den Inhalt darin verschieben. Das ist
  praktisch, um nur ein Detail zu zeigen.

<!-- src: e95bb6c7a66c -->
In der Leiste behält “Alles zeigen” diesen Rahmen bei und ändert den Maßstab so, dass der ganze
Inhalt hineinpasst. “Rahmen anpassen” behält den Maßstab bei und macht den Rahmen wieder
automatisch.

<!-- src: d7afe3a59bfc -->
### Maßstab

<!-- src: 5f98251aa0d8 -->
Der “Maßstab” einer Ansicht lässt sich stufenlos ändern, mit dem Mausrad oder durch Ziehen an einem
Griff bei gedrückter Umschalttaste. Für einen bestimmten Maßstab den Wert in den Elementinfos
eingeben ("1:7,5") oder in der Liste des Feldes einen genormten Maßstab wählen. Der angezeigte
Maßstab ist immer exakt. Eine perspektivische Ansicht ist “Ohne Maßstab”.

<!-- src: 1355bf931c84 -->
## Explosionsdarstellung

<!-- src: 2e5d616c92e8 -->
“Explosion” in den Elementinfos einer Ansicht zieht ihre Teile auseinander, um zu zeigen, wie sie
zusammengebaut werden. Das Modell selbst ändert sich nicht. Bei 0 werden die Teile nicht
auseinandergezogen. Die Einstellung erscheint nur, wenn die Ansicht mindestens zwei Teile zeigt.

<!-- src: bc75e395dec0 -->
![Das Regal in Explosionsdarstellung mit Positionsnummern und Stückliste](../images/de/layout-03-exploded.png)

<!-- src: 56d1d471c0d2 -->
Das Kettensymbol am Ende des Schiebereglers (“Jede Achse einzeln einstellen”) gibt jeder Achse, X, Y
und Z, einen eigenen Schieberegler. So lassen sich die Teile zum Beispiel nur in der Höhe
auseinanderziehen. Ein gekauftes Teil oder Modul bleibt in einem Stück.

<!-- src: 382079766d78 -->
Ein Maß zwischen zwei auseinandergezogenen Teilen verschwindet, weil es einen falschen Wert anzeigen
würde. Es erscheint wieder, wenn “Explosion” auf 0 steht.

<!-- src: 7fe819cb4788 -->
## Teile kennzeichnen

<!-- src: cf185ddde1ea -->
“Positionsnummern” in der Gruppe “Teile” setzt rund um die ausgewählte Ansicht die Nummer jedes
Teils und verbindet sie durch eine Linie mit dem Teil. Es sind die Nummern der
[Stückliste](parts.md#teile-nummerieren). Sie werden aktualisiert, wenn sich das Modell ändert.

<!-- src: 15c529fa9b00 -->
![Die Elementinfos der Positionsnummern](../images/de/layout-04-marks.png)

<!-- src: 55199a5e8fa6 -->
Ein Klick auf eine Positionsnummer wählt alle aus. In den Elementinfos gibt es folgende
Einstellungen:

<!-- src: 852f17e92102 -->
- “Text”: “Nummer” oder “Nummer und Name”.
- “Eine pro Teil”: eine einzige Positionsnummer für alle Instanzen eines Teils statt einer an jeder
  Instanz.
- “Farbe”: Der Kreis erhält die Farbe des Materials.
- “Gruppen”: nur die Positionsnummern bestimmter Gruppen der Stückliste anzeigen.
- “Größe”: die Höhe des Textes auf dem Papier, standardmäßig 3 mm.

<!-- src: 6efe49eede83 -->
Die Kreise lassen sich durch Ziehen verschieben. “Neu anordnen” setzt alle wieder an ihren
automatischen Platz.

<!-- src: b574ac246066 -->
Haben zwei verschiedene Teile der Ansicht dieselbe Nummer, steht in den Elementinfos “Doppelt”. Die
Schaltfläche daneben nummeriert die Teile in der ganzen Liste fortlaufend.

<!-- src: 565097ea5af9 -->
## Stückliste platzieren

<!-- src: 4e1c6e94dee5 -->
“Stückliste” in der Gruppe “Teile” setzt eine Tabelle der Teile, die die ausgewählte Ansicht zeigt,
mit denselben Nummern wie ihre Positionsnummern. Auf das Blatt klicken, um die linke obere Ecke der
Tabelle zu setzen.

<!-- src: bf6a968400fa -->
In den Elementinfos legt “Spalten” fest, welche Spalten angezeigt werden. “Nach Gruppe” erstellt
eine Tabelle für jede Gruppe der Stückliste, also für jedes Material und jede Dicke. Mit “Gruppen”
lassen sich nur bestimmte Gruppen anzeigen.

<!-- src: f09d3810e8e3 -->
Eine Ansicht, ihre Maße, ihre Positionsnummern und ihre Stückliste gehören zusammen. Ist eines davon
ausgewählt, sind die anderen gestrichelt umrandet. “Inhalt” in den Elementinfos jedes dieser
Elemente ändert die Teile der Ansicht, und alle anderen passen sich an.

<!-- src: b43b650b42cc -->
Um ein Blatt mit Ansichten, Maßen, Positionsnummern und Stückliste in einem Schritt zu erstellen,
von der [Stückliste](parts.md#zeichnung-erstellen) ausgehen.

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
