<!-- src: 19f034c3adf9 -->
# Ein Profil bearbeiten

<!-- src: 7b6f733f587b -->
Ein Teil, das mit [Prisma](prism.md), [Quader](cuboid.md), [Zylinder](cylinder.md) oder
[Drehkörper](turn.md) erstellt wurde, behält seine Kontur, das sogenannte Profil. Es lässt sich
später mit dem Werkzeug “Profil” bearbeiten: Sie können eine Ecke oder eine Seite verschieben, die
ganze Kontur versetzen, eine Ecke abrunden oder eine Seite wölben. Das Teil passt sich an.

<!-- src: abdf7012e590 -->
Das Teil mit einem Doppelklick öffnen und anschließend auf seinen Volumenkörper doppelklicken.
Alternativ im “Navigator” in der Zeile des Volumenkörpers auf “Profil” klicken.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 2b64e3fe76e8 -->
Als Beispiel dient ein 400 × 150 mm großer und 18 mm dicker Boden, von oben gesehen.

<!-- src: 4f12aecd4fd0 -->
1. Auf den Boden doppelklicken, um ihn zu öffnen, und erneut doppelklicken, um sein Profil zu
   öffnen. Die Kontur erscheint mit ihren Griffen: An jeder Ecke sitzt ein Quadrat, und auf der
   Seite unter dem Mauszeiger erscheint in der Mitte eine Raute.

<!-- src: c0e63147c690 -->
   ![Das Profil des Bodens mit dem Mauszeiger auf der oberen Seite](../images/de/profile-01-grips.png)

<!-- src: c7c8109af343 -->
2. Die Raute der oberen Seite anklicken, die Höhe der Wölbung eingeben, hier `30`, und mit der
   Eingabetaste bestätigen. Die Seite wölbt sich nach außen.
3. Den Mauszeiger in die Nähe der Ecke oben rechts bewegen. Knapp innerhalb der Ecke erscheint ein
   kleiner runder Griff. Den Griff anklicken: Die Abrundung folgt dem Mauszeiger. Den Radius
   eingeben, hier `40`, und mit der Eingabetaste bestätigen. Die Abrundung geht weiterhin tangential
   in die rechte und in die gewölbte Seite über.

<!-- src: 07be359d70b6 -->
   ![Der Ablauf: den Griff der Ecke anklicken, die Abrundung folgt dem Mauszeiger, 40 eingeben](../images/de/profile-06-fillet.png)

<!-- src: b3740c6f5274 -->
   ![Die gewölbte Seite und die abgerundete Ecke](../images/de/profile-02-edited.png)

<!-- src: 8e9d6b281d9a -->
4. Das Profil mit Esc oder mit einem Klick außerhalb des Teils schließen.

<!-- src: 4503c1e68ad2 -->
Jeder Griff hat genau eine Funktion. Er lässt sich mit einem Klick aufnehmen und mit einem weiteren
absetzen oder aber ziehen. Esc bricht die laufende Änderung ab. Ist sie abgeschlossen, lässt sie
sich in einem einzigen Schritt rückgängig machen.

<!-- src: ebfed2db98e1 -->
- **Eine Ecke** (Quadrat) wird allein verschoben, und ihre beiden Seiten schwenken mit. Bei
  gedrückter Umschalttaste behalten die beiden Seiten ihre Richtung und verschieben sich mit der
  Ecke, sodass ein Rechteck ein Rechteck bleibt. Sobald der Mauszeiger dann auf der Ecke steht,
  werden die beiden Seiten hervorgehoben, und am Mauszeiger erscheint “Seiten beibehalten”. Die Ecke
  rastet an den anderen Ecken des Profils ein, an der Mitte und den Dritteln seiner geraden oder
  gewölbten Seiten und am Mittelpunkt seiner Bögen, auch mit “Rest des Teils ausblenden”. Wenn Sie
  den Mauszeiger kurz auf eine andere Ecke halten, können Sie die verschobene Ecke anschließend an
  ihr ausrichten. Wird die Ecke auf einer Nachbarecke abgesetzt, verschmelzen die beiden, und am
  Mauszeiger erscheint “Ecken verschmelzen”. Beim Klick verschwindet die verschobene Ecke zusammen
  mit der Seite zwischen den beiden Ecken. Die Nachbarecke bleibt an ihrem Platz und behält ihre
  Abrundung. Die Ecke rastet auch an Hilfslinien ein. Wo eine Hilfslinie (Linie, Kreis oder Punkt)
  eine Seite oder die Verlängerung einer der beiden Seiten der Ecke schneidet, erscheint ein Kreuz
  mit “Hilfslinie × Kante”. Das gilt auch für Hilfslinien, die in der Ansicht von oben auf der
  Oberseite des Teils gezeichnet wurden, selbst mit “Rest des Teils ausblenden”.

