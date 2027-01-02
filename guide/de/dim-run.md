<!-- src: 898b42b5f341 -->
# Steigende Bemaßung

<!-- src: 17230a11dcdb -->
“Steigende Bemaßung” bemaßt mehrere Punkte von einem gemeinsamen Ursprung aus auf einer einzigen
Linie. Das ist praktisch zum Anreißen und Bohren, weil sich Fehler nicht summieren.

<!-- src: e494b7e039ae -->
Der Befehl befindet sich im Arbeitsbereich “Zeichnung” auf der Registerkarte “Beschriften” in der Gruppe
“Bemaßen”. Ein Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 74087eebe11e -->
1. “Steigende Bemaßung” wählen.

<!-- src: 9172c542c30d -->
   ![“Steigende Bemaßung” in der Gruppe “Bemaßen” des Menübands](../images/de/annotate-tools-02-dim-run.png)

<!-- src: 493889a31437 -->
2. Den Ursprung anklicken, also einen Eckpunkt oder Mittelpunkt einer Ansicht. Ein kleiner Kreis markiert
   ihn.
3. Die Punkte anklicken, die bemaßt werden sollen. Ein Klick auf einen bereits bemaßten Punkt entfernt ihn
   wieder.
4. Daneben klicken, um die Linie zu setzen. Je nach Position des Mauszeigers verläuft sie waagerecht oder
   senkrecht. Sie rastet an der Linie eines benachbarten Maßes ein.

<!-- src: 45cbffb7ba67 -->
Um eine vorhandene steigende Bemaßung zu ändern, das Werkzeug wählen und ihre Linie anklicken. Dann
lassen sich Punkte hinzufügen oder entfernen, und die Linie lässt sich neu setzen. Mit Esc bleibt
alles, wie es war.

<!-- src: 113129a17fc0 -->
![Eine steigende Bemaßung, der die rechte Kante der Platte bei 720 hinzugefügt wird](../images/de/machinings-03-run.png)

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: c7c193ab5163 -->
Die Optionen stehen in den Elementinfos, wenn das Maß ausgewählt ist.

<!-- src: b2aa0952351b -->
- **“Größe”**: die Höhe des Textes. Mit “Zeichnung” gilt wieder die Höhe, die für alle Maße eingestellt
  ist.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: d8cfb516515d -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Punkte, Platzieren | Klick auf einen bemaßten Punkt | Diesen Punkt entfernen |
| Punkte, Platzieren | Esc | Abbrechen; eine vorhandene Bemaßung bleibt, wie sie war |
| Alle | Leertaste | Werkzeug beenden und zu “Auswählen” zurückkehren |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 605f57e1d2ff -->
- Liegt ein Punkt innerhalb des Teils, verbindet ihn eine dünne Linie mit seinem Wert. Zu einem Mittelpunkt
  führt eine Mittellinie, zu einem Eckpunkt eine durchgezogene Linie.
- Die Werte haben kein Vorzeichen, außer wenn Punkte auf beiden Seiten des Ursprungs liegen. Dann sind die
  Werte links oder unterhalb des Ursprungs negativ.
- In einer isometrischen oder perspektivischen Ansicht lässt sich mit diesem Werkzeug nichts anklicken.
- “Die Explosionsdarstellung zieht diese beiden Teile auseinander: Messen Sie sie in einer Ansicht ohne
  Explosion”: Die Punkte müssen zu Teilen gehören, die die [Explosionsdarstellung](explode-view.md) nicht
  auseinanderzieht.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: fd4027e24111 -->
- [Maße](dimensions.md): ihre Größe, ihr Griff, schräge und perspektivische Ansichten.
- [Maß](dim-linear.md): eine einzelne Länge.
- [Bearbeitungen bemaßen](dimension-machinings.md): steigende Bemaßungen, die Skraft selbst setzt.
