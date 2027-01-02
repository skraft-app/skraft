<!-- src: c91f2aa41cbd -->
# Anfasen

<!-- src: 367359a753f4 -->
“Anfasen” schneidet die Kanten eines Teils schräg ab, auf beiden Flächen um denselben Abstand, wie
ein Fasenfräser. So lassen sich zum Beispiel die Enden einer Tischplatte oder die Kante eines Bodens
anfasen. Das Werkzeug wird genauso bedient wie “Abrunden”.

<!-- src: d79a81e510f3 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Umgestalten”. Ein Tastenkürzel
ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 30f707f8e2ff -->
1. “Anfasen” wählen.

<!-- src: e01b6cb062a1 -->
   ![“Anfasen” in der Gruppe “Umgestalten” des Menübands](../images/de/chamfer-01-tool.png)

<!-- src: 80184cadaefb -->
2. Die Kanten anklicken, die angefast werden sollen. Ein Klick wählt auch die Kanten aus, die die
   angeklickte Kante ohne Knick fortsetzen.
3. Den Abstand eingeben, hier `10`, und mit der Eingabetaste bestätigen. Das Ergebnis ist als
   Vorschau zu sehen, bevor es angewendet wird.
4. Die Fase mit der Eingabetaste anwenden.

<!-- src: 51c195b40641 -->
   ![Die Tischplatte mit angefasten Enden](../images/de/chamfer-02-chamfered.png)

<!-- src: 7448a814a18c -->
Wenn Sie den Mauszeiger auf eine Kante bewegen, leuchten alle Kanten auf, die ein Klick auswählen
würde. Um nur eine einzige Kante auszuwählen oder aus der Auswahl zu entfernen, sie bei gedrückter
Umschalttaste anklicken.

<!-- src: d047d7620dc6 -->
Alle ausgewählten Kanten müssen zum selben Teil gehören oder, in einem geöffneten Teil, zum selben
Körper. Die Fase lässt sich später ändern. Öffnen Sie dazu das Teil: In den Elementinfos der Fase
können Sie den Abstand ändern oder über “Bearbeiten” andere Kanten auswählen. Ein Doppelklick auf
die Fase bietet außerdem “Fase bearbeiten” an sowie “Körper … bearbeiten”, um an den angefasten
Körper selbst zu gelangen. Während der Bearbeitung übernimmt ein Klick außerhalb des gestrichelten
Rahmens oder die Eingabetaste die Änderungen und schließt die Fase. Esc verwirft sie.

<!-- src: 6ee82696f5f4 -->
Sollen die Kanten wieder scharf werden, das Teil öffnen, mit der rechten Maustaste auf die Fase
klicken und “Fase entfernen” wählen. Der Körper erhält in allen seinen Instanzen im Teil seine
vorherige Form zurück.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 443329f92fc5 -->
- **Abstand** (“Abstand”): Zum Beispiel `10`. So viel nimmt die Fase an der Kante von jeder der
  beiden Flächen weg. Der Wert lässt sich jederzeit eingeben, während Sie die Kanten auswählen
  (siehe [Werte eingeben](values.md)).

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 60948aeedbe1 -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: a676ea3ad6be -->
![Die Optionen von “Anfasen”, nummeriert wie in der folgenden Liste](../images/de/chamfer-03-options.png)

<!-- src: 2cf09a78eaef -->
1. **“Abstand”**: Der Abstand der Fasen, auf beiden Flächen gleich. Zwischen zwei rechtwinklig
   zueinander stehenden Flächen ergibt das eine 45°-Fase. `×` setzt den Abstand auf 2 mm zurück.
2. **“Geltungsbereich”: “Alle Instanzen”**: Das Teil selbst wird angefast, sodass sich alle seine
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

<!-- src: a6b6a98809dd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Kanten auswählen | Klick | Eine Kante und die Kanten, die sie fortsetzen, hinzufügen oder, wenn sie bereits ausgewählt sind, entfernen |
| Kanten auswählen | Umschalt + Klick | Eine einzige Kante hinzufügen oder entfernen |
| Kanten auswählen | Cmd kurz drücken | Den “Geltungsbereich” auf “Nur diese” umschalten und zurück |
| Kanten auswählen | Eingabe | Die Fase anwenden |
| Kanten auswählen | Esc | Die Auswahl aller Kanten aufheben |
| Fase bearbeiten | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |
| Fase bearbeiten | Esc | Die Änderungen verwerfen |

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

<!-- src: 3d9c802ae14c -->
- [Abrunden](round.md): eine Kante abrunden, statt sie abzuschneiden.
- [Ein Blatt bemaßen und beschriften](dimensions.md): eine Fase bemaßen.
- [Das Modellierprinzip](modelling.md): die Volumenkörper, aus denen ein Teil besteht.
