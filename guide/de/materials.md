<!-- src: d92d913d7bbc -->
# Die Materialien

<!-- src: e605118f7706 -->
Jedem Teil lässt sich ein Material zuweisen. Es bestimmt, wie das Teil in der Ansicht aussieht, und
wird in der “Stückliste” verwendet. Das Bedienfeld “Materialien” hat drei Registerkarten: “Material”
für das, woraus die Teile bestehen, “Beschichtung” für das, was auf ihre Flächen geklebt wird
(Furniere, Kantenbänder), und “Oberfläche” für die Oberflächenbehandlungen.

<!-- src: 6238dedd80c9 -->
## Ein Material erstellen

<!-- src: ac9805cacb1a -->
Im Bedienfeld “Materialien” auf die Schaltfläche `+` klicken.

<!-- src: a162660a1519 -->
![Das Bedienfeld “Materialien”: Mit `+` wird ein Material erstellt](../images/de/paint-01-panel.png)

<!-- src: c968e9a3753a -->
Der Dialog “Neues Material” öffnet sich. Ein Name ist bereits eingetragen und markiert, sodass Sie
ihn einfach überschreiben können. Hier wird das Material mit seiner Farbe oder Textur eingestellt,
bevor es angelegt wird. “Erstellen” fügt es der Liste hinzu. Bei “Abbrechen” wird nichts erstellt.

<!-- src: 2dea66dc83c3 -->
Das neue Material anklicken, um es auszuwählen. “Einfärben” trägt dann dieses Material auf. Die
“Elementinfos” zeigen die wichtigsten Angaben (Name, Kategorie, Aussehen) und die Schaltfläche
“Bearbeiten…”.

<!-- src: 12e5a18a1147 -->
![Das neue Material ist ausgewählt](../images/de/paint-02-material.png)

<!-- src: 6eda16420f3b -->
## Ein Material bearbeiten

<!-- src: 5787f5ff2d9e -->
Der Dialog eines Materials lässt sich auf mehreren Wegen öffnen: mit einem Doppelklick auf das
Material im Bedienfeld, mit “Bearbeiten” in seinem Kontextmenü (Rechtsklick), mit “Bearbeiten…” in
den “Elementinfos” oder mit dem Stift einer Gruppe in der [Stückliste](parts.md). Zum Umbenennen im
selben Kontextmenü “Umbenennen” wählen oder F2 drücken.

<!-- src: da66e1e697d5 -->
Solange der Dialog geöffnet ist, ändert sich am Material nichts. “OK” wendet alle Änderungen auf
einmal an, und sie lassen sich in einem einzigen Schritt rückgängig machen. “Abbrechen” oder Esc
verwirft sie. Ist ein Wert nicht lesbar, wird sein Feld rot umrandet, und auf der Registerkarte
erscheint ein Zeichen. “OK” bleibt ausgegraut, bis der Wert korrigiert ist.

<!-- src: 49b263d8eec7 -->
Der Dialog hat zwei Seiten: “Allgemein” und “Darstellung”.

<!-- src: 68ea70e41e51 -->
## Allgemein

<!-- src: d9afa80f56bd -->
Oben stehen der **Name**, eine **Beschreibung** und eine **URL**. Die Beschreibung kann mehrere
Zeilen lang sein und zum Beispiel eine Artikelnummer oder eine Holzart enthalten. Als URL eignet
sich etwa die Seite des Lieferanten. Die Schaltfläche rechts neben dem Feld öffnet sie im Browser.
Beide Angaben sind optional. Danach folgt die **Kategorie**.

<!-- src: ad276f6b787f -->
Die “Kategorie” gibt an, in welcher Form ein Material gekauft wird. “Allgemein” steht für alles, was
stückweise gezählt wird (Glas, ein gedrucktes Teil), “Platte” für Plattenware (Sperrholz, Blech,
Plexiglas), “Profil” für Stangen (Leiste, Rohr, Aluprofil) und “Massivholz” für rohe Bretter. Eine
Beschichtung ist “Allgemein”, “Furnier” oder “Kantenband”. Eine Oberflächenbehandlung ist entweder
eine “Schicht” oder eine “Schichtfolge” aus mehreren Schichten übereinander, die unter “Schichten”
stehen.

