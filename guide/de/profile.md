<!-- src: 19f034c3adf9 -->
# Ein Profil bearbeiten

<!-- src: 7b6f733f587b -->
Ein Teil, das mit [Prisma](prism.md), [Quader](cuboid.md), [Zylinder](cylinder.md) oder
[Drehkörper](turn.md) erstellt wurde, behält seine Kontur: sein Profil. Es lässt sich
nachträglich mit dem Werkzeug “Profil” bearbeiten: eine Ecke oder eine Seite verschieben, die
ganze Kontur versetzen, eine Ecke abrunden, eine Seite wölben. Das Teil folgt.

<!-- src: abdf7012e590 -->
Wo: das Teil mit einem Doppelklick öffnen, dann seinen Volumenkörper mit einem weiteren
Doppelklick. Oder im “Navigator” in der Zeile des Volumenkörpers auf “Profil” klicken.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 2b64e3fe76e8 -->
Hier ein Boden von 400 mal 150, 18 dick, von oben gesehen.

<!-- src: 4f12aecd4fd0 -->
1. Den Boden doppelklicken, um ihn zu öffnen, dann erneut doppelklicken, um sein Profil zu
   öffnen. Die Kontur erscheint mit ihren Griffen: ein Quadrat an jeder Ecke; unter dem
   Mauszeiger eine Raute in der Mitte der Seite, auf die er zeigt.

<!-- src: c0e63147c690 -->
   ![Das Profil des Bodens, die obere Seite unter dem Mauszeiger](../images/de/profile-01-grips.png)

<!-- src: c7c8109af343 -->
2. Die Raute der oberen Seite anklicken, dann die Höhe ihrer Wölbung eingeben: `30`, dann die
   Eingabetaste. Die Seite wölbt sich nach außen.
3. Den Mauszeiger der Ecke oben rechts nähern: Knapp innerhalb erscheint ein kleiner runder
   Griff. Ihn anklicken: Die Abrundung folgt dem Mauszeiger. Den Radius eingeben: `40`, dann
   die Eingabetaste. Die Abrundung bleibt tangential zur rechten wie zur gewölbten Seite.

<!-- src: 07be359d70b6 -->
   ![Die Geste: der Griff der Ecke angeklickt, die Abrundung, die dem Mauszeiger folgt, dann 40 eingegeben](../images/de/profile-06-fillet.png)

<!-- src: b3740c6f5274 -->
   ![Die gewölbte Seite und die abgerundete Ecke](../images/de/profile-02-edited.png)

<!-- src: 8e9d6b281d9a -->
4. Esc oder ein Klick außerhalb des Teils schließt das Profil.

<!-- src: 4503c1e68ad2 -->
Jeder Griff hat nur eine Geste. Er wird mit einem Klick aufgenommen und mit einem weiteren
abgesetzt oder aber gezogen; Esc bricht die laufende Geste ab. Danach lässt sich jede Geste in
einem Zug rückgängig machen.

<!-- src: ebfed2db98e1 -->
- **Eine Ecke** (Quadrat) wird allein verschoben: Ihre beiden Seiten schwenken mit. Bei
  gehaltener Umschalttaste behalten ihre beiden Seiten ihre Richtung und verschieben sich mit
  ihr: Ein Rechteck bleibt ein Rechteck. Schon beim Darüberfahren leuchten diese beiden Seiten
  auf, und der Mauszeiger zeigt es an: “Seiten beibehalten”.
  Die Ecke rastet an den anderen Ecken des Profils ein, an der Mitte und den Dritteln seiner
  geraden oder gewölbten Seiten und am Mittelpunkt seiner Bögen, auch mit “Rest des Teils ausblenden”;
  eine Ecke, auf die kurz gezeigt wird, wird verfolgt, um sich danach an ihr auszurichten.
  Auf einer Nachbarecke abgesetzt, verschmilzt sie mit ihr: Der Mauszeiger zeigt
  “Ecken verschmelzen”. Beim Klick verschwindet die verschobene Ecke samt der Seite, die beide
  verband; die Nachbarecke bleibt an ihrem Platz und behält ihre Abrundung.
  Sie rastet auch an den Hilfslinien ein: Wo eine Hilfslinie (Linie, Kreis oder Punkt) eine
  Seite oder die Verlängerung einer der Seiten der Ecke schneidet, zeigt ein Kreuz dies mit
  “Hilfslinie × Kante” an. Eine von oben gesehen auf der Oberseite des Teils gezogene
  Hilfslinie zählt ebenfalls, auch mit “Rest des Teils ausblenden”.

