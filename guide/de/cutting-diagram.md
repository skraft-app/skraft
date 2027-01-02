<!-- src: 2a8fda18cff3 -->
# Einen Schnittplan erstellen

<!-- src: 41c3fb92b009 -->
Bei Platten und Profilen steht rechts im Titel der Tabelle die Schaltfläche “Schnittplan” mit dem
Symbol des Schnittplans. Sie öffnet zunächst die Einstellungen des Schnittplans für diese Gruppe:

<!-- src: f03874784f9f -->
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
  die “Formen der Teile” ([Formen der Teile](diagram-shapes.md)), außer bei der Stange, und bei der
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
