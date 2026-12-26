<!-- src: bc46ffc68199 -->
# Gruppieren und Gruppierung aufheben

<!-- src: ea387e500d39 -->
Wenn Sie ein Teil öffnen, sehen Sie seine Körper, also seine Rohlinge und seine Bearbeitungen. Der
“Navigator” listet sie unter dem Teil auf. Die hier gezeigte Traverse hat zwei Löcher und besteht
daher aus einem Rohling und zwei Bearbeitungen.

<!-- src: a9c88d263b9d -->
![Die Körper der Traverse im “Navigator”](../images/de/bodies-01-navigator.png)

<!-- src: beeee0a5dc6c -->
Körper lassen sich zu einer **Komposition** zusammenfassen. Sie werden dann gemeinsam verschoben und
gemeinsam kopiert. Eine Bearbeitung in einer Komposition entfernt nur Material von den Rohlingen
dieser Komposition.

<!-- src: 50c92dc781cd -->
1. Im geöffneten Teil die Körper auswählen, die gruppiert werden sollen. Hier wird dazu ein Rechteck
   nach rechts um die beiden Löcher aufgezogen. Es wählt nur aus, was vollständig darin liegt, also
   die Löcher, aber nicht den Rohling (siehe [Auswählen](select.md)).

<!-- src: a465d0ce02e6 -->
   ![Das Rechteck hat die beiden Löcher ausgewählt, den Rohling nicht](../images/de/bodies-07-window.png)

<!-- src: fa29bb0e01b0 -->
2. Auf der Registerkarte “Zusammenstellen” in der Gruppe “Komponenten” den Befehl “Gruppieren”
   wählen (Tastenkürzel: G).

<!-- src: 82523e7b378d -->
   ![“Gruppieren” in der Gruppe “Komponenten” des Menübands](../images/de/bodies-02-tool.png)

<!-- src: 1b449ab036b0 -->
Die beiden Löcher bilden jetzt eine Komposition.

<!-- src: 533fb05c8be1 -->
![Die Komposition im “Navigator”](../images/de/bodies-03-grouped.png)

