<!-- src: d2be6f8e907d -->
# Das Modellierprinzip

<!-- src: a55f8318c3fd -->
Skraft zeichnet **Volumenkörper**: echte geschlossene Volumen, keine zusammengesetzten Flächen.
Ein Loch bleibt rund, ein Teil kennt immer sein Volumen und seine genauen Maße. Diese Seite
stellt die wenigen Ideen vor, auf denen alles beruht, und baut dabei ein kleines Regal: zwei
Seiten, drei Böden und einen Ausschnitt am Fuß der Seiten.

<!-- src: c34b36f7bdca -->
Zur Orientierung im Fenster: [Der Bildschirm von Skraft](screen.md).

<!-- src: e12c426d544f -->
Die Längen sind in Millimetern angegeben. Ein Wert wird auf der Tastatur eingegeben, während ein
Werkzeug aktiv ist, dann folgt die Eingabetaste: Ein Klick in ein Feld ist nicht nötig.

<!-- src: 849c897829dd -->
## 1. Alles Gezeichnete ist ein Teil

<!-- src: 2593c17c72db -->
In der Registerkarte “Bauen”, Gruppe “Zeichnen”, das Werkzeug “Quader” wählen.

<!-- src: 1f9cafa6187c -->
![“Quader” in der Gruppe “Zeichnen” des Menübands](../images/de/shelf-01-cuboid-tool.png)

<!-- src: 077963b4249c -->
Eine erste Ecke auf dem Boden anklicken, für die Grundfläche `18;300` eingeben und mit der
Eingabetaste bestätigen, dann für die Höhe `800` und wieder die Eingabetaste.

<!-- src: cc17c6d447f4 -->
![Die erste Seite: 18 × 300 × 800](../images/de/shelf-02-upright.png)

<!-- src: 2173934059e2 -->
Dieser Block ist bereits ein **Teil**: ein eigenständiges Objekt mit Länge, Breite und Dicke,
das die “Stückliste” zählen wird. Freie Geometrie gibt es in Skraft nicht: keine einzelnen
Linien oder Flächen, die anschließend gruppiert werden müssten. Jede gezeichnete Form wird zu
einem Teil, und ein Teil verschmilzt nie mit seinem Nachbarn, auch wenn sich beide berühren.

<!-- src: 0e80474147ab -->
## 2. Die Kopien eines Teils bleiben verknüpft

<!-- src: a79a765d9ab2 -->
In der Gruppe “Handhaben” das Werkzeug “Verschieben” wählen.

<!-- src: 525e7d9c4692 -->
![“Verschieben” in der Gruppe “Handhaben” des Menübands](../images/de/shelf-03-move-tool.png)

<!-- src: fff5465cdd21 -->
Die Seite anklicken, dann ihre Ecke am Boden als Startpunkt. Einmal die Kopiertaste drücken
(Option auf dem Mac, sonst Strg): Nun wird eine Kopie verschoben. `<582;0;0>` eingeben und die
Eingabetaste drücken: Die Kopie landet 582 weiter auf der roten Achse.

<!-- src: 9e0758bd39eb -->
![Zwei Seiten, zwei Instanzen desselben Teils](../images/de/shelf-04-two-uprights.png)

<!-- src: d8df4ed93fb0 -->
Diese zwei Seiten sind nicht zwei Teile, sondern **zwei Instanzen desselben Teils**. Jede
Änderung an der einen findet sich in der anderen wieder, und die “Stückliste” zählt ein Teil mit
der Menge 2. Schritt 5 zeigt es.

<!-- src: 73c94bbd499b -->
Die Eingabe `<dx;dy;dz>` verschiebt um diese Abstände auf der roten, grünen und blauen Achse.
Eine einfache Länge wie `582` verschiebt in die Richtung, in die die Maus bewegt wurde.

<!-- src: e04b577c4c40 -->
## 3. Die Böden platzieren

