<!-- src: 7c579ecb3833 -->
# Abrunden

<!-- src: b59e4695122a -->
“Abrunden” rundet die Kanten eines Teils zu einem Viertelkreis ab, wie ein Abrundfräser. So erhält
zum Beispiel eine Tischplatte weiche Kanten oder ein Tischbein runde Ecken.

<!-- src: d79a81e510f3 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Umgestalten”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 2f6d39be720c -->
1. “Abrunden” wählen.

<!-- src: 67afbde02475 -->
   ![“Abrunden” in der Gruppe “Umgestalten” des Menübands](../images/de/round-01-tool.png)

<!-- src: 8c01c5275ebc -->
2. Die Kanten anklicken, die abgerundet werden sollen, hier die beiden langen Oberkanten einer
   Tischplatte. Ein Klick wählt auch die Kanten aus, die die angeklickte Kante ohne Knick
   fortsetzen.
3. Den Radius eingeben, hier `6`, und mit der Eingabetaste bestätigen. Das Ergebnis ist als Vorschau
   zu sehen, bevor es angewendet wird.

<!-- src: f8cbd581bac9 -->
   ![Die beiden ausgewählten Kanten mit der Vorschau der Abrundung](../images/de/round-02-edges.png)

<!-- src: 35b1baf2a5af -->
4. Die Abrundung mit der Eingabetaste anwenden.

<!-- src: 011a85f97a85 -->
   ![Die Tischplatte mit abgerundeten Kanten](../images/de/round-03-rounded.png)

<!-- src: 5b5b4c78171c -->
Bei einer Tischplatte mit abgerundeten Ecken genügt so ein einziger Klick für den ganzen oberen
Rand. Wenn Sie den Mauszeiger auf eine Kante bewegen, leuchten alle Kanten auf, die ein Klick
auswählen würde. Um nur eine einzige Kante auszuwählen oder aus der Auswahl zu entfernen, sie bei
gedrückter Umschalttaste anklicken.

<!-- src: 127467dd935a -->
![Der ganze Rand leuchtet auf, wenn der Mauszeiger auf einer seiner Kanten steht](../images/de/round-05-tangent.png)

<!-- src: 0ed191c370a4 -->
Alle ausgewählten Kanten müssen zum selben Teil gehören oder, in einem geöffneten Teil, zum selben
Körper. Die Abrundung lässt sich später ändern. Öffnen Sie dazu das Teil: In den Elementinfos der
Abrundung können Sie den Radius ändern oder über “Bearbeiten” andere Kanten auswählen. Ein
Doppelklick auf die Abrundung bietet außerdem “Abrundung bearbeiten” an sowie “Körper … bearbeiten”,
um an den abgerundeten Körper selbst zu gelangen. Während der Bearbeitung übernimmt ein Klick
außerhalb des gestrichelten Rahmens oder die Eingabetaste die Änderungen und schließt die Abrundung.
Esc verwirft sie.

<!-- src: e3dc5f58c997 -->
Sollen die Kanten wieder scharf werden, das Teil öffnen, mit der rechten Maustaste auf die Abrundung
klicken und “Abrundung entfernen” wählen. Der Körper erhält in allen seinen Instanzen im Teil seine
vorherige Form zurück.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: fceb4338e8f4 -->
- **Radius** (“Radius”): Zum Beispiel `6`. Der Wert lässt sich jederzeit eingeben, während Sie die
  Kanten auswählen (siehe [Werte eingeben](values.md)).

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 60948aeedbe1 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: fc0e9fc9e96f -->
![Die Optionen von “Abrunden”, nummeriert wie in der folgenden Liste](../images/de/round-04-options.png)

<!-- src: 8f614a3f7515 -->
1. **“Radius”**: Der Radius der Abrundungen. Jede Abrundung ist ein Kreisbogen, der tangential in
   beide Flächen übergeht, wie bei einem Abrundfräser. `×` setzt den Radius auf 2 mm zurück.
2. **“Geltungsbereich”: “Alle Instanzen”**: Das Teil selbst wird abgerundet, sodass sich alle seine
   Instanzen ändern. Während Sie die Kanten auswählen, sind die anderen Instanzen farbig
   hervorgehoben.
3. **“Geltungsbereich”: “Nur diese”**: Nur die angeklickte Instanz ändert sich. Sie wird zu einem
   eigenen Teil.

<!-- src: 57504a587714 -->
Hat ein Teil nur eine Instanz, ist der “Geltungsbereich” ausgegraut. In einem geöffneten Teil gilt
der Geltungsbereich, der in der linken Karte für dieses Teil eingestellt ist.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: e5ff17cc03fe -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Kanten auswählen | Klick | Eine Kante und die Kanten, die sie fortsetzen, hinzufügen oder, wenn sie bereits ausgewählt sind, entfernen |
| Kanten auswählen | Umschalt + Klick | Eine einzige Kante hinzufügen oder entfernen |
| Kanten auswählen | Cmd kurz drücken | Den “Geltungsbereich” auf “Nur diese” umschalten und zurück |
| Kanten auswählen | Eingabe | Die Abrundung anwenden |
| Kanten auswählen | Esc | Die Auswahl aller Kanten aufheben |
| Abrundung bearbeiten | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |
| Abrundung bearbeiten | Esc | Die Änderungen verwerfen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 8b39f249127a -->
- Kanten eines anderen Körpers oder eines anderen Teils lassen sich nicht zur laufenden Auswahl
  hinzufügen.
- “Mit Boden verknüpfte Bearbeitung: Ihre Kanten folgen Boden; lösen Sie die Verknüpfung, um sie zu
  ändern”: Diese Meldung erscheint bei einer verknüpften Bearbeitung, die mit “Einprägen” erstellt
  wurde. Ihre Kanten richten sich nach dem Teil, von dem sie stammt.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 4ee69028d6dc -->
- [Anfasen](chamfer.md): eine Kante schräg abschneiden, statt sie abzurunden.
- [Ein Blatt bemaßen und beschriften](dimensions.md): den Radius einer Abrundung bemaßen.
- [Das Modellierprinzip](modelling.md): die Volumenkörper, aus denen ein Teil besteht.