<!-- src: bc67e09b0c23 -->
  ![Die Ecke entlang der unteren Seite verschoben, am Hilfspunkt eingerastet](../images/de/profile-05-corner-guide.png)

<!-- src: 8fa70cea111b -->
- **Eine Seite**, an beliebiger Stelle gefasst, verschiebt sich parallel zu sich selbst; ihre
  Nachbarn werden länger oder kürzer. Eine gewölbte Seite behält ihre Wölbung.
- **Eine Seite bei gehaltener Umschalttaste** versetzt die ganze Kontur: Alle Seiten rücken um
  denselben Abstand nach außen oder innen, wie eine parallel um das Teil gezogene Linie. Schon
  beim Darüberfahren leuchtet die ganze Kontur auf, und der Mauszeiger zeigt “Umriss versetzen”.
  Die Abrundungen folgen: Wird die Kontur größer, wächst der Radius einer nach außen gerundeten
  Ecke, und der einer nach innen gerundeten schrumpft, bis die Ecke scharf ist. Scharfe Ecken bleiben scharf. Die Umschalttaste lässt
  sich während der Geste loslassen oder drücken: So wechselt sie zwischen der einzelnen Seite
  und der ganzen Kontur.

<!-- src: ff39f925a89e -->
  ![Die untere Seite mit der Umschalttaste gezogen: Die ganze Kontur folgt, ihre Abrundung wird größer](../images/de/profile-07-offset.png)

<!-- src: db196ed07d89 -->
- **Die Raute** in der Mitte einer Seite stellt deren Wölbung ein: Die Seite verläuft durch den
  Mauszeiger. Auf die Seite zurückgeführt, macht sie diese wieder gerade; sie rastet auch am
  Halbkreis ein. Das Maß erscheint gestrichelt: die Sehne und die Stichhöhe oder der Radius vom
  Mittelpunkt des Bogens aus. Die Kopiertaste, kurz gedrückt, wechselt zwischen beiden. Ein
  Doppelklick auf die Raute übernimmt die zuletzt angegebene Wölbung, im angezeigten Maß
  (Stichhöhe oder Radius) und zur selben Seite hin.
- **Der runde Griff** innerhalb einer Ecke stellt deren Abrundung ein. Auf die Ecke
  zurückgeführt, macht er sie scharf. Beim Ziehen rastet er an drei Arten von Radien ein:
  - zu einer benachbarten Abrundung hin, wo beide tangential aufeinandertreffen: Ein grüner
    Punkt markiert die Stelle, an der sie sich berühren, und “Tangential zur nächsten Abrundung” erscheint;
  - wo die Abrundung eine ganze Seite bis zur nächsten scharfen Ecke einnimmt: ein grüner Punkt
    auf dieser Ecke und “Bis zur Ecke”;
  - wo die Abrundung auf einer Hilfslinie (Linie, Kreis oder Punkt) endet, die eine der beiden
    Seiten schneidet: ein rotes Kreuz an dieser Stelle und “Auf der Hilfslinie”. Eine auf der
    Oberseite des Teils gezogene Hilfslinie zählt ebenfalls: Von oben gesehen schneidet sie die
    Seite.

<!-- src: 473fdd20857f -->
  ![Die Abrundung einer Ecke, eingerastet am Hilfspunkt auf der unteren Seite](../images/de/profile-04-guide-snap.png)

<!-- src: 79410f8b21a3 -->
- **Ein Doppelklick auf eine gerade Seite** fügt dort eine Ecke hinzu.
- **Entf** entfernt eine Ecke; auf einem runden Griff macht es die Ecke scharf; auf einer Raute
  macht es die Seite gerade.

