# Connecter un assistant d'IA

Un assistant d'IA qui sait utiliser des serveurs MCP (Claude, par exemple) peut modéliser dans
Skraft : lui décrire une pièce, il la dessine ; lui demander les dimensions d'un meuble, il les
lit. Cette page explique comment le brancher, une fois pour toutes.

## Ce qu'il faut

- **Skraft installé** sur l'ordinateur, sous macOS, Windows ou Linux
  ([Installer Skraft](install.md)). La version web ne peut pas servir à un assistant.
- **Sous macOS, Skraft ouvert une première fois** et autorisé ("Ouvrir quand même", voir
  [Installer Skraft](install.md)) : tant que macOS ne l'a pas autorisé, il arrête Skraft
  lancé par l'assistant, sans message.
- **Un assistant qui sait utiliser des serveurs MCP** : Claude Desktop, Claude Code, ou un
  autre qui le dit dans sa documentation.

Skraft sert de serveur à l'assistant : l'assistant lance l'application avec l'option `--mcp`,
et c'est par elle qu'ils se parlent. Il lui faut donc deux choses : le chemin de
l'application, et cette option.

## Le chemin de l'application

Selon le système :

- macOS : `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows : `C:\Program Files\Skraft\skraft.exe`
- Linux : le fichier AppImage téléchargé, là où il a été rangé

Le plus simple est de laisser Skraft l'écrire : cliquer la marque du pilotage distant, dans la
barre de titre à gauche des « Préférences », puis choisir « Copier la configuration MCP ». Le presse-papiers reçoit la configuration complète, avec le chemin de
l'application sur cet ordinateur : il n'y a plus qu'à la coller.

## Dans Claude Desktop

1. Ouvrir les réglages de Claude Desktop, "Développeur", puis "Modifier la configuration" : le
   fichier `claude_desktop_config.json` s'ouvre.
2. Y coller la configuration copiée par Skraft, ou l'écrire à la main :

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

   Si le fichier contient déjà d'autres serveurs, ajouter seulement l'entrée `"skraft"` dans
   `"mcpServers"`.
3. Relancer Claude Desktop.

Sous Windows, le chemin s'écrit avec des barres doublées :
`"C:\\Program Files\\Skraft\\skraft.exe"`.

## Dans Claude Code

Une commande suffit :

```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

## Dans un autre assistant

Il demande la même chose, sous une autre forme : comme commande, le chemin de l'application ;
comme argument, `--mcp`.

## Travailler avec l'assistant

**Skraft ouvert, « Pilotage distant » actif** (« Activer le pilotage distant », dans le menu de
la marque) : l'assistant travaille dans sa fenêtre. Ce qu'il
fait se voit à mesure et s'annule comme le reste ; dans le « Journal », ses actions sont
marquées comme celles du « Pilote ». « Pilotage distant » reste actif d'un lancement à
l'autre, jusqu'à ce qu'on l'arrête (« Arrêter le pilotage distant », dans le menu de la marque).

**Sinon**, l'assistant travaille seul sur un document à lui, sans fenêtre. Pour garder son
travail, lui demander de l'enregistrer dans un fichier, à ouvrir ensuite dans Skraft.

Il suffit ensuite de lui parler comme à quelqu'un qui tient la souris : "dessine un panneau
de 600 × 400 × 18 mm", "quelle est l'épaisseur de la tablette du haut ?", "peins les
montants en chêne".

## Bon à savoir

- L'assistant apprend Skraft auprès de Skraft lui-même : la façon de modéliser, ses pièges, et
  les pages de ce guide, celles de la version installée. Rien d'autre à lui donner ; pour qu'il
  s'y mette tout de suite, il suffit de lui demander de "lire le skill de Skraft".
- Il place les points aux cotes qu'il a calculées, au millimètre, sans s'accrocher à ce qui
  passe à côté : ses pièces tombent où il l'a prévu.
- Le pilotage distant n'accepte que les programmes de l'ordinateur lui-même, jamais ceux du
  réseau. Il est arrêté par défaut.

## Voir aussi

- [Pour aller plus loin](advanced.md) : le pilotage distant et le journal.
- [Installer Skraft](install.md)
