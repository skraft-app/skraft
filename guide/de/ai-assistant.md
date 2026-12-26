<!-- src: 97a12305ed9c -->
# Einen KI-Assistenten verbinden

<!-- src: 9cfb05bcb678 -->
Ein KI-Assistent, der MCP-Server verwenden kann (zum Beispiel Claude), kann auch in Skraft
modellieren. Wenn Sie ihm ein Teil beschreiben, zeichnet er es. Wenn Sie nach den Maßen eines Möbels
fragen, liest er sie aus dem Modell ab. Diese Seite erklärt, wie Sie den Assistenten verbinden. Das
ist nur einmal nötig.

<!-- src: e9223f50b646 -->
## Voraussetzungen

<!-- src: 40fe1510b57b -->
- **Skraft ist** auf einem Computer mit macOS, Windows oder Linux **installiert** (siehe [Skraft
  installieren](install.md)). Mit der Webversion kann ein Assistent nicht arbeiten.
- **Unter macOS wurde Skraft bereits einmal geöffnet** und zugelassen ("Dennoch öffnen", siehe
  [Skraft installieren](install.md)). Vorher beendet macOS die Anwendung ohne Meldung, sobald der
  Assistent sie startet.
- **Der Assistent kann MCP-Server verwenden**, wie Claude Desktop, Claude Code oder ein anderer
  Assistent, in dessen Dokumentation das angegeben ist.

<!-- src: 0f2385134e3a -->
Skraft dient dem Assistenten als Server. Der Assistent startet die Anwendung mit der Option `--mcp`
und tauscht darüber Daten mit ihr aus. Er braucht also zwei Angaben: den Pfad der Anwendung und
diese Option.

<!-- src: 507f745fe9ea -->
## Pfad der Anwendung

<!-- src: d0fdbd9d11f4 -->
Der Pfad hängt vom System ab:

<!-- src: 8c598b129f3b -->
- macOS: `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows: `C:\Program Files\Skraft\skraft.exe`
- Linux: die heruntergeladene AppImage-Datei an ihrem Speicherort

<!-- src: 7d84533308a2 -->
Am einfachsten ist es, den Pfad von Skraft eintragen zu lassen. Dazu in der Titelleiste links von
den “Einstellungen” auf das Symbol der Fernsteuerung klicken und “MCP-Konfiguration kopieren”
wählen. Die Zwischenablage enthält dann die vollständige Konfiguration mit dem Pfad der Anwendung
auf diesem Computer. Sie muss nur noch eingefügt werden.

<!-- src: 6954b8fb092b -->
## In Claude Desktop

<!-- src: 704873eb5e5a -->
1. In den Einstellungen von Claude Desktop "Entwickler" und dann "Konfiguration bearbeiten" wählen.
   Die Datei `claude_desktop_config.json` wird geöffnet.
2. Die aus Skraft kopierte Konfiguration dort einfügen oder von Hand schreiben:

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
   Enthält die Datei bereits andere Server, nur den Eintrag `"skraft"` unter `"mcpServers"`
   hinzufügen.
3. Claude Desktop neu starten.

<!-- src: 02bc9a3c870d -->
Unter Windows müssen die Backslashes im Pfad verdoppelt werden:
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
Andere Assistenten brauchen dieselben Angaben, nur in anderer Form: den Pfad der Anwendung als
Befehl und `--mcp` als Argument.

<!-- src: ff2b5a19fbe6 -->
## Mit dem Assistenten arbeiten

<!-- src: a644b3fdbdc3 -->
**Ist Skraft geöffnet und die “Fernsteuerung” aktiv** (“Fernsteuerung einschalten” im Menü des
Symbols), arbeitet der Assistent im Fenster von Skraft. Sie können ihm dabei zusehen und seine
Schritte wie alles andere rückgängig machen. Im “Protokoll” sind seine Aktionen mit “Steuerung”
gekennzeichnet. Die “Fernsteuerung” bleibt auch beim nächsten Start aktiv, bis Sie sie im Menü des
Symbols mit “Fernsteuerung ausschalten” beenden.

<!-- src: dee4fa2906a3 -->
**Andernfalls** arbeitet der Assistent ohne Fenster an einem eigenen Dokument. Damit seine Arbeit
nicht verloren geht, bitten Sie ihn, das Dokument in einer Datei zu speichern. Diese können Sie
anschließend in Skraft öffnen.

<!-- src: 5cd364e08503 -->
Danach sprechen Sie mit ihm einfach wie mit jemandem, der die Maus in der Hand hat: "Zeichne eine
Platte von 600 × 400 × 18 mm", "Wie dick ist der obere Boden?", "Färbe die Seiten in Eiche ein".

<!-- src: af1b7967e28a -->
## Gut zu wissen

<!-- src: 779e8177391c -->
- Wie man mit Skraft arbeitet, erfährt der Assistent von Skraft selbst: wie modelliert wird, welche
  Fallstricke es gibt und was in diesem Handbuch steht, und zwar in der Fassung der installierten
  Version. Mehr müssen Sie ihm nicht mitgeben. Damit er sofort loslegt, bitten Sie ihn einfach, "den
  Skill von Skraft zu lesen".
- Er setzt Punkte millimetergenau auf die berechneten Maße, ohne an benachbarten Elementen
  einzurasten. Seine Teile liegen daher genau dort, wo er sie vorgesehen hat.
- Die Fernsteuerung lässt nur Programme zu, die auf demselben Computer laufen, niemals solche aus
  dem Netzwerk. Standardmäßig ist sie ausgeschaltet.

<!-- src: 77c43a270dc4 -->
## Siehe auch

<!-- src: 56bf98a95c0c -->
- [Für Fortgeschrittene](advanced.md): die Fernsteuerung und das Protokoll.
- [Skraft installieren](install.md)
