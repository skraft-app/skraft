<!-- src: d92d913d7bbc -->
# Die Materialien

<!-- src: e605118f7706 -->
Jedes Teil kann ein Material haben: das, welches es in der Ansicht zeigt und welches die
“Stückliste” liest. Das Bedienfeld “Materialien” versammelt sie in drei Registerkarten:
“Material”, woraus die Teile bestehen, “Beschichtung”, was auf ihre Flächen geklebt wird
(Furniere, Kantenbänder), und “Oberfläche”.

<!-- src: 6238dedd80c9 -->
## Ein Material erstellen

<!-- src: ac9805cacb1a -->
Im Bedienfeld “Materialien” auf die Schaltfläche `+` klicken.

<!-- src: a162660a1519 -->
![Das Bedienfeld “Materialien”: `+` erstellt ein Material](../images/de/paint-01-panel.png)

<!-- src: c968e9a3753a -->
Das Dialogfeld “Neues Material” öffnet sich, der Name ist bereits vorgeschlagen und markiert: Zum
Ersetzen genügt es, einen anderen einzugeben. Hier wird das Material eingestellt, bevor es
existiert, auch seine Farbe oder Textur; dann fügt “Erstellen” es der Liste hinzu. “Abbrechen”
erstellt nichts.

<!-- src: 2dea66dc83c3 -->
Ein Klick auf das neue Material wählt es: Dieses Material trägt “Einfärben” dann auf.
“Elementinfos” zeigt das Wesentliche (Name, Kategorie, Aussehen) und die Schaltfläche
“Bearbeiten…”.

<!-- src: 12e5a18a1147 -->
![Das neue Material, gewählt](../images/de/paint-02-material.png)

<!-- src: 6eda16420f3b -->
## Ein Material bearbeiten

<!-- src: 5787f5ff2d9e -->
Das Dialogfeld eines Materials öffnet sich mit einem Doppelklick darauf im Bedienfeld, mit
“Bearbeiten” in seinem Menü (Rechtsklick), mit “Bearbeiten…” in “Elementinfos” oder mit dem Stift
einer Gruppe der [Stückliste](parts.md). Umbenennen lässt es sich auch mit “Umbenennen” im selben
Menü oder mit F2.

<!-- src: da66e1e697d5 -->
Solange das Dialogfeld geöffnet ist, ändert sich nichts: “OK” wendet alles an, was darin geändert
wurde, und ein einziges Rückgängigmachen nimmt es zurück; “Abbrechen” oder Esc wenden nichts an.
Ein nicht lesbarer Wert wird rot umrandet, seine Registerkarte trägt ein Zeichen, und “OK” bleibt
ausgegraut, bis er korrigiert ist.

<!-- src: 49b263d8eec7 -->
Das Dialogfeld hat zwei Seiten: “Allgemein” und “Darstellung”.

<!-- src: 68ea70e41e51 -->
## Allgemein

<!-- src: d9afa80f56bd -->
Oben stehen der **Name**, eine **Beschreibung** von einigen Zeilen (eine Artikelnummer, eine Holzart) und eine
**URL** (die Seite des Lieferanten, die die Schaltfläche rechts neben dem Feld im Browser öffnet): Beide sind optional. Danach folgt die **Kategorie**.

<!-- src: ad276f6b787f -->
Die “Kategorie” eines Materials sagt, in welcher Form es gekauft wird: “Allgemein” für alles, was
stückweise gezählt wird (Glas, ein gedrucktes Teil), “Platte” für Plattenware (Sperrholz, Blech,
Plexiglas), “Profil” für eine Stange (Leiste, Rohr, Aluprofil), “Massivholz” für ein rohes Brett.
Eine Beschichtung ist “Allgemein”, “Furnier” oder “Kantenband”; eine Oberflächenbehandlung ist
“Schicht” oder “Schichtfolge” (mehrere Schichten übereinander, unter “Schichten”).

<!-- src: 89df23777b9a -->
Unter der Kategorie sind ihre Einstellungen in Registerkarten geordnet; das `?` am Ende einer
Zeile erklärt, wozu sie dient.

<!-- src: b246837b5cb2 -->
### Formate

<!-- src: 420f247cfa76 -->
Die Standardmaße, also die im Handel erhältlichen:

