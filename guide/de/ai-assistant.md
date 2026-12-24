<!-- src: 97a12305ed9c -->
# Einen KI-Assistenten verbinden

<!-- src: 9cfb05bcb678 -->
Ein KI-Assistent, der MCP-Server verwenden kann (zum Beispiel Claude), kann in Skraft modellieren:
Beschreiben Sie ihm ein Teil, zeichnet er es; fragen Sie ihn nach den Maßen eines Möbels, liest er
sie ab. Diese Seite erklärt, wie er ein für alle Mal verbunden wird.

<!-- src: e9223f50b646 -->
## Voraussetzungen

<!-- src: 40fe1510b57b -->
- **Skraft ist installiert**, auf einem Computer mit macOS, Windows oder Linux
  ([Skraft installieren](install.md)). Die Webversion kann einem Assistenten nicht dienen.
- **Unter macOS wurde Skraft einmal geöffnet** und erlaubt ("Dennoch öffnen", siehe
  [Skraft installieren](install.md)): Solange macOS es nicht erlaubt hat, beendet es das vom
  Assistenten gestartete Skraft ohne Meldung.
- **Ein Assistent, der MCP-Server verwenden kann**: Claude Desktop, Claude Code oder ein anderer,
  dessen Dokumentation dies angibt.

<!-- src: 0f2385134e3a -->
Skraft dient dem Assistenten als Server: Der Assistent startet die Anwendung mit der Option `--mcp`,
und darüber verständigen sich beide. Er braucht also zwei Dinge: den Pfad der Anwendung und diese
Option.

<!-- src: 507f745fe9ea -->
## Der Pfad der Anwendung

<!-- src: d0fdbd9d11f4 -->
Je nach System:

<!-- src: 8c598b129f3b -->
- macOS: `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows: `C:\Program Files\Skraft\skraft.exe`
- Linux: die heruntergeladene AppImage-Datei, dort, wo sie abgelegt wurde

<!-- src: 7d84533308a2 -->
Am einfachsten schreibt Skraft ihn selbst: das Fernsteuerungssymbol in der Titelleiste, links von
den “Einstellungen”, anklicken und “MCP-Konfiguration kopieren” wählen. Die Zwischenablage enthält
dann die vollständige Konfiguration mit dem Pfad der Anwendung auf diesem Computer: Sie muss nur
noch eingefügt werden.

<!-- src: 6954b8fb092b -->
## In Claude Desktop

<!-- src: 704873eb5e5a -->
1. Die Einstellungen von Claude Desktop öffnen, "Entwickler", dann "Konfiguration bearbeiten": Die
   Datei `claude_desktop_config.json` wird geöffnet.
2. Die von Skraft kopierte Konfiguration dort einfügen oder von Hand schreiben:

<!-- src: 3ec5dc740a1d -->
   ```json
   {
     "mcpServers": {
       "skraft": {
         "command": "/Applications/Skraft.app/Contents/MacOS/skraft",
         "args": ["--mcp"]
       }
     }
   }
   ```

<!-- src: 96572ffbebc9 -->
   Enthält die Datei bereits andere Server, nur den Eintrag `"skraft"` in `"mcpServers"`
   hinzufügen.
3. Claude Desktop neu starten.

<!-- src: 02bc9a3c870d -->
Unter Windows wird der Pfad mit doppelten Backslashes geschrieben:
`"C:\\Program Files\\Skraft\\skraft.exe"`.

<!-- src: cdd8a7a41223 -->
## In Claude Code

<!-- src: 8c6656645fa8 -->
Ein Befehl genügt:

<!-- src: 0e9b30c60c6d -->
```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

<!-- src: d4e2b7fdeebd -->
## In einem anderen Assistenten

<!-- src: c5eada041f74 -->
Er verlangt dasselbe in anderer Form: als Befehl den Pfad der Anwendung, als Argument `--mcp`.

<!-- src: ff2b5a19fbe6 -->
## Mit dem Assistenten arbeiten

<!-- src: a644b3fdbdc3 -->
**Skraft geöffnet, “Fernsteuerung” aktiv** (“Fernsteuerung einschalten”, im Menü des Symbols): Der
Assistent arbeitet im Fenster von Skraft. Was er tut, ist laufend zu sehen und lässt sich wie alles
andere rückgängig machen; im “Protokoll” sind seine Aktionen als solche der “Steuerung”
gekennzeichnet. “Fernsteuerung” bleibt von einem Start zum nächsten aktiv, bis sie beendet wird
(“Fernsteuerung ausschalten”, im Menü des Symbols).

<!-- src: dee4fa2906a3 -->
**Andernfalls** arbeitet der Assistent allein an einem eigenen Dokument, ohne Fenster. Um seine
Arbeit zu behalten, bitten Sie ihn, sie in einer Datei zu speichern, die Sie danach in Skraft
öffnen.

<!-- src: 5cd364e08503 -->
Danach genügt es, mit ihm zu sprechen wie mit jemandem, der die Maus in der Hand hat: "Zeichne eine
Platte von 600 × 400 × 18 mm", "Wie dick ist der obere Boden?", "Färbe die Seiten in Eiche ein".

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 779e8177391c -->
- Der Assistent lernt Skraft von Skraft selbst: die Art zu modellieren, die Fallstricke und die
  Seiten dieses Handbuchs, und zwar die der installierten Version. Mehr braucht er nicht; damit er
  sofort loslegt, genügt die Bitte, "den Skill von Skraft zu lesen".
- Er setzt die Punkte auf die Maße, die er berechnet hat, auf den Millimeter genau, ohne an dem
  einzurasten, was in der Nähe liegt: Seine Teile landen dort, wo er sie vorgesehen hat.
- Die Fernsteuerung akzeptiert nur Programme auf dem Computer selbst, niemals solche aus dem
  Netzwerk. Standardmäßig ist sie ausgeschaltet.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 56bf98a95c0c -->
- [Für Fortgeschrittene](advanced.md): die Fernsteuerung und das Protokoll.
- [Skraft installieren](install.md)
