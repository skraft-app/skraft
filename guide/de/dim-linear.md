<!-- src: 61fa83a09d7b -->
# Maß

<!-- src: 27bd3f6170a9 -->
“Maß” gibt in einer Ansicht eine Länge an: zwischen zwei Punkten, zwischen einem Punkt und einer Kante
oder zwischen zwei parallelen Kanten.

<!-- src: e494b7e039ae -->
Der Befehl befindet sich im Arbeitsbereich “Zeichnung” auf der Registerkarte “Beschriften” in der Gruppe
“Bemaßen”. Ein Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 52b8846da686 -->
1. “Maß” wählen.

<!-- src: ee78c57031b4 -->
   ![“Maß” in der Gruppe “Bemaßen” des Menübands](../images/de/annotate-tools-01-dim-linear.png)

<!-- src: e2d1058823a1 -->
2. Einen ersten Eckpunkt der Ansicht anklicken. Eine gestrichelte Linie verbindet ihn mit dem
   Mauszeiger.
3. Den zweiten Eckpunkt anklicken.
4. Den Mauszeiger an die Stelle bewegen, an der das Maß stehen soll. Über oder unter den Punkten wird es
   waagerecht, links oder rechts davon senkrecht, dazwischen an den Punkten ausgerichtet. Klicken, um es
   zu platzieren.

<!-- src: 4e2894af2ee0 -->
   ![Ein Maß zwischen zwei Ecken der Vorderansicht](../images/de/annotate-01-linear.png)

<!-- src: a1f52913755e -->
Das Werkzeug bleibt aktiv, sodass sich gleich das nächste Maß setzen lässt.

<!-- src: 29901efddc94 -->
**Von einer Kante aus.** Ist kein Eckpunkt in der Nähe, erfasst der Klick eine gerade Kante. Zwischen
einem Eckpunkt und einer Kante oder zwischen zwei parallelen Kanten gibt das Maß den senkrechten Abstand
an. Falls nötig, wird die Kante durch eine Linie verlängert. Die Kontur eines von der Seite gesehenen
Zylinders oder Kegels lässt sich wie eine gerade Kante anklicken.

<!-- src: bc7ba57338f6 -->
**Von einem Mittelpunkt aus.** Eine rosa Scheibe markiert den Mittelpunkt eines Kreises, eines Bogens oder
eines regelmäßigen Vielecks (Dreieck, Fünfeck, Sechseck…, aber nicht Quadrat). Zwischen zwei
Mittelpunkten gibt das Maß den Achsabstand an, zwischen dem Mittelpunkt eines regelmäßigen Prismas und
einer seiner Ecken den Radius des Prismas.

<!-- src: fa4ec6e6d0fa -->
![Der Achsabstand zwischen Loch und Pfosten und der Radius des Pfostens](../images/de/annotate-13-centres.png)

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: c7c193ab5163 -->
Die Optionen stehen in den Elementinfos, wenn das Maß ausgewählt ist.

<!-- src: 92a4d1842e1c -->
- **“Text”**: “Davor”, “In der Mitte” oder “Danach”, bezogen auf die Maßlinie. Bei “Automatisch”
  entscheidet Skraft.
- **“Pfeile”**: “Innen” oder “Außen”. Bei “Automatisch” entscheidet Skraft.
- **“Größe”**: die Höhe des Textes. Mit “Zeichnung” gilt wieder die Höhe, die für alle Maße eingestellt
  ist.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: c5039bfbc418 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Zweiter Klick, Platzieren | Esc | Begonnenes Maß verwerfen und zum ersten Klick zurückgehen |
| Alle | Leertaste | Werkzeug beenden und zu “Auswählen” zurückkehren |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 8bb9e9df6037 -->
- Beide Punkte müssen in derselben Ansicht liegen.
- In einer schrägen oder perspektivischen Ansicht verläuft das Maß entlang einer Achse des Modells und
  gibt [die wahre Länge](dimensions.md#in-einer-schrägen-oder-perspektivischen-ansicht) an.
- “Die Explosionsdarstellung zieht diese beiden Teile auseinander: Messen Sie sie in einer Ansicht ohne
  Explosion”: In einer [Explosionsdarstellung](explode-view.md) wäre der Abstand zwischen zwei
  auseinandergezogenen Teilen falsch.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: f6b03644a434 -->
- [Maße](dimensions.md): ihre Größe, ihr Griff, schräge und perspektivische Ansichten.
- [Steigende Bemaßung](dim-run.md): mehrere Punkte von einem gemeinsamen Ursprung aus.
- [Durchmesser](dim-diameter.md): der Durchmesser eines von der Seite gesehenen Stabs.
