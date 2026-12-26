<!-- src: 7c579ecb3833 -->
# Abrunden

<!-- src: b59e4695122a -->
“Abrunden” bricht die Kanten eines Teils als Viertelkreis, wie ein Abrundfräser: eine Tischplatte
mit weichen Kanten, ein Bein mit runden Ecken.

<!-- src: d79a81e510f3 -->
Wo: Registerkarte “Bauen”, Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 2f6d39be720c -->
1. “Abrunden” wählen.

<!-- src: 67afbde02475 -->
   ![“Abrunden” in der Gruppe “Umgestalten” des Menübands](../images/de/round-01-tool.png)

<!-- src: 1d7a0aea0520 -->
2. Die abzurundenden Kanten anklicken, hier die beiden langen Oberkanten einer Tischplatte. Ein
   Doppelklick nimmt eine ganze Folge von Kanten, die ineinander übergehen.
3. Den Radius eingeben: `6`, dann die Eingabetaste. Das Ergebnis erscheint, bevor es angewendet
   wird.

<!-- src: f8cbd581bac9 -->
   ![Die beiden gewählten Kanten, die Abrundung in der Vorschau](../images/de/round-02-edges.png)

<!-- src: 35b1baf2a5af -->
4. Die Eingabetaste wendet die Abrundung an.

<!-- src: 011a85f97a85 -->
   ![Die Tischplatte mit abgerundeten Kanten](../images/de/round-03-rounded.png)

<!-- src: a4d9354c79d5 -->
Alle gewählten Kanten müssen zum selben Teil gehören oder, in einem geöffneten Teil, zum selben
Körper. Die Abrundung bleibt änderbar: Sie ist im geöffneten Teil zu finden, wo sich ihr Radius in
den Elementinfos ändern lässt; “Bearbeiten” nimmt dort die Wahl der Kanten wieder auf. Ein
Doppelklick auf die Abrundung bietet außerdem “Abrundung bearbeiten” an oder “Körper … bearbeiten”,
um zu erreichen, was sie abrundet.

<!-- src: e3dc5f58c997 -->
Zurück zu scharfen Kanten: bei geöffnetem Teil mit Rechtsklick auf die Abrundung “Abrundung
entfernen” wählen. Der Körper erhält seine vorherige Form zurück, in allen seinen Instanzen im
Teil.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: fceb4338e8f4 -->
- **Der Radius** (“Radius”): `6`, jederzeit während der Wahl der Kanten
  ([Werte eingeben](values.md)).

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 60948aeedbe1 -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: fc0e9fc9e96f -->
![Die Optionen von “Abrunden”, nummeriert wie unten](../images/de/round-04-options.png)

<!-- src: 8f614a3f7515 -->
1. **“Radius”**: der Radius der Abrundungen, ein Kreisbogen tangential zu beiden Flächen, wie bei
   einem Abrundfräser. Sein `×` stellt wieder 2 mm ein.
2. **“Umfang”: “Alle Instanzen”**: Das Teil selbst wird abgerundet, und alle seine Instanzen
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

<!-- src: 230f15bd925e -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl der Kanten | Klick | Eine Kante hinzufügen oder eine schon gewählte Kante entfernen |
| Wahl der Kanten | Doppelklick | Die ganze Folge von Kanten nehmen, die ohne Knick ineinander übergehen |
| Wahl der Kanten | Cmd, kurz drücken | Den “Umfang” umschalten: “Nur diese” |
| Wahl der Kanten | Eingabe | Die Abrundung anwenden |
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

<!-- src: 4ee69028d6dc -->
- [Anfasen](chamfer.md): die Kante schräg abschneiden statt abrunden.
- [Ein Blatt bemaßen und beschriften](annotate.md): den Radius einer Abrundung bemaßen.
- [Das Modellierprinzip](modelling.md): die Körper eines Teils.
