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
« Copier une commande de test » ou de « Copier la configuration MCP », d'ouvrir le « Journal »
ou d'« Arrêter le pilotage distant ». Dans le journal, ce que le pilote a fait est marqué comme
tel.

Un assistant d'IA s'y branche une fois pour toutes, puis modélise dans Skraft :
[Connecter un assistant d'IA](ai-assistant.md).
