<!-- src: 0c57280450a4 -->
# Prisma

<!-- src: 7c304ef84382 -->
Mit “Prisma” zeichnen Sie ein Teil mit beliebiger Kontur, zum Beispiel einen Winkel, eine
Knotenplatte, eine Konsole oder ein geschweiftes Bein. Zuerst wird die Kontur Punkt für Punkt
gezeichnet und geschlossen, danach die Dicke angegeben.

<!-- src: 26d6e550eec9 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Zeichnen”. Tastenkürzel: P.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 11b50dce8867 -->
1. “Prisma” wählen.

<!-- src: 496d003dbe13 -->
   ![“Prisma” in der Gruppe “Zeichnen” des Menübands](../images/de/prism-01-tool.png)

<!-- src: 6abd24d97afe -->
2. Den ersten Punkt und danach jede Ecke der Kontur anklicken. Sie können auch die Länge einer Seite
   eingeben. Die Seite verläuft dann in Richtung der Maus. Dieses Beispiel zeigt einen L-förmigen
   Winkel, 300 mal 300 mm groß, mit 60 mm breiten Schenkeln.

<!-- src: 15bf91608dca -->
   ![Ein Prisma zeichnen: Die Ecken nacheinander anklicken, die Kontur schließen, dann die Dicke 18 eingeben](../images/de/prism-05-gesture.png)

<!-- src: 406b63c584d3 -->
3. Die Kontur schließen. Dazu einen bereits gesetzten Punkt erneut anklicken, doppelklicken oder die
   Eingabetaste drücken.
4. Die Maus für die Dicke nach oben bewegen und klicken. Alternativ die Dicke eingeben, hier `18`,
   und mit der Eingabetaste bestätigen.

<!-- src: 71af2f558dab -->
   ![Der fertige Winkel, 18 mm dick](../images/de/prism-03-bracket.png)

<!-- src: f5428734b528 -->
Die Kontur lässt sich auch später noch ändern. Sie ist das Profil des Teils und erscheint wieder,
wenn Sie das Teil öffnen (siehe [Ein Profil bearbeiten](profile.md)). Wird das Prisma in einem
geöffneten Teil gezeichnet, entsteht ein Volumenkörper dieses Teils, der Material hinzufügt oder
entfernt (siehe [Das Modellierprinzip](modelling.md)).

<!-- src: 5583307934df -->
### Beim Zeichnen abrunden und wölben

<!-- src: b2962ad29c52 -->
Mit “Prisma” werden nur gerade Seiten gezeichnet, denn gesetzt werden die Ecken. Rundungen fügen Sie
noch während des Zeichnens mit zwei Arten von Griffen hinzu. Diese erscheinen ab dem dritten Punkt
am bereits gezeichneten Teil der Kontur, sobald ihnen der Mauszeiger nahe kommt:

<!-- src: 0584f5bd7a22 -->
- **Der runde Griff** innerhalb einer Ecke bestimmt ihre Abrundung. Ziehen Sie ihn, wird die Ecke
  abgerundet. Führen Sie ihn auf die Ecke zurück, wird sie wieder scharf. Beim Ziehen rastet er ein,
  wo die Abrundung auf eine benachbarte Abrundung trifft oder die nächste Ecke erreicht (grüner
  Punkt). Er rastet auch ein, wo die Abrundung auf einer Hilfslinie endet, die eine Seite schneidet
  (rotes Kreuz), wie im Werkzeug Profil.
- **Die Raute** in der Mitte einer Seite bestimmt deren Wölbung. Ziehen Sie die Raute, wölbt sich
  die Seite. Führen Sie die Raute auf die Seite zurück, wird die Seite wieder gerade.

<!-- src: 1378ebc17b3e -->
Ein Griff wird mit einem Klick aufgenommen und mit einem weiteren abgesetzt, oder Sie ziehen ihn.
Liegt der Mauszeiger auf einem Griff, wird die Seite ausgeblendet, die sonst dem Mauszeiger folgt:
Ein Klick nimmt dann den Griff auf und setzt keinen Punkt. Solange ein Griff aufgenommen ist, lässt
sich sein Wert eingeben. Mit Esc setzen Sie ihn ab, ohne etwas zu ändern, und zeichnen an derselben
Stelle weiter. Ist eine Raute aufgenommen, zeigen gestrichelte Linien, was gemessen wird: entweder
die Sehne und die Stichhöhe oder der Radius ab der Mitte des Bogens. Ein kurzer Druck auf die
Kopiertaste wechselt zwischen beiden.

