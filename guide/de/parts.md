<!-- src: 816509a38483 -->
# Die Stückliste

<!-- src: 71d881f1b3e2 -->
Der Arbeitsbereich “Stückliste” führt alle Teile auf, die im Modell platziert sind, mit Material,
Maßen und Anzahl der Instanzen. Das ist der erste Schritt zu einer Zuschnittliste.

<!-- src: 76897de0b6e3 -->
1. Auf die erste Schaltfläche des Menübands klicken. Sie ist mit dem Namen des aktuellen
   Arbeitsbereichs beschriftet und öffnet die Liste der Arbeitsbereiche. Dort “Stückliste” wählen.

<!-- src: 39a9760b8a85 -->
   ![“Stückliste” im Menü der Arbeitsbereiche](../images/de/parts-01-switch.png)

<!-- src: 7b6e171fce87 -->
2. Links erscheint die Tabelle, rechts die 3D-Ansicht. Um einer der beiden Seiten mehr Platz zu
   geben, die Trennlinie verschieben. Ein Doppelklick setzt sie wieder in die Mitte.

<!-- src: 56922084d526 -->
   ![Ein kleines Regal: zwei Seiten, drei Böden, eine Deckplatte](../images/de/parts-02-list.png)

<!-- src: df9b37870df1 -->
## Was die Tabelle zählt

<!-- src: 5fe434862d65 -->
Jedes Teil hat eine Zeile, egal wie viele Kopien es davon gibt. Die beiden Seiten eines Regals
stehen also in einer einzigen Zeile, mit einer 2 in der Spalte “Anz.”. Die Tabelle hat folgende
Spalten:

<!-- src: 2190876ece5e -->
- “Name”: der Name des Teils.
- “Anz.”: wie oft das Teil im Modell platziert ist. Ausgeblendete Teile werden nicht mitgezählt. Bei
  einem Teil [aus mehreren Lagen](#ein-teil-aus-mehreren-lagen-verleimen) ist es die Anzahl der
  Stücke, die zuzuschneiden sind.
- “Länge”, “Breite”, “Dicke”: die Maße des Teils entlang seiner roten, grünen und blauen Achse.
- “Roh” und “Fertig” stehen über den Maßen, sobald ein Teil der Gruppe ein
  [Übermaß](#übermaß-für-ein-teil-hinzufügen) hat. “Roh” sind die Maße für den Zuschnitt
  einschließlich Übermaß, “Fertig” die Maße des fertigen Teils. Ein Rohmaß ist fett gedruckt, wenn
  es vom Maß des fertigen Teils abweicht.

<!-- src: 463b856f4cc1 -->
Wie ein Teil oder ein Modul gezählt wird, hängt von seiner “Herkunft” ab. Sie lässt sich in [seinem
Dialog](#ein-teil-ändern) oder in den “Elementinfos” angeben:

<!-- src: 45ac623e0b64 -->
- “Gefertigt”: Ein Teil erhält eine eigene Zeile. Ein Modul erhält keine, dafür aber jedes Teil, das
  es enthält.
- “Gekauft”: Der Artikel erhält eine einzige Zeile unter “Zu kaufende Artikel”, ohne dass sein
  Inhalt aufgeschlüsselt wird. Ein Schubladenauszug zum Beispiel zählt als ein Artikel. Auch ein
  gekauftes Teil steht dort und nicht in der Gruppe seines Materials. In den Schnittplänen dieser
  Gruppe fehlt es ebenfalls.
- “Vorhanden”: Es gibt keine Zeile, zum Beispiel für eine Wand oder ein Gerät, das schon da ist.

<!-- src: b02f9147f1e1 -->
Ein Teil, das mit der “Symmetrie” von [Entlang Linie kopieren](copy-line.md) oder mit
[Spiegeln](flip.md) gespiegelt wurde, gilt als anderes Teil. Die linke Seite eines Korpus lässt sich
nämlich nicht mehr als rechte verwenden, sobald sie eine Nut oder nur an einer Kante ein Kantenband
hat. Die gespiegelten Instanzen erhalten deshalb eine eigene Zeile mit eigener Nummer. Der Name
bleibt derselbe, ein blaues Symbol dahinter kennzeichnet sie. Ist ein Teil mit seinem Spiegelbild
identisch, in [seinem Dialog](#ein-teil-ändern) “Symmetrisch” ankreuzen, sodass alle Instanzen in
einer einzigen Zeile stehen. Dasselbe gilt für gekaufte Artikel.

<!-- src: 0444e8316f46 -->
![Eine Korpusseite und ihre gespiegelte Kopie in zwei Zeilen, die zweite mit Symbol gekennzeichnet](../images/de/parts-09-mirrored.png)

<!-- src: 4e3900aeb9c2 -->
### Gebogene Teile

<!-- src: ab3bd265d8d8 -->
Ein Teil, das aus einer Platte gebogen ist, zählt als die Platte, die dafür zuzuschneiden ist.
Länge, Breite und Dicke sind die Maße der flachen Platte vor dem Biegen. So steht das Teil in
derselben Gruppe wie die anderen Teile gleicher Dicke und in deren [Schnittplan](#schnittplan). Ein
blaues Symbol hinter dem Namen kennzeichnet es. Wenn Sie den Mauszeiger darauf bewegen, steht dort,
wie viel Platz das gebogene Teil einnimmt. Welches Maß die Länge ist, bestimmen weiterhin die Achsen
des Teils. [Neu ausrichten](reorient.md) vertauscht Länge und Breite.

<!-- src: 5982dc9094e0 -->
![Eine gebogene und eine gerade Platte, beide 19 mm dick; die Maße der gebogenen Platte sind die der flachen](../images/de/parts-19-bent.png)

<!-- src: 7631b9b2c2b6 -->
Die Länge wird in der Mitte der Dicke gemessen, wie es für ein Teil aus einer einzigen Platte
richtig ist. Besteht das Teil aus mehreren dünnen Platten, die über einer Form verleimt werden, die
[Anzahl der Lagen](#ein-teil-aus-mehreren-lagen-verleimen) angeben. Bei einer Platte, die auf der
Rückseite genutet ist, die Länge mit einem [Übermaß](#übermaß-für-ein-teil-hinzufügen) korrigieren.

<!-- src: 57cbc047a676 -->
Im Schnittplan ist das Teil mit demselben Symbol gekennzeichnet und flach mit seinen Ausschnitten
gezeichnet, ebenso in den [DXF- und SVG-Dateien](#den-schnittplan-als-dxf-oder-svg-exportieren):

<!-- src: dd8d306f8cbe -->
- **Durchgezogen** ist, was sich vor dem Biegen in der flachen Platte ausführen lässt: eine Bohrung
  senkrecht zur Oberfläche oder eine Nut, die der Biegung folgt.
- **Schraffiert oder gestrichelt** ist, was nach dem Biegen ausgeführt oder nachgearbeitet wird.
  Eine Öffnung, die gerade durch die gebogene Platte geschnitten ist, hat in der flachen Platte
  keine senkrechten Kanten. Sie wird an der engsten Stelle gezeichnet, damit genug Holz zum
  Nacharbeiten bleibt. Eine gerade Nut in der Biegung ist nicht überall gleich tief, und Enden, die
  nicht senkrecht zur Oberfläche stehen, müssen nachgeschnitten werden.

<!-- src: 6fc1725dd38d -->
![Eine gebogene Platte und ihr Schnittplan: Die Bohrung ist durchgezogen, die Öffnung, die Nut und die Enden sind schraffiert](../images/de/parts-20-bent-shapes.png)

<!-- src: f17b3ccb1927 -->
In zwei Fällen gelten die Maße des umschließenden Quaders: bei einem Teil aus Massivholz, das aus
dem Vollen gearbeitet ist, und bei einer Platte, die Skraft nicht abwickeln kann, zum Beispiel einem
Kegel oder einem geschlossenen Rohr. Bei einer solchen Platte weist das Symbol darauf hin.

<!-- src: 5c273eaac9a3 -->
## Gruppen

<!-- src: 0610a3f3aacf -->
Die Teile sind nach Material und Standardmaß gruppiert, so wie man das Material kauft: Alle Teile
aus 18 mm dicken Platten stehen in einer Gruppe, die Teile aus 22 mm dicken Platten in einer
anderen. Jede Gruppe hat ihre eigene Tabelle mit einem Rand links in der Farbe ihrer Kategorie. Der
Titel nennt das Material und das Standardmaß (Birkensperrholz / 18). Welche Spalten es gibt, hängt
von der Kategorie ab. Die Dicke einer Platte und der Querschnitt eines Profils stehen bereits im
Titel. Bei Profilen wird daher nur die Länge angegeben, bei gekauften Artikeln nur die Anzahl. Die
Reihenfolge der Gruppen richtet sich nach der [Sortierung](#sortieren). Am Ende stehen die Teile
ohne Material und danach die zu kaufenden Artikel.

<!-- src: 75a32be7c44f -->
Die “Übersicht” am Anfang der Liste fasst jede Gruppe in einer Zeile zusammen. Sie nennt die Anzahl
der Teile und die Menge, die zu kaufen ist: bei Platten die Fläche, bei Massivholz das Volumen, bei
Profilen die Länge, jeweils einschließlich Übermaß. Haben die Materialien einen [Preis oder eine
Dichte](materials.md), stehen dort auch die Masse und die Kosten jeder Gruppe sowie die Summen. Jede
Zeile hat wie die zugehörige Tabelle einen Rand in der Farbe der Kategorie. Sie beginnt mit dem
Symbol des Materialtyps, das eine eigene Spalte hat, und der Farbe des Materials. Beides steht auch
im Titel der Tabelle, hinter dem Augensymbol. Ein Klick auf die Zeile oder ihren Pfeil führt zur
Tabelle, die kurz aufleuchtet, damit sie leicht zu finden ist. War die Gruppe ausgeblendet, wird sie
dabei wieder eingeblendet. Der Stift in der Zeile oder in der Titelleiste des Schnittplans öffnet
den [Dialog des Materials](materials.md). Dort lassen sich Formate, Übermaße oder Preise ändern,
ohne die Liste zu verlassen. Das Auge neben dem Stift oder am Anfang des Tabellentitels blendet die
Gruppe aus. Nur ihr Titel bleibt ausgegraut stehen, und ein zweiter Klick blendet sie wieder ein.
Mit dem Auge am Anfang ihres Titels lässt sich auch die “Übersicht” ausblenden.

<!-- src: 19247a1fe1e5 -->
Das Standardmaß hängt von der [Kategorie des Materials](materials.md) ab: Bei einer Platte ist es
die Dicke, bei einem Profil der Querschnitt und bei Massivholz die Rohdicke, und zwar die kleinste,
die für das Teil und sein Übermaß ausreicht. Steht das Maß eines Teils nicht in der Liste des
Materials, bildet das Teil eine eigene Gruppe. In der “Übersicht” ist das Maß dann orange, gefolgt
von einem Dreieck. Im Titel der Gruppe steht es in der Warnfarbe, gefolgt von “Keine Standarddicke”
oder “Kein Standardquerschnitt”. Mit dem “+” am Ende dieser Warnung wird das Maß in die Standardmaße
des Materials aufgenommen.

<!-- src: bcde39c76a79 -->
![Die 25 mm dicke Deckplatte hat kein Standardmaß. Das “+” fügt es zu den Dicken der Platte hinzu](../images/de/parts-05-groups.png)

<!-- src: f98d281316c1 -->
Ein orangefarbenes Dreieck hinter dem Namen eines Teils bedeutet, dass seine Dicke größer ist als
seine Breite. Vermutlich stimmen dann seine Achsen nicht. Sie lassen sich mit [Neu
ausrichten](reorient.md) in der Gruppe “Umgestalten” des Menübands korrigieren. Die Tabelle zeigt
sofort die neuen Maße.

<!-- src: 642864f7628f -->
## Schnittplan

<!-- src: 41c3fb92b009 -->
Bei Platten und Profilen steht rechts im Titel der Tabelle die Schaltfläche “Schnittplan” mit dem
Symbol des Schnittplans. Sie öffnet zunächst die Einstellungen des Schnittplans für diese Gruppe:

<!-- src: 29f77c2a6775 -->
- Der Typ: Mit “Guillotine” werden die Teile durch Schnitte zugeschnitten, die über die ganze Platte
  laufen. Mit “Rechteck” liegen die Teile frei auf der Platte und werden ohne durchlaufende Schnitte
  ausgeschnitten, etwa mit einer CNC-Maschine oder einem Laser. Mit “Stange” werden Stangen
  abgelängt, entweder Profile oder in Streifen geschnittene Platten.
- Die Registerkarte “Material”: Unter “Standardplatten” oder “Standardstangen” steht für jede
  verwendbare Größe eine Zeile mit der verfügbaren Anzahl. Bleibt die Anzahl leer, werden so viele
  verwendet wie nötig. Um die Größe zu ändern, die Zeile anklicken. “+” und “−” fügen eine Zeile
  hinzu oder entfernen sie. Darunter folgen die “Plattenreste” oder die “Stangenreste”. Sie kosten
  nichts und werden zuerst verwendet. Länge, Breite und Anzahl werden in einem Zug eingegeben, zum
  Beispiel `1850x900x2`. Die Taste `+` beginnt eine neue Zeile, `-` entfernt die aktuelle.
- Die Registerkarte “Konfiguration”: Der “Abstand” zwischen den Teilen entspricht der Schnittfuge,
  der “Besäumrand” dem Streifen, der an den Kanten abgeschnitten wird. Für die Guillotine lassen
  sich außerdem die Anzahl der Schnittstufen (“Stufen”), die Richtung unter “Erste Schnitte” und die
  “Sortierung der Stufen” festlegen. Für Guillotine und Stange bestimmt “Behaltene Reste”, welche
  Reste aufgehoben werden: “Alle”, “Mindestens” eine bestimmte Größe (bei der Stange eine
  “Mindestlänge”) oder “Keine”. Unter “Anzeige” legt “Ursprung” fest, von welcher Ecke der Platte
  oder welchem Ende der Stange aus der Schnittplan gemessen und gezeichnet wird. Dort stehen auch
  die “Formen der Teile” ([weiter unten](#formen-der-teile)), außer bei der Stange, und bei der
  Guillotine die “Hervorhebung”, mit der die Schnitte unter “Erste Schnitte” dauerhaft hervorgehoben
  bleiben.

<!-- src: 30d18a140565 -->
Die “Sortierung der Stufen” legt fest, in welcher Reihenfolge Streifen und Teile auf jeder
Schnittstufe nebeneinanderliegen. Bei “Nach abnehmender Größe” kommen die größten zuerst, bei “Nach
abnehmender Dichte” die am besten gefüllten. Für die Größe eines Streifens zählen nur seine Teile,
nicht der Verschnitt, den er enthält. Der Verschnitt kommt ans Ende. Verläuft der Verschnitt eines
Streifens am Plattenrand entlang, bleibt dieser Streifen dort, damit der Verschnitt in einem Stück
erhalten bleibt. Die Sortierung ändert nur die Reihenfolge, nicht die Schnitte oder den Verschnitt
selbst.

<!-- src: 7ba12f73cf41 -->
Die Einstellungen bleiben für jede Gruppe gespeichert. Im Menü “Voreinstellungen” lassen sie sich
unter “Meine Standardwerte” ablegen, die für jede Gruppe ohne eigene Einstellungen gelten. Sie
lassen sich auch als benannte Voreinstellung speichern ("Tischkreissäge", "CNC") und mit einem Klick
wieder abrufen. Formate und Reste gehören nicht dazu, sie bleiben bei der Gruppe.

<!-- src: 03caeb6abca2 -->
![Die Einstellungen des Schnittplans für die 18 mm dicken Teile](../images/de/parts-06-settings.png)

<!-- src: a27e9fcbe57e -->
Die Schaltfläche “Schnittplan” unten in den Einstellungen startet die Berechnung. Der Schnittplan
schiebt sich dann über die Liste. Links steht eine Spalte mit Miniaturbildern, rechts ist das
ausgewählte Bild groß zu sehen. Befindet sich der Mauszeiger über dem Schnittplan, wechseln die
Pfeiltasten von einem Miniaturbild zum nächsten. Ist die Liste schmal, stehen die Miniaturbilder in
einer Leiste über der Zeichnung.

<!-- src: 0e48ec6c58c2 -->
Das erste Miniaturbild ist die “Übersicht”. Sie ist beim Öffnen ausgewählt und nennt die Ausbeute
und die Anzahl der Platten oder Stangen. In der großen Darstellung zeigt der “Bestand” für jedes
Format und jeden Rest, wie viele Stück verfügbar, verwendet und übrig sind. Ein “—” bedeutet, dass
so viele genommen werden wie nötig. Darunter nennt das “Ergebnis” die Ausbeute, die behaltenen
Reste, die Schnitte und, falls das Material einen Preis hat, die Kosten. Reicht der Bestand nicht
für alle Teile, wird platziert, was möglich ist. Die Übersicht führt die übrigen Teile unter “Nicht
platzierte Teile” auf und nennt den “Grund”: “Größer als alle Formate” oder “Bestand aufgebraucht”.
In diesem Fall in den Einstellungen Formate hinzufügen oder die Mengen erhöhen.

<!-- src: be73519f0e74 -->
Danach folgen die Platten oder Stangen: zuerst die Platten- oder Stangenreste, dann die Formate in
der Reihenfolge der Registerkarte “Material”, jeweils von der vollsten zur leersten. Für gleiche
Platten gibt es nur ein Miniaturbild, mit ihrer Anzahl (“×2”) in der Ecke. Unter jedem Miniaturbild
stehen Nummer und Ausbeute. Alle Miniaturbilder haben denselben Maßstab, ebenso alle großen
Zeichnungen. So ist auf einen Blick zu sehen, dass ein Rest kleiner ist als eine Platte.

<!-- src: 9ef6f0991dff -->
In der großen Darstellung stehen die Maße der Platte außen an den beiden Seiten, die am Ursprung
zusammentreffen. Unter der Platte stehen ihr Format und ihre Ausbeute, danach die Tabelle “Teile”
mit der jeweiligen Anzahl auf dieser Platte. Ein kleines Kreuz markiert den Ursprung, ein
gepunkteter Rahmen die Fläche innerhalb des Besäumrands. Jedes Teil hat die Farbe seiner Nummer, wie
sie auch in der Spalte “Nr.” zu sehen ist. Seine Rohmaße stehen an den Kanten auf der Seite des
Ursprungs, jeweils an dem Ende, das vom Ursprung weiter entfernt ist. Sie sind fett gedruckt, wenn
ein Übermaß darin enthalten ist. Die behaltenen Reste sind schraffiert und bemaßt. Bewegen Sie den
Mauszeiger auf eine Zeile der Tabelle, werden die zugehörigen Teile auf der Platte und in der
3D-Ansicht hervorgehoben.

<!-- src: 182d7e110646 -->
Die Schnittfugen sind so breit gezeichnet, wie das Sägeblatt dick ist. Gibt es einen “Besäumrand”,
kommen zuerst die beiden Besäumschnitte auf der Seite des Ursprungs, danach die Schnitte des
Schnittplans. Bewegen Sie den Mauszeiger auf eine Schnittfuge, leuchtet sie auf. Angezeigt werden
dann die Art des Schnitts (“Besäumschnitt”, “Erster Schnitt”, “Schnitt · Stufe 2”…), der Abstand vom
Ursprung, die Länge und die Breite der Schnittfuge. Bewegen Sie den Mauszeiger auf ein Teil,
leuchtet in der 3D-Ansicht nur diese eine Instanz auf. Steht das Miniaturbild für mehrere gleiche
Platten, ist es eine Instanz pro Platte. Ein Klick auf ein Teil öffnet [seinen
Dialog](#ein-teil-ändern). In der Titelleiste des Schnittplans öffnet der Stift den Dialog des
Materials. “Schnittplan” öffnet wieder die Einstellungen, um einen anderen Schnittplan zu berechnen,
und “Schließen” führt zurück zur Liste. Beim Typ “Rechteck” zeigt der Schnittplan nur, wo die Teile
auf der Platte liegen. Schnitte und Verschnitt gibt es hier nicht, denn der Werkzeugweg ist Sache
des CAM-Programms.

<!-- src: 2e83af6f12a9 -->
Der Schnittplan verwendet die Formate und Preise des Materials ([Die Materialien](materials.md)). Er
wird nur einmal berechnet. Haben sich seine Teile und Einstellungen nicht geändert, erscheint er
beim nächsten Öffnen sofort.

<!-- src: 080b25a68203 -->
![Der Schnittplan der 18 mm dicken Teile: links die Miniaturbilder, rechts groß die ausgewählte Platte, darunter ihre Teile](../images/de/parts-07-diagram.png)

<!-- src: d8dc0b306b5c -->
### Formen der Teile

<!-- src: ec62673819b0 -->
Auf einer Platte ist jedes Teil in seiner tatsächlichen Form gezeichnet, mit seiner Kontur und
seinen Ausschnitten. Bohrungen und Nuten, die nicht durchgehen, sind dunkler dargestellt. Das
Rechteck, aus dem das Teil zugeschnitten wird, bleibt blasser um das Teil herum sichtbar. Was
gezeichnet wird, legt die Option “Formen der Teile” fest. Sie steht in den Einstellungen auf der
Registerkarte “Konfiguration” unter “Anzeige”:

<!-- src: 8830d923968d -->
- “Vorderseite”: das Teil von oben gesehen.
- “Rückseite”: das Teil umgedreht, also von unten gesehen.
- “Rechteck”: nur das Zuschnittrechteck.

<!-- src: 1f88fb9c3035 -->
![Ein Winkel und ein gebohrtes Brett, jeweils in ihrem Zuschnittrechteck gezeichnet](../images/de/parts-15-shapes.png)

<!-- src: 8b31fadea801 -->
Was ein Werkzeug von oben nicht in einer einzigen Tiefe ausarbeiten kann, ist **schraffiert und
gestrichelt umrandet**: eine Schräge, eine Senkung, eine Abrundung, eine Nut oder eine Bohrung in
einer Schmalfläche. Bewegen Sie den Mauszeiger auf das Teil, erklärt ein Hinweis diese Schraffuren
und nennt ihre Tiefen. Er weist auch darauf hin, wenn das Teil “Auch auf der anderen Seite
bearbeitet, hier nicht gezeichnet” ist. “Rückseite” zeigt dann diese Bearbeitungen.

<!-- src: 063abc98b91d -->
Ein rotes Dreieck in der Ecke eines Teils kennzeichnet eine unvollständige Zeichnung. Entweder
konnte ein Bereich der Form nicht gelesen werden, oder es sind nach dem Verleimen der
[Lagen](#ein-teil-aus-mehreren-lagen-verleimen) noch Bearbeitungen auszuführen. Der Hinweis nennt
den Grund. Diese Bearbeitungen in der 3D-Ansicht prüfen.

<!-- src: d414ce2ab1ea -->
Diese Einstellung wirkt sich nur auf die Zeichnung aus, am Bildschirm, im Druck und in den [DXF- und
SVG-Dateien](#den-schnittplan-als-dxf-oder-svg-exportieren). Für die Platzierung der Teile zählt
immer ihr Rechteck. Wird die Form eines Teils noch berechnet oder lässt sie sich nicht berechnen,
ist stattdessen das Rechteck zu sehen.

<!-- src: 378e285b97b7 -->
## Den Schnittplan drucken

<!-- src: 3a3520450f8d -->
In der Titelleiste des Schnittplans stehen das Druckersymbol (“Schnittplan drucken”) und das
Exportsymbol (“Schnittplan exportieren”), dessen Menü den Eintrag “PDF” enthält. Beide Befehle
öffnen zuerst einen Dialog mit folgenden Einstellungen:

<!-- src: 51a83e77d799 -->
- “Papier”: A4, A3 oder Letter.
- “Ausrichtung”: Im “Querformat” werden die Platten und Stangen am größten dargestellt. Das
  “Hochformat” lässt mehr Platz für die Liste der Teile.
- “Farben”: Mit “Farben” hat jedes Teil wie am Bildschirm die Farbe seiner Nummer. Mit “Schwarzweiß”
  werden nur die Konturen der Teile gedruckt, was Tinte spart.

<!-- src: cc87a255b2f4 -->
Voreingestellt ist A4 quer in Farbe, bei Dokumenten in Zoll Letter. Danach übernimmt der Dialog
immer die letzten Einstellungen. Weitere lassen sich als “Voreinstellungen” speichern. “Drucken”
öffnet das Druckfenster des Systems. “Exportieren” fragt, wo die PDF-Datei gespeichert werden soll.

<!-- src: d7ef2542b049 -->
![Der Dialog vor dem Drucken des Schnittplans](../images/de/parts-09-print.png)

<!-- src: 0fae4b4118e1 -->
Oben auf der ersten Seite stehen der Titel des Schnittplans, der Name des Dokuments, das Datum und
die Einheit. Unten auf jeder Seite stehen das Dokument und die Seitenzahl. Die erste Seite beginnt
mit einer Zeile Kennzahlen: Ausbeute, verwendete Formate, behaltene Reste, Schnitte und Anzahl der
Teile. Falls es welche gibt, folgen in Rot “Nicht platzierte Teile”.

<!-- src: 2e5ef5718098 -->
Danach kommen die Platten oder Stangen. Jede hat einen eigenen Rahmen und ist wie am Bildschirm
gezeichnet: Die Maße sind nach dem Ursprung angeordnet, die Schnittfugen sind eingezeichnet, und die
ersten Schnitte sind rosa, falls der Schnittplan sie hervorhebt. Oben im Rahmen steht die laufende
Nummer mit der Gesamtzahl (“3 / 4”). Gleiche Platten werden nur einmal gedruckt, mit gemeinsamer
Nummer (“1 … 2 / 4”) und ihrer Anzahl in der Ecke (“× 2”). Die Tabelle der Teile steht im Querformat
neben der Zeichnung, im Hochformat darunter. Unten im Rahmen steht die Ausbeute. Falls nötig, wird
dort auch erklärt, was die Schraffuren und das Dreieck bedeuten und welche Teile auch auf der
anderen Seite bearbeitet sind. Eine Platte nimmt eine ganze Seite ein, Stangen stehen untereinander,
solange der Platz reicht. Alle haben denselben Maßstab.

<!-- src: 48220dc13a58 -->
Die Seiten sind für die Werkstatt gedacht: schwarze Tinte auf weißem Grund, keine grauen Flächen und
5 mm breite Ränder.

<!-- src: 8cf7db50b0e1 -->
## Den Schnittplan als DXF oder SVG exportieren

<!-- src: a5e9dcc7cdb2 -->
Für eine CNC-Maschine, ein CAM-Programm oder einen Laserschneider lässt sich der Schnittplan von
Platten als Datei speichern. Sie enthält die Teile an ihrem Platz, mit ihren Konturen und
Bearbeitungen.

<!-- src: b2153b4bd032 -->
1. In der Titelleiste des Schnittplans auf das Exportsymbol (“Schnittplan exportieren”) klicken und
   “DXF” oder “SVG” wählen.

<!-- src: 57dd50cba16f -->
   ![Das Menü des Exportsymbols: “PDF”, “DXF” und “SVG”](../images/de/parts-16-export-menu.png)

<!-- src: 47b592d5cc84 -->
2. Festlegen, was die Dateien enthalten sollen und auf welchen Layern und in welchen Farben. Der
   Dialog ist derselbe wie beim [Export eines Teils](export-flat.md#alle-optionen), mit den
   Einstellungen und Voreinstellungen des gewählten Formats.

<!-- src: 9163fb448b4f -->
   ![Der Dialog für den Export des Schnittplans, mit einer Zeile pro Linienart](../images/de/parts-17-export-layers.png)

<!-- src: a65cfc39c683 -->
3. Auf “Exportieren” klicken.

<!-- src: 3015b0a00f5b -->
Für jede Platte entsteht eine Datei. Gleiche Platten ergeben nur eine einzige, mit ihrer Anzahl im
Namen: "Platte 01 (x2).svg". Bei einer einzelnen Datei können Sie den Speicherort frei wählen.
Mehrere Dateien kommen in einen neuen Ordner am gewählten Ort. Im Browser werden sie in einer
ZIP-Datei zusammengefasst.

<!-- src: de9f2141b0e3 -->
Gegenüber dem Export eines Teils hat die Tabelle drei zusätzliche Zeilen:

<!-- src: 71e7170205ec -->
| Linienart | Was sie ist | Voreingestellter Layer |
|---|---|---|
| “Platte” | Der Rand der Platte | `PLATTE` |
| “Reste” | Die behaltenen Reste | `REST` |
| “Schnitte” | Die Sägeschnitte, jeweils als Mittellinie | `SCHNITT` |

<!-- src: 7723b3fc7712 -->
“Reste”, “Schnitte” und “Text” sind standardmäßig ausgeschaltet. Als Text eines Teils dient hier
seine Nummer im Schnittplan.

<!-- src: 46ac6de40501 -->
- **Die exportierte Seite** ist die unter [Formen der Teile](#formen-der-teile) gewählte. Mit
  “Rechteck” werden die Teile ohne ihre Form und ohne ihre Bearbeitungen exportiert.
- **“Berechnete Zugabe”**: legt fest, wie weit eine Nut, eine Tasche oder ein Ausschnitt, die nur
  bis zum Rand gezeichnet sind, über den Rand hinaus verlängert werden. Mehr als der Abstand
  zwischen den Teilen ist nicht möglich, damit das Nachbarteil nicht angeschnitten wird.
- **Eine Bearbeitung, die weiter als der Abstand hinausgezeichnet ist**, endet aus demselben Grund
  dort. Nur eine Bohrung bleibt ganz.
- **Der Nullpunkt der Datei** liegt an der linken unteren Ecke der Platte.
- **Was im Schnittplan schraffiert ist**, liegt auf dem Layer “Relief”, getrennt von dem, was flach
  geschnitten wird.
- “Zu prüfende Dateien” erscheint, wenn Teile auf der anderen Seite bearbeitet sind, wenn eine
  Bearbeitung am Abstand endet, wenn eine Bohrung darüber hinausragt oder wenn eine Form ganz oder
  teilweise nicht gelesen werden konnte.
- Schnittpläne von Stangen lassen sich nur als PDF exportieren.

<!-- src: 1abdbc9323f3 -->
## Sortieren

<!-- src: 186dfe4d8c73 -->
Das Zahnrad am Ende der Titelleiste der Liste öffnet die “Optionen”. Auf der Registerkarte
“Sortierung” wird wie in OpenCutList festgelegt, in welcher Reihenfolge die Gruppen und die Teile
innerhalb jeder Gruppe stehen:

<!-- src: 1b97266455f8 -->
- “Sortierung der Gruppen”: “Materialtyp”, “Materialname”, “Standardbreite”, “Standarddicke”.
- “Sortierung der Teile”: “Dicke”, “Länge”, “Breite”, “Anzahl”, “Name”.

<!-- src: 1ad2d10b341a -->
Sortiert wird nach der ersten Eigenschaft in der Liste. Die folgenden entscheiden bei Gleichstand.
Die Reihenfolge der Eigenschaften lässt sich durch Ziehen ändern. Die Schaltfläche am Ende des
Feldes wechselt zwischen aufsteigender und absteigender Sortierung. Zu Beginn sind die Gruppen nach
Typ und Name sortiert, die dicksten zuerst. Die Teile sind nach Dicke, Länge und Breite sortiert,
die größten zuerst. Verglichen werden die Maße so, wie sie angezeigt werden: Zeigt das Dokument
ganze Millimeter an, gilt eine Dicke von 18,0004 als 18. Teile ohne Material und danach die zu
kaufenden Artikel stehen immer am Schluss.

<!-- src: 128576ce596c -->
Ein Klick auf einen Spaltentitel sortiert die Liste nicht.

<!-- src: 977212211d19 -->
“Anwenden” übernimmt die Optionen für das Dokument. Sie werden mit ihm gespeichert, und “Rückgängig”
stellt die vorherigen wieder her. Unter “Voreinstellungen” lassen sich Optionen speichern und wieder
abrufen. Für ein Dokument, dessen Optionen nie eingestellt wurden, gelten “Meine Standardwerte”.

<!-- src: 241da4898a11 -->
![Die Optionen der Liste mit der Sortierung der Gruppen und der Teile](../images/de/parts-03-sort.png)

<!-- src: 82e9df471657 -->
## Teile nummerieren

<!-- src: 3d41ef5174ea -->
Die Spalte “Nr.” gibt jedem Teil eine Nummer, die aus Buchstaben oder Ziffern besteht. Sie ist in
der Liste, im Druck und in den Schnittplänen dieselbe. Die Nummern folgen der Sortierung. Sie werden
in den “Optionen” auf der Registerkarte “Nummerierung” eingestellt:

<!-- src: 5f69533cb203 -->
- “Nummern”: “Buchstaben” (A, B, C…, dann AA, AB) oder “Ziffern” (1, 2, 3…).
- “Reihenfolge”: Bei “Nach Gruppe” beginnt jede Gruppe wieder von vorne, bei “Fortlaufend” gibt es
  eine einzige Folge für die ganze Liste.

<!-- src: 623881eb16cd -->
![Die Registerkarte “Nummerierung”: Ziffern in einer einzigen Folge](../images/de/parts-18-numbering.png)

<!-- src: 2b18e830a850 -->
Bei der Nummerierung nach Gruppe können zwei Teile aus verschiedenen Materialien dieselbe Nummer
haben, zum Beispiel A. Bei fortlaufender Nummerierung hat jede Zeile ihre eigene Nummer und in den
Schnittplänen ihre eigene Farbe.

<!-- src: 8b87aee98d1d -->
Wenn Sie ein Teil hinzufügen oder seine Maße ändern, können sich die Nummern der folgenden Teile
verschieben.

<!-- src: b35549cdb125 -->
## Liste einer Auswahl

<!-- src: 9debbdbd8e1a -->
Ist in der Ansicht etwas ausgewählt, zeigt die Liste nur die zugehörigen Teile. Zeilen, Mengen,
Gruppen und Schnittpläne berücksichtigen dann nur die ausgewählten Instanzen. Darauf weist eine
Zeile am Anfang der Liste hin. Ist nichts ausgewählt, umfasst die Liste das ganze Modell.

<!-- src: 745061e5e92c -->
![In der Ansicht sind die drei Böden ausgewählt, und die Liste zählt nur sie](../images/de/parts-04-selection.png)

<!-- src: d77b22e23132 -->
Umgekehrt gilt: Bewegen Sie den Mauszeiger auf eine Zeile, werden in der Ansicht alle Instanzen
dieses Teils hervorgehoben.

<!-- src: b4e3d9d5ccf2 -->
## Ein Teil suchen

<!-- src: 0a0d3780db55 -->
Das Suchfeld oben in der Liste beschränkt die Anzeige auf Teile, deren Name oder Material jedes
eingegebene Wort enthält. Groß- und Kleinschreibung sowie Akzente spielen dabei keine Rolle. "eiche
seit" findet zum Beispiel die Seiten aus Eiche. Wie eine Auswahl wirkt sich die Suche auf die ganze
Liste aus: Die “Übersicht”, die Summen, der Druck und die Schnittpläne berücksichtigen nur die
gefundenen Teile. Darauf weist eine Zeile am Anfang der Liste hin. Esc oder das Kreuz am Ende des
Feldes löscht die Suche.

<!-- src: 4e57c4151009 -->
Auch bei einer Auswahl oder einer Suche behält jedes Teil die Nummer, die es in der Liste des ganzen
Modells hat. In den Schnittplänen stehen also dieselben Nummern wie in der vollständigen Liste.

<!-- src: abc6cda7242e -->
![Die Suche nach "Teil#2": Die Liste zeigt nur noch dieses Teil, weiterhin mit der Nummer B](../images/de/parts-11-search.png)

<!-- src: d24356072132 -->
## Teile markieren

<!-- src: b734f1c18387 -->
Hinter jedem Teilenamen steht nach dem Stift ein Kontrollkästchen (“Teil „Boden“ markieren”). Es
markiert das Teil, ohne es in der Ansicht auszuwählen. Es können immer nur Teile einer einzigen
Gruppe markiert sein. Wird ein Teil einer anderen Gruppe markiert, wird die Markierung in der ersten
Gruppe aufgehoben. Ein Doppelklick auf ein Kontrollkästchen markiert die ganze Gruppe oder hebt ihre
Markierung auf.

<!-- src: 5d7363274576 -->
Das Kontrollkästchen am Ende der Spaltenüberschrift “Name” markiert alle Teile der Gruppe (“Alle
Teile der Gruppe markieren”). Sind bereits einige markiert, hebt es deren Markierung auf. Ein Strich
im Kontrollkästchen bedeutet, dass nur einige Teile der Gruppe markiert sind.

<!-- src: 021575febcc2 -->
Markierte Zeilen erscheinen in der Farbe der Auswahl. Bewegen Sie den Mauszeiger auf eine davon,
leuchten alle markierten Zeilen auf, und in der Ansicht werden alle Instanzen dieser Teile
hervorgehoben.

<!-- src: 860f4e97388d -->
![Die Seiten und die Böden sind markiert, ebenso das Kontrollkästchen der Spaltenüberschrift “Name”. Das Symbol der Schaltfläche “Schnittplan” hat ein Häkchen](../images/de/parts-12-checked.png)

<!-- src: 67e7932bf26d -->
Ein Klick auf eine markierte Zeile oder ihren Stift (“Die 2 markierten Teile bearbeiten”) öffnet
einen gemeinsamen Dialog für alle markierten Teile, “Eigenschaften · 2 Teile”. Oben weist ein
Hinweisstreifen darauf hin (“Diese Änderungen gelten für die 2 markierten Teile.”). Der Dialog zeigt
die Werte, die bei allen Teilen gleich sind, und sonst “Mehrere Werte”. Was Sie auswählen oder
eingeben, gilt für jedes der Teile. Bleiben Beschreibung oder URL unverändert, behält jedes Teil
seine eigene. “OK” wendet alles in einem Schritt an, der sich auch auf einmal rückgängig machen
lässt. Name, 3D-Ansicht und Eigenschaften gehören zum einzelnen Teil und lassen sich nur dort
ändern.

<!-- src: 82e9097c78fc -->
![Die Eigenschaften der beiden markierten Teile mit dem Hinweisstreifen und den gemeinsamen Werten](../images/de/parts-14-checked-box.png)

<!-- src: b565000e665d -->
Sind Teile einer Gruppe markiert, erscheint am Symbol ihrer Schaltfläche “Schnittplan” ein Häkchen,
und der Schnittplan platziert nur diese Teile. Darauf weist ein Hinweisstreifen oben auf jeder
Registerkarte der Einstellungen hin (“Dieser Schnittplan beschränkt sich auf die 2 markierten
Teile.”). Auch der Titel des Schnittplans nennt am Bildschirm und im Druck die Anzahl der markierten
Teile (“Schnittplan · Material 1 / 18 · 2 markierte Teile”).

<!-- src: 49a3c9c1bc54 -->
![Die Einstellungen des Schnittplans für die markierten Teile, darüber der Hinweisstreifen](../images/de/parts-13-checked-cutting.png)

<!-- src: b5e6d32b9c48 -->
Eine neue Suche oder eine andere Auswahl in der Ansicht hebt alle Markierungen auf, denn markieren
lassen sich nur Teile, die in der Liste zu sehen sind.

<!-- src: d8428e759139 -->
## Zeichnung erstellen

<!-- src: a75c6be4b86d -->
Das Blattsymbol in der Titelleiste der Liste bereitet ein Blatt mit den Teilen der Liste vor. Die
Schaltfläche “Zeichnung erstellen” einer Gruppe, neben ihrem “Schnittplan”, berücksichtigt nur diese
Gruppe.

<!-- src: e159aef22085 -->
![Die Einstellungen der Zeichnung](../images/de/layout-01-box.png)

<!-- src: fd8e8c53f561 -->
- “Teile”: “Das ganze Modell”, die angezeigten Teile oder die markierten Teile. Diese Wahl erscheint
  nur, wenn die Liste nicht alle Teile zeigt oder wenn Teile markiert sind.
- “Ansichten”: “Isometrisch”, “Drei Ansichten” oder “Drei Ansichten und isometrisch”.
- “Maße”, bei drei Ansichten: “Gesamtmaße”, “Gesamtmaße und Bearbeitungen” (siehe
  [unten](#bearbeitungen-bemaßen)) oder “Keine”. Die isometrische Ansicht wird nicht bemaßt.
- “Positionsnummern”: “An jeder Instanz”, “Eine pro Teil” oder “Keine”.
- “Stückliste”: “Eine Tabelle”, “Eine Tabelle pro Gruppe” oder “Keine”.

<!-- src: 963f0ba5f8f7 -->
Unter “Blatt”:

<!-- src: 92c67e9428be -->
- “Blätter”: “Nur eines” oder [eines pro Teil](#ein-blatt-pro-teil).
- “Titel”: der Name des Blatts, der oben auf dem Blatt steht. Für ein Blatt ohne Titel das Feld
  leeren.
- “Präsentation”, wenn das Dokument schon eine hat: die Präsentation, zu der das Blatt hinzukommt,
  oder “Neue Präsentation”.
- “Format” und “Ausrichtung”: das Papier.

<!-- src: a914bf95e311 -->
Der Dialog merkt sich die letzten Einstellungen, auch das Papier. Die Einstellungen für ein Blatt
mit mehreren Teilen und für ein Blatt mit nur einem Teil bleiben getrennt gespeichert. Oben unter
“Voreinstellungen” lassen sich weitere unter einem Namen speichern.

<!-- src: 9d0b9b9e1a51 -->
“Zeichnung erstellen” erzeugt das Blatt und öffnet es im Arbeitsbereich “Zeichnung”. Die Ansichten
sind so groß wie möglich und haben einen genormten Maßstab. Die Nummern sind die der Liste.

<!-- src: 58069a57ed37 -->
![Das fertige Blatt mit Titel, Ansicht, Positionsnummern und Stückliste](../images/de/layout-02-sheet.png)

<!-- src: 07474270c5b6 -->
Danach lässt sich alles wie auf jedem anderen Blatt ändern: [die Ansicht
drehen](drawing.md#eine-ansicht-einstellen), [ihre Teile
auseinanderziehen](drawing.md#explosionsdarstellung), eine Positionsnummer oder ein Maß verschieben,
die Spalten wählen.

<!-- src: e0b8d45f9f3d -->
Das Blatt einer ganzen Gruppe folgt dem Modell: Ein Teil, das zur Gruppe hinzukommt, erscheint auch
auf dem Blatt. Sind Teile der Gruppe markiert oder zeigt die Liste nur einen Teil der Gruppe, etwa
bei einer Auswahl in der Ansicht oder einer Suche, enthält das Blatt nur diese Teile, und es kommen
keine weiteren hinzu. Der Dialog weist darauf hin.

<!-- src: 9f9c3fdcc2c8 -->
### Ein Blatt pro Teil

<!-- src: cf177f847d93 -->
Für die Werkstatt unter “Blätter” die Option “Eines pro Teil” wählen. Jedes Teil erhält ein eigenes
Blatt mit seinem Namen. Es zeigt das Teil von oben, von der Seite und von vorne sowie isometrisch,
mit Länge, Breite und Dicke. Dazu kommt die Zeile der Stückliste mit der herzustellenden Anzahl.

<!-- src: 5cddec03daea -->
![Das Blatt der Deckplatte: drei bemaßte Ansichten und eine isometrische Ansicht](../images/de/layout-05-part.png)

<!-- src: a71e7d3c5142 -->
Die Blätter folgen der Reihenfolge der Liste und lassen sich in einem einzigen Schritt rückgängig
machen. Gekaufte Artikel erhalten kein Blatt.

<!-- src: 04cdf7c16d90 -->
Ist nur ein Teil markiert oder in der Ansicht ausgewählt, entsteht dasselbe Blatt, ohne dass etwas
einzustellen ist.

<!-- src: fc46819cba50 -->
Die Maße verhalten sich wie von Hand gesetzte Maße. Sie lassen sich verschieben oder löschen und
werden aktualisiert, wenn sich das Teil ändert. Hat eine Form an ihrem äußersten Punkt weder einen
Eckpunkt noch eine kreisförmige Kante, wie eine Kugel, wird dieses Maß nicht gesetzt.

<!-- src: e2e04ec3e560 -->
### Bearbeitungen bemaßen

<!-- src: 53163cae647b -->
Um ein Teil nach seinem Blatt zu bohren oder zu nuten, unter “Maße” die Option “Gesamtmaße und
Bearbeitungen” wählen.

<!-- src: 65bd2d9f125e -->
![“Gesamtmaße und Bearbeitungen” in den Einstellungen](../images/de/machinings-01-box.png)

<!-- src: e56a52685ab4 -->
![Eine Platte mit Bohrungen und Nut, deren Bearbeitungen bemaßt sind](../images/de/machinings-02-sheet.png)

<!-- src: 8d4597442012 -->
Zusätzlich zu Länge, Breite und Dicke gibt das Blatt dann Folgendes an:

<!-- src: 60f80b8d20b5 -->
- **wo** die Bohrungen, Nuten, Taschen und Ausklinkungen liegen, als [steigende
  Bemaßung](dimensions.md) ab der linken unteren Ecke;
- **welche Bohrungen eine Reihe bilden**: Mindestens drei Bohrungen in einer Linie und mit gleichem
  Abstand werden gemeinsam bemaßt, zum Beispiel "7 × 32 = 224";
- **worum es sich handelt**, nur einmal für jede Art von Bearbeitung: "8 × Ø5, 12 tief".

<!-- src: 8931af0104fa -->
Bohrungen in den Schmalflächen werden in den Seitenansichten bemaßt. Eine rechteckige Ausklinkung
oder Öffnung hat keinen Text, stattdessen sind ihre Seiten bemaßt.

<!-- src: 7d69b306a16a -->
Gut zu wissen:

<!-- src: fa55029e3acd -->
- Nur ein Blatt mit einem einzigen Teil enthält diese Maße. Um für jedes Teil ein solches Blatt zu
  erhalten, zusätzlich “Eines pro Teil” wählen.
- Kommt später eine Bohrung hinzu, ändert sich die angegebene Anzahl, nicht aber die steigende
  Bemaßung. Diese von Hand ändern oder das Blatt neu erstellen.
- Eine Form, die Skraft nicht erkennt, zum Beispiel eine abgerundete Ausklinkung, wird nicht bemaßt.

<!-- src: cce9cd385772 -->
## Liste drucken

<!-- src: 6af24bc35e8a -->
In der Titelleiste “Stückliste” öffnen das Druckersymbol (“Stückliste drucken”) und das Exportsymbol
(“Stückliste als PDF exportieren”) denselben Dialog wie beim Schnittplan, aber mit eigenen
Einstellungen. Voreingestellt ist A4 hoch. Die Einstellung “Farben” fehlt, dafür gibt es das
Kontrollkästchen “Eine Gruppe pro Seite”.

<!-- src: e1949a277b60 -->
![Der Dialog vor dem Drucken der Stückliste](../images/de/parts-10-print-list.png)

<!-- src: f17201e83986 -->
Die gedruckte Liste entspricht der Liste am Bildschirm. Sie hat dieselbe Sortierung und enthält nur
die ausgewählten Teile, falls es eine Auswahl gibt. Gruppen und Übersicht fehlen, wenn sie mit dem
Auge ausgeblendet sind. Oben auf der ersten Seite stehen der Titel, der Name des Dokuments, das
Datum und die Einheit. Unten auf jeder Seite stehen das Dokument und die Seitenzahl. Zuerst kommt
die “Übersicht”, mit der Zeile “Gesamt”, falls die Materialien eine Masse oder einen Preis haben.
Danach folgt jede Gruppe in einer gerahmten Tabelle. Im Titel stehen links der Farbpunkt, der Name
und die Dicke des Materials, rechts die Anzahl der Teile und die Summe. Die Spalten sind dieselben
wie am Bildschirm. Auch gespiegelte Teile sind hinter dem Namen mit demselben Symbol gekennzeichnet.

<!-- src: a341e3086eec -->
Die Gruppen folgen direkt aufeinander. Eine Gruppe, die auf eine Seite passt, wird nicht geteilt.
Eine längere geht auf der nächsten Seite weiter, dort steht hinter dem Titel “(Fortsetzung)”. Mit
“Eine Gruppe pro Seite” steht die Übersicht allein auf der ersten Seite, und jede Gruppe beginnt auf
einer neuen. So lässt sich für jedes Material oder jede Maschine eine eigene Liste weitergeben.

<!-- src: fa64e792be21 -->
## Ein Teil ändern

<!-- src: e5172b2fae7c -->
Ein Klick auf eine Zeile oder auf den Stift hinter dem Namen öffnet den Dialog des Teils. Er lässt
sich auch mit “Bearbeiten…” in den “Elementinfos” öffnen, in der [Bibliothek](library.md) außerdem
mit einem Doppelklick auf das Teil oder mit “Bearbeiten” in seinem Menü.

<!-- src: e40793a2e215 -->
Oben ist das Teil in 3D zu sehen. Durch Ziehen wird es gedreht, durch Ziehen bei gedrückter
Umschalttaste verschoben. Alle anderen Gesten sind dieselben wie in der 3D-Ansicht und werden in den
Einstellungen festgelegt. Die Schaltflächen links zeigen das Teil isometrisch, von oben, von vorne
oder von rechts. "Alles zeigen" oder ein Doppelklick passt es wieder in den Ausschnitt ein.

<!-- src: a1a947244b15 -->
Darunter stehen folgende Felder:

<!-- src: c17f42ad20be -->
- “Name”.
- “Material” und “Oberflächenbehandlung”. Das Material wird aus einer Liste gewählt, die zu jedem
  Eintrag das Symbol des Typs und die Farbe zeigt.
- “Herkunft”: “Gefertigt”, “Gekauft” oder “Vorhanden”.
- “Symmetrisch”: Das Teil ist mit seinem Spiegelbild identisch. Gespiegelte Instanzen werden dann
  mit den anderen zusammengezählt.
- “Beschreibung” und “URL”, beide optional: was das Teil ist und woher es stammt.

<!-- src: 6f0924d72ba8 -->
Die Seite “Schnittparameter” kommt hinzu, wenn das Teil aus Massivholz, einer Platte oder einer
Stange besteht (siehe [unten](#schnittparameter)). Hat das Teil Eigenschaften, gibt es außerdem die
Seite “Eigenschaften”. Der Dialog öffnet sich auf der zuletzt gewählten Seite. Solange er geöffnet
ist, ändert sich am Teil nichts. “OK” wendet alle Änderungen auf einmal an, und sie lassen sich in
einem einzigen Schritt rückgängig machen. “Abbrechen” oder Esc verwirft sie. Module haben denselben
Dialog, jedoch ohne Material und Oberflächenbehandlung.

<!-- src: 1c5734002111 -->
![Der Dialog eines Bodens mit 3D-Ansicht, Name und Material](../images/de/parts-08-box.png)

<!-- src: e5766dd90c43 -->
## Schnittparameter

<!-- src: 81ae0ddddfbe -->
Ein Teil wird nicht immer in seinen fertigen Maßen zugeschnitten. Manchmal wird es etwas größer
gesägt und danach auf Maß gebracht oder aus mehreren Stücken verleimt. Das Teil in seinen fertigen
Maßen zeichnen und den Zuschnitt in seinem Dialog auf der Seite “Schnittparameter” angeben. Das
Modell ändert sich nicht. Nur die Liste und der Schnittplan berücksichtigen diese Angaben.

<!-- src: b781ba0b0f91 -->
![Die Schnittparameter einer 36 mm dicken Deckplatte: zwei Lagen und 20 mm Übermaß in der Länge](../images/de/parts-21-cutting-options.png)

<!-- src: 0daa2c978eae -->
![In der Liste ergibt die Deckplatte zwei 18 mm dicke Stücke in derselben Gruppe wie die Seiten](../images/de/parts-22-cutting-list.png)

<!-- src: b4e8135b5915 -->
### Übermaß für ein Teil hinzufügen

<!-- src: 395964a43715 -->
“Längenübermaß”, “Breitenübermaß” und bei Massivholz “Dickenübermaß” bestehen aus zwei Werten, die
zusammengezählt werden:

<!-- src: a8f53737e29b -->
- **“Material”**: das Übermaß aller Teile aus diesem Material. Der Stift öffnet den [Dialog des
  Materials](materials.md#schnittparameter), in dem es sich ändern lässt.
- **“Teil”**: was nur für dieses Teil hinzukommt.

<!-- src: ff7c2a6ce736 -->
In der Liste kennzeichnet ein blaues Symbol vor dem Rohmaß ein eigenes Übermaß des Teils. Wenn Sie
den Mauszeiger darauf bewegen, erscheinen die Einzelheiten. Ist das Quadrat in der Mitte des Symbols
ausgefüllt, kommt auch vom Material ein Übermaß hinzu.

<!-- src: 61f79e30dd2d -->
Es erscheinen nur die Maße, die geschnitten werden. Die Dicke einer Platte und der Querschnitt einer
Stange haben kein Übermaß.

<!-- src: 45d36593938d -->
### Ein Teil aus mehreren Lagen verleimen

<!-- src: 2c82026916db -->
Für eine 36 mm dicke Deckplatte aus zwei 18 mm dicken Platten die Deckplatte 36 mm dick zeichnen und
unter “Anzahl der Lagen” den Wert `2` eingeben. Die Liste gibt dann an, was zuzuschneiden ist:

<!-- src: 0f8554175797 -->
- **Die Dicke ist die einer Lage.** Das Teil steht in der Gruppe der 18 mm dicken Platten.
- **“Anz.” zählt die Stücke**: 2 für eine Deckplatte, 4 für zwei. Ein blaues Sternchen weist darauf
  hin, dass diese Zahl berechnet ist. Wenn Sie den Mauszeiger darauf bewegen, erscheint die
  Rechnung.
- **Die Übermaße kommen zu jedem Stück hinzu.**

<!-- src: 78c9e8c93523 -->
Dasselbe Symbol wie im Dialog kennzeichnet das Teil hinter seinem Namen und im Schnittplan.

<!-- src: 87c49a0ebc15 -->
**Ein gebogenes Teil** lässt sich so aus mehreren dünnen Lagen herstellen, die über einer Form
verleimt werden. Die äußerste Lage der Biegung ist die längste. Alle Lagen werden in dieser Länge
zugeschnitten und nach dem Verleimen bündig geschnitten.

<!-- src: d2835944be16 -->
**Im Schnittplan und in seinen Dateien** hat ein Stück nur die Ausschnitte, die durch das ganze Teil
gehen. Eine Nut oder Bohrung, die nicht ganz durchgeht, wird erst nach dem Verleimen der Lagen
ausgeführt. Ein rotes Dreieck weist darauf hin. Die Lagen eines gebogenen Teils sind einfache
Rechtecke.