<!-- src: edd45e5ca236 -->
Daneben auf dem Boden einen “Quader” zeichnen: `564;280`, dann `18`. Ihn mit “Verschieben” an
seiner vorderen linken Ecke greifen und mit einem Klick auf die innere Ecke der ersten Seite,
am Boden, absetzen. Er bleibt ausgewählt: Diese Ecke erneut anklicken, `<0;0;80>` eingeben, und
er rückt um 80 nach oben.

<!-- src: 797dd5f7e417 -->
Für die beiden anderen Böden noch einmal seine Ecke anklicken, die Kopiertaste drücken und
`<0;0;351>` eingeben: 351 weiter oben erscheint eine Kopie. Dann `2x` eingeben: Nun sind es zwei
Kopien im gleichen Abstand.

<!-- src: 7dfedf85add7 -->
![Drei Böden zwischen den Seiten](../images/de/shelf-05-shelves.png)

<!-- src: 8e3747bb7176 -->
Auch die drei Böden sind drei Instanzen ein und desselben Teils.

<!-- src: e58abf4eda9a -->
## 4. Ein Teil besteht aus Volumenkörpern, die hinzufügen und wegnehmen

<!-- src: 91a39e5c2904 -->
Am Fuß jeder Seite soll vorn ein Ausschnitt entstehen, der eine Sockelleiste aufnimmt. Auf die
linke Seite doppelklicken: Das Teil **wird geöffnet**. Der Rest des Modells verblasst, die Seite
erscheint durchsichtig, und ihre eigenen Achsen ersetzen die des Modells.

<!-- src: a058c9f3a136 -->
In einem geöffneten Teil erzeugt das Zeichnen kein neues Teil: Die Form wird zu einem
**Volumenkörper des Teils**. “Quader” wählen, die vordere Ecke der Seite am Boden anklicken,
dann auf ihrer Vorderfläche den Punkt bei 18 Breite und 80 Höhe. Die Höhe folgt nun dem
Mauszeiger: Sie in die Seite hineindrücken, dann `60` eingeben. Eine eingegebene Höhe behält die
Richtung des Mauszeigers; `-60` ginge zur anderen Seite.

<!-- src: 99e7a4a8387f -->
Schon beim Zeichnen, ab der Grundfläche, erscheint die Form in der Farbe dessen, was sie bewirken
wird: in Rot, der Farbe der Bearbeitungen, da sie Material wegnehmen wird.

<!-- src: 71cbb1b1901f -->
![Der in die Seite gedrückte Quader, in Rot: Er wird Material wegnehmen](../images/de/shelf-08-pushing.png)

<!-- src: 2938a18d3c50 -->
![Die geöffnete Seite: Der gezeichnete Quader ist eine Bearbeitung](../images/de/shelf-08-machining.png)

<!-- src: 8fe9d911b7f7 -->
Dieser Quader ist eine “Bearbeitung”: Er **nimmt** Material weg. Ein Teil besteht somit aus
Volumenkörpern dreier Arten:

<!-- src: 92653c03d9d7 -->
- ein “Rohling” fügt Material hinzu: Er ist der erste Volumenkörper jedes Teils;
- eine “Bearbeitung” nimmt Material weg: ein Ausschnitt, ein Loch, eine Nut;
- eine “Schnittmenge” behält nur, was darin liegt.

<!-- src: 69004a4d6be0 -->
In einem geöffneten Teil legt die Auswahl “Körper” in den Optionen des Werkzeugs fest, was die
gezeichnete Form bewirkt: “Wegnehmen” (die anfängliche Wahl), “Hinzufügen” oder “Verschneiden”.
Die Wahl gilt für alle Zeichenwerkzeuge und bleibt von einem geöffneten Teil zum nächsten
erhalten. Die Form nimmt beim Zeichnen die entsprechende Farbe an: Rot für “Wegnehmen”, die
Farbe des Teils für “Hinzufügen”, das Blaugrün der Schnittmengen für “Verschneiden”. Das gilt
auch für die kleine Form, die vor dem ersten Klick dem Mauszeiger folgt: So ist schon vor dem
Beginn zu sehen, was das Werkzeug bewirkt.

