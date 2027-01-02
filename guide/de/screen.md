<!-- src: d0a9f12cf0ce -->
# Der Bildschirm von Skraft

<!-- src: 2d07a4ceb28a -->
Alle Seiten des Handbuchs beziehen sich auf die Bereiche dieses Fensters. Im Bild ist das Werkzeug
“Quader” aktiv, und ein Quader ist bereits gezeichnet.

<!-- src: 334881b2ac47 -->
![Das Fenster von Skraft mit nummerierten Bereichen](../images/de/screen-01-window.png)

<!-- src: 09c4a821e043 -->
1. **Das Menüband.** Links wird der Arbeitsbereich gewählt: “Modellierung” zum Zeichnen,
   “Stückliste” zum Zählen der Teile und “Zeichnung” für Blätter zum Drucken. Rechts befinden sich
   die Registerkarten “Bauen”, “Zusammenstellen”, “Prüfen” und “Exportieren”. Darin sind die
   Werkzeuge in Gruppen geordnet: “Zeichnen”, “Handhaben”, “Umgestalten”… Das aktive Werkzeug ist
   hervorgehoben. Ist es gerade nicht zu sehen, ist stattdessen die Stelle hervorgehoben, an der es
   sich befindet: der Name der Gruppe, wenn das Werkzeug nur in deren Menü steht, oder der Name der
   Registerkarte, wenn eine andere angezeigt wird.
2. **Die Optionen des Werkzeugs.** Hier stehen die Einstellungen des aktiven Werkzeugs, beim
   “Quader” zum Beispiel “Versatz” und “Abrundung”. Sie wechseln mit dem Werkzeug. Ist das Fenster
   zu schmal für alle Optionen, stehen die übrigen im Menü "»" am Ende der Leiste.
3. **“Elementinfos”.** Hier stehen Name, Maße und Material der ausgewählten Elemente und lassen sich
   ändern.
4. **“Materialien”.** “Material”, “Beschichtung” und “Oberfläche”, die sich auf die Teile anwenden
   lassen.
5. **“Navigator”.** Der Inhalt des Modells, also seine Teile und Module, als Baum. Ein Klick auf
   eine Zeile wählt das zugehörige Element in der Ansicht aus. Eine farbige Linie am linken Rand
   führt vom Dateinamen bis zu dem Modul oder Teil, das gerade geöffnet ist. Eine Zeile lässt sich
   durch Ziehen verschieben. Wenn Sie zum Beispiel ein Teil auf die Zeile eines Moduls ziehen, wird
   es in das Modul eingeordnet. Wenn Sie beim Ziehen in die Nähe des oberen oder unteren Rands der
   Liste kommen, scrollt die Liste. Wenn Sie kurz auf einer eingeklappten Zeile verweilen, wird
   diese aufgeklappt.
6. **Die Ansichtsleiste.** Sie enthält die Standardansichten, “Alles zeigen” für das ganze Modell,
   “Parallelprojektion”, “Röntgenansicht” für den Blick ins Innere der Teile und “Schnitt anzeigen”.
   In einem geöffneten Teil stehen am unteren Ende die Einstellungen für diese Ebene, zum Beispiel
   “Rest des Modells ausblenden”.
7. **Die Statusleiste.** Links steht, was das aktive Werkzeug erwartet, also was anzuklicken ist und
   welche Tasten dabei helfen. Rechts befindet sich das Feld “Maße”. Ein Wert, den Sie eintippen,
   erscheint dort, ohne dass Sie vorher in das Feld klicken müssen.
8. **Die [“Befehlspalette”](palette.md).** Hier lässt sich jeder Befehl über seinen Namen finden.
9. **[“Unterstützen”](support.md).** Hier können Sie die Entwicklung von Skraft mit einer Spende
   unterstützen.
