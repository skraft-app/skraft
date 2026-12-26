<!-- src: f6f4c25756cb -->
# Drehkörper

<!-- src: 01b421a99a7e -->
Mit “Drehkörper” zeichnen Sie ein rotationssymmetrisches Teil wie von der Drehbank, zum Beispiel ein
konisches Bein, einen Knopf oder einen Griff. Zuerst wird die Drehachse gezeichnet, danach auf einer
Seite der Achse die Hälfte des Profils. Das Teil entsteht, indem sich dieses halbe Profil einmal
ganz um die Achse dreht.

<!-- src: 2ca29b228699 -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Zeichnen”. Tastenkürzel: L.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 4e470292b825 -->
1. “Drehkörper” wählen.

<!-- src: dfef005ab9de -->
   ![“Drehkörper” in der Gruppe “Zeichnen” des Menübands](../images/de/turn-01-tool.png)

<!-- src: ce8d837b2a4e -->
2. Die beiden Punkte der Achse anklicken, hier den ersten am Boden und den zweiten 600 mm darüber.
3. Den ersten Punkt des halben Profils neben der Achse anklicken. Das Profil liegt in der Ebene, die
   durch die Achse und diesen Punkt verläuft. In der Vorderansicht blicken Sie genau auf diese
   Ebene.
4. Die folgenden Punkte wie bei “Prisma” anklicken, bis das Profil wieder die Achse erreicht. Dann
   das Profil schließen. Dazu einen bereits gesetzten Punkt erneut anklicken, doppelklicken oder die
   Eingabetaste drücken.

<!-- src: 2197da4ea9cc -->
   ![Einen Drehkörper zeichnen: die Achse, dann das halbe Profil Punkt für Punkt bis zurück zur Achse, dann die Eingabetaste](../images/de/turn-04-gesture.png)

<!-- src: 5fe9acd46e92 -->
   ![Ein gedrehtes Bein: auf den ersten 350 mm mit 30 mm Radius, danach konisch bis auf 12 mm](../images/de/turn-02-leg.png)

<!-- src: 88fa3202f4d4 -->
Während des Zeichnens lassen sich wie beim [Prisma](prism.md) die Ecken mit dem runden Griff
abrunden und die Seiten mit der Raute wölben.

<!-- src: 9ee55309dee8 -->
Das Teil ist fertig, sobald das Profil geschlossen ist. Eine Höhe wird nicht angegeben. Berührt das
Profil die Achse nicht, entsteht ein Ring oder eine Schale. Wird der Drehkörper in einem geöffneten
Teil gezeichnet, entsteht ein Volumenkörper dieses Teils, der Material hinzufügt oder entfernt
(siehe [Das Modellierprinzip](modelling.md)).

<!-- src: dda9d4f2edec -->
Bevor Sie den ersten Punkt des Profils setzen, zeigen gestrichelte Linien seinen Abstand zur Achse
und den Kreis, den er beschreiben wird. Während des Zeichnens erscheint auf der anderen Seite der
Achse gestrichelt das Spiegelbild des Profils.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte lassen sich direkt eintippen, ohne vorher in ein Feld zu klicken. Sie erscheinen im Feld
“Maße” und werden mit der Eingabetaste bestätigt (siehe [Werte eingeben](values.md)).

<!-- src: 76f662cff85b -->
- **Die Achse** (“Achse”): ihre Länge, `600`, in Richtung der Maus.
- **Eine gerade Seite** (“Länge”): `30`, vom letzten Punkt aus in Richtung der Maus. Auch ein Punkt
  lässt sich eingeben: `[30;0;350]` oder `<0;0;350>`.
- **Eine Abrundung** (“Abrundung”) und **eine gewölbte Seite** (“Stichhöhe” oder ein Radius, gefolgt
  von `r`), solange der zugehörige Griff aufgenommen ist: wie beim [Prisma](prism.md).
- **Die Abrundung**, jederzeit: `5r`.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 39a92d288ddf -->
Die Optionen befinden sich in der Karte des Werkzeugs unter dem Menüband.

<!-- src: b08ba1880e29 -->
![Die Optionen von “Drehkörper”, nummeriert wie in der folgenden Liste](../images/de/turn-03-options.png)

