<!-- src: f6f4c25756cb -->
# Drehkörper

<!-- src: 01b421a99a7e -->
“Drehkörper” zeichnet ein rotationssymmetrisches Teil, wie auf einer Drehbank: ein konisches
Bein, einen Knopf, einen Griff. Zuerst wird die Drehachse gezeichnet, dann die Hälfte des
Profils auf einer Seite der Achse; das Teil ist dieses Profil, um eine volle Umdrehung gedreht.

<!-- src: 2ca29b228699 -->
Wo: Registerkarte “Bauen”, Gruppe “Zeichnen”. Tastenkürzel: L.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 4e470292b825 -->
1. “Drehkörper” wählen.

<!-- src: dfef005ab9de -->
   ![“Drehkörper” in der Gruppe “Zeichnen” des Menübands](../images/de/turn-01-tool.png)

<!-- src: ce8d837b2a4e -->
2. Die beiden Punkte der Achse anklicken: hier am Boden, dann 600 höher.
3. Den ersten Punkt des halben Profils neben der Achse anklicken. Seine Ebene verläuft durch die
   Achse und diesen Punkt: In der Vorderansicht ist es die Ebene, auf die Sie blicken.
4. Die folgenden Punkte anklicken, wie beim “Prisma”, bis zurück auf die Achse, dann das Profil
   schließen: Klick auf einen bereits gesetzten Punkt, Doppelklick oder Eingabetaste.

<!-- src: 2197da4ea9cc -->
   ![Die Geste: die Achse, dann das halbe Profil Punkt für Punkt bis zur Achse und die Eingabetaste](../images/de/turn-04-gesture.png)

<!-- src: 5fe9acd46e92 -->
   ![Ein gedrehtes Bein: Radius 30 auf 350, dann konisch bis auf 12](../images/de/turn-02-leg.png)

<!-- src: 88fa3202f4d4 -->
Während des Zeichnens lassen sich die Ecken abrunden und die Seiten wölben, mit ihren Griffen,
dem runden Griff und der Raute, wie beim [Prisma](prism.md).

<!-- src: 9ee55309dee8 -->
Das Teil ist fertig, sobald das Profil geschlossen ist: Eine Höhe ist nicht anzugeben. Ein
Profil, das die Achse nicht berührt, ergibt einen Ring oder eine Schale. In einem geöffneten
Teil gezeichnet, wird daraus einer seiner Volumenkörper, der Material hinzufügt oder wegnimmt
([Das Modellierprinzip](modelling.md)).

<!-- src: dda9d4f2edec -->
Vor dem ersten Punkt des Profils erscheint sein Abstand zur Achse gestrichelt, mit dem Kreis,
den er durchlaufen wird. Während des Zeichnens erscheint das Spiegelbild des Profils auf der
anderen Seite der Achse gestrichelt.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 76f662cff85b -->
- **Die Achse** (“Achse”): ihre Länge, `600`, in Richtung der Maus.
- **Eine gerade Seite** (“Länge”): `30`, vom letzten Punkt aus in Richtung der Maus; oder ein
  Punkt, `[30;0;350]` oder `<0;0;350>`.
- **Eine Abrundung** (“Abrundung”) und **eine gewölbte Seite** (“Stichhöhe” oder ein Radius
  gefolgt von `r`), während ihr Griff gehalten wird: wie beim [Prisma](prism.md).
- **Die Abrundung**, jederzeit: `5r`.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 39a92d288ddf -->
Sie stehen in der Karte des Werkzeugs, unter dem Menüband.

<!-- src: b08ba1880e29 -->
![Die Optionen von “Drehkörper”, nummeriert wie unten](../images/de/turn-03-options.png)

<!-- src: d126578dfb4d -->
1. **“Abrundung”**: rundet alle Ecken des Profils mit einem Radius ab. Eine über ihren runden
   Griff abgerundete Ecke behält ihren eigenen Radius.
2. **“Umgekehrt”**: Neue Punkte werden vor dem ersten statt nach dem letzten hinzugefügt.
3. **“Zeichnen in”**: Das Teil kommt in das Modul des Teils, auf das beim ersten Punkt der Achse
   gezeigt wird.
4. **“Pipette”**: Das Teil übernimmt das Material des Teils, auf das beim ersten Punkt der Achse
   gezeigt wird.
5. **“Teile benennen”**: fragt nach dem Namen des Teils, sobald es fertig ist.

<!-- src: 1a26f02232b5 -->
“Drehkörper” hat weder “Versatz” noch “Zentrierte Höhe”. “Zeichnen in”, “Pipette” und
“Teile benennen” gelten auch für die anderen Formen; in einem geöffneten Teil verschwinden sie.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: cb6b458c88d2 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Achse | → ← ↑ | Die Achse auf die rote, grüne oder blaue Achse fixieren |
| Achse, zweiter Punkt | Esc | Den ersten Punkt neu setzen |
| Erster Punkt des Profils | Esc | Die Achse neu setzen |
| Punkte | → ← ↑ | Die Seite auf die rote, grüne oder blaue Achse fixieren; ↓ gibt sie frei |
| Punkte | Umschalt gehalten | Die vorgeschlagene Richtung beibehalten |
| Punkte | Umschalt, kurz gedrückt | Eine Hilfslinie vom letzten Punkt zum Mauszeiger setzen |
| Punkte | Option | “Umgekehrt” umschalten (ohne gehaltene Raute) |
| Punkte | Klick auf einen runden Griff oder Ziehen | Die Ecke abrunden |
| Punkte | Klick auf eine Raute oder Ziehen | Die Seite wölben |
| Raute gehalten | Option, kurz gedrückt | Stichhöhe oder Radius messen und eingeben |
| Punkte | Doppelklick oder Eingabe ohne Wert | Das Profil schließen: Das Teil ist fertig |
| Punkte | Esc | Den gehaltenen Griff loslassen, sonst den letzten Punkt entfernen |

<!-- src: 000075345c4b -->
Die Punkte des Profils rasten an der Achse und ihrem Ursprung ein sowie an den bereits gesetzten
Punkten.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: d7f17e46ca0b -->
- Die Ebene des Profils verläuft durch die Achse und den ersten Punkt. Ins Leere geklickt, wird
  dieser Punkt auf der Höhe des Achsenanfangs gesetzt. Ein erster Punkt auf der Achse lässt die
  Ebene frei, bis zum ersten Punkt, der von ihr abweicht.
- Das Profil bleibt auf einer Seite der Achse: Es darf sie berühren, aber nicht überschreiten.
- “Das halbe Profil kreuzt die Achse: Es kann nicht gedreht werden”.
- “Zum Schließen des Umrisses sind mindestens drei Punkte nötig”.
- “Der Umriss kreuzt sich: Er kann nicht geschlossen werden”: Zwei Seiten schneiden sich.
- “Der Umriss läuft an einer Ecke ohne Winkel in sich zurück (ein zum Nachbarn tangentialer Bogen): Er kann nicht geschlossen werden”.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: ff53a087cadd -->
- [Prisma](prism.md): die gleiche Art, eine Kontur zu zeichnen, die Dicke erhält, statt gedreht
  zu werden.
- [Ein Profil bearbeiten](profile.md): Das halbe Profil lässt sich nachträglich bearbeiten, wie
  das eines Prismas.
- [Zylinder](cylinder.md): für ein ganz gerades rundes Teil.
- [Das Modellierprinzip](modelling.md): Teile, Volumenkörper, Profile.
