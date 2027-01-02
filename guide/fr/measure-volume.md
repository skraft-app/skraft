# Mesurer un volume

« Mesurer un volume » donne le volume d'une pièce, d'un module ou de plusieurs pièces, et leur masse
quand leurs matières ont une masse volumique.

Où : onglet « Inspecter », groupe « Mesurer ».

## Pas à pas

1. Choisir « Mesurer un volume ».

   ![« Mesurer un volume » dans le groupe « Mesurer » du ruban](../images/fr/measure-volume-01-tool.png)

2. Cliquer une pièce ou un module : il passe en bleu et son volume s'affiche.

   ![Le volume d'un plateau](../images/fr/measure-volume-02-part.png)

3. Maj + clic sur une autre pièce l'ajoute : seul le total s'affiche, avec le nombre de pièces.

   ![Le volume total de deux pièces](../images/fr/measure-volume-03-total.png)

Un rectangle prend plusieurs pièces d'un coup. Les pièces déjà sélectionnées quand on choisit l'outil
sont mesurées tout de suite.

La mesure reste affichée jusqu'au clic suivant, qui en commence une autre, ou jusqu'à Échap. Rien ne
s'ajoute au modèle.

## Taper les cotes

« Mesurer un volume » ne prend pas de valeur tapée.

## Les options

L'option s'affiche sous le ruban, et se garde d'une fois sur l'autre. Elle est commune à tous les
outils qui sélectionnent.

![L'option « Sélection » de « Mesurer un volume », numérotée comme ci-dessous](../images/fr/measure-volume-04-options.png)

1. **« Sélection » : « Contexte »** : un clic mesure la pièce ou le module sous le pointeur, au niveau
   du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic mesure la pièce sous le pointeur, à toute profondeur.

Dans une pièce ouverte, l'option disparaît : un clic mesure un de ses corps.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Toutes | Tab | Passer de « Contexte » à « Pièces », et retour |
| Choix | Maj + clic | Ajouter à la mesure, ou retirer |
| Choix | glisser | Rectangle : vers la droite, les pièces qu'il contient ; vers la gauche, celles qu'il touche |
| Mesure affichée | Échap | Effacer la mesure |

## Bon à savoir

- La masse s'affiche quand toutes les pièces mesurées ont une matière avec une [masse
  volumique](materials.md).
- Les « Infos sur l'entité » donnent aussi le volume et la masse de la pièce ou du module sélectionné.
- Les pièces masquées ne comptent pas.
- En quittant l'outil, les pièces choisies avec lui ne restent pas sélectionnées.
- « Mesure en cours » : le calcul prend un peu de temps sur un grand modèle ; le résultat s'affiche dès
  qu'il est prêt.
- « La mesure a échoué » : Skraft n'a pas pu mesurer une des pièces ; aucun total partiel n'est
  donné.

## Voir aussi

- [Mesurer une surface](measure-area.md) : l'aire d'une face ou d'une pièce.
- [Les matières](materials.md) : régler la masse volumique d'une matière.
