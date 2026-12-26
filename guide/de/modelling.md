<!-- src: d2be6f8e907d -->
# Das Modellierprinzip

<!-- src: a55f8318c3fd -->
Skraft arbeitet mit **Volumenkörpern**, also mit echten, geschlossenen Volumen und nicht mit
zusammengesetzten Flächen. Ein Loch bleibt rund, und Volumen und genaue Maße eines Teils sind
jederzeit bekannt. Diese Seite stellt die wenigen Grundideen vor, auf denen alles beruht. Als
Beispiel entsteht dabei ein kleines Regal mit zwei Seiten, drei Böden und einem Ausschnitt am Fuß
der Seiten.

<!-- src: c34b36f7bdca -->
Einen Überblick über das Fenster gibt die Seite [Der Bildschirm von Skraft](screen.md).

<!-- src: e12c426d544f -->
Alle Längen sind in Millimetern angegeben. Ein Wert wird einfach eingetippt, während ein Werkzeug
aktiv ist, und mit der Eingabetaste bestätigt. Ein vorheriger Klick in ein Feld ist nicht nötig.

<!-- src: 849c897829dd -->
## 1. Alles Gezeichnete ist ein Teil

<!-- src: 2593c17c72db -->
Auf der Registerkarte “Bauen” in der Gruppe “Zeichnen” das Werkzeug “Quader” wählen.

<!-- src: 1f9cafa6187c -->
![“Quader” in der Gruppe “Zeichnen” des Menübands](../images/de/shelf-01-cuboid-tool.png)

<!-- src: 077963b4249c -->
Eine erste Ecke auf dem Boden anklicken. Für die Grundfläche `18;300` eingeben und mit der
Eingabetaste bestätigen. Danach für die Höhe `800` eingeben und ebenfalls mit der Eingabetaste
bestätigen.

<!-- src: cc17c6d447f4 -->
![Die erste Seite: 18 × 300 × 800](../images/de/shelf-02-upright.png)

<!-- src: 2173934059e2 -->
Dieser Block ist bereits ein **Teil**: ein eigenständiges Objekt mit Länge, Breite und Dicke, das in
der “Stückliste” mitgezählt wird. Lose Geometrie gibt es in Skraft nicht, also auch keine einzelnen
Linien oder Flächen, die erst noch gruppiert werden müssten. Jede gezeichnete Form wird zu einem
Teil, und ein Teil verschmilzt nie mit seinem Nachbarn, auch wenn sich beide berühren.

<!-- src: 0e80474147ab -->
## 2. Die Kopien eines Teils bleiben verknüpft

<!-- src: a79a765d9ab2 -->
In der Gruppe “Handhaben” das Werkzeug “Verschieben” wählen.

<!-- src: 525e7d9c4692 -->
![“Verschieben” in der Gruppe “Handhaben” des Menübands](../images/de/shelf-03-move-tool.png)

<!-- src: fff5465cdd21 -->
Die Seite anklicken und danach ihre Ecke am Boden als Startpunkt wählen. Einmal die Kopiertaste
drücken (auf dem Mac Option, sonst Strg). Jetzt wird eine Kopie verschoben. `<582;0;0>` eingeben und
mit der Eingabetaste bestätigen. Die Kopie steht nun 582 mm weiter auf der roten Achse.

<!-- src: 9e0758bd39eb -->
![Zwei Seiten, zwei Instanzen desselben Teils](../images/de/shelf-04-two-uprights.png)

<!-- src: d8df4ed93fb0 -->
Die beiden Seiten sind nicht zwei verschiedene Teile, sondern **zwei Instanzen desselben Teils**.
Jede Änderung an der einen wirkt sich auch auf die andere aus, wie Schritt 5 zeigt. In der
“Stückliste” stehen sie als ein Teil mit der Menge 2.

<!-- src: 73c94bbd499b -->
Mit einer Eingabe der Form `<dx;dy;dz>` wird um diese Abstände entlang der roten, grünen und blauen
Achse verschoben. Bei einer einzelnen Länge wie `582` bestimmt die Mausbewegung die Richtung.

<!-- src: e04b577c4c40 -->
## 3. Die Böden platzieren

