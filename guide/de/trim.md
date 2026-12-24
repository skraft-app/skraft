<!-- src: c4a73ee021ee -->
# Stutzen

<!-- src: d1b4b2d18c5d -->
“Stutzen” schneidet Teile an einer Ebene ab und behält nur eine Seite: ein Brett auf Länge
bringen, ein Ende entfernen, Überstehendes bündig abschneiden. Das Teil bleibt dasselbe, nur
kürzer: gleicher Name, gleiche Instanzen, kein Modul darum herum. Sein Schnitt bleibt mit dem
ursprünglichen Teil verknüpft, das zu seinem Quellteil wird: Die Ebene lässt sich weiterhin
verschieben und die Quelle ändern, und das Teil folgt.

<!-- src: 8a8b2ab63116 -->
Wo: Registerkarte “Bauen”, Menü ▾ der Gruppe “Umgestalten”. Standardmäßig kein Tastenkürzel.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: e8c5fba2bdca -->
1. Den Namen der Gruppe “Umgestalten” anklicken, um ihr Menü zu öffnen, dann “Stutzen” wählen.
   Die Pinnnadel fügt das Werkzeug den Schaltflächen der Gruppe hinzu.

<!-- src: 7fc1a85d0b6e -->
   ![“Stutzen” im Menü der Gruppe “Umgestalten” des Menübands](../images/de/trim-01-tool.png)

<!-- src: d8ce727fc941 -->
2. Das zu stutzende Teil anklicken. Sind schon Teile ausgewählt, übernimmt das Werkzeug sie und
   geht zum nächsten Schritt über.
3. Die Bezugsfläche anklicken: Die Ebene wird parallel zu ihr liegen. Sie kann irgendwo im
   Modell sein; hier ist es das Ende des Bretts, beim Darüberfahren magenta umrandet.
4. Den Mauszeiger bewegen: Die Ebene folgt parallel zum Bezug und zeigt ihren Abstand an. Ein
   Klick setzt sie an diese Stelle; oder den Abstand eingeben: `250`, dann die Eingabetaste.

<!-- src: 88c4a9bfe279 -->
   ![Eine Ebene im Abstand von 250 zum Ende des Bretts](../images/de/trim-03-plane.png)

<!-- src: 959628b93dc8 -->
5. Den Mauszeiger auf die Seite bewegen, die bleiben soll: Das Teil erscheint so, wie es sein
   wird, ein Pfeil zeigt die behaltene Seite. Ein Klick stutzt das Teil.

<!-- src: 44af9ab66844 -->
   ![Die rechte Seite bleibt, der Pfeil geht von der Ebene aus](../images/de/trim-04-side.png)

<!-- src: a997ca89454b -->
![Das auf 750 gestutzte Brett](../images/de/trim-05-trimmed.png)

