<!-- src: 48280d707cc1 -->
# Die Zeichnung

<!-- src: 949e60295f87 -->
Der Arbeitsbereich “Zeichnung” setzt das Modell auf Blätter zum Drucken: Ansichten von vorn, von
oben und von der Seite, bemaßt und mit einem Schriftfeld. Das Modell ändert sich dabei nicht: Eine
Ansicht zeigt es, wie es ist, und folgt seinen Änderungen.

<!-- src: 8fc18122479c -->
## Zur Zeichnung wechseln

<!-- src: f14a13cf20f1 -->
Die erste Schaltfläche des Menübands trägt den Namen des Arbeitsbereichs und öffnet die Liste der
Arbeitsbereiche: “Zeichnung” wählen.

<!-- src: 5b56732cffae -->
![Die Liste der Arbeitsbereiche](../images/de/drawing-01-workspace.png)

<!-- src: cb18e51e90ad -->
Das Menüband hat nur noch eine Registerkarte, “Blatt”, und an die Stelle der 3D-Ansicht tritt der
Tisch, auf dem alle Blätter liegen.

<!-- src: 5378b3192728 -->
![Das Menüband der Zeichnung](../images/de/drawing-02-ribbon.png)

<!-- src: 7a6ae4fd755a -->
## Präsentationen und Blätter

<!-- src: 057d1325f0fa -->
Die Blätter sind in Präsentationen geordnet: ein Satz Blätter für jemanden, die Werkstatt oder einen
Kunden, mit eigener Nummerierung. “Neue Präsentation” erstellt eine mit einem A4-Blatt im
Querformat; “Neues Blatt” fügt der angezeigten Präsentation ein Blatt hinzu, im Format ihres letzten
Blatts. “Format”, “Ausrichtung”, “Raster” und “Rahmen” (mit “Rand” und “Linie”) eines Blatts werden
in den Elementinfos eingestellt. Die Elementinfos einer Präsentation legen fest, auf welcher Seite
ihre projizierten Ansichten liegen: “Projektion” “Europäisch” (die Draufsicht unter der
Vorderansicht) oder “Amerikanisch” (darüber).

<!-- src: 462f715c5ffc -->
Nur ein Blatt ist aktiv, nämlich das, das bearbeitet wird: Ein Klick auf ein anderes macht dieses
aktiv. Ein Doppelklick auf ein anderes Blatt macht es aktiv und passt es in die Ansicht ein; auf dem
leeren Papier des aktiven Blatts passt er dieses ein; außerhalb der Blätter den ganzen Tisch.

<!-- src: 333e6883d983 -->
Um sich auf dem Tisch zu bewegen, mit der mittleren oder der rechten Maustaste ziehen; das Mausrad
zoomt zum Mauszeiger hin. Auf einem Trackpad verschiebt das Ziehen mit zwei Fingern den Tisch in
alle Richtungen, und das Zusammen- oder Auseinanderziehen der Finger zoomt, ebenso zwei Finger mit ⌘
(sonst Strg).

<!-- src: 2d937a7c4809 -->
## Der Navigator

<!-- src: b884a33be284 -->
Der “Navigator” listet das Dokument, seine Präsentationen, deren Blätter und das, was sie enthalten.
Ein Klick auf ein Blatt macht es aktiv; ein Klick auf ein Element wählt es aus und öffnet dabei die
Kompositionen, die es enthalten. Wie beim Modellieren verläuft am linken Rand ein farbiger Strich
neben dem aktiven Pfad: das Dokument, die aktive Präsentation und das aktive Blatt, die geöffneten
Kompositionen. Ein Doppelklick oder F2 benennt eine Präsentation, ein Blatt oder eine Ansicht um.

<!-- src: 3239b9a5e8b9 -->
- Ein Blatt wird verschoben, indem seine Zeile an eine andere Stelle oder in eine andere
  Präsentation gezogen wird; mit der Kopiertaste (Option auf dem Mac, sonst Strg) kommt eine Kopie
  dorthin.
- Ein Element, das auf die Zeile eines anderen Blatts gezogen wird, wechselt dorthin, an dieselbe
  Stelle des Papiers.
- Wird beim Ziehen einer Zeile der obere oder untere Rand der Liste erreicht, scrollt die Liste; ein
  kurzes Verweilen auf einer eingeklappten Zeile klappt diese auf.
