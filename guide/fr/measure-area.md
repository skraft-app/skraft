# Mesurer une surface

« Mesurer une surface » donne l'aire d'une face, de plusieurs faces, ou de pièces entières : par
exemple, la surface à vernir.

Où : onglet « Inspecter », groupe « Mesurer ».

## Pas à pas

1. Choisir « Mesurer une surface ».

   ![« Mesurer une surface » dans le groupe « Mesurer » du ruban](../images/fr/measure-area-01-tool.png)

2. Cliquer une face : elle passe en magenta et son aire s'affiche.

   ![L'aire du dessus d'un plateau](../images/fr/measure-area-02-face.png)

3. Maj + clic sur une autre face l'ajoute : seul le total s'affiche, avec le nombre de faces.

   ![L'aire totale de deux faces](../images/fr/measure-area-03-total.png)

On peut aussi appuyer et glisser sur les faces : toutes celles que la souris survole sont prises.

La mesure reste affichée jusqu'au clic suivant, qui en commence une autre, ou jusqu'à Échap. Rien ne
s'ajoute au modèle.

### La surface de pièces entières

Choisir « Pièces » ou « Contexte » dans l'option « Sélection ». Un clic mesure alors toutes les faces
de la pièce ou du module, et un rectangle prend plusieurs pièces. Les pièces déjà sélectionnées sont
mesurées tout de suite.

## Taper les cotes

« Mesurer une surface » ne prend pas de valeur tapée.

## Les options

L'option s'affiche sous le ruban.

![L'option « Sélection » de « Mesurer une surface », numérotée comme ci-dessous](../images/fr/measure-area-04-options.png)

1. **« Sélection » : « Contexte »** : un clic mesure la pièce ou le module sous le pointeur, au niveau
   du contexte ouvert ; dans une pièce ouverte, un de ses corps.
2. **« Sélection » : « Pièces »** : un clic mesure la pièce sous le pointeur, à toute profondeur.
3. **« Sélection » : « Faces »** : un clic mesure la face sous le pointeur. C'est le réglage par
   défaut, et il ne change pas la « Sélection » des autres outils.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Toutes | Tab | Passer de « Contexte » à « Pièces », puis à « Faces » |
| Choix | Maj + clic | Ajouter à la mesure, ou retirer |
| Choix de faces | glisser | Mesurer les faces survolées ; avec Maj, les ajouter ou les retirer |
| Choix de pièces | glisser | Rectangle : vers la droite, les pièces qu'il contient ; vers la gauche, celles qu'il touche |
| Glisser | Échap | Abandonner, et revenir à la mesure d'avant |
| Mesure affichée | Échap | Effacer la mesure |

## Bon à savoir

- L'aire d'une pièce compte toutes ses faces, celles qui touchent une autre pièce aussi.
- Les pièces masquées ne comptent pas.
- En quittant l'outil, les pièces choisies avec lui ne restent pas sélectionnées.
- « Mesure en cours » : le calcul prend un peu de temps sur un grand modèle ; le résultat s'affiche dès
  qu'il est prêt.
- « La mesure a échoué » : Skraft n'a pas pu mesurer un des éléments ; aucun total partiel n'est
  donné.

## Voir aussi

- [Mesurer une longueur](measure-length.md) : une arête, ou le périmètre d'une face.
- [Mesurer un volume](measure-volume.md) : le volume et la masse d'une pièce.
- [La liste des pièces](parts.md) : les surfaces de panneau à acheter.
