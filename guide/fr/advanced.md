# Pour aller plus loin

Trois commandes de la [« Palette de commandes »](palette.md) servent à comprendre ce que fait Skraft : pour
signaler un problème, mesurer une lenteur, ou laisser un programme piloter l'application.

## Les statistiques de rendu

« Statistiques de rendu » affiche, dans un coin de la vue, ce que coûte son dessin : le nombre
d'images par seconde, le temps de chaque image, les triangles et les traits dessinés. Utile pour
dire, en signalant une lenteur, où elle se trouve. La même commande les cache.

La première ligne nomme la carte graphique employée : un ordinateur peut en avoir deux. Dans un
navigateur, elle n'est pas connue et la ligne manque.

« Instances » compte les pièces dessinées dans l'image, « Hors champ » celles laissées de côté
parce qu'elles sont hors de la vue : en zoomant sur une partie du modèle, la première baisse, la
seconde monte. « Pièces affinées » compte les pièces vues de près, dessinées avec des facettes
plus fines, et le palier le plus fin employé (de 1 à 4).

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

Sa marque, dans la barre de titre à gauche des « Préférences », est grise tant qu'il est
arrêté ; un clic ouvre son menu : « Activer le pilotage distant », « Copier la configuration
MCP » ou la page « Connecter un assistant d'IA ». Actif, la marque est verte et clignote à
chaque requête ; son menu propose alors, dans cet ordre, d'« Arrêter le pilotage distant », puis
d'« Ouvrir la console de pilotage » ou d'« Ouvrir le journal », enfin de « Copier une commande de
test » ou de « Copier la configuration MCP ». Il se règle aussi dans les
« Préférences », onglet « Général » : « Pilotage distant » et « Port du pilotage distant ». Dans le journal, ce que le pilote a fait est marqué comme
tel.

Un assistant d'IA s'y branche une fois pour toutes, puis modélise dans Skraft :
[Connecter un assistant d'IA](ai-assistant.md).

### La console de pilotage

« Ouvrir la console de pilotage » ouvre, dans le navigateur, la « Console de pilotage » : de quoi essayer à
la main ce qu'un programme peut demander à Skraft, sans rien écrire ni installer.

- À gauche, les « Méthodes » du pilotage, rangées en arbre selon ce sur quoi elles agissent :
  `model`, puis ses composants (`.components`), leurs corps (`.bodies`)… Chacune y est nommée par
  son verbe (`list`, `edit`…), et dit si elle ne fait que lire (« lecture ») ou si elle change
  quelque chose (« modifie »). Le champ « Filtrer » cherche dans leur nom complet.
- Au centre, la méthode choisie : ce qu'elle fait, puis ses paramètres dans un « Formulaire »
  (un point se saisit en trois nombres, une liste s'allonge avec « Ajouter »), ou en « JSON »
  pour qui préfère l'écrire. « Envoyer » (⌘ Entrée, ou Ctrl Entrée) l'exécute dans Skraft,
  comme si un programme l'avait demandé : ce qu'elle fait se voit dans la fenêtre et s'annule
  comme le reste.
- Dessous, la « Réponse » de Skraft, dépliable ; pour `app.screenshot`, l'image de la vue.
- L'« Historique » garde les derniers appels : un clic en recharge un, ses paramètres compris.

Par exemple, `tool.input` avec les entrées `tool` → `cuboid`, deux `click` aux points
`0, 0, 0` et `600, 400, 0`, puis `vcb` → `18` dessine un panneau de 600 × 400 × 18 mm.

La console ne marche que tant que le pilotage distant est actif, et seulement ouverte depuis ce
menu : l'adresse qu'il ouvre contient la clé que Skraft change à chaque démarrage. Si Skraft a
été relancé, la console le dit ; il suffit de la rouvrir depuis le menu.
