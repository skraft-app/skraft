<!-- src: 0c57280450a4 -->
# Prisma

<!-- src: 7c304ef84382 -->
Das “Prisma” zeichnet ein Teil aus einer freien Kontur, die anschließend aufgedickt wird: einen
Winkel, ein Knotenblech, eine Konsole, einen ausgeschnittenen Fuß. Die Kontur Punkt für Punkt
zeichnen, schließen und ihr dann ihre Dicke geben.

<!-- src: 26d6e550eec9 -->
Wo: Registerkarte “Bauen”, Gruppe “Zeichnen”. Tastenkürzel: P.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 11b50dce8867 -->
1. “Prisma” wählen.

<!-- src: 496d003dbe13 -->
   ![“Prisma” in der Gruppe “Zeichnen” des Menübands](../images/de/prism-01-tool.png)

<!-- src: 6abd24d97afe -->
2. Den ersten Punkt anklicken, dann jede Ecke der Kontur. Eine Länge lässt sich auch eingeben:
   Sie wird in Richtung der Maus angetragen. Hier ein L-förmiger Winkel, 300 mal 300, 60 breit.

<!-- src: 15bf91608dca -->
   ![Die Geste: die Ecken nacheinander angeklickt, die Kontur geschlossen, dann die Dicke, 18](../images/de/prism-05-gesture.png)

<!-- src: 406b63c584d3 -->
3. Die Kontur schließen: einen bereits gesetzten Punkt erneut anklicken, doppelklicken oder die
   Eingabetaste drücken.
4. Die Maus für die Dicke nach oben bewegen und klicken, oder die Dicke eingeben: `18`, dann die
   Eingabetaste.

<!-- src: 71af2f558dab -->
   ![Der fertige Winkel: 18 dick](../images/de/prism-03-bracket.png)

<!-- src: f5428734b528 -->
Die Kontur bleibt auch danach änderbar: Sie ist das Profil des Teils und erscheint wieder, wenn
das Teil geöffnet wird ([Ein Profil bearbeiten](profile.md)). In einem geöffneten Teil gezeichnet,
wird das Prisma zu einem seiner Körper, der Material hinzufügt oder wegnimmt
([Das Modellierprinzip](modelling.md)).

<!-- src: 5583307934df -->
### Beim Zeichnen abrunden und wölben

<!-- src: b2962ad29c52 -->
Das “Prisma” zeichnet nur gerade Seiten: Gesetzt werden die Ecken. Die Kurven entstehen danach,
noch während des Zeichnens, mit zwei Griffen. Sie erscheinen ab dem dritten Punkt auf dem bereits
gesetzten Abschnitt, sobald der Mauszeiger in ihre Nähe kommt:

<!-- src: 0584f5bd7a22 -->
- **der runde Griff** innerhalb einer Ecke bestimmt ihre Abrundung: Ihn zu ziehen rundet die Ecke
  ab, ihn auf die Ecke zurückzuführen macht sie wieder scharf; beim Ziehen rastet er dort ein, wo
  er auf eine benachbarte Abrundung trifft oder die nächste Ecke erreicht (ein grüner Punkt), und
  dort, wo die Abrundung auf einer Hilfslinie endet, die eine Seite schneidet (ein rotes Kreuz),
  wie im Werkzeug Profil;
- **die Raute** in der Mitte einer Seite bestimmt ihre Wölbung: Sie zu ziehen wölbt die Seite, sie
  auf die Seite zurückzuführen macht diese wieder gerade.

<!-- src: 1378ebc17b3e -->
Ein Griff wird mit einem Klick genommen und mit einem weiteren abgesetzt, oder er wird gezogen.
Unter dem Mauszeiger blendet er die Seite aus, die sonst dem Zeiger folgt: Ein Klick nimmt dann
den Griff und setzt keinen Punkt. Solange er gehalten wird, lässt sich sein Wert eingeben. Esc
lässt ihn los, ohne etwas zu ändern, und das Zeichnen geht dort weiter, wo es stand. Eine gehaltene
Raute zeigt ihr Maß gestrichelt: die Sehne und die Stichhöhe oder den Radius ab der Mitte des
Bogens; ein kurzer Druck auf die Kopiertaste wechselt zwischen beiden.

<!-- src: c70364ac3167 -->
Für ein Karniesprofil, eine S-Kurve: das Zickzack seiner Tangenten zeichnen, dann dessen zwei
Ecken abrunden. Die beiden Abrundungen gehen tangential ineinander über; sind sie zu groß für die
Seite zwischen ihnen, werden sie verkleinert, bis sie sich treffen.

