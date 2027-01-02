<!-- src: 5833048d4c9c -->
# Einfärben

<!-- src: 0d62eb56bdc1 -->
“Einfärben” trägt das im Bedienfeld “Materialien” ausgewählte Material auf die Teile auf. Das kann
das Material sein, aus dem ein Teil besteht, eine auf eine Fläche geklebte Beschichtung oder eine
Oberflächenbehandlung.

<!-- src: 7403aedc26bc -->
Der Befehl befindet sich auf der Registerkarte “Bauen” in der Gruppe “Darstellung”. Tastenkürzel: B.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: d77182913c85 -->
1. Im Bedienfeld “Materialien” auf das Miniaturbild des Materials klicken, um es auszuwählen (siehe
   [Die Materialien](materials.md)).

<!-- src: 978e0a60eaf9 -->
   ![Das im Bedienfeld “Materialien” ausgewählte Material](../images/de/paint-02-material.png)

<!-- src: ca4985ceaf82 -->
2. “Einfärben” wählen.

<!-- src: dbd7d775c452 -->
   ![“Einfärben” in der Gruppe “Darstellung” des Menübands](../images/de/paint-03-tool.png)

<!-- src: 0307a2260ade -->
3. Die Teile anklicken, die eingefärbt werden sollen.

<!-- src: 7d9670cbe278 -->
   ![Die eingefärbte Tischplatte](../images/de/paint-04-painted.png)

<!-- src: 03d19533b520 -->
Was ein Klick einfärbt, hängt davon ab, auf welcher Registerkarte das Material steht:

<!-- src: 318e1e7a08bb -->
- Ein “Material” gilt für das ganze Teil. Eingefärbt wird das angeklickte Teil oder, bei einem Klick
  auf ein Modul, alle Teile des Moduls. Gehört das angeklickte Teil zur Auswahl, wird die ganze
  Auswahl eingefärbt.
- Eine “Beschichtung” wird auf die angeklickte Fläche aufgetragen, und zwar bei allen Instanzen des
  Teils.
- Eine “Oberflächenbehandlung” ist für beides möglich. Die Option “Auswahl” bietet dann neben “Kontext”
  und “Teile” auch “Flächen” an.

<!-- src: a63c99168263 -->
Um das Material eines Teils zu entfernen, im Bedienfeld “Keine” wählen und das Teil anklicken.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 10fa14a771b2 -->
Bei “Einfärben” lassen sich keine Werte eingeben, alles geschieht per Klick.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: 7ccc7169c6ff -->
Die Optionen befinden sich in den Karten des Werkzeugs unter dem Menüband. Die Einstellungen bleiben
für die nächste Verwendung gespeichert.

<!-- src: 28a7099b3aa4 -->
![Die Optionen von “Einfärben”, nummeriert wie in der Liste unten](../images/de/paint-05-options.png)

<!-- src: 204ce59a363f -->
1. **“Auswahl”: “Kontext”**: Ein Klick färbt das Teil oder Modul unter dem Mauszeiger ein, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick färbt das Teil unter dem Mauszeiger ein, egal wie tief es
   verschachtelt ist.
3. **“Geltungsbereich”: “Alle Instanzen”**: Das Material wird dem Teil selbst zugewiesen und damit
   allen seinen Instanzen. Bewegen Sie den Mauszeiger auf ein Teil, von dem es Kopien gibt, wird die
   Anzahl der Instanzen angezeigt.
4. **“Geltungsbereich”: “Nur diese”**: Nur die eingefärbten Instanzen ändern sich. Sie werden zu
   einem eigenen Teil.

<!-- src: 21593713cfeb -->
Bei einer “Oberflächenbehandlung” hat “Auswahl” eine dritte Einstellung, “Flächen”: Ein Klick färbt die
Fläche unter dem Mauszeiger ein. Der “Geltungsbereich” ist ausgegraut, wenn das Teil nur eine Instanz hat
oder wenn Flächen eingefärbt werden, denn eine Fläche wird immer bei allen Instanzen ihres Teils
eingefärbt.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: f727f17f62bf -->
Die andere Taste ist auf dem Mac Cmd, sonst Alt.

<!-- src: 2a7b5b8adb40 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Einfärben | Cmd gehalten | Material aufnehmen: Ein Klick übernimmt das Material unter dem Mauszeiger. Nach dem Loslassen der Taste ist wieder “Einfärben” aktiv |
| Einfärben | Ziehen | Rechteck aufziehen: Nach rechts werden alle Teile eingefärbt, die vollständig darin liegen, nach links alle, die es berührt |
| Einfärben mit einer “Oberflächenbehandlung” | Tab | Von “Kontext” zu “Teile” und dann zu “Flächen” wechseln |
| Einfärben mit einem anderen Material | Tab | Beim “Geltungsbereich” zur anderen Wahl wechseln oder, wenn er ausgegraut ist, bei “Auswahl” |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 1a8e97a7cd89 -->
- Die “Stückliste” verwendet das Material des Teils. Ein Material, das nur auf eine Fläche
  aufgetragen ist, ändert daran nichts.
- Außerhalb des geöffneten Elements färbt ein Klick nichts ein. Skraft meldet dann “Außerhalb des
  bearbeiteten Elements”.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 85c3c4954b4e -->
- [Die Materialien](materials.md): Materialien erstellen und einstellen.
- [Material aufnehmen](sample.md): mit dem Material eines vorhandenen Teils einfärben.