<!-- src: a5440a15e4fd -->
![“Körper” in den Optionen von “Quader”: “Wegnehmen” ist gewählt](../images/de/shelf-06-solid.png)

<!-- src: 8b2adec2fabd -->
Diese Volumenkörper bleiben bestehen, jeder mit seiner Form und seinem Platz. Eine Bearbeitung
lässt sich nachträglich verschieben, ändern oder löschen; wird sie gelöscht, ist der Ausschnitt
wieder gefüllt. Die Reihenfolge, in der sie gezeichnet wurden, spielt keine Rolle: Jede
Bearbeitung nimmt allen Rohlingen des Teils Material weg.

<!-- src: d3f340274d7f -->
Um das Teil zu schließen, daneben klicken oder mit “Auswählen” Esc drücken: Das erste Esc hebt
eine vorhandene Auswahl auf, das nächste schließt das Teil. Esc wirkt auf jeder Ebene gleich:
bei einem geöffneten Modul, einer Komposition, einem Profil.

<!-- src: e1a2d5c58d5b -->
## 5. Die Kopien folgen

<!-- src: da9cc2033b41 -->
![Beide Seiten haben den Ausschnitt](../images/de/shelf-09-copies.png)

<!-- src: 172415e88d98 -->
Der Ausschnitt wurde nur in einer Seite gezeichnet, aber beide haben ihn: Sie sind zwei Instanzen
desselben Teils. So muss, was sich wiederholt, nur einmal gezeichnet werden.

<!-- src: f444d4a18860 -->
Soll sich nur eine Instanz ändern, entscheidet darüber der “Umfang” in der Karte unter dem
Menüband, solange das Teil geöffnet ist: “Alle Instanzen” (Standard bei jedem Öffnen) oder
“Nur diese”, was aus ihr ein eigenes Teil macht.

<!-- src: 420dbf0cb7bf -->
![“Umfang”: “Nur diese”, um nur diese Instanz zu ändern](../images/de/shelf-07-scope.png)

<!-- src: e56cfcf31945 -->
“Eindeutig machen” (Registerkarte “Zusammenstellen”, Gruppe “Komponenten”) trennt die ausgewählte
Instanz jederzeit von den anderen.

<!-- src: 686663b592ca -->
## Teile zu Modulen gruppieren

<!-- src: f9a34377e574 -->
Damit das Regal ein Ganzes bleibt, seine fünf Teile auswählen und “Gruppieren” wählen
(Registerkarte “Zusammenstellen”, Gruppe “Komponenten”, Tastenkürzel G). Ein **Modul** fasst
Instanzen von Teilen oder andere Module zusammen; es lässt sich wie ein Teil verschieben und
kopieren, und seine Kopien bleiben ebenso verknüpft. Ein Doppelklick auf ein Modul öffnet es, um
an seinen Teilen zu arbeiten; “Gruppierung aufheben” löst es auf.

<!-- src: 39e1e4623754 -->
## Punkte und Ausrichtungen

