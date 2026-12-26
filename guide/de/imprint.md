<!-- src: 95a41a83f33a -->
# Einprägen

<!-- src: 7b7c0c116ee9 -->
Wenn ein Teil in ein anderes hineinragt, arbeitet “Einprägen” seine Form dort ein und verknüpft die
beiden Teile. Wird das hineinragende Teil verschoben oder geändert, passt sich der Abdruck an. So
entstehen Aussparungen, Nuten oder Zapfenlöcher, die immer passen. Teil **A** ist das Teil, in das
eingearbeitet wird, Teil **B** das Teil, dessen Form eingeprägt wird.

<!-- src: aab31af6e6e6 -->
In diesem Beispiel ragt ein Boden 10 mm tief in eine Korpusseite.

<!-- src: f426e863e1d6 -->
1. “Einprägen” auf der Registerkarte “Zusammenstellen” in der Gruppe “Komponenten” wählen.

<!-- src: 15ce62d9399e -->
   ![“Einprägen” in der Gruppe “Komponenten” des Menübands](../images/de/imprint-01-tool.png)

<!-- src: 1a2887450a1d -->
2. Teil A anklicken, in das das andere hineinragt, hier die Korpusseite.
3. Teil B anklicken, dessen Form eingeprägt wird, hier den Boden.
4. Ein Fenster beschreibt, was geschehen wird. Hier lässt sich ringsum (“Spiel der Öffnung”) und am
   Grund (“Spiel in der Tiefe”) Spiel vorsehen. Auf “Einprägen” klicken.

<!-- src: 5e85d062e395 -->
   ![Das Fenster “Einprägen”](../images/de/imprint-02-dialog.png)

<!-- src: ab0b7ad573fc -->
Die Korpusseite hat jetzt eine Aussparung. Hier ist der Boden ausgeblendet, damit sie zu sehen ist:

<!-- src: 8af81cd44d59 -->
![Die Aussparung für den Boden in der Korpusseite](../images/de/imprint-03-housing.png)

<!-- src: 76149fcfa004 -->
Wird der Boden um 100 mm nach oben verschoben, wandert die Aussparung mit:

<!-- src: 0bacb719838c -->
![Die Aussparung hat sich mit dem Boden verschoben](../images/de/imprint-04-moved.png)

<!-- src: 8b2920548cc3 -->
Die Aussparung ist eine verknüpfte Bearbeitung. Sie lässt sich nicht direkt ändern, sondern richtet
sich nach dem Boden. Im “Navigator” ist die Verknüpfung an beiden Enden am grünen Symbol des
Werkzeugs zu erkennen. In der Zeile der Aussparung steht es links vom Namen, und das Zeichen der
Bearbeitung ist mit einem Schloss versehen. In der Zeile des Bodens steht es rechts. Ist der Boden
in zwei oder mehr Instanzen eingearbeitet, steht ihre Anzahl neben diesem Symbol.

<!-- src: e648e89de338 -->
![Die Aussparung und der Boden im “Navigator”](../images/de/imprint-05-navigator.png)

<!-- src: 2827da40a26e -->
Wenn Sie die Korpusseite öffnen, ist die Aussparung gestrichelt dargestellt, und ein grünes Etikett
zeigt auf sie (siehe [Einen Körper erkennen, der folgt](bodies.md#verknüpfte-körper-erkennen)).

<!-- src: 32a43f441c4a -->
![Die geöffnete Korpusseite mit dem Etikett des Abdrucks](../images/de/imprint-06-tag.png)

<!-- src: 6ab0bd57c284 -->
Es gibt zwei Möglichkeiten, die Aussparung unabhängig zu machen:

<!-- src: 513bbf96977f -->
- Mit der rechten Maustaste auf die Zeile oder das Etikett der Aussparung klicken und “Verknüpfung
  lösen” wählen. Die Aussparung wird zu einer gewöhnlichen Bearbeitung.
- Mit der rechten Maustaste auf die Zeile des Bodens klicken und “Verknüpfungen lösen” wählen. Alle
  Bearbeitungen, die durch den Boden entstanden sind, werden zu gewöhnlichen Bearbeitungen, außer
  denen, an denen noch ein anderes Teil beteiligt ist.

<!-- src: f8878edc8ad9 -->
Die Formen selbst ändern sich dabei nicht.

<!-- src: 3a66363b15b9 -->
Soll eine Form ein für alle Mal und ohne Verknüpfung eingearbeitet werden, verwenden Sie stattdessen
[Abziehen](difference.md) mit “B behalten”.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: e5b575163152 -->
- “Einprägen” arbeitet nur mit ganzen Teilen. In einem geöffneten Teil ist das Werkzeug nicht
  verfügbar, weil sich dort nur Körper auswählen lassen.
