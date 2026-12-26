<!-- src: f620cc43c3c1 -->
# Löschen

<!-- src: 0b1b00c51cc7 -->
“Löschen” löscht mit einem Klick das Teil, das Modul oder die Hilfslinie unter dem Mauszeiger. Beim
Ziehen wird alles gelöscht, worüber sich die Maus bewegt. Bei gedrückter Umschalttaste werden Teile
ausgeblendet statt gelöscht, und ausgeblendete Teile werden wieder eingeblendet.

<!-- src: cf5e5d7caea9 -->
Der Befehl befindet sich links im Menüband in der Gruppe “Auswahl” und ist auf allen Registerkarten
verfügbar. Tastenkürzel: E.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: ffb9fe53299f -->
1. “Löschen” wählen.

<!-- src: f6d362e9ef50 -->
   ![“Löschen” in der Gruppe “Auswahl” des Menübands](../images/de/erase-01-tool.png)

<!-- src: 8ff5fe604593 -->
2. Anklicken, was gelöscht werden soll, hier das mittlere Brett.

<!-- src: 6dd922e3968b -->
   ![Das mittlere Brett ist gelöscht](../images/de/erase-03-erased.png)

<!-- src: 034600253e44 -->
Um mehrere Teile zu löschen, die Maus bei gedrückter Maustaste darüberziehen. Alles, was sie dabei
überfährt, wird beim Loslassen der Maustaste gelöscht. Esc vor dem Loslassen bricht den Vorgang ab.

<!-- src: a5f6779984ea -->
Eine bestehende Auswahl wird nicht gelöscht, sondern beim Start des Werkzeugs aufgehoben. Um die
Auswahl zu löschen, die Taste Entf drücken oder “Löschen” im Menü “Bearbeiten” wählen
([Bearbeiten](editing.md)).

<!-- src: 8638e33fd08a -->
## Maße eingeben

<!-- src: a8e0f95ff8d0 -->
Bei “Löschen” gibt es keine Werte einzugeben.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: d0f87a7fb43d -->
![Die Option “Auswahl” von “Löschen”, nummeriert wie unten](../images/de/erase-02-options.png)

<!-- src: 75677a3010b7 -->
1. **“Auswahl”: “Kontext”**: Ein Klick löscht das Teil oder das Modul unter dem Mauszeiger, und zwar
   auf der Ebene des geöffneten Kontexts.
2. **“Auswahl”: “Teile”**: Ein Klick löscht das Teil unter dem Mauszeiger, egal wie tief es
   verschachtelt ist.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 56677e362367 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Alle | Umschalt gedrückt halten | Ausblenden statt löschen; ein ausgeblendetes Teil wieder einblenden |
| Alle | Ziehen | Alles, was die Maus überfährt, beim Loslassen löschen |
| Ziehen | Esc | Abbrechen |
| Alle | Tab | Zwischen “Kontext” und “Teile” wechseln |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 6d24c8a1f2fa -->
- Ein ausgeblendetes Teil bleibt im Modell, fehlt aber in der “Stückliste”, solange es ausgeblendet
  ist. Im “Navigator” lässt es sich wieder einblenden ([Die Ansicht](view.md)).
- Mit “Ausgeblendete Elemente anzeigen” sind ausgeblendete Teile durchscheinend zu sehen. Ein Klick
  bei gedrückter Umschalttaste blendet ein solches Teil wieder ein. Schon wenn Sie den Mauszeiger
  darauf bewegen, sehen Sie es so, wie es wieder erscheinen wird. Beim Ziehen entscheidet das erste
  berührte Teil für alle: Ist es sichtbar, werden die Teile ausgeblendet; ist es ausgeblendet,
  werden sie eingeblendet.
- Das Löschen lässt sich wie jede andere Änderung mit “Rückgängig” (⌘Z) zurücknehmen.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: d27e7f41b2ef -->
- [Auswählen](select.md): Teile auswählen, um mit ihnen zu arbeiten.
- [Bearbeiten](editing.md): die Auswahl löschen, Änderungen rückgängig machen.
