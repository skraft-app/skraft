<!-- src: 690bef50dfbf -->
# Quader

<!-- src: 2e3930da69fc -->
Der “Quader” zeichnet ein rechteckiges Teil: ein Brett, eine Platte, ein Bein. Zuerst wird seine
Grundfläche auf dem Boden oder auf einer Fläche gezeichnet, dann erhält er seine Höhe.

<!-- src: 18fdcd08ccac -->
Wo: Registerkarte “Bauen”, Gruppe “Zeichnen”. Tastenkürzel: R.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: c9079ba0ed1d -->
1. “Quader” wählen.

<!-- src: 1f9cafa6187c -->
   ![“Quader” in der Gruppe “Zeichnen” des Menübands](../images/de/shelf-01-cuboid-tool.png)

<!-- src: 4f5189dc8502 -->
2. Die erste Ecke der Grundfläche anklicken. Die Grundfläche legt sich auf die anvisierte Fläche
   oder auf den Boden, wenn keine Fläche unter dem Mauszeiger ist.
3. Die gegenüberliegende Ecke anklicken oder ihre beiden Längen eingeben: `600;400`, dann die
   Eingabetaste.
4. Die Maus für die Höhe nach oben bewegen und klicken oder die Höhe eingeben: `18`, dann die
   Eingabetaste.

<!-- src: 5cdb3c22b300 -->
   ![Die Geste: die erste Ecke angeklickt, die Grundfläche folgt der Maus, 600;400 eingegeben, dann die Höhe, 18](../images/de/cuboid-03-gesture.png)

<!-- src: 9cb8a9bcff48 -->
   ![Ein Quader von 600 × 400 × 18](../images/de/cuboid-01-made.png)

<!-- src: 50597fa354bc -->
Der Quader ist ein Teil: Er erscheint in der “Stückliste” mit seiner Länge, seiner Breite und
seiner Dicke. In einem geöffneten Teil gezeichnet, ist er kein neues Teil, sondern ein
Volumenkörper dieses Teils, der Material hinzufügt oder entfernt
([Das Modellierprinzip](modelling.md)).

<!-- src: 7a45aebd0066 -->
Statt zu klicken, lässt sich auch ziehen: an der ersten Ecke drücken, ziehen, an der
gegenüberliegenden Ecke loslassen.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 6ea9c057d44c -->
Werte werden eingegeben, ohne irgendwohin zu klicken: Sie erscheinen unter “Maße”, unten rechts,
und die Eingabetaste wendet sie an.

<!-- src: e05fe03008c6 -->
- **Die Grundfläche** (“Maße”): `600;400`; `600=` für ein Quadrat; `;400` behält die aktuelle
  Länge und ändert die Breite.
- **Grundfläche und Höhe auf einmal**: `600;400;18` oder `50==` für einen Würfel. Der Quader wird
  sofort erstellt.
- **Die Höhe** (“Höhe”): `18`.
- **Der Versatz**, jederzeit: `3x` (siehe “Versatz” weiter unten).
- **Die Abrundung**, jederzeit: `5r` (siehe “Abrundung” weiter unten).
- **Von einer Ecke aus**: die Abstände zur Ecke, `20` entlang einer Kante, `20;30` auf einer
  Fläche.
- **Direkt nach dem Quader**: Eine andere Höhe, `30`, erstellt ihn an seiner Stelle neu;
  `600;300` erstellt seine Grundfläche neu, die Höhe bleibt; `600;300;30` beides. Seine Seiten
  bleiben auf der Seite, auf der sie gezeichnet wurden, und er behält den Namen, den er gerade
  erhalten hat. Rückgängig zu machen ist nur ein einziger Schritt.

<!-- src: e8fc1e8af542 -->
Ein eingegebener Wert behält die Richtung der Geste: Die Grundfläche dehnt sich zu der Seite aus,
zu der sich die Maus bewegt. Auch eine Berechnung lässt sich eingeben: `600-2*18` oder `@/2` für
die Hälfte des aktuellen Werts. Einheiten, Berechnungen und Listen: [Werte eingeben](values.md).

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 667d11ed9836 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband: Die ersten beiden sind Felder, die
anderen Schaltflächen mit Symbol, die leuchten, wenn die Option aktiv ist. Alle außer “Von einer
Ecke aus” bleiben von einem Mal zum nächsten erhalten.

<!-- src: a554d4af46a3 -->
![Die Optionen von “Quader”, nummeriert wie unten](../images/de/cuboid-02-options.png)

<!-- src: 714ad3c45f12 -->
1. **“Versatz”**: versetzt die Kontur der Grundfläche, nicht die Höhe. Ist er positiv, wächst die
   Grundfläche auf jeder Seite um diese Länge; ist er negativ, schrumpft sie. Die angezeigten und
   eingegebenen Längen bleiben die der gezeichneten, gestrichelten Kontur; der erstellte Quader
   erscheint mit durchgezogener Linie.