- Am Ende der Zeile eines Elements: Das Auge blendet es aus, das Schloss sperrt es (“Sperren”, es
  lässt sich nicht mehr auswählen), und die Pfeile setzen es über oder unter das nächste.
- Das Menü einer Präsentation (Rechtsklick): “Als Vorlage speichern” und “Präsentation löschen”; das
  eines Blatts: “Blatt löschen”.
- Das “+” am Ende der Dokumentzeile erstellt eine Präsentation: leer (“Leere Präsentation”) oder aus
  einer [Vorlage](annotate.md#die-blattvorlagen). Das “+” einer Präsentation fügt ihr ein
  Blatt hinzu.

<!-- src: 8a26da7f737f -->
## Eine Ansicht platzieren

<!-- src: eedd5240b1a2 -->
1. “Neue Ansicht” (Gruppe “Ansicht”) fragt, was die Ansicht zeigen soll: “Das Modell” als Ganzes
   oder Teile, die in der Liste angekreuzt werden. Die Auswahl der 3D-Ansicht ist bereits angekreuzt.

<!-- src: 27cce4a2cbd1 -->
   ![Was die neue Ansicht zeigt](../images/de/drawing-03-picker.png)

<!-- src: c24d955029de -->
2. “Platzieren”: Der Rahmen der Ansicht folgt dem Mauszeiger auf dem Blatt, im größten genormten
   Maßstab, der in die Hälfte des Papiers passt.

<!-- src: c3f376a78c4e -->
   ![Die Ansicht folgt dem Mauszeiger](../images/de/drawing-04-place.png)

<!-- src: 235eea3c079e -->
3. Klicken, um sie abzusetzen. Es ist eine Vorderansicht; Richtung, Maßstab und Name lassen sich in
   den Elementinfos ändern.

<!-- src: 7e3b1d68599a -->
Auf dem Blatt zeigt eine Ansicht nur ihre Zeichnung. Steht der Mauszeiger darüber und ist das
Werkzeug “Auswählen” aktiv, erscheint ihr Rahmen gestrichelt mit ihrem Namen; ist sie ausgewählt,
ist der Rahmen durchgezogen, mit Name und Maßstab. Eine leere Ansicht behält einen blassen,
gestrichelten Rahmen, damit sie auffindbar bleibt.

<!-- src: c2b9923053a4 -->
## Die projizierten Ansichten

<!-- src: 6c3cdb9beaab -->
“Projizierte Ansicht”, bei ausgewählter Grundansicht in Parallelprojektion: Steht der Mauszeiger auf
einer Seite der Ansicht, erscheint gestrichelt die zu dieser Seite projizierte Ansicht, an ihr
ausgerichtet. Ein Klick setzt sie ab; weitere Klicks setzen weitere ab, die Leertaste beendet.

<!-- src: b07de69ebf65 -->
![Die Draufsicht unter der Vorderansicht](../images/de/drawing-05-project.png)

<!-- src: 5d9b073839ac -->
Eine projizierte Ansicht bleibt an ihrer Grundansicht ausgerichtet: Wird die Grundansicht
verschoben, geht sie mit, und sie selbst lässt sich nur entlang ihrer Seite verschieben. Sie
übernimmt den Stil ihrer Grundansicht. Verdeckte Kanten sind grau gestrichelt.

<!-- src: a58bdcd9ff96 -->
![Drei Ansichten des durchbohrten Blocks](../images/de/drawing-06-views.png)

<!-- src: 9bf827a6fdcf -->
## Der Stil einer Ansicht

<!-- src: 72d43a1aa577 -->
Die Gruppe “Stil” ändert die ausgewählten Ansichten:

<!-- src: f9fdd8056674 -->
- “Sichtbare und verdeckte Kanten”: nur die Kanten, die verdeckten gestrichelt;
- “Sichtbare Kanten”: nur die Kanten, die zu sehen sind; die Teile verdecken, was hinter ihnen
  liegt;
- “Gerendert”: ein Bild der Teile, wie in der 3D-Ansicht;
- “Hybrid”: das Bild mit seinen Kanten darüber.

<!-- src: cbdba1f0e0e9 -->
![Die Draufsicht in “Hybrid”](../images/de/drawing-07-hybrid.png)

<!-- src: 746fe92f3371 -->
![Die Ansicht von links in “Sichtbare Kanten”: Die Bohrung ist nicht mehr zu sehen](../images/de/drawing-07-visible-edges.png)

<!-- src: b5db9901f389 -->
Eine Ansicht verdeckt mit dem Weiß des Papiers, was unter ihr liegt. “Transparenter Hintergrund”, in
ihren Elementinfos angekreuzt, lässt es durchscheinen: einen Rahmen, eine Linie oder eine andere
Ansicht, die sie überlappt. Eine projizierte Ansicht übernimmt beim Erstellen den Hintergrund ihrer
Grundansicht.

<!-- src: 48cecd9acb96 -->
**Tangentiale Kanten**, also die zwischen einer Abrundung und den Flächen, die sie verbindet, werden
dünn und grau gezeichnet, damit sie nicht wie scharfe Kanten wirken; eine tangentiale Kante, die
genau von der Seite gesehen wird, bleibt eine Kontur in kräftiger Linie. “Tangentiale Kanten”, in
den Elementinfos der Ansicht: “Sichtbar” (wie die anderen Kanten, auch die verdeckten),
“Abgeschwächt” (Standard: dünn, ohne die verdeckten) oder “Ausgeblendet”. Eine projizierte Ansicht
übernimmt beim Erstellen die Einstellung ihrer Grundansicht.

<!-- src: c4869e5797d2 -->
![Ein Block mit abgerundeten senkrechten Kanten: in der Vorderansicht die tangentialen Kanten in dünner Linie](../images/de/drawing-13-tangent-edges.png)

<!-- src: 76c787ebd9ea -->
## Den Ausschnitt einer Ansicht anpassen

<!-- src: d5216a5a5958 -->
“Ansichtsausschnitt anpassen” oder ein Doppelklick auf eine Ansicht zeigt, was sie hinter ihrem
Rahmen sieht; der Rahmen selbst bewegt sich nicht. Ziehen dreht das Bild, das Mausrad zoomt, die
rechte Maustaste (oder zwei Finger auf dem Trackpad) verschiebt es, Ziehen mit der Umschalttaste
bewegt den Blickpunkt; die Leiste unten stellt eine genormte Richtung wieder her, parallel oder
perspektivisch. “Alles zeigen” passt den Maßstab an das Gezeigte an, “Rahmen anpassen” den Rahmen.
“Bestätigen” oder die Eingabetaste ändert die Ansicht, “Abbrechen” oder Esc lässt sie, wie sie ist.
Bei einer projizierten Ansicht öffnet “Ansichtsausschnitt anpassen” ihre Grundansicht.

<!-- src: b913725f65bb -->
Eine ausgewählte Ansicht hat Griffe an den Ecken ihres Rahmens: Daran ziehen ändert den Ausschnitt,
ohne dass sich das Bild bewegt; mit der Umschalttaste ändert es den Maßstab, auf den nächstliegenden
genormten.

<!-- src: 8b7006621e8c -->
![Die Vorderansicht, gedreht in “Ansichtsausschnitt anpassen”](../images/de/drawing-08-frame.png)

<!-- src: 532ff67f4d70 -->
## Drucken

<!-- src: 1d4d0a37a534 -->
“Als PDF exportieren” schreibt die angezeigte Präsentation in eine PDF-Datei, eine Seite pro Blatt,
maßstabsgetreu: Mit 100 % gedruckt, misst ein 1:2 die Hälfte der wirklichen Größe.

<!-- src: a03ad18923e3 -->
“Drucken”, daneben (Tastenkürzel Cmd+P auf dem Mac, sonst Strg+P, und im Menü Datei), schickt
dieselbe PDF-Datei zum Drucken: Das Druckfenster des Systems öffnet sich mit der Vorschau und der
Wahl des Druckers, der Anzahl der Kopien und der Seiten. Ein Blatt, das größer als das Papier des
Druckers ist, wird passend verkleinert; die anderen werden in ihrer Größe gedruckt, also
maßstabsgetreu. Im Browser ist es das Druckfenster des Browsers; unter Linux öffnet sich die
PDF-Datei im Anzeigeprogramm, das sie druckt.