<!-- src: 3de366bf9818 -->
Die Abrundungen bleiben tangential, was auch immer gezogen wird: Eine Abrundung ist ein Radius,
der zu seiner Ecke gehört, kein ein für alle Mal gesetzter Bogen. Eine S-Kurve, ein Karnies,
ist ein Zickzack aus abgerundeten Ecken: Wird eine davon gezogen, bleibt die Kurve glatt.

<!-- src: 5754bea605cc -->
## Das Profil allein sehen

<!-- src: 9fa6ff96190e -->
Das Profil erscheint dort, wo es gezeichnet wurde, die anderen Volumenkörper des Teils blass
darum herum: auf der Unterseite eines nach oben gezogenen Teils, auf der Oberseite eines nach
unten gezogenen, in der Mitte mit “Zentrierte Höhe”, auf der Fläche einer Wand, wenn dort
gezeichnet wurde. Um es allein und flach zu sehen:

<!-- src: 0860f8908b5b -->
- “Rest des Teils ausblenden” (Umschalt+W), unten in der Ansichtsleiste, lässt nur die Kontur
  und ihre Griffe stehen: weder den Volumenkörper noch die anderen Volumenkörper des Teils;
- “Oben”, in den “Standardansichten”, blickt gerade auf das Profil, wie das Teil auch liegt;
  mit der “Parallelprojektion” ist es wie eine Zeichnung zu sehen.

<!-- src: 08be6b87de22 -->
![Das Profil allein, von oben gesehen](../images/de/profile-03-alone.png)