<!-- src: 89df23777b9a -->
Unter der Kategorie stehen die zugehörigen Einstellungen, auf Registerkarten verteilt. Das `?` am
Ende einer Zeile erklärt, wozu die Einstellung dient.

<!-- src: b246837b5cb2 -->
### Formate

<!-- src: 420f247cfa76 -->
Hier stehen die Standardmaße, also die im Handel erhältlichen Größen:

<!-- src: 26a07ecf9ca4 -->
- **Dicken** einer Platte, **Rohdicken** von Massivholz, **Formate** einer Platte oder eines
  Furniers (Länge x Breite), **Querschnitte** eines Profils (Breite x Dicke), **Längen** sowie die
  **Breiten** eines Kantenbands. Jede Zeile enthält einen Wert: `+` fügt eine Zeile hinzu, `−`
  entfernt sie, `×` leert sie. Innerhalb einer Zeile springt die Eingabe mit `x` von der Länge zur
  Breite.
- **Dicke** eines Furniers oder eines Kantenbands: Hier gibt es nur einen Wert. Für zwei Dicken sind
  zwei Materialien nötig.
- **Faserrichtung**: Die Teile haben einen Faserverlauf in Längsrichtung, sei es der des Holzes oder
  der eines Dekors.

<!-- src: efe827ea721b -->
![Eine Platte und ihre Standardmaße](../images/de/materials-01-standards.png)

<!-- src: 5bd80a9eb6da -->
Bei einer neuen Kategorie gelten zunächst deren **Standardwerte**. Anfangs sind das die Werte von
OpenCutList. Das Menü “Voreinstellungen” am Ende der Registerkartenleiste speichert die Werte des
Materials unter “Meine Standardwerte” für seine Kategorie oder als benannte Voreinstellung
("Sperrholz von Lieferant A"). Mit einem Klick lassen sie sich wieder abrufen. “Ursprüngliche Werte”
stellt die Werte von OpenCutList wieder her.

<!-- src: a995fc00c69e -->
### Attribute

<!-- src: d6b62b079497 -->
Hier werden die **Dichte** und die **Preise** eines Materials oder einer Beschichtung festgelegt.
Für beide gibt es zunächst einen Standardwert, der für alle Maße gilt. Hat ein Maß einen eigenen
Wert, mit `+` eine Zeile hinzufügen, das Maß in der Liste wählen (eine Dicke, einen Querschnitt oder
eine Dicke mit einem Format) und den Wert eingeben. Die Einheit wird in dem kleinen Feld am Anfang
des Eingabefelds gewählt. Ein Preis gilt pro m², pro m³, pro Meter, pro Stück oder pro
entsprechender imperialer Einheit. Der Stückpreis steht zur Verfügung, wenn das Maß eine bestimmte
Platte oder Stange bezeichnet. Eine Dichte wird in Kilogramm oder Pfund angegeben. Die Reihenfolge
der Zeilen lässt sich durch Ziehen am Griff ändern.

<!-- src: 16c6bececd5e -->
![Ein Standardpreis und ein abweichender Preis für eine Dicke](../images/de/materials-02-prices.png)

<!-- src: fa926b713914 -->
Die “Stückliste” berechnet daraus die Masse und die Kosten jeder Gruppe. Das Währungssymbol wird in den
[Einstellungen](preferences.md) des Modells festgelegt.

<!-- src: 5f52e69e3c74 -->
### Schnittparameter

