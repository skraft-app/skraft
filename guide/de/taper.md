<!-- src: 72a90f56e581 -->
# Verjüngen

<!-- src: 43e60001d485 -->
“Verjüngen” neigt Flächen eines Teils und behält dabei die Kontur einer festen Fläche: die
Seiten einer Form, eines Teils, das sich aus einer Form lösen soll, einer Tischplatte, die nach
unten schmaler wird.

<!-- src: 8a8b2ab63116 -->
Wo: Registerkarte “Bauen”, Menü ▾ der Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 1c1eef380887 -->
1. Den Namen der Gruppe “Umgestalten” anklicken, um ihr Menü zu öffnen, dann “Verjüngen” wählen.
   Die Pinnnadel daneben fügt es den Schaltflächen der Gruppe hinzu.

<!-- src: 9d6eb9d3c766 -->
   ![“Verjüngen” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/taper-01-tool.png)

<!-- src: 5b2a42a4c643 -->
2. Die feste Fläche anklicken: eine ebene Fläche, die ihre Kontur behält. Die Neigung geht von
   ihr aus, und ein Pfeil zeigt, zu welcher Seite. Ein Doppelklick wählt sie mit allen Flächen,
   die an sie grenzen: Dann muss nur noch bestätigt werden.
3. Das Teil erscheint nun als Drahtmodell, mit einem Punkt auf jeder Fläche, die sich neigen
   lässt, und einem magentafarbenen Punkt auf der festen Fläche. Die Punkte der zu neigenden
   Flächen anklicken oder von einem Punkt zum anderen ziehen, um mehrere zu wählen. Ein
   Doppelklick auf einen Punkt wählt alle Flächen, die an die feste Fläche grenzen.

<!-- src: b8df062caf76 -->
   ![Die Oberseite des Blocks als feste Fläche, seine vier Seiten über ihre Punkte gewählt, und die Vorschau](../images/de/taper-02-faces.png)

<!-- src: 42ca2c84d486 -->
4. Den Einzug eingeben: `3`, dann die Eingabetaste. Das Ergebnis erscheint, bevor es angewendet
   wird. Auch der blaue Punkt am Fuß einer Fläche lässt sich ziehen: Die Neigung folgt der Maus.

<!-- src: 1bdfa16a11fb -->
   ![Der blaue Punkt am Fuß der vorderen Fläche und der Einzug von 3](../images/de/taper-05-grip.png)

<!-- src: 0cf38309c2fc -->
5. Die Eingabetaste wendet die Verjüngung an.

<!-- src: 33df7ea30890 -->
   ![Der Block mit verjüngten Seiten, 3 Einzug an ihrem Fuß](../images/de/taper-03-tapered.png)

<!-- src: 8c95a4103301 -->
Alle gewählten Flächen müssen zum selben Körper gehören. Während der Auswahl ist die feste
Fläche magentafarben umrandet, wie ihr Punkt und der Pfeil, der von ihr ausgeht; die Punkte der
gewählten Flächen sind blau, die anderen grau. Ein Klick auf den magentafarbenen Punkt gibt die
feste Fläche samt ihren Flächen frei: Dann lässt sich eine andere wählen.

<!-- src: fbd7b5b0b2a7 -->
### Winkel oder Einzug

<!-- src: a0e1e7f69036 -->
Die Neigung wird auf zwei Arten gemessen, je nach Option “Messung”:

<!-- src: ae2164993943 -->
- **Der Einzug** (Standard): wie weit die Flächen an ihrem von der festen Fläche entferntesten
  Ende einrücken. Die Verjüngung behält ihn: Wird das Teil höher gestreckt, wird der Winkel
  kleiner, und der Fuß behält seinen Einzug.
- **Der Winkel**: die Neigung der Flächen. Die Verjüngung behält ihn: Wird das Teil höher
  gestreckt, wächst der Einzug, bis die Flächen aufeinandertreffen.