<!-- src: 3bda99ff30fa -->
Erwartet ein Werkzeug einen Punkt, rastet der Mauszeiger an dem ein, worauf er zeigt, und ein
Tooltip nennt es: “Endpunkt” an einer Ecke, “Mittelpunkt” oder “Drittel” auf einer Kante,
“Zentrum” eines Kreises oder eines regelmäßigen Vielecks (nicht eines Quadrats), “Auf der Kante”,
“Auf der Fläche” und “Auf dem Raster”, wenn der Mauszeiger auf nichts zeigt und das
[Raster](view.md#was-die-ansicht-zeigt) eingeblendet ist. Ein Punkt hat Vorrang vor einer Kante,
eine Kante vor einer Fläche.

<!-- src: 908d4b9b2f92 -->
Vom Startpunkt eines Werkzeugs aus folgt der Mauszeiger auch der roten, grünen und blauen Achse:
Eine gepunktete Linie in der Farbe der Achse zeigt es an, mit “Auf Achse Rot”.

<!-- src: 9ce4732d5ad2 -->
**Verfolgte Punkte.** Den Mauszeiger eine halbe Sekunde auf einer Ecke, einem Mittelpunkt oder
einem Zentrum ruhen lassen, ohne zu klicken: Der Punkt wird **verfolgt** und erhält einen
violetten Ring. Entfernt sich der Mauszeiger, richtet er sich entlang der Achsen an ihm aus,
“Vom Punkt aus, auf Achse Grün”: praktisch, um eine Ecke lotrecht über eine andere zu setzen,
ohne diese zu berühren. Zwei Punkte bleiben gleichzeitig verfolgt, die beiden letzten; zwischen
ihnen markiert ein kleiner violetter Punkt die “Mitte der verfolgten Punkte”. Sie verschwinden
mit Esc, beim Wechsel des Werkzeugs und nach jeder ausgeführten Operation.

<!-- src: ef853fb303bc -->
**Die Kante unter dem Mauszeiger hat Vorrang vor den Achsen.** Gleitet der Mauszeiger an einer
Kante entlang, die vom Startpunkt oder von einem verfolgten Punkt ausgeht, bleibt er
“Auf der Kante”: Er springt nicht auf eine Achse, die ganz in der Nähe verläuft. Wo die Achse
eines verfolgten Punktes eine andere Kante kreuzt, hält der Mauszeiger auf dem Schnittpunkt an:
auf der Kante und am Punkt ausgerichtet.

<!-- src: 63aff46f9c56 -->
**Eine Richtung fixieren.** Solange eine Linie vorgeschlagen wird, hält die gedrückte
Umschalttaste sie fest: Der Mauszeiger verlässt sie nicht mehr, auch wenn er auf etwas anderes
zeigt. Die Pfeiltasten fixieren eine Achse: → die rote, ← die grüne, ↑ die blaue; ↓ gibt sie
wieder frei.

<!-- src: 83fa723adab2 -->
Zeigt der Mauszeiger dann auf eine Ecke, einen Mittelpunkt, einen Schnittpunkt, eine Kante oder
eine Hilfslinie abseits der Linie, wird der Punkt daran **ausgerichtet**. Das Ziel trägt seine
Markierung, eine violette gestrichelte Linie verbindet es mit dem Punkt, und der Tooltip nennt
beide: “Auf Achse Rot, ausgerichtet am Endpunkt”. An einer schräg verlaufenden Kante oder
Hilfslinie wird nichts ausgerichtet. Wo eine Hilfslinie die Linie kreuzt, hält der Mauszeiger auf
dem Schnittpunkt an.

<!-- src: 8a209589b5be -->
## Kein Verlauf, aber nichts ist endgültig

<!-- src: c5b364092a78 -->
Jede Operation wirkt sofort: Es gibt keinen Konstruktionsbaum, der neu durchlaufen werden müsste,
wie in manchen CAD-Programmen. Änderbar bleibt das Teil selbst: seine Volumenkörper, ihre Form
und ihr Platz. “Rückgängig” geht Schritt für Schritt zurück.

<!-- src: c8b532a9de54 -->
## Kurz gefasst

<!-- src: 402c994eed48 -->
- Alles Gezeichnete ist ein **Teil** mit seinen Maßen.
- Die Kopien eines Teils sind **Instanzen**: Sie ändern sich gemeinsam.
- Ein Teil besteht aus **Volumenkörpern**: Rohlinge fügen hinzu, Bearbeitungen nehmen weg; ein
  Doppelklick öffnet das Teil, um sie zu ändern.
- **Module** fassen Teile zusammen und lassen sich wie diese kopieren.
- Der Mauszeiger rastet an Punkten und Kanten ein und richtet sich an den **verfolgten Punkten**
  aus: denen, auf die er eine halbe Sekunde lang gezeigt hat.