2. **“Abrundung”**: rundet die vier Ecken der Grundfläche mit einem Radius ab, nach dem Versatz.
3. **“Zentriert”**: Der erste Klick ist die Mitte der Grundfläche, nicht eine Ecke; die
   eingegebenen Längen sind dann die ganzen Längen.
4. **“Zentrierte Höhe”**: Der Quader dehnt sich nach beiden Seiten der Grundfläche gleich weit
   aus; die eingegebene Höhe ist die ganze Höhe.
5. **“Von einer Ecke aus”**: Der erste Punkt wird von der Ecke aus gemessen, die dem Mauszeiger am
   nächsten liegt: Eingegeben werden seine Abstände zu dieser Ecke.
6. **“Zeichnen in”**: Der Quader kommt in das Modul des Teils, das beim ersten Klick anvisiert
   wird.
7. **“Pipette”**: Der Quader übernimmt das Material des Teils, das beim ersten Klick anvisiert
   wird; die Schaltfläche nimmt die Farbe dieses Materials an.
8. **“Teile benennen”**: fragt nach dem Namen des Quaders, sobald er erstellt ist. Andernfalls
   bietet die Meldung zum erstellten Teil “Umbenennen” an.

<!-- src: a0bdb1ea661b -->
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die sie haben: In einer eingestellt, sind sie es auch in den anderen. In einem
geöffneten Teil entfallen die letzten drei: Was dort gezeichnet wird, ist ein Volumenkörper des
Teils, kein neues Teil.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: ee1f0a7847f6 -->
Auf dem Mac ist die Kopiertaste Option und die andere Taste Cmd, sonst Strg und Alt.

<!-- src: aa28e2ce92f7 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Erste Ecke | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach) |
| Erste Ecke | ↓ | In der Ebene der anvisierten Fläche zeichnen |
| Erste Ecke | Option gehalten | Der erste Punkt in der Mitte der anvisierten Fläche |
| Erste Ecke | Option gehalten, dann Umschalt | Die ganze anvisierte Fläche wird zur Grundfläche |
| Erste Ecke | Cmd | “Von einer Ecke aus” umschalten |
| Gegenüberliegende Ecke | Pfeiltasten | Die Ebene der Grundfläche fixieren |
| Gegenüberliegende Ecke | Option | “Zentriert” umschalten |
| Gegenüberliegende Ecke | Doppelklick | Die letzte Höhe übernehmen: Der Quader ist erstellt |
| Höhe | Umschalt gehalten | Die letzte Höhe übernehmen |
| Höhe | Option gehalten | Bis zur ersten getroffenen Fläche gehen |
| Höhe | Option, kurz gedrückt | “Zentrierte Höhe” umschalten |
| Alle | Esc | Einen Schritt zurückgehen |
| Alle | Eingabe | Den eingegebenen Wert anwenden |

<!-- src: e82c8419ba9a -->
Die gegenüberliegende Ecke rastet am Quadrat ein, wenn sie in dessen Nähe kommt. Die Höhe rastet
an der Höhe eines anvisierten Punkts oder einer anvisierten parallelen Fläche ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 0f1a6122e354 -->
- Die Grundfläche folgt dem, worauf der Mauszeiger zeigt: Der erste Klick auf eine Fläche legt sie
  auf diese Fläche; auf einer schrägen Kante folgen ihre Seiten der Kante; eine gegenüberliegende
  Ecke senkrecht über der ersten stellt die Grundfläche aufrecht.
- “Leerer Quader: Ein Maß ist null”: Eine Länge oder die Höhe ist null; es wird nichts erstellt.
- “Leere Grundfläche: eine gegenüberliegende Ecke wählen”: Die gegenüberliegende Ecke ist die
  erste Ecke.
- “Leere Grundfläche: Zwei Längen sind nötig”: Für die Grundfläche wurde nur eine Länge
  eingegeben.
- “Abrundung zu groß: höchstens die Hälfte der kurzen Seite der erstellten Grundfläche”: die
  “Abrundung” verkleinern.
- “Der Versatz lässt nichts von der Form übrig”: Ein negativer “Versatz” ist größer als die halbe
  Breite der Grundfläche.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: cf933553faa5 -->
- [Zylinder](cylinder.md), [Regelmäßiges Prisma](regular-prism.md), [Prisma](prism.md),
  [Drehkörper](turn.md): die anderen Formen, mit denselben gemeinsamen Optionen.
- [Das Modellierprinzip](modelling.md): Teile, Volumenkörper, Kopien.
- [Strecken](stretch.md): die Länge eines Quaders nachträglich ändern.