<!-- src: 977ec691447d -->
“Gruppieren” ist überall derselbe Befehl. Außerhalb eines Teils fasst er die ausgewählten Teile zu
einem [Modul](modelling.md#teile-zu-modulen-gruppieren) zusammen, auf einem Blatt die Elemente zu
einer [Komposition](annotate.md#kompositionen). “Gruppierung aufheben” daneben macht das wieder
rückgängig: Die Körper der ausgewählten Komposition gehören dann wieder direkt zum Teil, und die
Teile eines Moduls sind wieder einzeln. Beide Befehle erreichen Sie auch, indem Sie in der Ansicht
mit der rechten Maustaste auf die Auswahl klicken (siehe [Das Menü eines
Teils](view.md#menü-eines-teils)).

<!-- src: 9a6bd73f3c01 -->
Um einen einzelnen Körper aus einer Komposition herauszunehmen, die Komposition mit einem
Doppelklick öffnen. Anschließend im “Navigator” mit der rechten Maustaste auf den Körper klicken und
“Aus der Komposition herausnehmen” wählen. Der Körper gehört dann wieder direkt zum Teil.

<!-- src: 29b98740359c -->
![Ein Loch wurde aus der Komposition herausgenommen](../images/de/bodies-04-moved-out.png)

<!-- src: 5773854c29a6 -->
Bei einer Komposition, die als Bearbeitung wirkt und selbst eine Bearbeitung enthält, lässt sich die
Gruppierung nicht aufheben. Ein Beispiel ist eine Tasche, die um eine Insel herum ausgefräst ist.
Die innere Bearbeitung sorgt dafür, dass dort Material des Teils stehen bleibt. Ohne die Gruppierung
würde sie wie die Tasche Material entfernen, und die Form würde sich ändern. “Gruppierung aufheben”
ist in diesem Fall ausgegraut, und der Tooltip nennt den Grund.

<!-- src: ba0c47ee2863 -->
![“Gruppierung aufheben” ist bei einer Tasche mit Insel ausgegraut](../images/de/bodies-06-ungroup-refused.png)

<!-- src: cb68888b1235 -->
Auch eine Abrundung, eine Fase oder eine Verjüngung enthält Körper, nämlich diejenigen, die sie
verändert. Um nur die Abrundung, Fase oder Verjüngung zu entfernen und diese Körper zu behalten, mit
der rechten Maustaste darauf klicken und “Abrundung entfernen” (“Fase entfernen”, “Verjüngung
entfernen”) wählen. “Zweig löschen” im “Navigator” löscht den Körper dagegen mit allem, was er
enthält. Dieser Befehl ist auch für eine Komposition verfügbar.

<!-- src: 67afc8caedac -->
## Einen Körper über den “Navigator” anzeigen

<!-- src: f7514eef818e -->
Um die Körper eines geschlossenen Teils aufzulisten, seine Zeile im “Navigator” aufklappen. Bewegen
Sie den Mauszeiger auf einen Körper, wird er in der Ansicht durch das Teil hindurch angezeigt. Seine
Füllung zeigt, was er ist: Eine Bearbeitung ist rot, ein Rohling hat das Material des Teils.
Sichtbare Kanten sind durchgezogen, vom Material verdeckte Kanten gestrichelt. Bei einer Komposition
wird die Form angezeigt, die sich aus ihr ergibt, bei einem “Profil” nur die Kontur.

<!-- src: 8043c51757fb -->
![Ein Loch, auf dem im “Navigator” der Mauszeiger steht, ist durch die Traverse hindurch zu sehen](../images/de/bodies-05-hover.png)

<!-- src: 4e642cca463c -->
Ist das Teil geöffnet, sind seine Körper bereits sichtbar. Bewegen Sie den Mauszeiger auf eine
Zeile, wird der zugehörige Körper in der Ansicht hervorgehoben.

<!-- src: ecb470ebcee0 -->
## Verknüpfte Körper erkennen

<!-- src: 898ed18ade6f -->
Manche Körper lassen sich nicht direkt ändern, weil sie etwas anderem folgen. Bei geöffnetem Teil
sind ihre Kanten gestrichelt. Im “Navigator” ist ihr Zeichen mit einem Vorhängeschloss versehen. An
Farbe und Symbol ist zu erkennen, wem sie folgen:

<!-- src: 5adb5acb4b9b -->
- **Violett (erzeugter Körper)**: Er wurde mit [Beplanken](paneling.md), [Trennen](slice.md) oder
  [Stutzen](trim.md) aus einem Quellteil erzeugt. Wird seine Zeile aufgeklappt, erscheint diese
  Quelle auf violettem Grund. Eine Änderung der Quelle wirkt sich auf alle Teile aus, die daraus
  erzeugt wurden. Der Körper hat das Symbol des Werkzeugs, in dem nur ein einziges Stück gefüllt
  ist. Steht der Mauszeiger auf der Zeile, wird angezeigt, wie viele Teile aus der Quelle stammen.
- **Grün (Abdruck)**: [Einprägen](imprint.md) hat ihn in der Form eines anderen Teils des Modells
  ausgeschnitten. Um ihn zu ändern, muss dieses andere Teil geändert werden.

<!-- src: ce7b4652cbe9 -->
![Eine Platte im “Navigator” mit aufgeklappter Quelle](../images/de/paneling-07-navigator.png)

<!-- src: 007f1f4708b0 -->
In der Ansicht hat jeder dieser Körper ein Etikett in derselben Farbe, das durch eine Linie mit ihm
verbunden ist:

<!-- src: 5e35979e1a6d -->
![Eine geöffnete Platte mit ihrem violetten Etikett](../images/de/paneling-08-tag.png)

<!-- src: abbdc0c2e75a -->
- Steht der Mauszeiger auf dem Etikett, wird der Körper hervorgehoben, und es wird angezeigt, wem er
  folgt.
- Ein Klick auf das Etikett wählt den Körper aus. Bei gedrückter Umschalttaste wird er zur Auswahl
  hinzugefügt oder daraus entfernt.
- Ein Klick mit der rechten Maustaste öffnet das Menü des Etiketts. Es enthält “Verknüpfung lösen”
  für einen Abdruck und “Abtrennen” für einen erzeugten Körper.

<!-- src: e7109f4f832d -->
Die Etiketten verschwinden, sobald Sie ein anderes Werkzeug als “Auswählen” wählen.
