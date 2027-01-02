# Ajouter une surcote à une pièce

Une pièce n'est pas toujours débitée à ses dimensions finies : on la coupe un peu plus grande pour la
mettre à la cote ensuite, ou on la [colle à partir de plusieurs morceaux](glued-layers.md). On la
dessine finie, et on l'indique dans sa boîte, page « Options de débit ». Le modèle ne change pas : seuls la liste et le
calepinage en tiennent compte.

![Les options de débit d'un dessus de 36 : deux couches, et 20 mm de plus en longueur](../images/fr/parts-21-cutting-options.png)

« Surcote longueur », « Surcote largeur » et, pour un bois massif, « Surcote épaisseur » s'écrivent en deux
parties qui s'additionnent :

- **« Matière »** : la surcote de toutes les pièces de cette matière. Son crayon ouvre la [boîte de la
  matière](materials.md#options-de-débit) pour la changer ;
- **« Pièce »** : ce qu'on ajoute à cette pièce seulement.

Dans la liste, une icône bleue devant la dimension de débit signale une surcote propre à la pièce ;
survolée, elle en donne le détail. Un carré plein en son centre dit que la matière en ajoute une aussi.

Seules s'affichent les dimensions qui se coupent : l'épaisseur d'un panneau et la section d'un profilé
n'ont pas de surcote.