<!-- src: 45e2f61c764f -->
Der Wechsel vom einen zum anderen ändert die Neigung nicht: Der Wert wird anhand der Höhe der
Flächen umgerechnet.

<!-- src: 62e17d9669b1 -->
### Die stärkste Neigung

<!-- src: 260b0175bba2 -->
Sobald die Flächen gewählt sind, erscheint hinter dem Wert die stärkste Neigung, die sich noch
erzeugen lässt, zum Beispiel “max. 100”: Darüber hinaus würden die Flächen aufeinandertreffen.
Ein Klick darauf übernimmt sie. Bei einem Einzug ist es oft die halbe Breite: Die Flächen
treffen sich dann in einer Kante.

<!-- src: 31d6538eb079 -->
### Der Punkt der Neigung

<!-- src: 78d487597a2c -->
Der blaue Punkt am Fuß einer Fläche (der unter dem Mauszeiger) zeigt die Neigung: beim Winkel
den Bogen zwischen der ursprünglichen Lage der Fläche und der geneigten Fläche; beim Einzug
dessen Wert auf der Linie vom Fuß der Fläche zum Punkt (direkt hinter dem Punkt, wenn die Linie
zu kurz ist). Er lässt sich ziehen, um die Neigung zu ändern:

<!-- src: 304f1bc283d6 -->
- Er bewegt sich in Schritten von 0,5° oder 1 mm oder rastet an einem Eckpunkt, einem Punkt
  oder einer Kreuzung, einer Kante oder einer Fläche eines anderen Teils ein, wie die Griffe
  von “Strecken”;
- er hält bei der stärksten Neigung an, die sich erzeugen lässt, und wird zum Halbkreis;
- ein beim Ziehen eingegebener Wert tritt an seine Stelle und lässt ihn los; Esc stellt die
  vorherige Neigung wieder her.

<!-- src: c833ff3420b2 -->
### Die Verjüngung nachträglich ändern

<!-- src: 02dbb361897a -->
Die Verjüngung bleibt bearbeitbar: Sie ist nach dem Öffnen des Teils wieder zu finden; ihr
Winkel oder ihr Einzug lässt sich dann in den Elementinfos ändern, und “Bearbeiten” nimmt die
Auswahl der Flächen wieder auf. Ein Doppelklick auf sie bietet auch “Verjüngung bearbeiten” an
oder “Körper … bearbeiten”, um zu dem zu gelangen, was sie neigt. Während der Bearbeitung
bestätigt und schließt ein Klick ins Leere außerhalb des gestrichelten Rahmens die Verjüngung.

<!-- src: af389ccb4df8 -->
Um zu den geraden Flächen zurückzukehren: bei geöffnetem Teil mit der rechten Maustaste auf die
Verjüngung klicken und “Verjüngung entfernen” wählen. Der Körper erhält seine vorherige Form
zurück, in allen seinen Instanzen im Teil.

<!-- src: 3b946ccce566 -->
Eine Verjüngung, die ihren Winkel behält, kann beim Strecken des Teils zu steil werden: Sie ist
dann fehlerhaft, und ihre Elementinfos bieten die stärkste Neigung an, die sich erzeugen lässt:
“20,5° übernehmen”.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 4bff4a3a9118 -->
- **Der Einzug** (“Einzug”): `3`, oder **der Winkel** (“Winkel”): `3` in Grad, je nach gewählter
  Messung, jederzeit während der Auswahl der Flächen ([Werte eingeben](values.md)). Positiv
  laufen die Flächen mit wachsender Entfernung von der festen Fläche zusammen; negativ laufen
  sie auseinander. Der Wert erscheint mit seinem Vorzeichen (`-40` bei auseinanderlaufenden
  Flächen): Unverändert erneut eingegeben, ergibt er dieselbe Neigung.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 6323ebca45d4 -->
![Die Optionen von “Verjüngen”, nummeriert wie unten](../images/de/taper-04-options.png)