<!-- src: 5b32373c4647 -->
1. Die ersten Ecken des Zickzacks zeichnen. Hier eine Profilleiste von 96 mal 38.
2. Den runden Griff einer Ecke nehmen und ihren Radius eingeben: `40`, dann die Eingabetaste.
3. Die nächste Ecke setzen, dann die zweite Ecke auf dieselbe Weise abrunden.

<!-- src: 8de0e398d844 -->
   ![Die zweite Ecke des Karniesprofils beim Abrunden](../images/de/prism-05-rounding.png)

<!-- src: 2c8e2b1c9cea -->
4. Die Kontur schließen, die Maus nach oben bewegen und die Länge der Profilleiste eingeben: `100`.

<!-- src: 93638be8bc48 -->
   ![Die fertige Profilleiste](../images/de/prism-06-moulding.png)

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 6c1781bfce4a -->
- **Eine gerade Seite** (“Länge”): `300`, vom letzten Punkt aus in Richtung der Maus. Oder ein
  Punkt: `[300;0;0]` in den Achsen, `<0;60;0>` vom letzten Punkt aus.
- **Eine Abrundung**, ihr runder Griff gehalten (“Abrundung”): ihr Radius, `40`.
- **Eine gewölbte Seite**, ihre Raute gehalten (“Stichhöhe”): die Höhe ihrer Wölbung, `5`, nach
  außen (negativ: nach innen); oder ihr Radius gefolgt von `r`, `40r`. Wird sie über ihren Radius
  gemessen (“Radius”, nach einem kurzen Druck auf die Kopiertaste): nur der Radius, `40`.
- **Die Dicke** (“Höhe”): `18`.
- **Der Versatz** und **die Abrundung**, jederzeit: `3x`, `5r`.
- **Von einer Ecke aus**: die Abstände des ersten Punkts zur Ecke, `20` oder `20;30`.
- **Direkt nach dem Prisma**: Eine andere Dicke, `22`, erzeugt es an seinem Platz neu, mit
  derselben Kontur. Es behält den Namen, den es gerade erhalten hat, und nur ein einziger Schritt
  ist rückgängig zu machen.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 39a92d288ddf -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband.

<!-- src: 52cbe36b19e8 -->
![Die Optionen von “Prisma”, nummeriert wie unten](../images/de/prism-04-options.png)

<!-- src: 79dbb617994d -->
1. **“Versatz”**: versetzt die fertige Kontur, nicht die Dicke: positiv nach außen, negativ nach
   innen. Die gezeichnete Kontur bleibt gestrichelt, die fertige erscheint als durchgezogene
   Linie.
2. **“Abrundung”**: rundet alle Ecken mit einem Radius ab, nach dem Versatz. Eine mit ihrem runden
   Griff abgerundete Ecke behält ihren eigenen Radius. Eine Abrundung, die für ihre Seiten zu groß
   ist, wird verkleinert, und ihr runder Griff wird zum Halbmond.
3. **“Umgekehrt”**: Neue Punkte werden vor dem ersten statt nach dem letzten angefügt: Die Kontur
   kann an beiden Enden wachsen.
4. **“Zentrierte Höhe”**: Die Dicke erstreckt sich gleich weit zu beiden Seiten der Kontur.
5. **“Von einer Ecke aus”**: Der erste Punkt wird von der Ecke aus gemessen, die dem Mauszeiger am
   nächsten liegt.
6. **“Zeichnen in”**: Das Prisma kommt in das Modul des Teils, auf das der erste Klick zeigt.
7. **“Pipette”**: Das Prisma übernimmt das Material des Teils, auf das der erste Klick zeigt.
8. **“Teile benennen”**: fragt nach dem Namen des Prismas, sobald es fertig ist.

<!-- src: 5ac107f88e0a -->
Die Optionen bleiben von einem Mal zum nächsten erhalten, außer “Von einer Ecke aus”. “Versatz”,
“Zentrierte Höhe”, “Zeichnen in”, “Pipette” und “Teile benennen” gelten auch für die anderen Formen
([Quader](cuboid.md)); in einem geöffneten Teil verschwinden die letzten drei.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: ee1f0a7847f6 -->
Auf dem Mac ist die Kopiertaste Option und die andere Taste Cmd, sonst Strg und Alt.

