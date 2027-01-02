<!-- src: fd40bc977126 -->
# Neue Ansicht

<!-- src: 9921f4c90775 -->
“Neue Ansicht” setzt eine Ansicht des ganzen Modells oder ausgewählter Teile auf das Blatt.

<!-- src: 1fb71f5dc63d -->
Der Befehl befindet sich im Arbeitsbereich “Zeichnung” auf der Registerkarte “Blatt” in der Gruppe
“Ansicht”. Ein Tastenkürzel ist standardmäßig nicht belegt.

<!-- src: c1c2736dcbb4 -->
## Schritt für Schritt

<!-- src: 98c881061080 -->
1. “Neue Ansicht” wählen. Ein Dialog fragt, was die Ansicht zeigen soll.

<!-- src: 77d37941c506 -->
   ![“Neue Ansicht” in der Gruppe “Ansicht” des Menübands](../images/de/drawing-tools-02-add-view.png)

<!-- src: 1e0568b945e1 -->
2. Den Inhalt festlegen. Ist nichts angekreuzt, zeigt die Ansicht das ganze Modell. Mit den [beiden
   Listen](#optionen) lässt sie sich auf bestimmte Teile beschränken. Was in der 3D-Ansicht ausgewählt
   ist, ist bereits angekreuzt.

<!-- src: 27cce4a2cbd1 -->
   ![Auswahl des Inhalts der neuen Ansicht](../images/de/drawing-03-picker.png)

<!-- src: 0cf997804b9d -->
3. Auf “Platzieren” klicken. Der Rahmen der Ansicht folgt dem Mauszeiger auf dem Blatt. Skraft wählt den
   größten genormten Maßstab, bei dem die Ansicht in die Hälfte des Papiers passt.

<!-- src: c3f376a78c4e -->
   ![Die Ansicht folgt dem Mauszeiger](../images/de/drawing-04-place.png)

<!-- src: fe010ae6da9c -->
4. Klicken, um die Ansicht zu platzieren. Sie zeigt das Modell von vorn. Die Richtung lässt sich in
   [ihrer Leiste](view-settings.md) ändern, Maßstab und Name in den Elementinfos.

<!-- src: 7e3b1d68599a -->
Auf dem Blatt ist von einer Ansicht nur die Zeichnung zu sehen. Wenn Sie den Mauszeiger mit dem
Werkzeug “Auswählen” auf die Ansicht bewegen, erscheinen ihr Name und ein gestrichelter Rahmen. Ist
die Ansicht ausgewählt, ist der Rahmen durchgezogen und zeigt Name und Maßstab. Eine leere Ansicht
hat immer einen blassen, gestrichelten Rahmen, damit sie auffindbar bleibt.

<!-- src: a6b0c2d92780 -->
## Optionen

<!-- src: eb2c2ded8962 -->
Der Dialog enthält zwei Listen. Die Ansicht zeigt, was in beiden Listen berücksichtigt ist:

<!-- src: 45f7c9870e0f -->
- “Im Modell”: die Module und Teile, wie im Navigator.
- “Teilegruppen”: die Gruppen der Stückliste, nach Material und Maß. Eine Gruppe lässt sich
  aufklappen, um nur bestimmte Teile daraus anzukreuzen.

<!-- src: 340f5fe0feab -->
Wenn Sie zum Beispiel in der einen Liste den linken Korpus und in der anderen das 18 mm dicke
Sperrholz ankreuzen, zeigt die Ansicht die 18 mm dicken Sperrholzteile des linken Korpus. Eine
Liste, in der nichts angekreuzt ist, schränkt nichts ein. Am Ende einer Zeile gibt zum Beispiel “5
von 11” an, wie viele ihrer Teile die andere Liste zulässt.

<!-- src: 7f4a38795b7c -->
Um ein Modul ohne seine Rückwand zu zeigen, das Modul ankreuzen, es aufklappen und das Kreuz bei der
Rückwand entfernen.

<!-- src: 559d0e6385df -->
Der Satz unter den Listen beschreibt, was die Ansicht zeigen wird. Ein angekreuztes Modul oder eine
angekreuzte Gruppe folgt dem Modell: Ein Teil, das dort hinzukommt, erscheint auch in der Ansicht.
Sind Teile einzeln angekreuzt, zeigt die Ansicht nur diese Teile.

<!-- src: a970831f8a94 -->
Ist nur ein Modul oder nur ein Teil angekreuzt, zeigt “In seinen Achsen” es gerade ausgerichtet. Bei
“An seinem Platz” bleibt es so gedreht wie im Modell.

<!-- src: 716357785271 -->
Um später zu ändern, was eine Ansicht zeigt, in ihren Elementinfos auf “Inhalt” klicken. Der Dialog
öffnet sich dann wieder.

<!-- src: 033ee144f2c9 -->
## Tasten

<!-- src: 55b394d28752 -->
| Schritt | Taste | Wirkung |
|---|---|---|
| Platzieren | Esc | Ansicht verwerfen |

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: e8a1ea5f0668 -->
- Eine Ansicht zeigt das Modell so, wie es ist, und wird aktualisiert, wenn es sich ändert.
- Eine Ansicht braucht ein Blatt. Solange es keines gibt, ist die Schaltfläche ausgegraut. “Neue
  Präsentation” erstellt eines.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 3daf235456d7 -->
- [Projizierte Ansicht](project-view.md): Ansichten von oben und von der Seite, an dieser Ansicht
  ausgerichtet.
- [Eine Ansicht einstellen](view-settings.md): Richtung, Rahmen und Maßstab.
- [Stil einer Ansicht](view-style.md): Kanten, gerenderte Darstellung oder beides.
- [Zeichnung erstellen](lay-out.md): ein Blatt mit Ansichten und Maßen in einem Schritt.