<!-- src: 8050d574d403 -->
**Übermaße** geben an, wie viel jedem Maß eines Teils für den Zuschnitt hinzugefügt wird. Ein
einzelnes Teil kann ein [zusätzliches eigenes Übermaß](parts.md#übermaß-für-ein-teil-hinzufügen)
haben.

<!-- src: b0abb0b21385 -->
## Darstellung

<!-- src: f755f0858f6f -->
Hier werden die **Farbe** des Materials und seine **Textur** festgelegt, ein Bild im Format PNG oder
JPEG. Um ein Bild auszuwählen, auf den Rahmen “Hinzufügen” klicken. Alternativ lässt sich ein Bild
aus dem Finder oder dem Explorer auf das Fenster ziehen. Der Rahmen leuchtet dann auf und zeigt
“Bild ablegen”. Das Bild wird dem Material zugewiesen, dessen Dialog geöffnet ist, sonst dem
Material, das die “Elementinfos” anzeigen. Mit einer Textur wird als Farbe die Durchschnittsfarbe
des Bildes verwendet. Sie bleibt gesperrt, solange das Bild vorhanden ist. Auf dem Bild befinden
sich zwei Schaltflächen: Eine dreht es um eine Vierteldrehung, sodass die Faser in die andere
Richtung verläuft, die andere entfernt es. Bei einem Material mit **Faserrichtung** zeigt ein Pfeil
unter dem Bild, wie die Faser auf den Teilen verläuft, nämlich in Längsrichtung. Das Bild so drehen,
dass seine eigene Faser dem Pfeil folgt. Die **Tatsächliche Größe** (Breite x Höhe) gibt an, welche
Fläche das Bild auf den Teilen bedeckt.

<!-- src: 1156a3d89de8 -->
### Wo das Material geschnitten ist

<!-- src: 838280bf6a5c -->
Eine Platte und Massivholz können dort, wo sie geschnitten sind, anders aussehen. Zunächst ist
nichts Besonderes eingestellt: Ein Schnitt sieht aus wie der Rest des Teils.

<!-- src: 0eb251bde31b -->
![Eine melaminbeschichtete Spanplatte, eine Sperrholzplatte und ein Stück Massivholz](../images/de/materials-04-cuts.png)

<!-- src: c3f1180d4f6d -->
- Der “Kern” einer Platte ist an ihren Schmalflächen und in ihren Nuten, Taschen und Bohrungen zu
  sehen: “Spanplatte”, “MDF” oder “Sperrholz”. Ein Kantenband verdeckt ihn. So ist auf einen Blick
  zu erkennen, welche Kanten noch ein Kantenband brauchen.
- Das “Hirnholz” von Massivholz ist dort zu sehen, wo die Faser durchtrennt ist: an den Enden, an
  einer Gehrung, in einer Bohrung. “Jahresringe” zeigt dort die Jahresringe.

<!-- src: 84bf675ee50f -->
“Anderer” beginnt mit einer einfachen Farbe. Sie lässt sich ändern oder durch ein eigenes Bild
ersetzen. Farbe, Textur und “Tatsächliche Größe” werden wie bei der Oberfläche eingestellt. Das Bild
wiederholt sich in dieser Größe.

<!-- src: a06077aa8bb8 -->
![Der Kern einer Platte, unter ihrer Darstellung](../images/de/materials-03-core.png)

<!-- src: ffea171e3e68 -->
Mit einem Bild erscheint eine weitere Zeile:

<!-- src: e6b1846a69ae -->
- **Taschenböden**, bei einer Platte: “Textur” zeigt das Bild auch am Grund der Taschen und Nuten.
  Das passt zu einem einheitlichen Kern wie dem einer Spanplatte. “Mittlere Farbe” zeigt dort eine
  einheitliche Farbe, was zu den Schichten von Sperrholz passt.
- **Farbton**, bei Massivholz: Bei “Aus der Oberfläche” übernehmen die Jahresringe die Farbe des
  Holzes, etwas dunkler, und ändern sich mit ihr. “Aus dem Bild” lässt das Bild unverändert, zum
  Beispiel für ein echtes Foto.

<!-- src: b7a7d79a2d37 -->
Auch eine gebogene Platte zeigt ihren Kern, an ihren Schmalflächen und in ihren Ausschnitten. Die
Schichten von Sperrholz werden dabei nicht gezeichnet: Die Schmalflächen haben die mittlere Farbe
des Kerns.

<!-- src: 0faa31d06725 -->
### Schichten

<!-- src: e63fd43d5bb6 -->
Eine Schicht hat außerdem einen **Modus** (“Deckend” oder “Tönend”) und eine **Intensität**.

<!-- src: 12a6663a1b1e -->
## Einfärben

<!-- src: 074bcf8a6121 -->
Wie Sie ein Material auf die Teile auftragen, steht unter [Einfärben](paint.md). Wie Sie das
Material eines vorhandenen Teils übernehmen, steht unter [Material aufnehmen](sample.md).
