<!-- src: 1c99bf75a02e -->
# Einen Schnittplan lesen

<!-- src: 516ca8c3f49e -->
Die Schaltfläche “Schnittplan” unten in den [Einstellungen](cutting-diagram.md) startet die Berechnung. Der Schnittplan
schiebt sich dann über die Liste. Links steht eine Spalte mit Miniaturbildern, rechts ist das
ausgewählte Bild groß zu sehen. Befindet sich der Mauszeiger über dem Schnittplan, wechseln die
Pfeiltasten von einem Miniaturbild zum nächsten. Ist die Liste schmal, stehen die Miniaturbilder in
einer Leiste über der Zeichnung.

<!-- src: 0e48ec6c58c2 -->
Das erste Miniaturbild ist die “Übersicht”. Sie ist beim Öffnen ausgewählt und nennt die Ausbeute
und die Anzahl der Platten oder Stangen. In der großen Darstellung zeigt der “Bestand” für jedes
Format und jeden Rest, wie viele Stück verfügbar, verwendet und übrig sind. Ein “—” bedeutet, dass
so viele genommen werden wie nötig. Darunter nennt das “Ergebnis” die Ausbeute, die behaltenen
Reste, die Schnitte und, falls das Material einen Preis hat, die Kosten. Reicht der Bestand nicht
für alle Teile, wird platziert, was möglich ist. Die Übersicht führt die übrigen Teile unter “Nicht
platzierte Teile” auf und nennt den “Grund”: “Größer als alle Formate” oder “Bestand aufgebraucht”.
In diesem Fall in den Einstellungen Formate hinzufügen oder die Mengen erhöhen.

<!-- src: be73519f0e74 -->
Danach folgen die Platten oder Stangen: zuerst die Platten- oder Stangenreste, dann die Formate in
der Reihenfolge der Registerkarte “Material”, jeweils von der vollsten zur leersten. Für gleiche
Platten gibt es nur ein Miniaturbild, mit ihrer Anzahl (“×2”) in der Ecke. Unter jedem Miniaturbild
stehen Nummer und Ausbeute. Alle Miniaturbilder haben denselben Maßstab, ebenso alle großen
Zeichnungen. So ist auf einen Blick zu sehen, dass ein Rest kleiner ist als eine Platte.

<!-- src: 9ef6f0991dff -->
In der großen Darstellung stehen die Maße der Platte außen an den beiden Seiten, die am Ursprung
zusammentreffen. Unter der Platte stehen ihr Format und ihre Ausbeute, danach die Tabelle “Teile”
mit der jeweiligen Anzahl auf dieser Platte. Ein kleines Kreuz markiert den Ursprung, ein
gepunkteter Rahmen die Fläche innerhalb des Besäumrands. Jedes Teil hat die Farbe seiner Nummer, wie
sie auch in der Spalte “Nr.” zu sehen ist. Seine Rohmaße stehen an den Kanten auf der Seite des
Ursprungs, jeweils an dem Ende, das vom Ursprung weiter entfernt ist. Sie sind fett gedruckt, wenn
ein Übermaß darin enthalten ist. Die behaltenen Reste sind schraffiert und bemaßt. Bewegen Sie den
Mauszeiger auf eine Zeile der Tabelle, werden die zugehörigen Teile auf der Platte und in der
3D-Ansicht hervorgehoben.

<!-- src: 1acef75b28fa -->
Die Schnittfugen sind so breit gezeichnet, wie das Sägeblatt dick ist. Gibt es einen “Besäumrand”,
kommen zuerst die beiden Besäumschnitte auf der Seite des Ursprungs, danach die Schnitte des
Schnittplans. Bewegen Sie den Mauszeiger auf eine Schnittfuge, leuchtet sie auf. Angezeigt werden
dann die Art des Schnitts (“Besäumschnitt”, “Erster Schnitt”, “Schnitt · Stufe 2”…), der Abstand vom
Ursprung, die Länge und die Breite der Schnittfuge. Bewegen Sie den Mauszeiger auf ein Teil,
leuchtet in der 3D-Ansicht nur diese eine Instanz auf. Steht das Miniaturbild für mehrere gleiche
Platten, ist es eine Instanz pro Platte. Ein Klick auf ein Teil öffnet [seinen
Dialog](edit-part.md). In der Titelleiste des Schnittplans öffnet der Stift den Dialog des
Materials. “Schnittplan” öffnet wieder die Einstellungen, um einen anderen Schnittplan zu berechnen,
und “Schließen” führt zurück zur Liste. Beim Typ “Rechteck” zeigt der Schnittplan nur, wo die Teile
auf der Platte liegen. Schnitte und Verschnitt gibt es hier nicht, denn der Werkzeugweg ist Sache
des CAM-Programms.

<!-- src: 2e83af6f12a9 -->
Der Schnittplan verwendet die Formate und Preise des Materials ([Die Materialien](materials.md)). Er
wird nur einmal berechnet. Haben sich seine Teile und Einstellungen nicht geändert, erscheint er
beim nächsten Öffnen sofort.

<!-- src: 080b25a68203 -->
![Der Schnittplan der 18 mm dicken Teile: links die Miniaturbilder, rechts groß die ausgewählte Platte, darunter ihre Teile](../images/de/parts-07-diagram.png)
