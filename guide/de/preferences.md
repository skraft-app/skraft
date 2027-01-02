<!-- src: dc05e7c48b7e -->
# Die Einstellungen

<!-- src: fe359c4d1528 -->
In den “Einstellungen” passen Sie Skraft an Ihre Arbeitsweise an: Sprache, Einheiten, Maus, Farben
und Tastenkürzel. Sie öffnen sich mit der Schaltfläche rechts in der Titelleiste oder mit ⌘, (Strg+,
wenn Sie keinen Mac verwenden).

<!-- src: 2ad4585efdcd -->
Eine Änderung wirkt sofort und wird ohne Bestätigung gespeichert. Das Schließen des Fensters mit
seinem Kreuz oder mit Esc macht nichts rückgängig. Die Einstellungen gelten für den Benutzer und
damit für alle Dokumente. Nur die Einstellungen auf der Registerkarte “Modell” werden im Dokument
gespeichert.

<!-- src: 6876bd7ab2c1 -->
## Allgemein

<!-- src: ed22937ccb47 -->
- “Sprache”: die Sprache der Benutzeroberfläche. “Systemsprache (Deutsch)” folgt der Sprache des
  Computers.
- “Dokumente beim Start wieder öffnen”: Skraft öffnet beim Start die gespeicherten Dokumente wieder,
  die beim Beenden geöffnet waren.
- “Nach Updates suchen”: Beim Start, höchstens einmal am Tag, fragt Skraft die Nummer der neuesten
  Version ab. Es werden weder persönliche Daten noch Dokumente gesendet.