<!-- src: edd45e5ca236 -->
Daneben auf dem Boden einen weiteren “Quader” zeichnen und dafür `564;280` und dann `18` eingeben.
Diesen Regalboden mit “Verschieben” an seiner vorderen linken Ecke greifen und unten auf die innere
Ecke der ersten Seite klicken, um ihn dort abzusetzen. Er bleibt ausgewählt. Dieselbe Ecke noch
einmal anklicken und `<0;0;80>` eingeben. Der Regalboden rückt um 80 mm nach oben.

<!-- src: 797dd5f7e417 -->
Für die beiden anderen Regalböden noch einmal die Ecke des ersten anklicken, die Kopiertaste drücken
und `<0;0;351>` eingeben. 351 mm weiter oben erscheint eine Kopie. Jetzt `2x` eingeben, um zwei
Kopien im gleichen Abstand zu erhalten.

<!-- src: 7dfedf85add7 -->
![Drei Böden zwischen den Seiten](../images/de/shelf-05-shelves.png)

<!-- src: 8e3747bb7176 -->
Auch die drei Regalböden sind Instanzen ein und desselben Teils.

<!-- src: e58abf4eda9a -->
## 4. Ein Teil besteht aus Volumenkörpern, die Material hinzufügen oder wegnehmen

<!-- src: 91a39e5c2904 -->
Am Fuß jeder Seite soll vorn ein Ausschnitt für eine Sockelleiste entstehen. Dazu auf die linke
Seite doppelklicken. Das Teil **wird geöffnet**: Das übrige Modell verblasst, die Seite wird
durchsichtig dargestellt, und statt der Achsen des Modells sind ihre eigenen Achsen zu sehen.

<!-- src: a058c9f3a136 -->
Solange ein Teil geöffnet ist, entsteht beim Zeichnen kein neues Teil. Die Form wird stattdessen zu
einem **Volumenkörper des Teils**. “Quader” wählen und die vordere Ecke der Seite am Boden
anklicken. Danach auf der Vorderfläche den Punkt anklicken, der 18 mm in der Breite und 80 mm in der
Höhe entfernt liegt. Die Höhe des Quaders folgt nun dem Mauszeiger. Den Quader in die Seite
hineinschieben und `60` eingeben. Eine eingegebene Höhe gilt in der Richtung, in die der Mauszeiger
weist; mit `-60` ginge es in die Gegenrichtung.

<!-- src: 99e7a4a8387f -->
Schon ab der Grundfläche zeigt die Farbe der Form, was sie bewirken wird. Hier ist sie rot, wie alle
Bearbeitungen, weil sie Material wegnehmen wird.

<!-- src: 71cbb1b1901f -->
![Der in die Seite geschobene Quader ist rot, weil er Material wegnehmen wird](../images/de/shelf-08-pushing.png)

<!-- src: 2938a18d3c50 -->
![Die geöffnete Seite: Der gezeichnete Quader ist eine Bearbeitung](../images/de/shelf-08-machining.png)

<!-- src: 8fe9d911b7f7 -->
Dieser Quader ist eine “Bearbeitung”, das heißt, er **nimmt** Material **weg**. Ein Teil kann aus
drei Arten von Volumenkörpern bestehen:

<!-- src: 92653c03d9d7 -->
- Ein “Rohling” fügt Material hinzu. Der erste Volumenkörper jedes Teils ist ein Rohling.
- Eine “Bearbeitung” nimmt Material weg, zum Beispiel für einen Ausschnitt, ein Loch oder eine Nut.
- Eine “Schnittmenge” lässt nur das Material stehen, das innerhalb ihrer Form liegt.

<!-- src: 69004a4d6be0 -->
Bei geöffnetem Teil legt die Option “Körper” des Werkzeugs fest, was die gezeichnete Form bewirkt:
“Wegnehmen” (die Voreinstellung), “Hinzufügen” oder “Verschneiden”. Die Einstellung gilt für alle
Zeichenwerkzeuge und bleibt auch beim Öffnen des nächsten Teils erhalten. Beim Zeichnen hat die Form
die passende Farbe: Rot für “Wegnehmen”, die Farbe des Teils für “Hinzufügen” und das Blaugrün der
Schnittmengen für “Verschneiden”. Dieselbe Farbe hat schon vor dem ersten Klick die kleine Form am
Mauszeiger, sodass von Anfang an zu sehen ist, was das Werkzeug bewirken wird.

