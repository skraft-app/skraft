<!-- src: bc46ffc68199 -->
# Gruppieren und Gruppierung auflösen

<!-- src: ea387e500d39 -->
Ein geöffnetes Teil zeigt seine Körper: seine Rohlinge und seine Bearbeitungen. Der “Navigator”
listet sie unter dem Teil auf. Hier eine Traverse mit zwei Löchern: ein Rohling und zwei
Bearbeitungen.

<!-- src: a9c88d263b9d -->
![Die Körper der Traverse im “Navigator”](../images/de/bodies-01-navigator.png)

<!-- src: beeee0a5dc6c -->
Körper lassen sich zu einer **Komposition** zusammenfassen: Sie werden gemeinsam verschoben und
gemeinsam kopiert, und eine Bearbeitung in einer Komposition nimmt nur den Rohlingen ihrer
Komposition Material weg.

<!-- src: 50c92dc781cd -->
1. Im geöffneten Teil die zu gruppierenden Körper auswählen: hier die beiden Löcher, mit einem um
   sie nach rechts aufgezogenen Rechteck. Es nimmt nur, was es vollständig enthält: die Löcher,
   nicht den Rohling ([Auswählen](select.md)).

<!-- src: a465d0ce02e6 -->
   ![Die beiden Löcher, von einem Rechteck erfasst, der Rohling nicht](../images/de/bodies-07-window.png)

<!-- src: fa29bb0e01b0 -->
2. In der Registerkarte “Zusammenstellen”, Gruppe “Komponenten”, den Befehl “Gruppieren” wählen
   (Tastenkürzel G).

<!-- src: 82523e7b378d -->
   ![“Gruppieren” in der Gruppe “Komponenten” des Menübands](../images/de/bodies-02-tool.png)

<!-- src: 1b449ab036b0 -->
Die beiden Löcher bilden nun eine Komposition.

<!-- src: 533fb05c8be1 -->
![Die Komposition im “Navigator”](../images/de/bodies-03-grouped.png)