<!-- src: adca25113fe6 -->
Das Brett ist in der “Stückliste” immer noch dasselbe Teil, jetzt 750 lang. Es behält einen
Körper "Fragment", der bei geöffnetem Teil gestrichelt erscheint: Das ist der Anteil der Quelle,
den es behält. Eine violette Markierung rechts in seiner Zeile im Navigator erinnert daran
([Einen Körper erkennen, der folgt](bodies.md#einen-körper-erkennen-der-folgt)).

<!-- src: 4fc91f1b4cca -->
Die Stutzung bleibt änderbar: Der Rechtsklick auf das Teil, im Navigator oder in der Ansicht,
bietet “Stutzung bearbeiten” oder “Quellteil bearbeiten” an; ebenso, bei geöffnetem Teil, ein
Doppelklick auf seinen Körper "Fragment". Der erste Befehl nimmt “Stutzen” an der ganzen Quelle
wieder auf, mit sichtbarer Ebene und einem Pfeil zur behaltenen Seite: einen anderen Abstand
eingeben, die Ebene anklicken, um sie zu verschieben, oder eine Fläche der Quelle als neuen
Bezug anklicken; ein Klick außerhalb des gestrichelten Rahmens oder die Eingabetaste übernimmt
die Änderungen, Esc verwirft sie, Rückgängig ebenso (ein zweites Rückgängig nimmt zurück, was
davor geschah). Der zweite Befehl öffnet die Quelle, um sie wie ein Teil mit allen Werkzeugen zu
ändern; das gestutzte Teil folgt. “Abtrennen”, im Rechtsklickmenü des Teils, macht es von seiner
Quelle unabhängig.

<!-- src: fe459b272a75 -->
“Stutzung entfernen”, im selben Menü, gibt dem Teil seine frühere Form zurück: Es behält seinen
Namen und seinen Platz und verliert, was ihm seither hinzugefügt wurde.

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: de43e68064a3 -->
([Werte eingeben](values.md))

<!-- src: 595a6a194372 -->
- **Der Abstand** (“Abstand”): `250`, der Abstand der Ebene zur Bezugsfläche.
- **Direkt nach dem Schnitt**: Ein anderer Abstand, `400`, führt ihn an seiner Stelle neu aus,
  auf derselben Seite, ohne erneut nach der Seite zu fragen und mit nur einem Schritt zum
  Rückgängigmachen. Die Umschalttaste übernimmt danach diesen Abstand.

<!-- src: a6b0c2d92780 -->
## Die Optionen

<!-- src: 7ccc7169c6ff -->
Sie stehen in den Karten des Werkzeugs, unter dem Menüband, und bleiben von einem Mal zum
nächsten erhalten.

<!-- src: 6bf035f76567 -->
![Die Optionen von “Stutzen”, nummeriert wie unten](../images/de/trim-02-options.png)

<!-- src: 8aa4f87f8127 -->
1. **“Auswahl”: “Kontext”**: Ein Klick nimmt das Teil oder das Modul unter dem Mauszeiger, auf
   der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick nimmt das Teil unter dem Mauszeiger, in beliebiger Tiefe.
3. **“Bezug”: “Fläche”**: Die Ebene liegt parallel zu einer angeklickten Fläche.
4. **“Bezug”: “3 Punkte”**: Die Ebene liegt parallel zu der Ebene durch drei angeklickte Punkte.
   Ab dem ersten Punkt erscheint die Linie, dann das Dreieck; der dritte Punkt bestätigt die
   Ebene.
5. **“Achsen”: “Modell”**: Die Pfeiltasten verwenden die Achsen des Modells.
6. **“Achsen”: “Kontext”**: die Achsen des geöffneten Moduls oder Teils.
7. **“Achsen”: “Instanz”**: die eigenen Achsen des Teils.
8. **“Umfang”: “Nur diese”**: Nur die gestutzte Instanz ändert sich; die anderen behalten das
   ganze Teil.
9. **“Umfang”: “Alle Instanzen”**: Alle Instanzen des Teils werden gestutzt.

<!-- src: 033ee144f2c9 -->
## Die Tasten

<!-- src: f727f17f62bf -->
Auf dem Mac ist die andere Taste Cmd, sonst Alt.

<!-- src: 2f4a92335dcd -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Wahl der Teile | Klick | Ein Teil nehmen oder alle Teile eines Moduls |
| Wahl der Teile | Umschalt | Ein Teil zur Auswahl hinzufügen oder daraus entfernen |
| Wahl der Teile | Ziehen | Die Teile in einem Rechteck nehmen (→ enthaltene, ← berührte) |
| Bezug | Klick | Die Fläche nehmen oder einen Punkt setzen (“3 Punkte”) |
| Bezug | → ← ↑ | Vom Ende der Auswahl ausgehen, entlang der roten, grünen oder blauen Achse |
| Bezug (“3 Punkte”) | → ← ↑, ↓ | Den nächsten Punkt auf einer Achse fixieren, ihn freigeben |
| Bezug (“3 Punkte”) | Esc | Den letzten Punkt zurücknehmen |
| Ebene | Klick | Die Ebene setzen, dann die Seite wählen |
| Ebene | → ← ↑, ↓ | Die Achse wechseln, zur gewählten Ebene zurückkehren |
| Ebene | Umschalt | Den letzten Abstand übernehmen |
| Ebene | andere Taste | Den “Umfang” umschalten |
| Seite | Klick | Die Seite des Mauszeigers behalten |
| Alle | Tab | Zum anderen “Bezug” wechseln |
| Alle | Esc | Zum vorherigen Schritt zurückkehren |
| Bearbeitete Stutzung | Eingabe, Klick außerhalb des Rahmens | Die Änderungen übernehmen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: be7aa8a11fe3 -->
- “Stutzen” nimmt ganze Teile: In einem geöffneten Teil, in dem sich nur Körper nehmen lassen,
  ist das Werkzeug nicht verfügbar.
- “Die Ebene schneidet kein Teil”: Die Ebene geht an der Auswahl vorbei.
- “Dieser Punkt bildet mit den vorherigen keine Ebene”: Bei “3 Punkte” liegt der Punkt auf einer
  Linie mit den ersten beiden.
- “Keine Fläche unter dem Mauszeiger”: Der Klick hat keine Fläche getroffen, die als Bezug dienen
  kann.
- Teile, die ganz auf der entfernten Seite liegen, verschwinden, auch in einem Modul: Sie werden
  mit dem Stutzen gelöscht, und ein einziges Rückgängig bringt sie zurück.
- Die Ebene bleibt im Teil an ihrem Platz, im eingegebenen Abstand: Sie folgt dem Teil nicht,
  wenn es länger wird.
- Ein Modul wird wie seine Teile gestutzt: jedes einzeln.
- Kopien desselben Teils, die an derselben Stelle gestutzt werden, bleiben Kopien: Sie behalten
  dasselbe Teil. Eine mitgewählte Kopie, die die Ebene nicht durchquert, behält ihre Form.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: eae06037cab5 -->
- [Trennen](slice.md): ein Teil in Stücke schneiden, die alle erhalten bleiben.
- [Strecken](stretch.md): ein Teil verlängern oder die Quelle einer Stutzung.
- [Das Modellierprinzip](modelling.md): die Teile und ihre Körper.
