<!-- src: fb6843c23d1e -->
# Für Fortgeschrittene

<!-- src: 68576e0911a3 -->
Drei Befehle der [“Befehlspalette”](palette.md) zeigen, was in Skraft vor sich geht. Sie sind
nützlich, um ein Problem zu melden, einer langsamen Darstellung auf den Grund zu gehen oder die
Anwendung von einem Programm steuern zu lassen.

<!-- src: 5df607d18554 -->
## Renderstatistik

<!-- src: a28b6c8f99c0 -->
Die “Renderstatistik” zeigt in einer Ecke der Ansicht, wie aufwendig das Zeichnen ist: die Bilder
pro Sekunde, die Zeit pro Bild und die Anzahl der gezeichneten Dreiecke und Linien. Wenn Sie melden,
dass Skraft langsam ist, lässt sich mit diesen Angaben die Ursache eingrenzen. Derselbe Befehl
blendet die Statistik wieder aus.

<!-- src: e8e31fc35a8c -->
Die erste Zeile nennt die verwendete Grafikkarte, denn manche Computer haben zwei. Im Browser ist
diese Angabe nicht verfügbar, und die Zeile fehlt.

<!-- src: 11563a286fc8 -->
“Instanzen” gibt an, wie viele Teile im Bild gezeichnet werden, “Außerhalb der Ansicht”, wie viele
ausgelassen werden, weil sie nicht im Bild sind. Beim Zoomen auf einen Bereich des Modells sinkt die
erste Zahl, und die zweite steigt. “Verfeinerte Teile” gibt an, wie viele Teile aus der Nähe zu
sehen sind und deshalb mit feineren Facetten gezeichnet werden. Dahinter steht die feinste
verwendete Stufe (von 1 bis 4).

<!-- src: cb1c96a19cb1 -->
![Die Renderstatistik](../images/de/advanced-01-stats.png)

<!-- src: 40372923dec4 -->
## Protokoll

<!-- src: 34f7521556cb -->
“Protokoll” öffnet ein Fenster mit allem, was im Dokument geschehen ist: Klicks und Eingaben,
gewählte Werkzeuge, ausgeführte Operationen und die Berechnungen des Kernels, jeweils mit ihrer
Dauer.

<!-- src: 2fe62bcf16b2 -->
![Das Protokoll eines Dokuments, in dem gerade ein Quader gezeichnet wurde](../images/de/advanced-02-journal.png)

<!-- src: 6153144f665c -->
Mit den Listen oben wählen Sie, welche Ereignisse angezeigt werden und von wem sie stammen:
“Benutzer”, “Steuerung” (die Fernsteuerung) oder “Alle”. “Kopieren” kopiert die angezeigten
Ereignisse, damit Sie sie einer Problemmeldung beifügen können. Auf der zweiten Registerkarte stehen
die fehlgeschlagenen Berechnungen des Kernels. “Berechnung kopieren” kopiert eine davon, sodass sie
sich zur Fehlersuche erneut ausführen lässt.

<!-- src: b19061d5630f -->
## Fernsteuerung

<!-- src: dc62f79d711e -->
Über die “Fernsteuerung” kann ein Programm auf diesem Computer, etwa ein Skript oder ein
KI-Assistent, Skraft bedienen: Werkzeuge wählen, klicken und das Modell auslesen. Sie ist
standardmäßig ausgeschaltet und lässt nur Programme zu, die auf demselben Computer laufen. In der
Webversion gibt es sie nicht.

<!-- src: 9c827faa153c -->
Das Symbol der Fernsteuerung befindet sich in der Titelleiste links von den “Einstellungen”. Bei
ausgeschalteter Fernsteuerung ist es grau. Ein Klick darauf öffnet ein Menü mit “Fernsteuerung
einschalten”, “MCP-Konfiguration kopieren” und der Seite “KI-Assistenten verbinden”. Bei
eingeschalteter Fernsteuerung ist das Symbol grün und blinkt bei jeder Anfrage. Das Menü enthält
dann in dieser Reihenfolge “Fernsteuerung ausschalten”, “Steuerkonsole öffnen”, “Protokoll öffnen”,
“Testbefehl kopieren” und “MCP-Konfiguration kopieren”. Einstellen lässt sich die Fernsteuerung auch
in den “Einstellungen” auf der Registerkarte “Allgemein” unter “Fernsteuerung” und “Port der
Fernsteuerung”. Im Protokoll sind alle Aktionen gekennzeichnet, die über die Fernsteuerung
ausgeführt wurden.

<!-- src: 76447214808d -->
Ein KI-Assistent muss nur einmal verbunden werden und kann danach in Skraft modellieren: siehe
[Einen KI-Assistenten verbinden](ai-assistant.md).

<!-- src: a7073f621c3e -->
### Steuerkonsole

<!-- src: cf59e6366017 -->
“Steuerkonsole öffnen” öffnet die “Steuerkonsole” im Browser. Dort können Sie von Hand ausprobieren,
was ein Programm von Skraft anfordern kann, ohne etwas zu programmieren oder zu installieren.

<!-- src: e0704201af76 -->
- Links stehen die “Methoden” der Fernsteuerung in einer Baumstruktur, geordnet danach, worauf sie
  wirken: `model`, dann seine Komponenten (`.components`), deren Körper (`.bodies`)… Jede Methode
  ist mit ihrem Verb benannt (`list`, `edit`…). Daneben steht, ob sie nur Daten liest (“liest”) oder
  etwas ändert (“ändert”). Das Feld “Filtern” durchsucht die vollständigen Namen.
- In der Mitte steht die gewählte Methode mit einer Beschreibung und ihren Parametern. Diese lassen
  sich in einem “Formular” ausfüllen, in dem ein Punkt aus drei Zahlen besteht und “Hinzufügen” eine
  Liste verlängert, oder direkt als “JSON” schreiben. “Senden” (⌘ Eingabe oder Strg Eingabe) führt
  die Methode in Skraft aus, als hätte ein Programm sie angefordert. Das Ergebnis ist im Fenster von
  Skraft zu sehen und lässt sich wie alles andere rückgängig machen.
- Darunter steht die “Antwort” von Skraft, die sich aufklappen lässt. Bei `app.screenshot` ist es
  das Bild der Ansicht.
- Im “Verlauf” bleiben die letzten Aufrufe gespeichert. Ein Klick lädt einen Aufruf mitsamt seinen
  Parametern erneut.

<!-- src: 6bdfac98ac4b -->
Ein Beispiel: Eine Platte von 600 × 400 × 18 mm entsteht mit `tool.input` und den Eingaben `tool` →
`cuboid`, zweimal `click` an den Punkten `0, 0, 0` und `600, 400, 0` und zuletzt `vcb` → `18`.

<!-- src: b0030f5afc0a -->
Die Konsole funktioniert nur bei eingeschalteter Fernsteuerung und nur, wenn sie über dieses Menü
geöffnet wurde. Die Adresse enthält nämlich einen Schlüssel, der sich bei jedem Start von Skraft
ändert. Wurde Skraft neu gestartet, weist die Konsole darauf hin. Öffnen Sie sie dann einfach erneut
über das Menü.