<!-- src: 04090f43704a -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Erster Punkt | → ← ↑ | Senkrecht zur roten, grünen oder blauen Achse zeichnen (↑: flach) |
| Erster Punkt | ↓ | In der Ebene der Fläche unter dem Mauszeiger zeichnen |
| Erster Punkt | Option gehalten | Der erste Punkt in der Mitte der Fläche unter dem Mauszeiger |
| Erster Punkt | Option gehalten, dann Umschalt | Die Kontur der Fläche unter dem Mauszeiger wird zur Kontur des Prismas |
| Erster Punkt | Cmd | “Von einer Ecke aus” umschalten |
| Punkte | → ← ↑ | Die Seite auf die rote, grüne oder blaue Achse fixieren; ↓ gibt sie frei |
| Punkte | Umschalt gehalten | Die vorgeschlagene Richtung beibehalten |
| Punkte | Umschalt, kurzer Druck | Eine Hilfslinie vom letzten Punkt zum Mauszeiger setzen (ohne gehaltenen Griff) |
| Punkte | Option | “Umgekehrt” umschalten (ohne gehaltene Raute) |
| Punkte | Klick auf einen runden Griff oder Ziehen | Die Ecke abrunden |
| Punkte | Klick auf eine Raute oder Ziehen | Die Seite wölben |
| Raute gehalten | Option, kurzer Druck | Die Stichhöhe oder den Radius messen und eingeben |
| Punkte | Doppelklick oder Eingabe ohne Wert | Die Kontur schließen |
| Punkte | Esc | Den gehaltenen Griff loslassen, sonst den letzten Punkt entfernen |
| Höhe | Umschalt gehalten, Doppelklick | Die letzte Dicke übernehmen |
| Höhe | Option gehalten | Bis zur ersten Fläche gehen, die im Weg liegt |
| Höhe | Option, kurzer Druck | “Zentrierte Höhe” umschalten |
| Höhe | Esc | Zurück zu den Punkten, alle bleiben erhalten |

<!-- src: fc9db4c5650e -->
Ab drei Punkten rastet der Mauszeiger auf einem bereits gesetzten Punkt ein, wenn er in dessen Nähe
kommt, und ein Klick darauf schließt die Kontur. Er richtet sich auch entlang der Achsen an den
gesetzten Punkten aus.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 3217cd1317b6 -->
- Die Ebene der Kontur ergibt sich aus den ersten Punkten: die der Fläche unter dem Mauszeiger,
  die des Bodens oder die senkrechte Ebene durch die ersten zwei Punkte; ab drei Punkten steht sie
  fest. Eine Pfeiltaste beim ersten Punkt legt sie von Anfang an fest.
- “Zum Schließen des Umrisses sind mindestens drei Punkte nötig”.
- “Der Umriss kreuzt sich: Er kann nicht geschlossen werden”: Zwei Seiten schneiden sich.
- “Der Umriss läuft an einer Ecke ohne Winkel in sich zurück (ein zum Nachbarn tangentialer Bogen): Er kann nicht geschlossen werden”.
- “Radius zu klein für diese Seite: mindestens 20”: Ein mit `r` für eine Raute eingegebener Radius
  muss mindestens halb so groß sein wie die Seite.
- Die runden Griffe und die Rauten erscheinen nur auf Seiten, die auf dem Bildschirm lang genug
  sind: bei einer kleinen Kontur hineinzoomen.
- “Diese Fläche hat Kanten, die weder gerade noch Bögen sind (Ellipse, freie Kurve): nicht unterstützt”:
  Die als Ganzes übernommene Fläche (Option, dann Umschalt) hat einen gekrümmten Rand, der kein
  Kreisbogen ist.
- “Leeres Prisma: Höhe ist null”: Die Dicke ist null.
- “Der Versatz lässt nichts von der Form übrig”: ein negativer “Versatz”, der größer ist als die
  halbe Breite der Kontur.
- “Durch den Versatz würde sich der Umriss kreuzen”: Der “Versatz” würde eine Kerbe schließen oder
  eine Engstelle abschnüren; aus einer Kontur können nicht zwei Stücke werden.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 2e62716a4774 -->
- [Quader](cuboid.md), [Zylinder](cylinder.md), [Regelmäßiges Prisma](regular-prism.md): die
  einfachen Formen.
- [Drehkörper](turn.md): eine Kontur, die um eine Achse gedreht statt aufgedickt wird.
- [Ein Profil bearbeiten](profile.md): die Ecken und Seiten verschieben, nachträglich abrunden und
  wölben.
- [Das Modellierprinzip](modelling.md): Teile, Körper, Profile.
