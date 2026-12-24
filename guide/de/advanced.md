<!-- src: fb6843c23d1e -->
# Für Fortgeschrittene

<!-- src: 68576e0911a3 -->
Drei Befehle der [“Befehlspalette”](palette.md) helfen zu verstehen, was Skraft tut: um ein
Problem zu melden, eine Verlangsamung zu messen oder die Anwendung von einem Programm steuern zu
lassen.

<!-- src: 5df607d18554 -->
## Die Renderstatistik

<!-- src: a28b6c8f99c0 -->
“Renderstatistik” zeigt in einer Ecke der Ansicht, was das Zeichnen kostet: die Bilder pro
Sekunde, die Zeit für jedes Bild, die gezeichneten Dreiecke und Linien. Das hilft, beim Melden
einer Verlangsamung anzugeben, wo sie liegt. Derselbe Befehl blendet sie wieder aus.

<!-- src: e8e31fc35a8c -->
Die erste Zeile nennt die verwendete Grafikkarte: Ein Computer kann zwei haben. In einem Browser
ist sie nicht bekannt, und die Zeile fehlt.

<!-- src: 11563a286fc8 -->
“Instanzen” zählt die im Bild gezeichneten Teile, “Außerhalb der Ansicht” die ausgelassenen, weil
sie außerhalb der Ansicht liegen: Beim Zoomen auf einen Bereich des Modells sinkt die erste Zahl,
die zweite steigt. “Verfeinerte Teile” zählt die aus der Nähe betrachteten Teile, die mit feineren
Facetten gezeichnet werden, und nennt die feinste verwendete Stufe (von 1 bis 4).

<!-- src: cb1c96a19cb1 -->
![Die Renderstatistik](../images/de/advanced-01-stats.png)

<!-- src: 40372923dec4 -->
## Das Protokoll

<!-- src: 34f7521556cb -->
“Protokoll” öffnet ein Fenster, das auflistet, was im Dokument geschehen ist: die Klicks und
Eingaben, die gewählten Werkzeuge, die ausgeführten Operationen und die Berechnungen des Kernels
mit ihrer Dauer.

<!-- src: 2fe62bcf16b2 -->
![Das Protokoll eines Dokuments, in dem gerade ein Quader gezeichnet wurde](../images/de/advanced-02-journal.png)

<!-- src: 6153144f665c -->
Die Listen oben legen fest, welche Ereignisse gezeigt werden und von wem: “Benutzer”,
“Steuerung” (die Fernsteuerung) oder “Alle”. “Kopieren” kopiert die angezeigten Ereignisse, um
sie einer Problemmeldung beizufügen. Die zweite Registerkarte listet die Berechnungen auf, die
dem Kernel nicht gelungen sind; “Berechnung kopieren” kopiert eine davon, damit sie sich zur
Fehlerbehebung erneut ausführen lässt.

<!-- src: b19061d5630f -->
## Die Fernsteuerung

<!-- src: dc62f79d711e -->
Mit “Fernsteuerung” kann ein Programm auf diesem Computer – ein Skript, ein KI-Assistent – Skraft
steuern: Werkzeuge wählen, klicken, das Modell lesen. Sie ist standardmäßig ausgeschaltet und
akzeptiert nur Programme auf dem Computer selbst. In der Webversion gibt es sie nicht.

<!-- src: 9c827faa153c -->
Ihr Symbol in der Titelleiste, links von den “Einstellungen”, ist grau, solange sie ausgeschaltet
ist; ein Klick öffnet sein Menü: “Fernsteuerung einschalten”, “MCP-Konfiguration kopieren” oder
die Seite “KI-Assistenten verbinden”. Ist sie eingeschaltet, ist das Symbol grün und blinkt bei
jeder Anfrage; sein Menü bietet dann in dieser Reihenfolge “Fernsteuerung ausschalten”, danach
“Steuerkonsole öffnen” oder “Protokoll öffnen”, schließlich “Testbefehl kopieren” oder
“MCP-Konfiguration kopieren” an. Eingestellt wird sie auch in den “Einstellungen”, Registerkarte
“Allgemein”: “Fernsteuerung” und “Port der Fernsteuerung”. Im Protokoll ist als solches
gekennzeichnet, was über die Fernsteuerung geschehen ist.

<!-- src: 76447214808d -->
Ein KI-Assistent wird ein für alle Mal verbunden und modelliert dann in Skraft:
[Einen KI-Assistenten verbinden](ai-assistant.md).

<!-- src: a7073f621c3e -->
### Die Steuerkonsole

<!-- src: cf59e6366017 -->
“Steuerkonsole öffnen” öffnet im Browser die “Steuerkonsole”: Dort lässt sich von Hand
ausprobieren, was ein Programm von Skraft verlangen kann, ohne etwas zu schreiben oder zu
installieren.

<!-- src: e0704201af76 -->
- Links die “Methoden” der Steuerung, als Baum danach geordnet, worauf sie wirken: `model`, dann
  seine Komponenten (`.components`), deren Körper (`.bodies`)… Jede ist dort nach ihrem Verb
  benannt (`list`, `edit`…) und gibt an, ob sie nur liest (“liest”) oder etwas ändert (“ändert”).
  Das Feld “Filtern” sucht in ihrem vollständigen Namen.
- In der Mitte die gewählte Methode: was sie tut, dann ihre Parameter in einem “Formular” (ein
  Punkt wird mit drei Zahlen eingegeben, eine Liste wächst mit “Hinzufügen”) oder als “JSON”, wenn
  Sie es lieber selbst schreiben. “Senden” (⌘ Eingabe oder Strg Eingabe) führt sie in Skraft aus,
  als hätte ein Programm sie verlangt: Was sie tut, ist im Fenster zu sehen und lässt sich wie
  alles andere rückgängig machen.
- Darunter die “Antwort” von Skraft, aufklappbar; bei `app.screenshot` das Bild der Ansicht.
- Der “Verlauf” behält die letzten Aufrufe: Ein Klick lädt einen davon wieder, mitsamt seinen
  Parametern.

<!-- src: 6bdfac98ac4b -->
Ein Beispiel: `tool.input` mit den Eingaben `tool` → `cuboid`, zweimal `click` an den Punkten
`0, 0, 0` und `600, 400, 0`, dann `vcb` → `18` zeichnet eine Platte von 600 × 400 × 18 mm.

<!-- src: b0030f5afc0a -->
Die Konsole funktioniert nur, solange die Fernsteuerung eingeschaltet ist, und nur, wenn sie aus
diesem Menü geöffnet wurde: Die Adresse, die es öffnet, enthält den Schlüssel, den Skraft bei
jedem Start ändert. Wurde Skraft neu gestartet, meldet es die Konsole; dann genügt es, sie aus dem
Menü erneut zu öffnen.