<!-- src: c70364ac3167 -->
Für ein Karniesprofil, also eine S-Kurve, zeichnen Sie das Zickzack seiner Tangenten und runden
danach die beiden Ecken ab. Die beiden Abrundungen gehen stets tangential ineinander über. Sind sie
zu groß für die Seite zwischen ihnen, werden sie so weit verkleinert, dass sie sich gerade berühren.

<!-- src: 5b32373c4647 -->
1. Die ersten Ecken des Zickzacks zeichnen. Dieses Beispiel zeigt eine Profilleiste von 96 mal 38
   mm.
2. Den runden Griff einer Ecke aufnehmen, den Radius eingeben, hier `40`, und mit der Eingabetaste
   bestätigen.
3. Die nächste Ecke setzen und die zweite Ecke auf dieselbe Weise abrunden.

<!-- src: 8de0e398d844 -->
   ![Die zweite Ecke des Karniesprofils wird abgerundet](../images/de/prism-05-rounding.png)

<!-- src: 2c8e2b1c9cea -->
4. Die Kontur schließen, die Maus nach oben bewegen und die Länge der Profilleiste eingeben, hier
   `100`.

<!-- src: 93638be8bc48 -->
   ![Die fertige Profilleiste](../images/de/prism-06-moulding.png)

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 6c1781bfce4a -->
- **Eine gerade Seite** (“Länge”): `300`, vom letzten Punkt aus in Richtung der Maus. Auch ein Punkt
  lässt sich eingeben: `[300;0;0]` in den Achsen oder `<0;60;0>` vom letzten Punkt aus.
- **Eine Abrundung**, solange ihr runder Griff aufgenommen ist (“Abrundung”): ihr Radius, `40`.
- **Eine gewölbte Seite**, solange ihre Raute aufgenommen ist (“Stichhöhe”): die Höhe der Wölbung,
  `5`, nach außen oder bei einem negativen Wert nach innen. Möglich ist auch der Radius, gefolgt von
  `r`: `40r`. Haben Sie mit einem kurzen Druck auf die Kopiertaste zur Messung über den Radius
  gewechselt (“Radius”), geben Sie nur den Radius ein: `40`.
- **Die Dicke** (“Höhe”): `18`.
- **Der Versatz** und **die Abrundung**, jederzeit: `3x`, `5r`.
- **Von einer Ecke aus**: die Abstände des ersten Punkts zur Ecke, `20` oder `20;30`.
- **Direkt nach dem Zeichnen**: Wenn Sie eine andere Dicke eingeben, zum Beispiel `22`, wird das
  Prisma an derselben Stelle mit derselben Kontur neu erstellt. Es behält den gerade vergebenen
  Namen. Rückgängig zu machen ist weiterhin nur ein einziger Schritt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 39a92d288ddf -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband.

<!-- src: 52cbe36b19e8 -->
![Die Optionen von “Prisma”, nummeriert wie in der folgenden Liste](../images/de/prism-04-options.png)

<!-- src: 79dbb617994d -->
1. **“Versatz”**: Versetzt die Kontur nach außen oder bei einem negativen Wert nach innen. Die Dicke
   bleibt unverändert. Die gezeichnete Kontur erscheint gestrichelt, die tatsächliche mit
   durchgezogenen Linien.
2. **“Abrundung”**: Rundet alle Ecken mit dem angegebenen Radius ab, und zwar nach dem Versatz. Eine
   Ecke, die Sie mit ihrem runden Griff abgerundet haben, behält ihren eigenen Radius. Ist eine
   Abrundung zu groß für ihre Seiten, wird sie verkleinert, und ihr runder Griff wird zum Halbmond.
3. **“Umgekehrt”**: Neue Punkte werden vor dem ersten statt nach dem letzten Punkt angefügt. So kann
   die Kontur an beiden Enden wachsen.
4. **“Zentrierte Höhe”**: Die Dicke erstreckt sich gleich weit nach beiden Seiten der Kontur.
5. **“Von einer Ecke aus”**: Der erste Punkt wird von der Ecke aus gemessen, die dem Mauszeiger am
   nächsten liegt.
6. **“Zeichnen in”**: Das Prisma wird im Modul des Teils erstellt, das beim ersten Klick unter dem
   Mauszeiger liegt.
7. **“Pipette”**: Das Prisma übernimmt das Material des Teils, das beim ersten Klick unter dem
   Mauszeiger liegt.
8. **“Teile benennen”**: Fragt nach dem Namen des Prismas, sobald es fertig ist.

