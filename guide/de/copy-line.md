<!-- src: 114dcdfde2a3 -->
# Entlang Linie kopieren

<!-- src: 9ab14e1fc7f6 -->
“Entlang Linie kopieren” reiht Kopien in gleichmäßigen Abständen entlang einer Richtung auf:
Sprossen, Latten, Regalböden. Die Kopien eines Teils sind Instanzen desselben Teils: Sie ändern
sich gemeinsam.

<!-- src: f97580651b9e -->
Wo: Registerkarte “Bauen”, Gruppe “Handhaben”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 32a73da698a7 -->
1. “Entlang Linie kopieren” wählen.

<!-- src: 407aebaadf8f -->
   ![“Entlang Linie kopieren” in der Gruppe “Handhaben” des Menübands](../images/de/copy-line-01-tool.png)

<!-- src: 6c259330c838 -->
2. In den Optionen die “Messung” wählen: was der eingegebene Abstand misst. Hier “Mitte zu Mitte”,
   der Schrittabstand zwischen zwei Kopien.
3. Das zu kopierende Teil anklicken. Sind schon Teile ausgewählt, übernimmt das Werkzeug sie.
4. Die Maus in die gewünschte Richtung bewegen (→ fixiert die rote Achse): Die Kopie folgt, ihr
   Abstand wird angezeigt.

<!-- src: a295e8f324a3 -->
   ![Der Ablauf: das Teil angeklickt, →, die Kopie folgt der Maus, 100 eingegeben, dann 4x](../images/de/copy-line-05-gesture.png)

<!-- src: f3ad6b975b10 -->
   Den Abstand eingeben: `100`, dann die Eingabetaste. Eine Kopie wird gesetzt.
5. Die gewünschte Anzahl der Kopien eingeben: `4x`, dann die Eingabetaste. Jetzt sind es vier, im
   gleichen Schrittabstand. `/4` würde vier auf den eingegebenen Abstand verteilen.

<!-- src: d6df3adebeee -->
   ![Fünf Sprossen im Schrittabstand 100](../images/de/copy-line-04-slats.png)

<!-- src: 60239103be04 -->
Direkt danach erstellt ein anderer Abstand oder eine andere Anzahl die Kopien an ihrer Stelle neu.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: 8c88326791f5 -->
Die Werte werden in die “Maße” geschrieben, ohne irgendwo zu klicken, und die
Eingabetaste übernimmt sie ([Werte eingeben](values.md)).

<!-- src: 1ca334c990fa -->
- **Der Abstand** (“Abstand”): `100`, gemessen, wie es die “Messung” vorgibt.
- **Die Anzahl der Kopien**: `4x` für vier Kopien im angegebenen Schrittabstand, `/4` für vier
  Kopien auf dem angegebenen Abstand.
- **Direkt nach den Kopien**: Ein anderer Wert erstellt sie an ihrer Stelle neu, vom selben Teil
  aus, in derselben Richtung, und nur ein einziger Schritt ist rückgängig zu machen: `/4` nach `4x`
  verteilt die vier Kopien auf den Abstand. Das gilt, solange nichts anderes getan oder ausgewählt
  wurde; Esc oder das Rückgängigmachen beendet es. Die nächsten Kopien übernehmen die eingegebene
  Anzahl.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 4e4adf09d426 -->
![Die Optionen von “Entlang Linie kopieren”, nummeriert wie unten](../images/de/copy-line-02-options.png)

<!-- src: 7bfd49203434 -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf der
   Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe.
3. **“Messung”: “Rand zu Rand”**: Der Abstand reicht von der Rückseite des Originals bis zur
   Vorderseite der letzten Kopie.
4. **“Messung”: “Mitte zu Mitte”**: Er reicht von der Mitte des Originals bis zur Mitte der letzten
   Kopie; bei einer einzigen Kopie ist das der Schrittabstand.
5. **“Messung”: “Zwischen den Teilen”**: Er misst den Zwischenraum zwischen dem Original und der
   ersten Kopie, und so weiter bis zur letzten.
6. **“Achsen”: “Modell”**: entlang der Achsen des Modells kopieren.
7. **“Achsen”: “Kontext”**: entlang der Achsen des Moduls, das das Teil enthält.
8. **“Achsen”: “Instanz”**: entlang der Achsen des Teils selbst, auch wenn es gedreht ist.
9. **“Symmetrie”**: eine einzige Kopie, symmetrisch zum Original.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: a48435575e3a -->
Auf dem Mac ist die Kopiertaste Option, sonst Strg.

<!-- src: 132789407a87 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl des Teils | Umschalt + Klick | Ein Teil hinzufügen oder entfernen; zum Fortfahren Umschalt loslassen |
| Wahl des Teils | Ziehen | Rechteck: nach rechts, was es enthält; nach links, was es berührt |
| Platzierung | → ← ↑ | Die Richtung auf der roten, grünen oder blauen Achse fixieren |
| Platzierung | Umschalt + `+`, Umschalt + `−` | Eine Kopie mehr, eine weniger |
| Platzierung | Option kurz drücken | “Symmetrie” umschalten |
| Alle | Tab | Zur nächsten “Messung” wechseln |
| Alle | Esc | Einen Schritt zurück; am Anfang die Auswahl aufheben |
| Alle | Eingabe | Den eingegebenen Wert übernehmen |

<!-- src: 35f24959c721 -->
Ohne Pfeiltaste folgt die Richtung der Achse, die der Maus auf dem Bildschirm am nächsten liegt,
oder der Achse der Seite, an der die Maus den Quader durchquert, der
das Teil umschließt.

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: db24bde60743 -->
- Die Kopien gehen von der Mitte des Quaders aus, der das Teil umschließt; diese Quader erscheinen
  während der Platzierung gestrichelt.
- Die Maus hält beim Mindestabstand an, dem Abstand, bei dem sich die Kopien berühren.
- “50 liegt unter dem Mindestabstand von 120”: Beim eingegebenen Abstand würden sich die Kopien
  überschneiden.
- “Symmetrisches Kopieren gilt nur für eine einzige Kopie”: Die “Symmetrie” lässt sich nicht auf
  mehrere Kopien anwenden.
- Sind die Kopien erstellt, wird die Auswahl aufgehoben.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: b61d5bb36351 -->
- [Spiegeln](flip.md): ein Teil an Ort und Stelle spiegeln.
- [Im Raster kopieren](copy-grid.md): Kopien in Reihen und Spalten.
- [Verteilen](distribute.md): Kopien mit gleichem Abstand zwischen zwei Punkten.
- [Verschieben](move.md): eine Kopie oder eine Reihe, von einem gewählten Punkt aus.
