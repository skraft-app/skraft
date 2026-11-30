# Boîte

La « Boîte » dessine une pièce rectangulaire : une planche, un panneau, un pied. On trace sa
base sur le sol ou sur une face, puis on lui donne sa hauteur.

Où : onglet « Construire », groupe « Dessiner ». Raccourci : R.

## Pas à pas

1. Choisir « Boîte ».

   ![« Boîte » dans le groupe « Dessiner » du ruban](../images/fr/shelf-01-box-tool.png)

2. Cliquer le premier coin de la base. La base se pose sur la face visée, ou sur le sol quand
   aucune face n'est sous le pointeur.
3. Cliquer le coin opposé, ou taper ses deux longueurs : `600;400`, puis Entrée.
4. Monter la souris pour la hauteur et cliquer, ou taper la hauteur : `18`, puis Entrée.

![Une boîte de 600 × 400 × 18](../images/fr/box-01-made.png)

La boîte est une pièce : elle apparaît dans la « Liste des pièces » avec sa longueur, sa
largeur et son épaisseur. Dessinée dans une pièce ouverte, elle n'est pas une nouvelle pièce
mais un solide de celle-ci, qui ajoute ou enlève de la matière ([Le principe de
modélisation](modelling.md)).

On peut aussi tirer au lieu de cliquer : appuyer au premier coin, glisser, relâcher au coin
opposé.

## Taper les cotes

Les valeurs se tapent sans cliquer nulle part : elles s'écrivent dans les « Mesures », en bas à
droite, et Entrée les applique.

- **La base** (« Dimensions ») : `600;400` ; `600=` pour un carré ; `;400` garde la longueur
  en cours et change la largeur.
- **La base et la hauteur d'un coup** : `600;400;18`, ou `50==` pour un cube. La boîte est
  faite aussitôt.
- **La hauteur** (« Hauteur ») : `18`.
- **Le décalage**, à tout moment : `3x` (voir « Décalage » plus bas).
- **Le congé**, à tout moment : `5r` (voir « Congé » plus bas).
- **Depuis un coin** : les distances au coin, `20` le long d'une arête, `20;30` sur une face.

Une valeur tapée garde le sens du geste : la base s'étend du côté où va la souris. On peut
taper un calcul : `600-2*18`, ou `@/2` pour la moitié de la valeur en cours. Les unités, les
calculs et les listes : [Taper des valeurs](values.md).

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban : les deux premières sont des champs,
les autres des boutons à icône, allumés quand l'option est active. Toutes, sauf « Depuis un
coin », se gardent d'une fois sur l'autre.

![Les options de la « Boîte », numérotées comme ci-dessous](../images/fr/box-02-options.png)

1. **« Décalage »** : décale le contour de la base, pas la hauteur. Positif, la base grandit de
   cette longueur de chaque côté ; négatif, elle rétrécit. Les longueurs affichées et tapées
   restent celles du contour tracé, en pointillés, et la boîte faite apparaît en trait plein.
2. **« Congé »** : arrondit les quatre coins de la base d'un rayon, après le décalage.
3. **« Centré »** : le premier clic est le centre de la base, et non un coin ; les longueurs
   tapées sont alors les longueurs entières.
4. **« Hauteur centrée »** : la boîte s'étend autant de part et d'autre de la base ; la hauteur
   tapée est la hauteur entière.
5. **« Depuis un coin »** : le premier point se mesure depuis le coin le plus proche du pointeur :
   on tape ses distances à ce coin.
6. **« Dessiner dans »** : la boîte va dans l'assemblage de la pièce visée au premier clic.
7. **« Pipette »** : la boîte prend la matière de la pièce visée au premier clic ; le bouton
   prend la couleur de cette matière.
8. **« Nommage des pièces »** : demande le nom de la boîte dès qu'elle est faite. Sinon, la
   notification de la pièce créée offre « Renommer ».

« Décalage », « Hauteur centrée », « Dessiner dans », « Pipette » et « Nommage des pièces » sont
partagés avec les autres formes qui les ont : réglés dans l'une, ils le sont dans les autres.
Dans une pièce ouverte, les trois derniers disparaissent : ce qu'on dessine y est un solide de
la pièce, pas une nouvelle pièce.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Premier coin | → ← ↑ | Dessiner perpendiculairement à l'axe rouge, vert ou bleu (↑ : à plat) |
| Premier coin | ↓ | Dessiner dans le plan de la face visée |
| Premier coin | Option maintenue | Le premier point au centre de la face visée |
| Premier coin | Option maintenue, puis Maj | Toute la face visée devient la base |
| Premier coin | Cmd | Basculer « Depuis un coin » |
| Coin opposé | flèches | Bloquer le plan de la base |
| Coin opposé | Option | Basculer « Centré » |
| Coin opposé | double-clic | Reprendre la dernière hauteur : la boîte est faite |
| Hauteur | Maj maintenue | Reprendre la dernière hauteur |
| Hauteur | Option maintenue | Monter jusqu'à la première face rencontrée |
| Hauteur | Option, appui bref | Basculer « Hauteur centrée » |
| Toutes | Échap | Revenir d'une étape |
| Toutes | Entrée | Appliquer la valeur tapée |

Le coin opposé s'accroche au carré quand il en passe près. La hauteur s'accroche à celle d'un
point ou d'une face parallèle visés.

## Bon à savoir

- La base suit ce que vise le pointeur : le premier clic sur une face la pose sur cette face ;
  sur une arête inclinée, ses côtés suivent l'arête ; un coin opposé pris à la verticale du
  premier dresse la base debout.
- « Boîte vide : une dimension est nulle » : une longueur ou la hauteur vaut zéro ; rien n'est
  fait.
- « Base vide : choisir un coin opposé » : le coin opposé est le premier coin.
- « Base vide : deux longueurs sont nécessaires » : une seule longueur a été tapée pour la base.
- « Congé trop grand : au plus la moitié du petit côté de la base faite » : réduire le
  « Congé ».
- « Le décalage ne laisse rien de la forme » : un « Décalage » négatif plus grand que la
  demi-largeur de la base.

## Voir aussi

- [Dessiner un cylindre](cylinder.md), [Dessiner un prisme](prism.md) : les autres formes,
  avec les mêmes options partagées.
- [Le principe de modélisation](modelling.md) : pièces, solides, copies.
- [Étirer](stretch.md) : changer après coup la longueur d'une boîte.