<!-- src: d126578dfb4d -->
1. **“Abrundung”**: Rundet alle Ecken des Profils mit dem angegebenen Radius ab. Eine Ecke, die Sie
   mit ihrem runden Griff abgerundet haben, behält ihren eigenen Radius.
2. **“Umgekehrt”**: Neue Punkte werden vor dem ersten statt nach dem letzten Punkt angefügt.
3. **“Zeichnen in”**: Der Drehkörper wird im Modul des Teils erstellt, das beim Klick auf den ersten
   Punkt der Achse unter dem Mauszeiger liegt.
4. **“Pipette”**: Der Drehkörper übernimmt das Material des Teils, das beim Klick auf den ersten
   Punkt der Achse unter dem Mauszeiger liegt.
5. **“Teile benennen”**: Fragt nach dem Namen des Teils, sobald es fertig ist.

<!-- src: 1a26f02232b5 -->
“Drehkörper” hat weder “Versatz” noch “Zentrierte Höhe”. “Zeichnen in”, “Pipette” und “Teile
benennen” gelten gemeinsam mit den anderen Formen. In einem geöffneten Teil entfallen sie.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: a48435575e3a -->
Die Kopiertaste ist auf dem Mac Option, sonst Strg.

<!-- src: cb6b458c88d2 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Achse | → ← ↑ | Die Drehachse auf die rote, grüne oder blaue Achse fixieren |
| Achse, zweiter Punkt | Esc | Zurück zum ersten Punkt |
| Erster Punkt des Profils | Esc | Zurück zur Achse |
| Punkte | → ← ↑ | Die Seite auf die rote, grüne oder blaue Achse fixieren (↓: wieder freigeben) |
| Punkte | Umschalt gedrückt halten | Die vorgeschlagene Richtung beibehalten |
| Punkte | Umschalt kurz drücken | Eine Hilfslinie vom letzten Punkt zum Mauszeiger setzen |
| Punkte | Option | “Umgekehrt” umschalten (wenn keine Raute aufgenommen ist) |
| Punkte | Runden Griff anklicken oder ziehen | Die Ecke abrunden |
| Punkte | Raute anklicken oder ziehen | Die Seite wölben |
| Raute aufgenommen | Option kurz drücken | Zwischen Stichhöhe und Radius wechseln, für Messung und Eingabe |
| Punkte | Doppelklick oder Eingabe ohne Wert | Das Profil schließen: Das Teil ist fertig |
| Punkte | Esc | Den aufgenommenen Griff ohne Änderung absetzen, sonst den letzten Punkt entfernen |

<!-- src: 000075345c4b -->
Die Punkte des Profils rasten an der Achse, an ihrem Ursprung und an den bereits gesetzten Punkten
ein.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: d7f17e46ca0b -->
- Die Ebene des Profils verläuft durch die Achse und den ersten Punkt. Klicken Sie dabei ins Leere,
  wird dieser Punkt auf der Höhe des Achsenanfangs gesetzt. Liegt der erste Punkt auf der Achse,
  steht die Ebene erst mit dem ersten Punkt neben der Achse fest.
- Das Profil muss auf einer Seite der Achse bleiben. Es darf die Achse berühren, aber nicht kreuzen.
- “Das halbe Profil kreuzt die Achse: Es kann nicht gedreht werden”.
- “Zum Schließen des Umrisses sind mindestens drei Punkte nötig”.
- “Der Umriss kreuzt sich: Er kann nicht geschlossen werden”: Zwei Seiten schneiden sich.
- “Der Umriss läuft an einer Ecke ohne Winkel in sich zurück (ein zum Nachbarn tangentialer Bogen):
  Er kann nicht geschlossen werden”.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: ff53a087cadd -->
- [Prisma](prism.md): eine Kontur auf dieselbe Weise zeichnen, ihr aber eine Dicke geben, statt sie
  zu drehen.
- [Ein Profil bearbeiten](profile.md): das halbe Profil nachträglich ändern, wie das Profil eines
  Prismas.
- [Zylinder](cylinder.md): für ein rundes, durchgehend gerades Teil.
- [Das Modellierprinzip](modelling.md): Teile, Volumenkörper und Profile.
