<!-- src: 185c50c3c001 -->
# Gebogene Teile

<!-- src: 2714cb45d500 -->
Ein Teil, das aus einer Platte gebogen ist, zählt als die Platte, die dafür zuzuschneiden ist.
Länge, Breite und Dicke sind die Maße der flachen Platte vor dem Biegen. So steht das Teil in
derselben Gruppe wie die anderen Teile gleicher Dicke und in deren [Schnittplan](cutting-diagram.md). Ein
blaues Symbol hinter dem Namen kennzeichnet es. Wenn Sie den Mauszeiger darauf bewegen, steht dort,
wie viel Platz das gebogene Teil einnimmt. Welches Maß die Länge ist, bestimmen weiterhin die Achsen
des Teils. [Neu ausrichten](reorient.md) vertauscht Länge und Breite.

<!-- src: 5982dc9094e0 -->
![Eine gebogene und eine gerade Platte, beide 19 mm dick; die Maße der gebogenen Platte sind die der flachen](../images/de/parts-19-bent.png)

<!-- src: e036f3301b30 -->
Die Länge wird in der Mitte der Dicke gemessen, wie es für ein Teil aus einer einzigen Platte
richtig ist. Besteht das Teil aus mehreren dünnen Platten, die über einer Form verleimt werden, die
[Anzahl der Lagen](glued-layers.md) angeben. Bei einer Platte, die auf der
Rückseite genutet ist, die Länge mit einem [Übermaß](allowance.md) korrigieren.

<!-- src: bae9124ada1d -->
Im Schnittplan ist das Teil mit demselben Symbol gekennzeichnet und flach mit seinen Ausschnitten
gezeichnet, ebenso in den [DXF- und SVG-Dateien](export-diagram.md):

<!-- src: dd8d306f8cbe -->
- **Durchgezogen** ist, was sich vor dem Biegen in der flachen Platte ausführen lässt: eine Bohrung
  senkrecht zur Oberfläche oder eine Nut, die der Biegung folgt.
- **Schraffiert oder gestrichelt** ist, was nach dem Biegen ausgeführt oder nachgearbeitet wird.
  Eine Öffnung, die gerade durch die gebogene Platte geschnitten ist, hat in der flachen Platte
  keine senkrechten Kanten. Sie wird an der engsten Stelle gezeichnet, damit genug Holz zum
  Nacharbeiten bleibt. Eine gerade Nut in der Biegung ist nicht überall gleich tief, und Enden, die
  nicht senkrecht zur Oberfläche stehen, müssen nachgeschnitten werden.

<!-- src: 6fc1725dd38d -->
![Eine gebogene Platte und ihr Schnittplan: Die Bohrung ist durchgezogen, die Öffnung, die Nut und die Enden sind schraffiert](../images/de/parts-20-bent-shapes.png)

<!-- src: f17b3ccb1927 -->
In zwei Fällen gelten die Maße des umschließenden Quaders: bei einem Teil aus Massivholz, das aus
dem Vollen gearbeitet ist, und bei einer Platte, die Skraft nicht abwickeln kann, zum Beispiel einem
Kegel oder einem geschlossenen Rohr. Bei einer solchen Platte weist das Symbol darauf hin.