<!-- src: bc67e09b0c23 -->
  ![Die entlang der unteren Seite verschobene Ecke, am Hilfspunkt eingerastet](../images/de/profile-05-corner-guide.png)

<!-- src: 8fa70cea111b -->
- **Eine Seite** lässt sich an jeder beliebigen Stelle aufnehmen. Sie verschiebt sich parallel, und
  ihre Nachbarseiten werden länger oder kürzer. Eine gewölbte Seite behält ihre Wölbung.
- **Eine Seite bei gedrückter Umschalttaste** versetzt die ganze Kontur. Alle Seiten rücken um
  denselben Abstand nach außen oder innen, wie bei einer Parallellinie rund um das Teil. Sobald der
  Mauszeiger dann auf der Seite steht, wird die ganze Kontur hervorgehoben, und am Mauszeiger
  erscheint “Umriss versetzen”. Die Abrundungen passen sich an: Wird die Kontur größer, wächst der
  Radius nach außen gerundeter Ecken, während der Radius nach innen gerundeter Ecken schrumpft, bis
  die Ecke scharf ist. Scharfe Ecken bleiben scharf. Sie können die Umschalttaste auch während des
  Verschiebens drücken oder loslassen, um zwischen der ganzen Kontur und der einzelnen Seite zu
  wechseln.

<!-- src: ff39f925a89e -->
  ![Die untere Seite, bei gedrückter Umschalttaste gezogen: Die ganze Kontur wird versetzt, und ihre Abrundung wird größer](../images/de/profile-07-offset.png)

<!-- src: db196ed07d89 -->
- **Die Raute** in der Mitte einer Seite bestimmt deren Wölbung: Die Seite verläuft durch den
  Mauszeiger. Wird die Raute auf die Seite zurückgeführt, ist diese wieder gerade. Die Raute rastet
  auch beim Halbkreis ein. Gestrichelte Linien zeigen, was gemessen wird: entweder Sehne und
  Stichhöhe oder den Radius vom Mittelpunkt des Bogens aus. Ein kurzer Druck auf die Kopiertaste
  wechselt zwischen beiden. Ein Doppelklick auf die Raute übernimmt die zuletzt verwendete Wölbung,
  im angezeigten Maß (Stichhöhe oder Radius) und zur selben Seite hin.
- **Der runde Griff** innerhalb einer Ecke bestimmt deren Abrundung. Wird er auf die Ecke
  zurückgeführt, ist diese wieder scharf. Beim Ziehen rastet er bei drei Arten von Radien ein:
  - Die Abrundung trifft tangential auf eine benachbarte Abrundung. Ein grüner Punkt markiert die
    Stelle, an der sich beide berühren, und “Tangential zur nächsten Abrundung” erscheint.
  - Die Abrundung nimmt eine ganze Seite bis zur nächsten scharfen Ecke ein. Auf dieser Ecke
    erscheint ein grüner Punkt mit “Bis zur Ecke”.
  - Die Abrundung endet auf einer Hilfslinie (Linie, Kreis oder Punkt), die eine der beiden Seiten
    schneidet. An dieser Stelle erscheint ein rotes Kreuz mit “Auf der Hilfslinie”. Das gilt auch
    für eine Hilfslinie auf der Oberseite des Teils, sofern sie die Seite von oben gesehen
    schneidet.

<!-- src: 473fdd20857f -->
  ![Die Abrundung einer Ecke, am Hilfspunkt auf der unteren Seite eingerastet](../images/de/profile-04-guide-snap.png)

<!-- src: 79410f8b21a3 -->
- **Ein Doppelklick auf eine gerade Seite** fügt dort eine Ecke hinzu.
- **Entf** entfernt eine Ecke. Auf einem runden Griff macht die Taste die Ecke scharf, auf einer
  Raute macht sie die Seite gerade.