<!-- src: a5440a15e4fd -->
![“Körper” in den Optionen von “Quader”, hier mit der Einstellung “Wegnehmen”](../images/de/shelf-06-solid.png)

<!-- src: 8b2adec2fabd -->
Alle diese Volumenkörper bleiben im Teil erhalten, jeder mit seiner Form und seiner Position. Eine
Bearbeitung lässt sich auch nachträglich verschieben, ändern oder löschen. Nach dem Löschen ist der
Ausschnitt wieder gefüllt. Die Reihenfolge, in der die Volumenkörper gezeichnet wurden, spielt keine
Rolle: Jede Bearbeitung nimmt von allen Rohlingen des Teils Material weg.

<!-- src: d3f340274d7f -->
Zum Schließen neben das Teil klicken oder mit dem Werkzeug “Auswählen” Esc drücken. Ist etwas
ausgewählt, hebt das erste Esc die Auswahl auf, und erst das nächste schließt das Teil. Auf allen
Ebenen funktioniert Esc gleich, auch in einem geöffneten Modul, einer Komposition oder einem Profil.

<!-- src: e1a2d5c58d5b -->
## 5. Änderungen gelten für alle Kopien

<!-- src: da9cc2033b41 -->
![Beide Seiten haben den Ausschnitt](../images/de/shelf-09-copies.png)

<!-- src: 172415e88d98 -->
Der Ausschnitt wurde nur in einer Seite gezeichnet, ist aber in beiden vorhanden, weil sie Instanzen
desselben Teils sind. Was sich wiederholt, muss deshalb nur einmal gezeichnet werden.

<!-- src: f444d4a18860 -->
Soll nur eine einzelne Instanz geändert werden, lässt sich das bei geöffnetem Teil über den “Umfang”
in der Karte unter dem Menüband einstellen. Bei jedem Öffnen ist zunächst “Alle Instanzen” gewählt.
Mit “Nur diese” wird die Instanz zu einem eigenen Teil.

<!-- src: 420dbf0cb7bf -->
![“Umfang” mit der Einstellung “Nur diese”, um nur diese Instanz zu ändern](../images/de/shelf-07-scope.png)

<!-- src: e56cfcf31945 -->
Mit “Eindeutig machen” (Registerkarte “Zusammenstellen”, Gruppe “Komponenten”) lässt sich die
ausgewählte Instanz auch jederzeit von den anderen trennen.

<!-- src: 686663b592ca -->
## Teile zu Modulen gruppieren

<!-- src: f9a34377e574 -->
Damit das Regal als Ganzes zusammenbleibt, seine fünf Teile auswählen und “Gruppieren” wählen
(Registerkarte “Zusammenstellen”, Gruppe “Komponenten”, Tastenkürzel G). Ein **Modul** fasst
Instanzen von Teilen oder auch andere Module zusammen. Es lässt sich wie ein Teil verschieben und
kopieren, und auch seine Kopien bleiben miteinander verknüpft. Um an den Teilen eines Moduls zu
arbeiten, das Modul mit einem Doppelklick öffnen. “Gruppierung aufheben” löst das Modul wieder auf.

<!-- src: 39e1e4623754 -->
## Punkte und Ausrichtungen