<!-- src: 26a07ecf9ca4 -->
- **Dicken** einer Platte, **Rohdicken** eines Massivholzes, **Formate** einer Platte oder eines
  Furniers (Länge x Breite), **Querschnitte** eines Profils (Breite x Dicke), **Längen**,
  **Breiten** eines Kantenbands. Ein Wert pro Zeile: `+` fügt einen hinzu, `−` entfernt ihn, `×`
  leert ihn. Innerhalb einer Zeile wechselt `x` von der Länge zur Breite.
- **Dicke** eines Furniers oder eines Kantenbands: nur eine, zwei Dicken ergeben zwei Materialien.
- **Faserrichtung**: Die Teile haben eine Faser entlang ihrer Länge, die des Holzes oder eines
  Dekors.

<!-- src: efe827ea721b -->
![Eine Platte und ihre Standardmaße](../images/de/materials-01-standards.png)

<!-- src: 5bd80a9eb6da -->
Eine neue Kategorie beginnt mit deren **Standardwerten**: anfangs denen von OpenCutList. Am Ende
der Zeile mit den Registerkarten speichert das Menü “Voreinstellungen” die Werte des Materials in
“Meine Standardwerte” seiner Kategorie oder in einer benannten Voreinstellung
("Sperrholz von Lieferant A") und stellt sie mit einem Klick wieder her; “Ursprüngliche Werte”
übernimmt wieder die von OpenCutList.

<!-- src: a995fc00c69e -->
### Attribute

<!-- src: d6b62b079497 -->
Die **Dichte** und die **Preise** eines Materials oder einer Beschichtung. Beide haben zunächst
einen Standardwert, der für alle Maße gilt. Das `+` fügt eine Zeile für ein Maß mit eigenem Wert
hinzu: Das Maß in der Liste wählen (eine Dicke, ein Querschnitt oder eine Dicke mit einem Format),
dann den Wert eingeben. Die Einheit wird in dem kleinen Feld am Anfang des Eingabefelds gewählt:
pro m², pro m³, pro Meter, pro Stück (wenn das Maß angibt, welche Platte oder welche Stange) oder
die entsprechenden imperialen Einheiten; eine Dichte in kg oder in Pfund. Die Zeilen lassen sich
durch Ziehen an ihrem Griff umordnen.

<!-- src: 16c6bececd5e -->
![Ein Standardpreis und ein anderer für eine Dicke](../images/de/materials-02-prices.png)

<!-- src: ec22233ceb7c -->
Die “Stückliste” leitet daraus die Masse und die Kosten jeder Gruppe ab. Die Währung ist die des
Modells und wird in dessen Einstellungen gewählt.

<!-- src: 5f52e69e3c74 -->
### Schnittparameter

<!-- src: d2d324ff7c12 -->
Die **Übermaße**: was dem Teil für den Zuschnitt hinzugefügt wird, für jedes seiner Maße.

<!-- src: b0abb0b21385 -->
## Darstellung

<!-- src: f755f0858f6f -->
Die **Farbe** des Materials und seine **Textur**: ein Bild (PNG, JPEG), das mit einem Klick in den
Rahmen “Hinzufügen” gewählt oder aus dem Finder oder dem Explorer auf das Fenster gezogen und dort
abgelegt wird: Der Rahmen leuchtet auf, “Bild ablegen”, und das Bild geht an das Material des
geöffneten Dialogfelds, sonst an das in “Elementinfos” angezeigte. Mit einer Textur wird die Farbe
zur Durchschnittsfarbe des Bildes und bleibt gesperrt, solange das Bild vorhanden ist. Auf dem
Bild dreht eine Schaltfläche es um eine Vierteldrehung (die Faser in die andere Richtung), eine
andere entfernt es. Unter dem Bild eines Materials mit **Faserrichtung** zeigt ein Pfeil, wohin
diese Faser auf den Teilen verläuft, entlang ihrer Länge: Das Bild so drehen, dass seine Faser
dazu passt. Seine **Tatsächliche Größe**, Breite x Höhe, gibt an, welche Fläche das Bild auf den
Teilen bedeckt.

<!-- src: e63fd43d5bb6 -->
Eine Schicht hat außerdem ihren **Modus** (“Deckend” oder “Tönend”) und ihre **Intensität**.

<!-- src: 12a6663a1b1e -->
## Einfärben

<!-- src: 074bcf8a6121 -->
Ein Material auf die Teile auftragen: [Einfärben](paint.md). Das Material eines Teils übernehmen:
[Material aufnehmen](sample.md).