10. **Das Symbol der Fernsteuerung.** Es ist blass, solange die Fernsteuerung ausgeschaltet ist. Ein
    Klick öffnet ein Menü, in dem sie sich für ein Skript oder einen
    [KI-Assistenten](ai-assistant.md) einschalten lässt (siehe [Die
    Fernsteuerung](advanced.md#fernsteuerung)).
11. **Die [“Einstellungen”](preferences.md).** Hier wird die Anwendung eingestellt, auf den
    Registerkarten “Allgemein”, “Modell”, “Navigation”, “Benutzeroberfläche”, “Rendern” und
    “Tastenkürzel”.

<!-- src: 9023fd36bcdc -->
In der Mitte zeigt die **Ansicht** das Modell in 3D mit seinen drei Achsen: Rot, Grün und Blau (die
Senkrechte). Ein Klick auf den Titel klappt ein Bedienfeld (Bereiche 3 bis 5) ein. Durch Ziehen am
Titel lässt es sich verschieben.

<!-- src: d170d35ed752 -->
Unten in der Mitte erscheinen **Meldungen**, zum Beispiel wenn ein Teil erstellt, eine Operation
abgelehnt oder eine Datei gespeichert wurde. Die meisten verschwinden von selbst. Ein Klick auf eine
Meldung schließt sie. Ist ein Dialog geöffnet, wird der ganze Bildschirm dahinter abgedunkelt. Nur
die Meldungen bleiben im Vordergrund und lesbar.

<!-- src: f04b7286f58a -->
Die Titelleiste oben enthält außerdem das Menü “Datei”, die Schaltflächen zum Rückgängigmachen und
Wiederholen sowie einen Tab für jedes geöffnete Dokument. Auch dieses Handbuch lässt sich über das
Menü “Datei” öffnen: “Benutzerhandbuch”.

<!-- src: bc70b742a295 -->
## Die “Elementinfos”

<!-- src: 517227226121 -->
Dieses Bedienfeld zeigt, was ausgewählt ist, und dient zum Bearbeiten. Im Titel stehen die Art des
Elements und seine Maße. Gibt es mehrere Instanzen, steht ihre Anzahl darunter.

<!-- src: f4da59aecc13 -->
![Die “Elementinfos” eines zweimal platzierten Teils](../images/de/screen-02-entity-info.png)

<!-- src: 16c2cac4c716 -->
Bei einem Teil, einem Modul oder einem Körper trennt eine Linie zwei Bereiche:

<!-- src: fd15022eadcc -->
- **Oberhalb steht, was alle Instanzen gemeinsam haben**: der Name, das Material, die Herkunft, die
  Oberflächenbehandlung, der Radius einer Abrundung… Eine Änderung wirkt sich dort auf jede Instanz aus.
- **Unter dem Titel “Instanz” steht, was nur für die ausgewählte Instanz gilt**: ihr “Instanzname” und
  ihre “Position” oder, bei einem Körper, seine “Rolle”.

<!-- src: ac66f2e772d3 -->
Die “Rolle” eines Körpers ist “Bearbeitung” (er entfernt Material), “Rohling” (er fügt Material hinzu)
oder “Schnittmenge” (nur das Material, das er überdeckt, bleibt erhalten). Sie ist ausgegraut, wenn der
Körper einem anderen Teil folgt. Der Tooltip nennt den Grund.

<!-- src: a6af88a8112a -->
Bei einem Teil oder einem Modul steht am Ende des oberen Bereichs das “Volumen” und, wenn alle Materialien
eine Dichte haben, die “Masse”. Um mehrere Teile zusammen zu messen, [Volumen
messen](measure-volume.md) verwenden.

<!-- src: d39e3a12a56c -->
Das Bedienfeld wird von selbst größer, um seinen ganzen Inhalt zu zeigen, wenn das Fenster hoch genug ist.
Um die Höhe selbst festzulegen, den unteren Rand ziehen. Ein Doppelklick auf diesen Rand passt die Höhe an
den Inhalt an, und das Bedienfeld wird wieder von selbst größer.

<!-- src: 9d544e7282b3 -->
## Die Reihenfolge im “Navigator”

<!-- src: 768281855cf9 -->
Auf jeder Ebene des Baums stehen die Module vor den Teilen und innerhalb eines Teils die Kompositionen vor
den anderen Körpern. Anfangs ist jede Art in der Reihenfolge geordnet, in der die Elemente erstellt wurden.

<!-- src: 98720709ec13 -->
Die Schaltfläche “Nach Name sortieren” rechts neben der Suche ordnet jede Art alphabetisch:

<!-- src: dfcdf22d59bb -->
1. zuerst nach dem Namen des Moduls, Teils oder Körpers, sodass die Instanzen desselben Teils zusammenbleiben;
2. danach nach dem Namen der Instanz. Instanzen ohne Namen stehen am Ende.

<!-- src: 5255cdef92d8 -->
Zahlen werden nach ihrem Wert geordnet: 2 steht vor 10. Ein weiterer Klick stellt die Reihenfolge der
Erstellung wieder her. Nur die Anzeige ändert sich, nicht das Modell.