<!-- src: 3de366bf9818 -->
Abrundungen bleiben immer tangential, ganz gleich, was gezogen wird. Eine Abrundung ist nämlich ein
Radius, der zu seiner Ecke gehört, und kein fest gezeichneter Bogen. Eine S-Kurve, also ein Karnies,
ist ein Zickzack aus abgerundeten Ecken. Sie bleibt glatt, auch wenn eine dieser Ecken gezogen wird.

<!-- src: 5754bea605cc -->
## Nur das Profil anzeigen

<!-- src: 9fa6ff96190e -->
Das Profil erscheint dort, wo es gezeichnet wurde, und die anderen Volumenkörper des Teils sind
ringsum blass dargestellt. Bei einem nach oben gezogenen Teil liegt es auf der Unterseite, bei einem
nach unten gezogenen auf der Oberseite und mit “Zentrierte Höhe” in der Mitte. Wurde es auf der
Fläche einer Wand gezeichnet, liegt es auf dieser Fläche. So zeigen Sie nur das Profil an und
blicken senkrecht darauf:

<!-- src: 0860f8908b5b -->
- “Rest des Teils ausblenden” (Umschalt+W), unten in der Ansichtsleiste, zeigt nur noch die Kontur
  und ihre Griffe. Der Volumenkörper selbst und die anderen Volumenkörper des Teils sind
  ausgeblendet.
- “Oben” in den “Standardansichten” richtet den Blick senkrecht auf das Profil, egal wie das Teil im
  Raum liegt. Mit der “Parallelprojektion” sieht es aus wie eine Zeichnung.

<!-- src: 08be6b87de22 -->
![Das Profil allein, von oben gesehen](../images/de/profile-03-alone.png)

