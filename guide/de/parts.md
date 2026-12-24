<!-- src: 816509a38483 -->
# Die Stückliste

<!-- src: 71d881f1b3e2 -->
Der Arbeitsbereich “Stückliste” zählt die Teile des Modells: was gesetzt ist, aus welchem Material,
mit welchen Maßen, in wie vielen Instanzen. Das ist der erste Schritt zu einer Zuschnittliste.

<!-- src: 76897de0b6e3 -->
1. Die erste Schaltfläche des Menübands trägt den Namen des Arbeitsbereichs und öffnet die Liste
   der Arbeitsbereiche: “Stückliste” wählen.

<!-- src: 39a9760b8a85 -->
   ![“Stückliste” im Menü der Arbeitsbereiche](../images/de/parts-01-switch.png)

<!-- src: 7b6e171fce87 -->
2. Links erscheint die Tabelle, rechts die 3D-Ansicht. Die Trennlinie lässt sich ziehen, um der
   einen oder der anderen mehr Platz zu geben; ein Doppelklick setzt sie zurück in die Mitte.

<!-- src: 56922084d526 -->
   ![Ein kleines Regal: zwei Seiten, drei Böden, eine Deckplatte](../images/de/parts-02-list.png)

<!-- src: df9b37870df1 -->
## Was die Tabelle zählt

<!-- src: 5fe434862d65 -->
Eine Zeile pro Teil, unabhängig von der Anzahl seiner Kopien: Die beiden Seiten eines Regals sind
eine einzige Zeile, mit 2 in der Spalte “Anz.”. Die Spalten:

<!-- src: 7d6134f2326c -->
- “Name”: der Name des Teils;
- “Anz.”: wie oft es im Modell gesetzt ist, ausgeblendete Teile nicht mitgezählt;
- “Länge”, “Breite”, “Dicke”: seine Maße entlang seiner roten, grünen und blauen Achse;
- “Länge roh”, “Breite roh”: seine Rohmaße, fett, wenn sein Material Übermaße hat: das Teil und
  sein Übermaß.