<!-- src: 3bda99ff30fa -->
Wenn ein Werkzeug einen Punkt erwartet, rastet der Mauszeiger an dem Element ein, auf das er zeigt.
Ein Tooltip gibt an, woran: “Endpunkt” an einer Ecke, “Mittelpunkt” oder “Drittel” auf einer Kante,
“Zentrum” bei einem Kreis oder einem regelmäßigen Vieleck (außer beim Quadrat), “Auf der Kante” oder
“Auf der Fläche”. Befindet sich nichts unter dem Mauszeiger und ist das
[Raster](view.md#was-die-ansicht-zeigt) eingeblendet, erscheint “Auf dem Raster”. Punkte haben
Vorrang vor Kanten und Kanten vor Flächen.

<!-- src: 908d4b9b2f92 -->
Vom Startpunkt eines Werkzeugs aus rastet der Mauszeiger auch auf der roten, grünen und blauen Achse
ein. Dann erscheinen eine gepunktete Linie in der Farbe der Achse und ein Tooltip wie “Auf Achse
Rot”.

<!-- src: 9ce4732d5ad2 -->
**Verfolgte Punkte.** Den Mauszeiger eine halbe Sekunde auf einer Ecke, einem Mittelpunkt oder einem
Zentrum ruhen lassen, ohne zu klicken. Der Punkt wird nun **verfolgt** und ist mit einem violetten
Ring markiert. Beim Wegbewegen richtet sich der Mauszeiger entlang der Achsen an diesem Punkt aus,
und der Tooltip lautet zum Beispiel “Vom Punkt aus, auf Achse Grün”. So lässt sich eine Ecke genau
senkrecht über eine andere setzen, ohne diese zu berühren. Verfolgt werden immer die beiden letzten
Punkte. Zwischen ihnen markiert ein kleiner violetter Punkt die “Mitte der verfolgten Punkte”. Die
Verfolgung endet mit Esc, beim Wechsel des Werkzeugs und nach jeder ausgeführten Operation.

<!-- src: ef853fb303bc -->
**Die Kante unter dem Mauszeiger hat Vorrang vor den Achsen.** Beim Entlangfahren an einer Kante,
die vom Startpunkt oder von einem verfolgten Punkt ausgeht, bleibt der Mauszeiger “Auf der Kante”.
Er springt nicht auf eine Achse, die dicht daneben verläuft. Kreuzt die Achse eines verfolgten
Punktes eine andere Kante, rastet der Mauszeiger am Schnittpunkt ein. Er liegt dann auf der Kante
und ist zugleich am Punkt ausgerichtet.

<!-- src: 63aff46f9c56 -->
**Eine Richtung fixieren.** Wird gerade eine Linie vorgeschlagen, lässt sie sich mit gedrückter
Umschalttaste fixieren. Der Mauszeiger bleibt dann auf dieser Linie, auch wenn er über andere
Elemente bewegt wird. Mit den Pfeiltasten wird eine Achse fixiert: → für die rote, ← für die grüne,
↑ für die blaue. ↓ hebt die Fixierung wieder auf.

<!-- src: 83fa723adab2 -->
Bei fixierter Linie lässt sich der Punkt an etwas **ausrichten**, das abseits der Linie liegt. Dazu
den Mauszeiger auf eine Ecke, einen Mittelpunkt, einen Schnittpunkt, eine Kante oder eine Hilfslinie
bewegen. Dieses Ziel wird markiert, eine violette gestrichelte Linie verbindet es mit dem Punkt, und
der Tooltip nennt sowohl die Linie als auch das Ziel: “Auf Achse Rot, ausgerichtet am Endpunkt”. An
schrägen Kanten und Hilfslinien ist kein Ausrichten möglich. Kreuzt eine Hilfslinie die fixierte
Linie, rastet der Mauszeiger am Schnittpunkt ein.

<!-- src: 8a209589b5be -->
## Kein Konstruktionsverlauf, aber nichts ist endgültig

<!-- src: c5b364092a78 -->
Jede Operation wird sofort angewendet. Anders als in manchen CAD-Programmen gibt es keinen
Konstruktionsbaum, der neu berechnet werden müsste. Änderbar bleibt das Teil selbst, also seine
Volumenkörper mit ihrer Form und ihrer Position. Mit “Rückgängig” geht es Schritt für Schritt
zurück.

<!-- src: c8b532a9de54 -->
## Kurz gefasst

<!-- src: 402c994eed48 -->
- Alles Gezeichnete ist ein **Teil** mit eigenen Maßen.
- Die Kopien eines Teils sind **Instanzen** und ändern sich gemeinsam.
- Ein Teil besteht aus **Volumenkörpern**: Rohlinge fügen Material hinzu, Bearbeitungen nehmen es
  weg. Um sie zu ändern, das Teil mit einem Doppelklick öffnen.
- **Module** fassen Teile zusammen und lassen sich ebenso kopieren.
- Der Mauszeiger rastet an Punkten und Kanten ein. Außerdem richtet er sich an **verfolgten
  Punkten** aus, das heißt an Punkten, auf denen er eine halbe Sekunde geruht hat.