<!-- src: 1b0aa42037b3 -->
Ist zusätzlich “Rest des Modells ausblenden” aktiv, holt “Alles zeigen” nur den Volumenkörper ins
Bild. Der Rest des Teils bleibt auch bei den nächsten Profilen ausgeblendet, bis Sie den Rest mit
Umschalt+W wieder anzeigen. Siehe [Die Ansicht](view.md#den-rest-ausblenden).

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: dedc06b25497 -->
Solange ein Griff aufgenommen ist, lassen sich die Werte direkt eintippen. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: dd19c1d15a6a -->
- **Ecke oder Seite** (“Abstand”): Die Strecke, um die verschoben wird, in Richtung der Maus. Für
  eine Ecke lässt sich auch ein Punkt eingeben, `[300;0;0]` oder `<0;20;0>`.
- **Versetzte Kontur** (“Versatz”): Der Abstand zwischen der alten und der neuen Kontur, zum
  Beispiel `10`, auf der Seite, zu der sich die Maus bewegt.
- **Gewölbte Seite** (“Stichhöhe”): Die Höhe der Wölbung, zum Beispiel `30`. Eine gerade Seite wölbt
  sich damit nach außen, bei einem negativen Wert zur anderen Seite. Alternativ den Radius gefolgt
  von `r` eingeben, zum Beispiel `250r`. Wird nach einem kurzen Druck auf die Kopiertaste der Radius
  gemessen (“Radius”), genügt der Radius allein: `250`. Diese Wahl gilt auch für die nächsten
  Rauten.
- **Abrundung** (“Abrundung”): Der Radius, zum Beispiel `40`.
- **Kreisscheibe** (“Radius”): Das Profil eines Zylinders hat nur einen Griff, der den Radius
  bestimmt.
- **Direkt nach einer Änderung**: Wird ein anderer Wert eingegeben, wird die Änderung ausgehend vom
  vorherigen Profil neu ausgeführt. Es bleibt bei einem einzigen Schritt zum Rückgängigmachen. Geben
  Sie zum Beispiel nach der Wölbung von `30` den Wert `50` ein, wölbt sich die Seite um 50 mm statt
  um 30 mm. Das gilt für alle oben genannten Werte und auch nach einem Doppelklick, der die letzte
  Wölbung oder die letzte Abrundung übernommen hat. Der Ausgangswert, zum Beispiel ein Abstand von
  `0`, stellt das vorherige Profil wieder her. Wurde eine Ecke per Doppelklick hinzugefügt oder mit
  Entf entfernt, ist das nicht möglich, weil dabei kein Wert eingegeben wird.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: 94c0ed45ee2d -->
| Griff | Taste | Wirkung |
|---|---|---|
| Ecke | Umschalt gehalten | Die Richtung ihrer Seiten beibehalten |
| Seite | Umschalt gehalten | Die ganze Kontur versetzen |
| Ecke | → ← ↑ | Die Verschiebung auf die rote, grüne oder blaue Achse fixieren |
| Ecke | Entf | Die Ecke entfernen |
| Ecke | Auf einer Nachbarecke absetzen | Die beiden Ecken verschmelzen |
| Gerade Seite | Doppelklick | Eine Ecke hinzufügen |
| Raute | Option kurz drücken | Zwischen Stichhöhe und Radius wechseln, für Anzeige und Eingabe |
| Raute | Doppelklick | Die letzte Wölbung erneut verwenden |
| Raute | Entf | Die Seite gerade machen |
| Runder Griff | Umschalt gehalten, Doppelklick | Den letzten Abrundungsradius erneut verwenden |
| Runder Griff | Entf | Die Ecke scharf machen |
| Alle | Esc | Die laufende Änderung abbrechen; ist keine im Gange, das Profil schließen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 0f09c50d283d -->
- Wird ein Griff dort abgesetzt, wo er aufgenommen wurde, entsteht kein Schritt zum
  Rückgängigmachen.
- Ist eine Abrundung zu groß für ihre Seiten, wird sie verkleinert, und ihr runder Griff wird zum
  Halbmond. Steht der Mauszeiger darauf, nennt das Maß beide Radien, “300 · angefordert 400”, und
  der angeforderte Bogen erscheint gestrichelt. Der angeforderte Radius bleibt gespeichert und gilt
  wieder, sobald genug Platz ist.
- Teilen sich zwei Abrundungen eine zu kurze Seite, werden beide verkleinert, bis sie ohne Knick
  aufeinandertreffen. Soll die eine Abrundung die andere berühren, ohne sie zu verkleinern, ihren
  runden Griff ziehen, bis er einrastet.
- Das Profil eines Drehkörpers wird genauso bearbeitet. Eine Ecke oder eine Seite hält an der Achse
  an und kann sie nicht überschreiten. Eine Ecke, die auf der Achse liegt, gleitet an ihr entlang.
  Die Kontur lässt sich nicht versetzen, weil sich die Seite auf der Achse sonst von ihr lösen
  würde.
- Der “Versatz” beim [Prisma](prism.md) funktioniert anders: Dort wird die Kontur versetzt, die
  gerade gezeichnet wird, und erst danach erhält sie die Abrundungen mit dem angeforderten Radius.
  Hier wird das fertige Teil versetzt, und seine Abrundungen werden mit ihm größer oder kleiner.
- Die Dicke wird nicht hier eingestellt, sondern mit [Strecken](stretch.md). Wird das Teil auf der
  Seite gestreckt, auf der das Profil gezeichnet wurde, verschiebt sich das Profil mit der Fläche.
  Wird es auf der anderen Seite gestreckt, bleibt das Profil, wo es ist.
- “Der Umriss würde sich kreuzen oder hätte keine Fläche mehr: nicht angewendet”: Diese Meldung
  erscheint auch, wenn eine Ecke auf einer anderen, nicht benachbarten Ecke abgesetzt wird.
- “Mindestens drei Ecken oder eine gewölbte Seite sind nötig: nicht angewendet”: Das geschieht zum
  Beispiel, wenn eine Ecke eines Dreiecks entfernt oder verschmolzen wird.
- “Eine Ecke hätte keinen Winkel mehr, ihr Bogen wäre tangential zur Nachbarseite: nicht
  angewendet”: Die Stichhöhe hat ihre Grenze erreicht. Stehen die Nachbarseiten rechtwinklig zur
  Seite, liegt sie beim Halbkreis, also bei der halben Länge der Seite. Knapp darunter ist die
  Wölbung möglich.
- “Diese Ecke kann nicht abgerundet werden: Ihre Seiten gehen dort bereits ohne Winkel ineinander
  über”.
- “Radius zu klein für diese Seite: mindestens 200”: Ein mit `r` eingegebener Radius muss mindestens
  halb so groß sein, wie die Seite lang ist.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 4a548cd7926f -->
- [Prisma](prism.md): eine Kontur zeichnen und dabei Ecken abrunden und Seiten wölben.
- [Drehkörper](turn.md): ein halbes Profil um eine Achse drehen.
- [Strecken](stretch.md): die Dicke ändern.