<!-- src: 977ec691447d -->
“Gruppieren” ist überall derselbe Befehl: Außerhalb eines Teils fasst er die ausgewählten Teile zu
einem [Modul](modelling.md#teile-zu-modulen-gruppieren) zusammen, auf einem Blatt die Elemente
zu einer [Komposition](annotate.md#die-kompositionen). “Gruppierung aufheben” daneben macht
rückgängig, was “Gruppieren” getan hat: Eine ausgewählte Komposition gibt ihre Körper an das Teil
zurück, ein Modul seine Teile. Beide stehen auch im Rechtsklick-Menü der Ansicht, für das, was
ausgewählt ist ([Das Menü eines Teils](view.md#das-menü-eines-teils)).

<!-- src: 9a6bd73f3c01 -->
Um einen einzelnen Körper aus einer Komposition zu nehmen, sie mit einem Doppelklick öffnen, dann
im “Navigator” mit der rechten Maustaste auf den Körper klicken und “Aus der Komposition herausnehmen”
wählen. Der Körper kehrt auf die Ebene des Teils zurück.

<!-- src: 29b98740359c -->
![Ein aus der Komposition genommenes Loch](../images/de/bodies-04-moved-out.png)

<!-- src: 5773854c29a6 -->
Bei einer zusammengesetzten Bearbeitung, die selbst eine Bearbeitung enthält, lässt sich die
Gruppierung nicht auflösen: zum Beispiel bei einer Tasche, die um eine Insel herum ausgehoben ist.
Die innere Bearbeitung spart Material des Teils aus; ohne Gruppierung würde sie wie die Tasche
Material wegnehmen, und die Form würde sich ändern. “Gruppierung aufheben” ist dann ausgegraut,
und der Tooltip nennt den Grund.

<!-- src: ba0c47ee2863 -->
![“Gruppierung aufheben”, ausgegraut bei einer Tasche, die eine Insel ausspart](../images/de/bodies-06-ungroup-refused.png)

<!-- src: cb68888b1235 -->
Auch eine Abrundung, eine Fase oder eine Verjüngung enthält Körper: die, die sie verändert. Per
Rechtsklick nimmt “Abrundung entfernen” (“Fase entfernen”, “Verjüngung entfernen”) sie weg und
behält die Körper. “Zweig löschen” im “Navigator” löscht dagegen den Körper mit allem, was er
enthält; auch eine Komposition bietet diesen Befehl an.

<!-- src: 67afc8caedac -->
## Einen Körper vom “Navigator” aus sehen

<!-- src: f7514eef818e -->
Bei geschlossenem Teil listet das Aufklappen seiner Zeile im “Navigator” seine Körper auf. Beim
Zeigen auf einen davon wird er in der Ansicht durch das Teil hindurch gezeichnet: gefüllt mit der
Farbe dessen, was er ist, Rot für eine Bearbeitung, das Material des Teils für einen Rohling;
seine Kanten durchgezogen, wo sie sichtbar sind, gestrichelt, wo das Material sie verdeckt. Eine
Komposition zeigt ihr Ergebnis, ein “Profil” nur seine Kontur.

<!-- src: 8043c51757fb -->
![Ein Loch unter dem Mauszeiger im “Navigator”, durch die Traverse hindurch gezeichnet](../images/de/bodies-05-hover.png)

<!-- src: 4e642cca463c -->
Bei geöffnetem Teil sind seine Körper bereits gezeichnet: Das Zeigen auf eine Zeile markiert den
Körper in der Ansicht.

<!-- src: ecb470ebcee0 -->
## Einen Körper erkennen, der folgt

<!-- src: 898ed18ade6f -->
Manche Körper lassen sich nicht dort ändern, wo sie sind: Sie folgen etwas anderem. Bei geöffnetem
Teil sind ihre Kanten gepunktet; im “Navigator” trägt ihr Zeichen ein Vorhängeschloss. Farbe und
Symbol sagen, wem sie folgen:

<!-- src: 5adb5acb4b9b -->
- **violett, ein erzeugter Körper**: [Beplanken](paneling.md), [Trennen](slice.md) oder
  [Stutzen](trim.md) hat ihn aus einem Quellteil gewonnen. Das Aufklappen seiner Zeile zeigt diese
  Quelle auf violettem Grund: Wird sie geändert, werden alle daraus gewonnenen Teile neu erzeugt.
  Sein Symbol ist das des Werkzeugs mit einem einzigen gefüllten Stück; beim Zeigen auf die Zeile
  steht dort, wie viele Teile aus der Quelle stammen;
- **grün, ein Abdruck**: [Einprägen](imprint.md) hat ihn in der Form eines anderen Teils des
  Modells ausgehoben. Zu ändern ist dieses andere Teil.

<!-- src: ce7b4652cbe9 -->
![Eine Platte im “Navigator”, ihre Quelle aufgeklappt](../images/de/paneling-07-navigator.png)

<!-- src: 007f1f4708b0 -->
In der Ansicht weist ein Etikett in derselben Farbe, durch eine Linie verbunden, auf jeden dieser
Körper hin:

<!-- src: 5e35979e1a6d -->
![Eine geöffnete Platte, ihr violettes Etikett](../images/de/paneling-08-tag.png)

<!-- src: abbdc0c2e75a -->
- darauf zeigen hebt den Körper hervor und sagt, wem er folgt;
- darauf klicken wählt den Körper aus, mit der Umschalttaste wird er der Auswahl hinzugefügt oder
  aus ihr entfernt;
- ein Rechtsklick öffnet sein Menü, mit “Verknüpfung lösen” für einen Abdruck, “Abtrennen” für
  einen erzeugten Körper.

<!-- src: e7109f4f832d -->
Die Etiketten verschwinden, sobald ein anderes Werkzeug als “Auswählen” gewählt wird.
