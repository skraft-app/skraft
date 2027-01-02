<!-- src: 70d2b3ebb3a6 -->
# Stil einer Ansicht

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

<!-- src: 16c59013cdf2 -->
Wird ebenfalls in den Elementinfos “Umrandung” angekreuzt, erhält der [Rahmen](view-settings.md#rahmen) der Ansicht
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

<!-- src: 6c25bb599b84 -->
## Mittellinien

<!-- src: 4230235468ff -->
“Mittellinien” in den Elementinfos einer Ansicht zeichnet die Achsen ihrer Bohrungen. Eine von vorn
gesehene Bohrung erhält ein Kreuz. Eine von der Seite gesehene Bohrung erhält eine Linie in
Längsrichtung, wenn die Ansicht verdeckte Kanten zeigt. In einer isometrischen oder perspektivischen
Ansicht erscheinen keine Mittellinien.
