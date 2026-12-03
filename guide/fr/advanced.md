# Pour aller plus loin

Trois commandes de la [« Palette de commandes »](palette.md) servent à comprendre ce que fait Skraft : pour
signaler un problème, mesurer une lenteur, ou laisser un programme piloter l'application.

## Les statistiques de rendu

« Statistiques de rendu » affiche, dans un coin de la vue, ce que coûte son dessin : le nombre
d'images par seconde, le temps de chaque image, les triangles et les traits dessinés. Utile pour
dire, en signalant une lenteur, où elle se trouve. La même commande les cache.

![Les statistiques de rendu](../images/fr/advanced-01-stats.png)

## Le journal

« Journal » ouvre une fenêtre qui liste ce que le document a traversé : les clics et les saisies,
les outils choisis, les opérations faites et les calculs du noyau, avec leur durée.

![Le journal d'un document où l'on vient de tracer un cuboïde](../images/fr/advanced-02-journal.png)

Les listes du haut choisissent quels événements montrer, et de qui : l'« Utilisateur », le
« Pilote » (le pilotage distant) ou « Tous ». « Copier » copie les événements affichés, à
joindre à un signalement de problème. Le second onglet liste les calculs que le noyau n'a pas
réussis ; « Copier le calcul » en copie un, de quoi le rejouer pour le corriger.

## Le pilotage distant

« Pilotage distant » laisse un programme de cet ordinateur — un script, un assistant d'IA —
piloter Skraft : choisir les outils, cliquer, lire le modèle. Il est arrêté par défaut, et
n'accepte que les programmes de l'ordinateur lui-même. Dans la version web, il n'existe pas.

Tant qu'il est actif, une marque dans la barre de titre le signale ; son menu propose de
« Copier une commande de test » ou de « Copier la configuration MCP » (voir plus bas), d'ouvrir
le « Journal » ou d'« Arrêter le pilotage distant ». Dans le journal, ce que le pilote a fait est
marqué comme tel.

### Connecter un assistant d'IA

Un assistant d'IA qui sait utiliser des serveurs MCP (Claude, par exemple) peut modéliser dans
Skraft : lui décrire une pièce, il la dessine ; lui demander les dimensions d'un meuble, il les
lit. Skraft lui sert de serveur : l'assistant lance l'application avec l'option `--mcp`, et
c'est par elle qu'ils se parlent. Le chemin de l'application, selon le système :

- macOS : `/Applications/Skraft.app/Contents/MacOS/skraft`
- Windows : `C:\Program Files\Skraft\skraft.exe`
- Linux : le fichier AppImage téléchargé, là où il a été rangé

Dans Claude Desktop, ce serveur s'ajoute à son fichier de configuration
(`claude_desktop_config.json`, ouvert par ses réglages, "Développeur", "Modifier la
configuration"), puis Claude Desktop se relance :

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

Plutôt que de recopier ce texte, « Copier la configuration MCP », dans le menu de la marque du
pilotage distant, le met dans le presse-papiers, avec le chemin de l'application sur cet
ordinateur : il n'y a plus qu'à le coller.

Sous Windows, le chemin s'écrit avec des barres doublées :
`"C:\\Program Files\\Skraft\\skraft.exe"`. Dans Claude Code, une commande suffit :

```sh
claude mcp add skraft -- /Applications/Skraft.app/Contents/MacOS/skraft --mcp
```

Un autre assistant demande la même chose : comme commande, le chemin de l'application ; comme
argument, `--mcp`.

Si Skraft est ouvert, « Pilotage distant » actif, l'assistant travaille dans sa fenêtre : ce
qu'il fait se voit à mesure, s'annule comme le reste, et le journal le marque comme le pilote.
Sinon, il travaille seul sur un document à lui, sans fenêtre : pour garder son travail, lui
demander de l'enregistrer dans un fichier, à ouvrir ensuite dans Skraft. « Pilotage distant »
reste actif d'un lancement à l'autre, jusqu'à ce qu'on l'arrête.