- “Neuigkeiten anzeigen”: [Neuigkeiten über Skraft](support.md#neuigkeiten) auf der Startseite.
- “Speicher des Verlaufs”: der Platz, den alle Schritte, die sich rückgängig machen oder wiederholen
  lassen, in allen geöffneten Dokumenten zusammen belegen dürfen. Wird er überschritten, entfallen
  die ältesten Schritte. Mit einem höheren Wert können Sie bei großen Modellen weiter zurückgehen.
  Ein niedrigerer Wert schont einen Computer mit wenig Arbeitsspeicher.
- “Fernsteuerung” und “Port der Fernsteuerung”: erlauben einem Skript oder einem KI-Assistenten,
  [Skraft zu steuern](advanced.md#fernsteuerung).

<!-- src: da90bcea2640 -->
In der Webversion fehlen das Wiederöffnen der Dokumente, die Updates und die Fernsteuerung.

<!-- src: 0f400b2ba168 -->
## Modell

<!-- src: 254dc97c2ba4 -->
Diese Einstellungen gehören zum angezeigten Dokument. Sie werden mit ihm gespeichert, und ihre
Änderung lässt sich wie jede andere rückgängig machen. Ist kein Dokument geöffnet, ist die
Registerkarte leer.

<!-- src: 330ec8a1546e -->
![Die Registerkarte “Modell” der Einstellungen](../images/de/preferences-01-model.png)

<!-- src: 47782a82ac82 -->
**“Anzeige”** legt fest, was die Ansicht zeigt:

<!-- src: 0b606847d387 -->
- “Raster”, “Achsen”, “Hilfslinien”, “Silhouetten” und “Tangentiale Kanten”: siehe [Die
  Ansicht](view.md).
- “Rest des Modells ausblenden”: Wenn Sie ein Teil oder ein Modul bearbeiten, verschwindet alles
  darum herum, statt blass dargestellt zu werden.
- “Rest des Teils ausblenden”: Dasselbe gilt für den Rest des Teils, wenn Sie ein Profil oder eine
  Komposition bearbeiten.
- “Kombiniertes Ergebnis anzeigen”: Wenn Sie die Körper eines Teils bearbeiten, wird an ihrer Stelle
  das fertige Teil gezeichnet.

<!-- src: 539d48b754d2 -->
**“Einheiten”** legt fest, wie Maße geschrieben werden:

<!-- src: 4a8ef6991f0c -->
- “Längen”: die Einheit des Dokuments. Sie gilt auch für einen [eingegebenen Wert](values.md) ohne
  Einheit.
- “Dezimalstellen”: die Anzahl der Stellen nach dem Komma, von 0 bis 6. Nur die Anzeige wird
  gerundet, das Modell behält seine genauen Maße.
- “Einheit anzeigen”: "12,5 mm" statt "12,5".
- “Beispiel”: eine Länge in der gewählten Schreibweise. Das Zeichen ~ davor bedeutet, dass sie
  gerundet ist.
- “Währungssymbol”: das Symbol für die Preise der [Materialien](materials.md) und die Kosten. Es lässt
  sich frei eingeben: €, CHF, zł. Skraft rechnet die Beträge nicht um. Ein anderes Symbol ändert nur die
  Anzeige.
- “Kosten”: mit oder ohne Cent. Ein Preis, den Sie eingegeben haben, behält immer seine Cent.

<!-- src: 90343dfcdced -->
Die Position des Symbols und das Tausendertrennzeichen richten sich nach den Einstellungen Ihres Systems.

<!-- src: abf6a582400f -->
Um diese Einstellungen in künftigen Dokumenten zu verwenden, auf “Für neue Modelle verwenden”
klicken. Vorhandene Dokumente ändern sich nicht. Umgekehrt erhält das angezeigte Dokument mit
“Standardeinstellungen übernehmen” die Einstellungen neuer Modelle.

<!-- src: 052b164fe146 -->
## Navigation

<!-- src: 0962ff104ce9 -->
Hier wird festgelegt, wie Maus und Trackpad in der 3D-Ansicht funktionieren: zuerst der
Navigationsstil, der einem anderen Programm nachempfunden ist, dann jede einzelne Geste.

<!-- src: 77723a7713c3 -->
![Die Registerkarte “Navigation” der Einstellungen](../images/de/preferences-02-navigation.png)

<!-- src: 40ca5422241e -->
- **“Navigationsstil”**: “Basierend auf” wählt das Programm, dessen Bedienung Sie gewohnt sind.
  “Drehpunkt der Ansicht” legt fest, worum sich die Ansicht dreht.
- **“Maus”** und **“Trackpad”**: die einzelnen Gesten und ihre Richtung. Näheres steht unter [Maus
  einstellen](view.md#maus-einstellen).
- **“Geschwindigkeiten”**: die Geschwindigkeit beim “Rotieren” und beim “Zoom”. Ist bei “Ziel des
  Zooms” die Option “zum Mauszeiger” angekreuzt, zoomt die Ansicht auf die Stelle unter dem
  Mauszeiger, sonst auf die Mitte der Ansicht.

<!-- src: 65c60dc08e83 -->
“Standardwerte” unten auf der Registerkarte setzt die gesamte Navigation auf den Zustand beim ersten
Start zurück.

<!-- src: 1ee1ffab6329 -->
## Benutzeroberfläche

<!-- src: 2189ee435450 -->
![Die Registerkarte “Benutzeroberfläche” der Einstellungen](../images/de/preferences-03-interface.png)

<!-- src: 84874bffe2a2 -->
- “Design”: “Hell”, “Dunkel” oder “System”, um dem Computer zu folgen.
- “Farbpalette”: die Farben der Benutzeroberfläche, zur Wahl stehen “Marineblau”, “Warm” und
  “Graphit”.
- “Zoom der Oberfläche”: die Größe der Texte und Schaltflächen, von 75 bis 200 %. Mit der Tastatur:
  ⌘+ und ⌘− (sonst Strg) sowie ⌘0 für 100 %. In der Webversion gehören diese Tasten dem Browser.
- “Beschriftungen im Menüband”: die Namen der Werkzeuge unter ihren Symbolen.
- “Bedienfelder”: die Bedienfelder, die der angezeigte Arbeitsbereich zeigt. Jeder Arbeitsbereich
  hat seine eigene Auswahl.

<!-- src: 8b223fa0a369 -->
## Rendern

<!-- src: dc6e8effc482 -->
![Die Registerkarte “Rendern” der Einstellungen](../images/de/preferences-04-render.png)

<!-- src: c91101807b93 -->
- “Qualität”: “Geglättet” liefert die schönsten Bilder. “Einfach” beansprucht die Grafikkarte viel
  weniger, die Kanten sind dafür weniger glatt und die Texturen gröber. Diese Einstellung eignet
  sich, wenn die Ansicht langsam ist oder Skraft zu wenig Grafikspeicher hat.
- “Renderstatistik”: zeigt in einer Ecke der Ansicht, wie aufwendig das Zeichnen der Ansicht ist
  (siehe [Für Fortgeschrittene](advanced.md)).

<!-- src: aab770369221 -->
## Tastenkürzel

<!-- src: 7d3f28552402 -->
Hier stehen alle Befehle nach Menüs geordnet mit ihren Tastenkürzeln. Über das Suchfeld lassen sie
sich nach ihrem Namen oder ihrem Tastenkürzel finden.

<!-- src: ab061450c529 -->
1. Einen Befehl anklicken. An der Stelle seiner Tasten erscheint “Tastenkürzel drücken”.
2. Das neue Tastenkürzel drücken. Esc behält das alte bei. ⌫ entfernt es, und der Befehl hat dann
   keines mehr.

<!-- src: 9d5b3b718321 -->
   ![Ein Befehl, der auf sein Tastenkürzel wartet](../images/de/preferences-05-shortcuts.png)

<!-- src: 95cc652f502a -->
Wurde ein Tastenkürzel geändert, erscheint in seiner Zeile ein Pfeil. Ein Klick darauf stellt das
ursprüngliche wieder her. Ein Warnzeichen weist darauf hin, dass zwei Befehle dasselbe Tastenkürzel
haben. Wenn Sie den Mauszeiger darauf bewegen, wird der andere Befehl genannt. Die Taste für
“Löschen” ist fest und lässt sich nicht ändern.
