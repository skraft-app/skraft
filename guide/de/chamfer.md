<!-- src: c91f2aa41cbd -->
# Anfasen

<!-- src: 367359a753f4 -->
“Anfasen” schneidet die Kanten eines Teils schräg ab, mit demselben Abstand auf jeder Fläche, wie
ein Fasenfräser: die Enden einer Tischplatte, die Kante eines Bodens. Es wird bedient wie
“Abrunden”.

<!-- src: d79a81e510f3 -->
Wo: Registerkarte “Bauen”, Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 30f707f8e2ff -->
1. “Anfasen” wählen.

<!-- src: e01b6cb062a1 -->
   ![“Anfasen” in der Gruppe “Umgestalten” des Menübands](../images/de/chamfer-01-tool.png)

<!-- src: b1864628e8a3 -->
2. Die anzufasenden Kanten anklicken. Ein Doppelklick nimmt eine ganze Folge von Kanten, die
   ineinander übergehen.
3. Den Abstand eingeben: `10`, dann die Eingabetaste. Das Ergebnis erscheint, bevor es angewendet
   wird.
4. Die Eingabetaste wendet die Fase an.

<!-- src: 51c195b40641 -->
   ![Die Tischplatte mit angefasten Enden](../images/de/chamfer-02-chamfered.png)

<!-- src: 336891a4c843 -->
Alle gewählten Kanten müssen zum selben Teil gehören oder, in einem geöffneten Teil, zum selben
Körper. Die Fase bleibt änderbar: Sie ist im geöffneten Teil zu finden, wo sich ihr Abstand in den
Elementinfos ändern lässt; “Bearbeiten” nimmt dort die Wahl der Kanten wieder auf. Ein Doppelklick
auf die Fase bietet außerdem “Fase bearbeiten” an oder “Körper … bearbeiten”, um zu erreichen, was
sie anfast.

<!-- src: 6ee82696f5f4 -->
Zurück zu scharfen Kanten: bei geöffnetem Teil mit Rechtsklick auf die Fase “Fase entfernen”
wählen. Der Körper erhält seine vorherige Form zurück, in allen seinen Instanzen im Teil.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 443329f92fc5 -->
- **Der Abstand** (“Abstand”): `10`, was die Fase von jeder Fläche an der Kante wegnimmt,
  jederzeit während der Wahl der Kanten ([Werte eingeben](values.md)).

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: a676ea3ad6be -->
![Die Optionen von “Anfasen”, nummeriert wie unten](../images/de/chamfer-03-options.png)

<!-- src: 2cf09a78eaef -->
1. **“Abstand”**: der Abstand der Fasen, auf beiden Flächen gleich: eine Fase von 45° zwischen zwei
   rechtwinkligen Flächen. Sein `×` stellt wieder 2 mm ein.
2. **“Umfang”: “Alle Instanzen”**: Das Teil selbst wird angefast, und alle seine Instanzen
   ändern sich; die anderen sind farbig hervorgehoben, während Sie die Kanten wählen.
3. **“Umfang”: “Nur diese”**: Nur die angeklickte Instanz ändert sich; sie wird zu einem
   eigenen Teil.

<!-- src: cd8a6e484f82 -->
Bei einem Teil mit nur einer Instanz erscheint der “Umfang” nicht. In einem geöffneten Teil gilt
der Umfang dieses Teils, in der linken Karte.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: f727f17f62bf -->
Auf dem Mac ist die andere Taste Cmd, sonst Alt.

<!-- src: 04eaa003366d -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl der Kanten | Klick | Eine Kante hinzufügen oder eine schon gewählte Kante entfernen |
| Wahl der Kanten | Doppelklick | Die ganze Folge von Kanten nehmen, die ohne Knick ineinander übergehen |
| Wahl der Kanten | Cmd, kurz drücken | Den “Umfang” umschalten: “Nur diese” |
| Wahl der Kanten | Eingabe | Die Fase anwenden |
| Wahl der Kanten | Esc | Alle gewählten Kanten entfernen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 8b39f249127a -->
- Kanten eines anderen Körpers oder eines anderen Teils kommen nicht zur laufenden Wahl hinzu.
- “Mit Boden verknüpfte Bearbeitung: Ihre Kanten folgen Boden; lösen Sie die Verknüpfung, um sie zu
  ändern”: Die Kanten einer verknüpften Bearbeitung, erstellt mit “Einprägen”, folgen ihrem
  Quellteil.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 3d9c802ae14c -->
- [Abrunden](round.md): die Kante abrunden statt abschneiden.
- [Ein Blatt bemaßen und beschriften](annotate.md): eine Fase bemaßen.
- [Das Modellierprinzip](modelling.md): die Körper eines Teils.