<!-- src: 5ac107f88e0a -->
Außer “Von einer Ecke aus” bleiben alle Einstellungen für die nächste Verwendung gespeichert.
“Versatz”, “Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten gemeinsam für
alle Formen, die diese Optionen haben (siehe [Quader](cuboid.md)). In einem geöffneten Teil
entfallen die letzten drei.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: ee1f0a7847f6 -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg. Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 04090f43704a -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Erster Punkt | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach liegend) |
| Erster Punkt | ↓ | In der Ebene der Fläche unter dem Mauszeiger zeichnen |
| Erster Punkt | Option gedrückt halten | Den ersten Punkt in die Mitte der Fläche unter dem Mauszeiger setzen |
| Erster Punkt | Option gedrückt halten, dann Umschalt | Die Kontur der Fläche unter dem Mauszeiger für das Prisma verwenden |
| Erster Punkt | Cmd | “Von einer Ecke aus” umschalten |
| Punkte | → ← ↑ | Die Seite auf die rote, grüne oder blaue Achse fixieren (↓: wieder freigeben) |
| Punkte | Umschalt gedrückt halten | Die vorgeschlagene Richtung beibehalten |
| Punkte | Umschalt kurz drücken | Eine Hilfslinie vom letzten Punkt zum Mauszeiger setzen (wenn kein Griff aufgenommen ist) |
| Punkte | Option | “Umgekehrt” umschalten (wenn keine Raute aufgenommen ist) |
| Punkte | Runden Griff anklicken oder ziehen | Die Ecke abrunden |
| Punkte | Raute anklicken oder ziehen | Die Seite wölben |
| Raute aufgenommen | Option kurz drücken | Zwischen Stichhöhe und Radius wechseln, für Messung und Eingabe |
| Punkte | Doppelklick oder Eingabe ohne Wert | Die Kontur schließen |
| Punkte | Esc | Den aufgenommenen Griff ohne Änderung absetzen, sonst den letzten Punkt entfernen |
| Höhe | Umschalt gedrückt halten oder Doppelklick | Die letzte Dicke übernehmen |
| Höhe | Option gedrückt halten | Bis zur ersten Fläche ziehen, auf die das Prisma trifft |
| Höhe | Option kurz drücken | “Zentrierte Höhe” umschalten |
| Höhe | Esc | Zurück zu den Punkten, die alle erhalten bleiben |

<!-- src: fc9db4c5650e -->
Ab drei Punkten rastet der Mauszeiger an einem bereits gesetzten Punkt ein, wenn er ihm nahe kommt.
Ein Klick auf diesen Punkt schließt die Kontur. Der Mauszeiger richtet sich außerdem entlang der
Achsen an den gesetzten Punkten aus.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 3217cd1317b6 -->
- Die ersten Punkte bestimmen die Ebene der Kontur. Das kann die Ebene der Fläche unter dem
  Mauszeiger sein, der Boden oder die senkrechte Ebene durch die ersten beiden Punkte. Ab drei
  Punkten steht die Ebene fest. Mit einer Pfeiltaste legen Sie sie schon beim ersten Punkt fest.
- “Zum Schließen des Umrisses sind mindestens drei Punkte nötig”.
- “Der Umriss kreuzt sich: Er kann nicht geschlossen werden”: Zwei Seiten schneiden sich.
- “Der Umriss läuft an einer Ecke ohne Winkel in sich zurück (ein zum Nachbarn tangentialer Bogen):
  Er kann nicht geschlossen werden”.
- “Radius zu klein für diese Seite: mindestens 20”: Ein Radius, der mit `r` für eine Raute
  eingegeben wird, muss mindestens halb so groß sein wie die Seitenlänge.
- Die runden Griffe und die Rauten erscheinen nur an Seiten, die auf dem Bildschirm lang genug sind.
  Bei einer kleinen Kontur die Ansicht vergrößern.
- “Diese Fläche hat Kanten, die weder gerade noch Bögen sind (Ellipse, freie Kurve): nicht
  unterstützt”: Die als Ganzes übernommene Fläche (Option, dann Umschalt) hat eine gekrümmte Kante,
  die kein Kreisbogen ist.
- “Leeres Prisma: Höhe ist null”: Die Dicke ist null.
- “Der Versatz lässt nichts von der Form übrig”: Der “Versatz” ist negativ und größer als die halbe
  Breite der Kontur.
- “Durch den Versatz würde sich der Umriss kreuzen”: Der “Versatz” würde eine Kerbe schließen oder
  eine Engstelle abschnüren. Eine Kontur kann nicht in zwei Stücke zerfallen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 2e62716a4774 -->
- [Quader](cuboid.md), [Zylinder](cylinder.md) und [Regelmäßiges Prisma](regular-prism.md): die
  einfachen Formen.
- [Drehkörper](turn.md): eine Kontur um eine Achse drehen, statt ihr eine Dicke zu geben.
- [Ein Profil bearbeiten](profile.md): Ecken und Seiten nachträglich verschieben, abrunden und
  wölben.
- [Das Modellierprinzip](modelling.md): Teile, Volumenkörper und Profile.