<!-- src: a831e1f6eca4 -->
1. **“Messung”: Winkel**: Die Neigung wird über ihren Winkel angegeben und behält ihn.
2. **“Messung”: Einzug**: Die Neigung wird über den Einzug am Fuß der Flächen angegeben und
   behält ihn.
3. **“Einzug”** (oder **“Winkel”**): der Wert der Neigung. Sein `×` setzt ihn auf 2 mm (oder 3°)
   zurück.
4. **“max. 35°”**, zum Beispiel: die stärkste Neigung, die sich erzeugen lässt; ein Klick
   übernimmt sie.

<!-- src: 9c814576de4b -->
Hat das Teil mehrere Instanzen, legt der **“Umfang”** fest, welche sich ändern: “Alle Instanzen”
(Voreinstellung) verjüngt das Teil selbst; “Nur diese” ändert nur die angeklickte Instanz, die zu
einem eigenen Teil wird. In einem geöffneten Teil gilt der “Umfang” dieses Teils, in der linken
Karte.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: f727f17f62bf -->
Auf dem Mac ist die andere Taste Cmd, sonst Alt.

<!-- src: 9aebdc1281cd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Auswahl der festen Fläche | Klick | Die feste Fläche wählen |
| Auswahl der festen Fläche | Doppelklick | Die feste Fläche und alle an sie grenzenden Flächen wählen |
| Auswahl der Flächen | Klick auf einen Punkt | Die Fläche wählen oder, wenn sie gewählt ist, entfernen |
| Auswahl der Flächen | über die Punkte ziehen | Die Flächen wählen oder, wenn die erste gewählt ist, entfernen |
| Auswahl der Flächen | Doppelklick auf einen Punkt | Alle Flächen wählen, die an die feste Fläche grenzen |
| Auswahl der Flächen | Klick auf den magentafarbenen Punkt | Die feste Fläche samt ihren Flächen freigeben, um eine andere zu wählen |
| Auswahl der Flächen | den blauen Punkt ziehen oder anklicken und dann bewegen | Die Neigung mit der Maus ändern |
| Blauer Punkt gezogen | Esc | Die vorherige Neigung wiederherstellen |
| Auswahl der Flächen | Tab | Zwischen Winkel und Einzug wechseln |
| Auswahl der Flächen | Cmd, kurz drücken | Den “Umfang” umschalten: “Nur diese” |
| Auswahl der Flächen | Eingabe | Die Verjüngung anwenden |
| Auswahl der Flächen | Esc | Die gewählten Flächen entfernen, dann die feste Fläche |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: b8ca20d5c030 -->
- “Die feste Fläche muss eben sein”: Eine gekrümmte Fläche kann nicht als feste Fläche dienen.
- Nur Flächen, die rechtwinklig zur festen Fläche stehen, haben einen Punkt. Eine bereits
  geneigte Fläche, wie der Mantel eines Kegels, hat keinen: Die Winkel addieren sich nicht.
- “zu steil: höchstens 36,8°, das sind 29,9 mm Einzug”: Eine Neigung, bei der die Flächen
  aufeinandertreffen würden, wird abgelehnt, mit Angabe der stärksten, die möglich ist.
- “Mit Boden verknüpfte Bearbeitung: Ihre Flächen folgen Boden; lösen Sie die Verknüpfung, um sie zu ändern”:
  Die Flächen einer verknüpften Bearbeitung, erstellt mit “Einprägen”, folgen ihrem Quellteil.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 0e5e6fc30eb3 -->
- [Anfasen](chamfer.md): eine Kante schräg abschneiden, statt eine Fläche zu neigen.
- [Abrunden](round.md): eine Kante abrunden.
- [Strecken](stretch.md): ein Teil verlängern; eine Verjüngung, die ihren Einzug behält, folgt.
- [Das Modellierprinzip](modelling.md): die Volumenkörper eines Teils.