<!-- src: 1b0aa42037b3 -->
Ist zusätzlich “Rest des Modells ausblenden” aktiv, holt “Alles zeigen” den Volumenkörper allein
ins Bild. Die Einstellung bleibt für die nächsten Profile aktiv; erneut Umschalt+W zeigt den
Rest wieder an. Siehe [Die Ansicht](view.md#den-rest-ausblenden).

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: dedc06b25497 -->
Die Werte werden in die “Maße” geschrieben, während ein Griff gehalten wird, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: dd19c1d15a6a -->
- **Eine Ecke oder eine Seite** (“Abstand”): die Strecke der Verschiebung, in Richtung der
  Maus; für eine Ecke auch ein Punkt, `[300;0;0]` oder `<0;20;0>`.
- **Die versetzte Kontur** (“Versatz”): der Abstand zwischen der alten und der neuen Kontur,
  `10`, zu der Seite hin, zu der die Maus geht.
- **Eine gewölbte Seite** (“Stichhöhe”): die Höhe ihrer Wölbung, `30`, bei einer geraden Seite
  nach außen (negativ: zur anderen Seite); oder ihr Radius gefolgt von `r`, `250r`. Wird sie
  über den Radius gemessen (“Radius”, nach kurzem Drücken der Kopiertaste): nur der Radius,
  `250`. Diese Wahl gilt auch für die nächsten Rauten.
- **Eine Abrundung** (“Abrundung”): ihr Radius, `40`.
- **Eine Kreisscheibe** (“Radius”): Das Profil eines Zylinders hat nur einen Griff, seinen Radius.
- **Direkt nach einer Geste**: Ein anderer Wert führt sie vom vorherigen Profil aus neu aus, in
  einem einzigen Schritt zum Rückgängigmachen. Zum Beispiel nach der Wölbung von `30` den Wert
  `50` eingeben: Die Seite wölbt sich um 50 statt um 30. Das gilt für alle oben genannten Werte
  und auch nach einem Doppelklick, der die letzte Wölbung oder die letzte Abrundung übernommen
  hat. Der Ausgangswert, zum Beispiel ein Abstand von `0`, stellt das vorherige Profil wieder
  her. Eine per Doppelklick hinzugefügte oder mit Entf entfernte Ecke lässt sich so nicht neu
  ausführen: Dabei wird nichts eingegeben.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: 94c0ed45ee2d -->
| Griff | Taste | Wirkung |
|---|---|---|
| Ecke | Umschalt gehalten | Die Richtung ihrer Seiten beibehalten |
| Seite | Umschalt gehalten | Die ganze Kontur versetzen |
| Ecke | → ← ↑ | Die Verschiebung auf die rote, grüne oder blaue Achse fixieren |
| Ecke | Entf | Die Ecke entfernen |
| Ecke | auf einer Nachbarecke abgesetzt | Die beiden Ecken verschmelzen |
| Gerade Seite | Doppelklick | Eine Ecke hinzufügen |
| Raute | Option, kurz gedrückt | Stichhöhe oder Radius messen und eingeben |
| Raute | Doppelklick | Die letzte Wölbung übernehmen |
| Raute | Entf | Die Seite gerade machen |
| Runder Griff | Umschalt gehalten, Doppelklick | Den letzten Abrundungsradius übernehmen |
| Runder Griff | Entf | Die Ecke scharf machen |
| Alle | Esc | Die laufende Geste abbrechen; ohne Geste das Profil schließen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 0f09c50d283d -->
- Ein Griff, der dort abgesetzt wird, wo er aufgenommen wurde, ergibt keinen Schritt zum
  Rückgängigmachen.
- Eine für ihre Seiten zu große Abrundung wird verkleinert, und ihr runder Griff wird zum
  Halbmond. Beim Darüberfahren nennt ihr Maß beide Radien, “300 · angefordert 400”, und der
  angeforderte Bogen erscheint gestrichelt. Der angeforderte Radius bleibt gespeichert und
  kehrt zurück, sobald wieder Platz ist.
- Zwei Abrundungen, die sich eine zu kurze Seite teilen, werden gemeinsam verkleinert, bis sie
  ohne Knick aufeinandertreffen. Damit die eine die andere berührt, ohne sie zu verkleinern,
  ihren runden Griff ziehen, bis er einrastet.
- Das Profil eines Drehkörpers wird genauso bearbeitet. Eine Ecke oder eine Seite hält an der
  Achse an, ohne sie zu überschreiten, und eine auf der Achse liegende Ecke gleitet an ihr
  entlang. Die Kontur lässt sich nicht versetzen: Ihre auf der Achse liegende Seite würde sie
  verlassen.
- Der “Versatz” beim [Prisma](prism.md) ist etwas anderes: Er versetzt die Kontur, die gerade
  gezeichnet wird, und bringt dann die Abrundungen mit dem angeforderten Radius an. Hier wird
  das fertige Teil versetzt: Seine Abrundungen werden mit ihm größer oder kleiner.
- Die Dicke wird nicht hier eingestellt: Sie wird mit [Strecken](stretch.md) geändert. Beim
  Strecken auf der Seite, auf der das Profil gezeichnet wurde, nimmt die Fläche es mit; auf der
  anderen Seite bleibt es, wo es ist.
- “Der Umriss würde sich kreuzen oder hätte keine Fläche mehr: nicht angewendet”. Das gilt auch
  für eine Ecke, die auf einer anderen, nicht benachbarten Ecke abgesetzt wird.
- “Mindestens drei Ecken oder eine gewölbte Seite sind nötig: nicht angewendet”: zum Beispiel
  beim Entfernen oder Verschmelzen einer Ecke eines Dreiecks.
- “Eine Ecke hätte keinen Winkel mehr, ihr Bogen wäre tangential zur Nachbarseite: nicht angewendet”:
  Die Stichhöhe erreicht ihre Grenze, die eines Halbkreises über der Seite (die halbe Seite),
  wenn die Nachbarseiten rechtwinklig zu ihr stehen. Knapp darunter geht es.
- “Diese Ecke kann nicht abgerundet werden: Ihre Seiten gehen dort bereits ohne Winkel ineinander über”.
- “Radius zu klein für diese Seite: mindestens 200”: Ein mit `r` eingegebener Radius muss
  mindestens halb so groß sein wie die Seite.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 4a548cd7926f -->
- [Prisma](prism.md): eine Kontur zeichnen und sie dabei abrunden und wölben.
- [Drehkörper](turn.md): ein halbes Profil, um eine Achse gedreht.
- [Strecken](stretch.md): die Dicke ändern.