<!-- src: 463b856f4cc1 -->
Was unter “Herkunft” für ein Teil oder ein Modul angegeben ist, in [seinem
Dialog](#ein-teil-ändern) oder in den “Elementinfos”, ändert, was gezählt wird:

<!-- src: 45ac623e0b64 -->
- “Gefertigt”: Das Teil ist eine Zeile; ein gefertigtes Modul ist keine, seine Teile sind es;
- “Gekauft”: eine einzige Zeile unter “Zu kaufende Artikel”, ohne den Inhalt aufzuschlüsseln (ein
  Schubladenauszug ist ein Artikel); auch ein gekauftes Teil kommt dorthin, außerhalb der Gruppe
  seines Materials und ihrer Schnittpläne;
- “Vorhanden”: keine Zeile (eine Wand, ein bereits vorhandenes Gerät).

<!-- src: ccb897e7bc1d -->
Ein gespiegelt gesetztes Teil, durch die “Symmetrie” von [Entlang Linie kopieren](copy-line.md)
oder durch [Spiegeln](flip.md), ist ein anderes Teil: Die linke Seite eines Korpus ist nicht seine
rechte, sobald sie genutet oder nur an einer Kante mit Kantenband versehen ist. Die gespiegelten
Instanzen bilden eine eigene Zeile mit eigenem Buchstaben, unter demselben Namen; ein blaues
Symbol am Ende des Namens weist darauf hin. Ein Teil, dessen Spiegelbild gleich ist und das in
[seinem Dialog](#ein-teil-ändern) als “Symmetrisch” angekreuzt ist, behält eine einzige Zeile.
Dasselbe gilt für einen gekauften Artikel.

<!-- src: 0444e8316f46 -->
![Eine Korpusseite und ihre gespiegelte Kopie: zwei Zeilen, die zweite gekennzeichnet](../images/de/parts-09-mirrored.png)

<!-- src: 5c273eaac9a3 -->
## Die Gruppen

<!-- src: 0610a3f3aacf -->
Die Teile werden nach Material und Standardmaß geordnet, so wie man sie kauft: die Teile von 18
aus einer Platte zusammen, die von 22 getrennt. Jede Gruppe hat ihre eigene Tabelle, links in der
Farbe ihrer Kategorie eingefasst. Der Titel nennt das Material und sein Maß (Birkensperrholz / 18).
Die Spalten richten sich nach der Kategorie: Die Dicke einer Platte und der Querschnitt eines
Profils stehen im Titel, ein Profil hat nur seine Länge, ein gekaufter Artikel nur seine Anzahl.
Die Gruppen folgen einander in der Reihenfolge der [Sortierung](#sortieren); die Teile ohne Material
und danach die zu kaufenden Artikel stehen am Ende.

<!-- src: 75a32be7c44f -->
Am Anfang der Liste fasst die “Übersicht” jede Gruppe in einer Zeile zusammen: die Anzahl ihrer
Teile und was zu kaufen ist, die Fläche einer Platte, das Volumen eines Massivholzes, die Länge
eines Profils, jeweils mit Übermaßen. Haben die Materialien einen [Preis oder eine
Dichte](materials.md), stehen dort auch Masse und Kosten jeder Gruppe und deren Summe. Jede Zeile
ist wie ihre Tabelle in der Farbe ihrer Kategorie eingefasst und beginnt mit dem Symbol des
Materialtyps in einer eigenen Spalte, dann mit der Farbe des Materials; der Titel jeder Tabelle
wiederholt beides nach seinem Auge. Ein Klick auf die Zeile oder auf ihren Pfeil führt zu ihrer
Tabelle, die kurz aufleuchtet, damit sie leicht zu finden ist; eine ausgeblendete Gruppe wird
zuerst wieder eingeblendet. Der Stift, in der Zeile oder in der Leiste des Schnittplans, öffnet den
[Dialog des Materials](materials.md), um Formate, Übermaße oder Preise zu ändern, ohne die Liste zu
verlassen. Das Auge neben dem Stift oder am Anfang des Tabellentitels blendet die Gruppe aus;
davon bleibt nur der ausgegraute Titel, und ein zweiter Klick zeigt sie wieder. Das Auge am Anfang
des Titels der “Übersicht” blendet diese ebenso aus.

<!-- src: 19247a1fe1e5 -->
Das Standardmaß stammt aus der [Kategorie des Materials](materials.md): die Dicke einer Platte,
der Querschnitt eines Profils, die Rohdicke eines Massivholzes (die kleinste, die das Teil und sein
Übermaß abdeckt). Ein Teil, dessen Maß nicht in der Liste steht, bildet eine eigene Gruppe, mit
seinem Maß in Orange und einem Dreieck dahinter in der “Übersicht”. Der Titel zeigt das Maß in der
Warnfarbe, gefolgt von “Keine Standarddicke” oder “Kein Standardquerschnitt”: Das “+” am Ende
dieser Warnung fügt das Maß zu den Standards des Materials hinzu.

<!-- src: bcde39c76a79 -->
![Die Deckplatte von 25, kein Standardmaß: Das “+” fügt es zu den Dicken der Platte hinzu](../images/de/parts-05-groups.png)

<!-- src: f98d281316c1 -->
Ein orangefarbenes Dreieck am Ende eines Teilenamens weist auf eine Dicke hin, die größer ist als
die Breite: Die Achsen sind vermutlich mit [Neu ausrichten](reorient.md) zu korrigieren, in der
Gruppe “Umgestalten” des Menübands; die Tabelle folgt sofort den neuen Maßen.

<!-- src: 642864f7628f -->
## Der Schnittplan

<!-- src: 41c3fb92b009 -->
Im Titel der Tabelle einer Platte oder eines Profils steht rechts die Schaltfläche “Schnittplan”,
davor das Symbol des Schnittplans. Sie öffnet zuerst die Einstellungen des Schnittplans dieser
Gruppe:

<!-- src: 29f77c2a6775 -->
- der Typ: “Guillotine”, Teile, die mit durchgehenden Schnitten aus einer Platte zugeschnitten
  werden, “Rechteck”, Teile, die frei auf der Platte liegen und ohne durchgehenden Schnitt
  ausgeschnitten werden (eine CNC, ein Laser), oder “Stange”, Längen aus Stangen (ein Profil oder
  eine in Streifen geschnittene Platte);
- die Registerkarte “Material”: die zu verwendenden “Standardplatten” oder “Standardstangen”, eine
  Zeile pro Größe, und wie viele es davon gibt (leer: so viele wie nötig). Eine Zeile anklicken, um
  die Größe zu ändern; “+” und “−” fügen eine Zeile hinzu und entfernen eine. Danach die
  “Plattenreste” oder die “Stangenreste”: Sie sind kostenlos und werden zuerst verwendet. Ihre
  Größen werden in einem Zug eingegeben, etwa `1850x900x2`: Länge, Breite, Anzahl; die Taste `+`
  wechselt zu einer neuen Zeile, `-` entfernt die aktuelle;
- die Registerkarte “Konfiguration”: der “Abstand” zwischen den Teilen (die Schnittfuge), der
  “Besäumrand” an den Kanten (der Besäumschnitt), für die Guillotine die Anzahl der “Stufen” der
  Schnitte, die Richtung der “Erste Schnitte” und die “Sortierung der Stufen”, dann, für die
  Guillotine und die Stange, die “Behaltene Reste”: “Alle”, “Mindestens” eine Größe (eine
  “Mindestlänge” für die Stange) oder “Keine”. Unter “Anzeige” der “Ursprung”: die Ecke der Platte,
  von der aus der Schnittplan gemessen und gezeichnet wird (das Ende einer Stange), außer bei der
  Stange die “Formen der Teile” ([weiter unten](#die-formen-der-teile)) und bei der Guillotine die
  “Hervorhebung” der “Erste Schnitte”, die sie dauerhaft aufleuchten lässt.

<!-- src: 30d18a140565 -->
Die “Sortierung der Stufen” ordnet auf jeder Schnittstufe die nebeneinanderliegenden Streifen und
Teile: “Nach abnehmender Größe”, die größten zuerst, oder “Nach abnehmender Dichte”, die am
stärksten gefüllten zuerst. Ein Streifen wird an seinen Teilen gemessen, nicht am Verschnitt, den
er enthält; der Verschnitt kommt ans Ende, und ein Streifen, dessen Verschnitt am Plattenrand
entlangläuft, bleibt dort, damit dieser Verschnitt ganz bleibt. Die Sortierung ändert weder die
Schnitte noch den Verschnitt, nur ihre Reihenfolge.

<!-- src: 7ba12f73cf41 -->
Die Gruppe behält ihre Einstellungen. Das Menü “Voreinstellungen” speichert sie unter “Meine
Standardwerte”, die eine Gruppe ohne eigene Einstellungen übernimmt, oder in einer benannten
Voreinstellung ("Tischkreissäge", "CNC"), die sich mit einem Klick wieder abrufen lässt; die
Formate und die Reste dagegen bleiben die der Gruppe.

<!-- src: 03caeb6abca2 -->
![Die Einstellungen des Schnittplans für die Teile von 18](../images/de/parts-06-settings.png)

<!-- src: a27e9fcbe57e -->
“Schnittplan” unten in den Einstellungen startet die Berechnung; der Schnittplan schiebt sich über
die Liste. Links eine Spalte mit Miniaturbildern, rechts groß das ausgewählte. Die Pfeiltasten
wechseln vom einen zum anderen, wenn die Maus über dem Schnittplan steht. Ist die Liste schmal,
stehen die Miniaturbilder in einem Streifen darüber.

<!-- src: 0e48ec6c58c2 -->
Das erste Miniaturbild, beim Öffnen ausgewählt, ist die “Übersicht”: die Ausbeute und die Anzahl
der Platten oder Stangen. Groß zeigt sie den “Bestand” (für jedes Format und jeden Rest: wie viele
verfügbar, verwendet und übrig sind, “—”, wenn so viele wie nötig genommen werden), dann das
“Ergebnis”: die Ausbeute, die behaltenen Reste, die Schnitte und, wenn das Material einen Preis
hat, die Kosten. Reicht der Bestand nicht für alle Teile, platziert der Schnittplan, was er kann,
und die Übersicht listet die “Nicht platzierte Teile” mit ihrem “Grund” auf: “Größer als alle
Formate” oder “Bestand aufgebraucht”. In diesem Fall in den Einstellungen Formate oder Mengen
hinzufügen.

<!-- src: be73519f0e74 -->
Danach kommen die Platten oder die Stangen: zuerst die Platten- oder Stangenreste, dann die Formate
in der Reihenfolge der Registerkarte “Material”, jeweils von der vollsten zur leersten. Gleiche
Platten haben nur ein Miniaturbild, mit ihrer Anzahl (“×2”) in der Ecke; unter jedem Miniaturbild
stehen seine Nummer und seine Ausbeute. Alle haben denselben Maßstab, die Miniaturbilder wie die
große Zeichnung: Auf einen Blick ist zu sehen, dass ein Rest kleiner ist als eine Platte.

<!-- src: 016f1c382a76 -->
In der großen Darstellung steht die Größe der Platte außen, entlang der Seiten des Ursprungs;
darunter ihr Format und ihre Ausbeute, dann die Tabelle ihrer “Teile” mit deren Anzahl auf dieser
Platte. Ein kleines Kreuz markiert den Ursprung, ein gepunkteter Rahmen das, was der Rand übrig
lässt. Jedes Teil hat die Farbe seines Buchstabens, dieselbe wie neben dem Buchstaben in der Spalte
“Nr.”; seine Rohmaße laufen auf der Seite des Ursprungs an den Kanten entlang, an deren
entgegengesetztem Ende, in Rot, wenn ein Übermaß sie ändert. Die behaltenen Reste sind schraffiert
und bemaßt. Beim Darüberfahren hebt eine Tabellenzeile ihre Teile auf der Platte und in der
3D-Ansicht hervor.

<!-- src: 182d7e110646 -->
Die Schnittfugen sind in der Dicke des Sägeblatts gezeichnet: die beiden Besäumschnitte auf der
Seite des Ursprungs, wenn es einen “Besäumrand” gibt, dann die Schnitte des Schnittplans. Beim
Darüberfahren leuchtet eine Schnittfuge auf und zeigt, was sie ist (“Besäumschnitt”, “Erster
Schnitt”, “Schnitt · Stufe 2”…), ihre Position vom Ursprung aus, ihre Länge und die Breite der
Schnittfuge. Beim Darüberfahren leuchtet ein Teil in der 3D-Ansicht auf: nur dieses, nicht die
anderen Instanzen (eine pro Platte, wenn das Miniaturbild für mehrere gleiche steht). Ein Klick auf
ein Teil öffnet [seinen Dialog](#ein-teil-ändern). In der Titelleiste des Schnittplans öffnet
der Stift den Dialog des Materials, “Schnittplan” öffnet erneut die Einstellungen für einen anderen
Schnittplan, und “Schließen” führt zurück zur Liste. Bei “Rechteck” sagt der Schnittplan nur, wo
die Teile liegen: weder Schnitte noch Verschnitt, der Weg des Werkzeugs ist Sache des
CAM-Programms.

<!-- src: 2e83af6f12a9 -->
Der Schnittplan geht von den Formaten des Materials und seinen Preisen aus ([Die
Materialien](materials.md)). Er wird einmal berechnet: Wird er wieder geöffnet, ohne dass sich
seine Teile oder seine Einstellungen geändert haben, erscheint er sofort.

<!-- src: 080b25a68203 -->
![Der Schnittplan der Teile von 18: links die Miniaturbilder, groß die ausgewählte Platte, darunter ihre Teile](../images/de/parts-07-diagram.png)

<!-- src: d8dc0b306b5c -->
### Die Formen der Teile

<!-- src: ec62673819b0 -->
Auf einer Platte ist jedes Teil in seiner wirklichen Form gezeichnet: seine Kontur, seine
Ausschnitte und, dunkler, seine Bohrungen und Nuten, die nicht durchgehen. Das Rechteck, in dem es
zugeschnitten wird, bleibt blasser um es herum sichtbar. Unter “Anzeige”, auf der Registerkarte
“Konfiguration” der Einstellungen, legt “Formen der Teile” fest, was gezeichnet wird:

<!-- src: 8830d923968d -->
- “Vorderseite”: das Teil von der Oberseite seiner Dicke gesehen;
- “Rückseite”: das Teil umgedreht, von unten gesehen;
- “Rechteck”: nur das Zuschnittrechteck.

<!-- src: 1f88fb9c3035 -->
![Ein Winkel und ein gebohrtes Brett, in ihrem Zuschnittrechteck gezeichnet](../images/de/parts-15-shapes.png)

<!-- src: d414ce2ab1ea -->
Diese Wahl ändert nur die Zeichnung, am Bildschirm, im Druck und in den [DXF- und
SVG-Dateien](#den-schnittplan-als-dxf-oder-svg-exportieren): Die Teile werden immer nach ihrem Rechteck
platziert. Ein Teil, dessen Form noch berechnet wird oder nicht berechnet werden kann, ist als
Rechteck gezeichnet.

<!-- src: 378e285b97b7 -->
## Den Schnittplan drucken

<!-- src: 3a3520450f8d -->
In der Titelleiste des Schnittplans öffnen das Druckersymbol (“Schnittplan drucken”) und “PDF” im
Menü des Exportsymbols (“Schnittplan exportieren”) zuerst einen Dialog mit Einstellungen:

<!-- src: b8b37953d7c9 -->
- “Papier”: A4, A3 oder Letter;
- “Ausrichtung”: “Querformat”, bei dem die Platten und Stangen am größten sind, oder “Hochformat”,
  das der Liste der Teile mehr Platz lässt;
- “Farben”: “Farben”, jedes Teil in der Farbe seines Buchstabens wie am Bildschirm, oder
  “Schwarzweiß”, die Teile nur als Kontur, was Tinte spart.

<!-- src: cc87a255b2f4 -->
Standardmäßig A4 quer in Farbe (Letter, wenn das Dokument in Zoll ist); danach übernimmt der Dialog
die letzte Wahl, und seine “Voreinstellungen” speichern weitere. “Drucken” öffnet das Druckfenster
des Systems; “Exportieren” fragt, wo die PDF-Datei gespeichert werden soll.

<!-- src: d7ef2542b049 -->
![Der Dialog vor dem Drucken des Schnittplans](../images/de/parts-09-print.png)

<!-- src: 0fae4b4118e1 -->
Die erste Seite trägt oben den Titel des Schnittplans, den Namen des Dokuments, das Datum und die
Einheit; jede Seite nennt unten das Dokument und ihre Nummer. Die erste Seite beginnt mit einer
Zeile Kennzahlen: die Ausbeute, die verwendeten Formate, die behaltenen Reste, die Schnitte, die
Anzahl der Teile. Gegebenenfalls folgen in Rot die “Nicht platzierte Teile”.

<!-- src: 57353c7563c0 -->
Danach kommen die Platten oder die Stangen, jede in einem Rahmen, gezeichnet wie am Bildschirm: die
Maße nach dem Ursprung angeordnet, die Schnittfugen, die ersten Schnitte in Rosa, wenn der
Schnittplan sie hervorhebt. Oben im Rahmen steht die Nummer unter allen (“3 / 4”); gleiche Platten
erscheinen nur einmal, gemeinsam nummeriert (“1 … 2 / 4”), mit ihrer Anzahl in der Ecke (“× 2”).
Im Querformat neben der Zeichnung, im Hochformat darunter, steht die Tabelle ihrer Teile; unten im
Rahmen ihre Ausbeute. Eine Platte nimmt eine Seite ein; die Stangen folgen einander, solange sie
Platz haben. Alle haben denselben Maßstab.

<!-- src: 48220dc13a58 -->
Die Seiten sind für die Werkstatt gemacht: schwarze Tinte auf weißem Grund, keine grauen Flächen,
Ränder von 5 mm.

<!-- src: 8cf7db50b0e1 -->
## Den Schnittplan als DXF oder SVG exportieren

<!-- src: a5e9dcc7cdb2 -->
Für eine CNC, ein CAM-Programm oder einen Laserschneider lässt sich ein Schnittplan aus Platten
speichern, mit den Teilen an ihrem Platz, ihren Konturen und ihren Bearbeitungen.

<!-- src: b2153b4bd032 -->
1. In der Titelleiste des Schnittplans das Exportsymbol (“Schnittplan exportieren”) anklicken und
   “DXF” oder “SVG” wählen.

<!-- src: 57dd50cba16f -->
   ![Das Menü des Exportsymbols: “PDF”, “DXF” und “SVG”](../images/de/parts-16-export-menu.png)

<!-- src: 616d4d4120b4 -->
2. Wählen, was die Dateien enthalten, auf welchen Layern und in welchen Farben. Der Dialog ist der
   des [Exports eines Teils](export-flat.md#die-layer), mit den Einstellungen und
   Voreinstellungen des gewählten Formats.

<!-- src: 9163fb448b4f -->
   ![Der Dialog vor dem Exportieren des Schnittplans: eine Zeile pro Linienart](../images/de/parts-17-export-layers.png)

<!-- src: a65cfc39c683 -->
3. “Exportieren” anklicken.

<!-- src: 3015b0a00f5b -->
Pro Platte entsteht eine Datei; gleiche Platten ergeben nur eine, mit ihrer Anzahl im Namen:
"Platte 01 (x2).svg". Eine einzelne Datei wird an einem beliebigen Ort gespeichert; mehrere kommen
in einen neuen Ordner am gewählten Ort. Im Browser werden sie in einer ZIP-Datei zusammengefasst.

<!-- src: de9f2141b0e3 -->
Zu den Zeilen der Teile kommen drei hinzu:

<!-- src: 71e7170205ec -->
| Linienart | Was sie ist | Layer zu Beginn |
|---|---|---|
| “Platte” | Der Rand der Platte | `PLATTE` |
| “Reste” | Die behaltenen Reste | `REST` |
| “Schnitte” | Die Sägeschnitte, je eine Linie in ihrer Mitte | `SCHNITT` |

<!-- src: a803663b1c6a -->
“Reste”, “Schnitte” und “Text” sind zu Beginn deaktiviert. Der Text eines Teils ist hier sein
Buchstabe, der des Schnittplans.

<!-- src: c6be0c69fd8f -->
- **Die geschriebene Seite** ist die der [Formen der Teile](#die-formen-der-teile). Mit “Rechteck”
  werden die Teile ohne ihre Form und ohne ihre Bearbeitungen geschrieben.
- **“Berechnete Zugabe”**: wie weit eine Nut oder eine Tasche, die nur bis zum Rand gezeichnet ist,
  über den Rand hinaus verlängert wird. Höchstens um den Abstand zwischen den Teilen, damit das
  Nachbarteil nicht angeschnitten wird.
- **Der Nullpunkt der Datei** liegt in der unteren linken Ecke der Platte.
- “Zu prüfende Dateien” erscheint, wenn Teile Bearbeitungen auf der anderen Seite haben, eine
  Zugabe, die breiter ist als der Abstand, oder eine Form, die nicht gelesen werden konnte.
- Stangen lassen sich nur als PDF exportieren.

<!-- src: 1abdbc9323f3 -->
## Sortieren

<!-- src: 186dfe4d8c73 -->
Das Zahnrad am Ende der Titelleiste der Liste öffnet ihre “Optionen”. Die Registerkarte
“Sortierung” legt die Reihenfolge der Gruppen und die der Teile in jeder Gruppe fest, wie in
OpenCutList:

<!-- src: 1b97266455f8 -->
- “Sortierung der Gruppen”: “Materialtyp”, “Materialname”, “Standardbreite”, “Standarddicke”;
- “Sortierung der Teile”: “Dicke”, “Länge”, “Breite”, “Anzahl”, “Name”.

<!-- src: 1ad2d10b341a -->
Die erste Eigenschaft der Liste sortiert, die folgenden entscheiden bei Gleichstand. Eine
Eigenschaft lässt sich durch Ziehen verschieben; die Schaltfläche am Ende ihres Feldes sortiert sie
in der anderen Richtung, aufsteigend oder absteigend. Zu Beginn sind die Gruppen nach Typ und Name
geordnet, die dicksten zuerst, und die Teile von den dicksten, längsten und breitesten zu den
dünnsten. Die Maße werden so verglichen, wie sie angezeigt werden: Eine Dicke von 18,0004 gilt als
18, wenn das Dokument ganze Millimeter zeigt. Die Teile ohne Material und danach die zu kaufenden
Artikel bleiben am Schluss.

<!-- src: 83f60d49972d -->
Die Buchstaben der Teile folgen dieser Reihenfolge: A ist das erste Teil seiner Gruppe, in der
Liste, im Druck und auf den Schnittplänen. Die Spaltentitel sortieren nicht.

<!-- src: e91c40db7606 -->
“Anwenden” wendet die Sortierung auf das Dokument an: Sie wird mit ihm gespeichert, ohne als
Änderung zu zählen, die sich rückgängig machen lässt. Die “Voreinstellungen” bewahren Sortierungen
zur Wiederverwendung auf, und “Meine Standardwerte” ist die der neuen Dokumente.

<!-- src: 241da4898a11 -->
![Die Optionen der Liste: die Sortierung der Gruppen und die der Teile](../images/de/parts-03-sort.png)

<!-- src: b35549cdb125 -->
## Die Liste einer Auswahl

<!-- src: 9debbdbd8e1a -->
Was in der Ansicht ausgewählt ist, beschränkt die Liste auf die betreffenden Teile: Zeilen,
Mengen, Gruppen und Schnittpläne zählen nur die ausgewählten Instanzen. Eine Zeile am Anfang der
Liste erinnert daran. Ist nichts ausgewählt, zählt die Liste das ganze Modell.

<!-- src: 745061e5e92c -->
![Die drei in der Ansicht ausgewählten Böden: Die Liste zählt nur sie](../images/de/parts-04-selection.png)

<!-- src: d77b22e23132 -->
Umgekehrt hebt das Zeigen auf eine Zeile in der Ansicht alle Instanzen dieses Teils hervor.

<!-- src: b4e3d9d5ccf2 -->
## Ein Teil suchen

<!-- src: 0a0d3780db55 -->
Das Suchfeld oben in der Liste behält nur die Teile, deren Name oder Material jedes eingegebene
Wort enthält, ohne auf Groß- und Kleinschreibung oder Akzente zu achten: "eiche seit" behält die
Seiten aus Eiche. Wie eine Auswahl gilt die Suche für die ganze Liste: Die “Übersicht”, die
Summen, der Druck und die Schnittpläne zählen nur diese Teile. Eine Zeile am Anfang der Liste
erinnert daran. Esc oder das Kreuz am Ende des Feldes löscht die Suche.

<!-- src: 5ae9d2d86fe7 -->
Bei einer Auswahl oder einer Suche behält jedes Teil seinen Buchstaben, den es in der Liste des
ganzen Modells hat: Seine Schnittpläne tragen dieselben Buchstaben wie die vollständige Liste.

<!-- src: 57c1eca5d359 -->
![Suche nach "Teil#2": Die Liste behält nur dieses Teil, mit seinem Buchstaben B](../images/de/parts-11-search.png)

<!-- src: d24356072132 -->
## Teile markieren

<!-- src: b734f1c18387 -->
Am Ende jedes Teilenamens, nach dem Stift, markiert ein Kontrollkästchen das Teil (“Teil „Boden“
markieren”), ohne es in der Ansicht auszuwählen. Markiert werden immer nur Teile einer einzigen
Gruppe: Wird ein Teil einer anderen Gruppe markiert, verlieren die der ersten ihre Markierung. Ein
Doppelklick auf ein Kontrollkästchen markiert die ganze Gruppe oder hebt ihre Markierung auf.

<!-- src: 5d7363274576 -->
Das Kontrollkästchen am Ende der Kopfzeile “Name” markiert alle Teile der Gruppe (“Alle Teile der
Gruppe markieren”) oder hebt die Markierung auf, wenn einige bereits markiert sind. Ein Strich im
Kontrollkästchen zeigt, dass nur ein Teil der Gruppe markiert ist.

<!-- src: 021575febcc2 -->
Die markierten Zeilen nehmen die Farbe der Auswahl an. Das Zeigen auf eine von ihnen lässt alle
aufleuchten und hebt in der Ansicht alle ihre Instanzen hervor.

<!-- src: 860f4e97388d -->
![Die Seiten und die Böden markiert: Das Kontrollkästchen der Kopfzeile “Name” ist es auch, das Symbol der Schaltfläche “Schnittplan” trägt ein Häkchen](../images/de/parts-12-checked.png)

<!-- src: 67e7932bf26d -->
Ein Klick auf eine markierte Zeile oder auf ihren Stift (“Die 2 markierten Teile bearbeiten”) öffnet
einen einzigen Dialog für alle markierten Teile, “Eigenschaften · 2 Teile”. Ein Hinweisstreifen
oben erinnert daran (“Diese Änderungen gelten für die 2 markierten Teile.”). Der Dialog zeigt den
Wert, den die Teile gemeinsam haben, sonst “Mehrere Werte”; was gewählt oder eingegeben wird, gilt
für jedes Teil, und eine Beschreibung oder URL, die unberührt bleibt, behält den Wert jedes Teils.
“OK” wendet alles in einem einzigen Schritt an, der sich auf einmal rückgängig machen lässt. Der
Name, die 3D-Ansicht und die Eigenschaften bleiben jedem Teil eigen: Sie werden einzeln geändert.

<!-- src: 82e9097c78fc -->
![Die Eigenschaften der beiden markierten Teile: der Hinweisstreifen, ihre gemeinsamen Werte](../images/de/parts-14-checked-box.png)

<!-- src: b565000e665d -->
Sind Teile einer Gruppe markiert, erhält das Symbol ihrer Schaltfläche “Schnittplan” ein Häkchen:
Der Schnittplan platziert nur sie. Ein Hinweisstreifen oben auf jeder Registerkarte seiner
Einstellungen erinnert daran (“Dieser Schnittplan beschränkt sich auf die 2 markierten Teile.”),
und sein Titel nennt die Anzahl, am Bildschirm wie im Druck (“Schnittplan · Material 1 / 18 · 2
markierte Teile”).

<!-- src: 49a3c9c1bc54 -->
![Die Einstellungen des Schnittplans der markierten Teile: der Hinweisstreifen über den Einstellungen](../images/de/parts-13-checked-cutting.png)

<!-- src: b5e6d32b9c48 -->
Eine neue Suche oder eine andere Auswahl in der Ansicht hebt alle Markierungen auf: Markiert wird
unter den Teilen, die die Liste zeigt.

<!-- src: cce9cd385772 -->
## Die Liste drucken

<!-- src: 6af24bc35e8a -->
In der Titelleiste “Stückliste” öffnen das Druckersymbol (“Stückliste drucken”) und das
Exportsymbol (“Stückliste als PDF exportieren”) denselben Dialog wie beim Schnittplan, mit eigenen
Einstellungen: standardmäßig A4 hoch, ohne “Farben”, und mit dem Kontrollkästchen “Eine Gruppe pro
Seite”.

<!-- src: e1949a277b60 -->
![Der Dialog vor dem Drucken der Stückliste](../images/de/parts-10-print-list.png)

<!-- src: f17201e83986 -->
Gedruckt wird die Liste wie am Bildschirm: nur die Teile der Auswahl, wenn es eine gibt, ohne die
Gruppen oder die Übersicht, die mit ihrem Auge ausgeblendet sind, in der Reihenfolge der
Sortierung. Die erste Seite trägt oben den Titel, den Namen des Dokuments, das Datum und die
Einheit; jede Seite nennt unten das Dokument und ihre Nummer. Zuerst kommt die “Übersicht”, mit der
Zeile “Gesamt”, wenn die Materialien eine Masse oder einen Preis haben, dann jede Gruppe in einer
gerahmten Tabelle: im Titel der Farbpunkt des Materials, sein Name und seine Dicke, rechts die
Anzahl der Teile und die Summe; darunter die Spalten wie am Bildschirm. Ein gespiegeltes Teil trägt
am Ende seines Namens dasselbe Symbol wie am Bildschirm.

<!-- src: a341e3086eec -->
Die Gruppen folgen einander; eine Gruppe, die auf eine Seite passt, wird nicht geteilt, sonst geht
sie auf der nächsten weiter, ihr Titel gefolgt von “(Fortsetzung)”. Mit “Eine Gruppe pro Seite”
steht die Übersicht allein auf der ersten Seite, und jede Gruppe beginnt auf einer eigenen: So
erhält jeder die Liste für sein Material oder seine Maschine.

<!-- src: fa64e792be21 -->
## Ein Teil ändern

<!-- src: e5172b2fae7c -->
Ein Klick auf eine Zeile oder auf den Stift am Ende ihres Namens öffnet den Dialog des Teils. Er
öffnet sich auch mit “Bearbeiten…” in den “Elementinfos” und in der [Bibliothek](library.md) mit
einem Doppelklick oder mit “Bearbeiten” in ihrem Menü.

<!-- src: e40793a2e215 -->
Oben das Teil in 3D. Ziehen dreht es, mit der Umschalttaste wird es verschoben, und die übrigen
Gesten sind die der 3D-Ansicht, wie in den Einstellungen festgelegt. Die Schaltflächen links zeigen
es isometrisch, von oben, von vorne oder von rechts; "Alles zeigen" oder ein Doppelklick passt es
wieder in den Ausschnitt ein.

<!-- src: a1a947244b15 -->
Darunter:

<!-- src: c17f42ad20be -->
- “Name”;
- “Material”, aus der Liste der Materialien gewählt, jedes mit dem Symbol seines Typs und seiner
  Farbe, und “Oberflächenbehandlung”;
- “Herkunft”: “Gefertigt”, “Gekauft” oder “Vorhanden”;
- “Symmetrisch”: Das Teil ist sein eigenes Spiegelbild, seine gespiegelten Instanzen zählen mit den
  anderen;
- “Beschreibung” und “URL”, optional: was das Teil ist, woher es kommt.

<!-- src: 479ab77383ed -->
Eine Seite “Eigenschaften” kommt hinzu, wenn das Teil welche hat. Solange der Dialog geöffnet ist,
ändert sich nichts: “OK” wendet alles auf einmal an, als ein einziger Schritt zum
Rückgängigmachen; “Abbrechen” oder Esc wenden nichts an. Ein Modul hat denselben Dialog, ohne
Material und Oberflächenbehandlung.

<!-- src: 1c5734002111 -->
![Der Dialog eines Bodens: seine 3D-Ansicht, sein Name, sein Material](../images/de/parts-08-box.png)
