# Prisme

Le « Prisme » dessine une pièce à partir d'un contour libre, qu'on épaissit ensuite : une
équerre, un gousset, une console, un pied découpé. On trace le contour point par point, on le
ferme, puis on lui donne son épaisseur.

Où : onglet « Construire », groupe « Dessiner ». Raccourci : P.

## Pas à pas

1. Choisir « Prisme ».

   ![« Prisme » dans le groupe « Dessiner » du ruban](../images/fr/prism-01-tool.png)

2. Cliquer le premier point, puis chaque coin du contour. Une longueur se tape aussi : elle
   part dans la direction de la souris. Ici, une équerre en L de 300 sur 300, de 60 de large.

   ![Le contour en cours de tracé](../images/fr/prism-02-profile.png)

3. Fermer le contour : cliquer de nouveau un point déjà posé, double-cliquer, ou Entrée.
4. Monter la souris pour l'épaisseur et cliquer, ou la taper : `18`, puis Entrée.

   ![L'équerre faite : 18 d'épaisseur](../images/fr/prism-03-bracket.png)

Les côtés peuvent être des arcs : voir « Tracé » plus bas, ou tirer depuis le dernier point au
lieu de cliquer, ce qui dessine un arc tangent au côté précédent.

Le contour reste modifiable après coup : c'est le profil de la pièce, qu'on retrouve en
l'ouvrant. Dessiné dans une pièce ouverte, le prisme en devient un solide, qui ajoute ou enlève
de la matière ([Le principe de modélisation](modelling.md)).

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **Un côté droit** (« Longueur ») : `300`, dans la direction de la souris depuis le dernier
  point. Ou un point : `[300;0;0]` dans les axes, `<0;60;0>` depuis le dernier point.
- **Un arc tangent** (« Rayon ») : son rayon, `40` ; il tourne du côté où va la souris.
- **Un arc 2 points** : la longueur de sa corde (« Longueur »), puis la hauteur de son bombé
  (« Flèche »).
- **L'épaisseur** (« Hauteur ») : `18`.
- **Le décalage** et **le congé**, à tout moment : `3x`, `5r`.
- **Depuis un coin** : les distances du premier point au coin, `20` ou `20;30`.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban.

![Les options du « Prisme », numérotées comme ci-dessous](../images/fr/prism-04-options.png)

1. **« Décalage »** : décale le contour fait, pas l'épaisseur : positif vers l'extérieur,
   négatif vers l'intérieur. Le contour tracé reste en pointillés, le contour fait apparaît en
   trait plein.
2. **« Congé »** : arrondit d'un rayon les coins entre deux côtés droits, après le décalage. Un
   coin dont les côtés sont trop courts pour ce rayon reste vif.
3. **« Tracé » : « Ligne »** : le côté suivant est droit.
4. **« Tracé » : « Arc tangent »** : le côté suivant est un arc qui prolonge le côté précédent
   sans cassure, jusqu'au point cliqué.
5. **« Tracé » : « Arc 2 points »** : le côté suivant est un arc libre : cliquer son extrémité,
   puis son bombé. Il s'accroche au demi-cercle quand il en passe près.
6. **« Inversé »** : les nouveaux points s'ajoutent avant le premier au lieu d'après le
   dernier : le contour peut grandir par ses deux bouts.
7. **« Hauteur centrée »** : l'épaisseur s'étend autant de part et d'autre du contour.
8. **« Depuis un coin »** : le premier point se mesure depuis le coin le plus proche du
   pointeur.
9. **« Dessiner dans »** : le prisme va dans l'assemblage de la pièce visée au premier clic.
10. **« Pipette »** : le prisme prend la matière de la pièce visée au premier clic.
11. **« Nommage des pièces »** : demande le nom du prisme dès qu'il est fait.

Chaque contour commence en « Ligne » : le « Tracé » ne se garde pas. Les autres options se
gardent d'une fois sur l'autre, sauf « Depuis un coin ». « Décalage », « Hauteur centrée »,
« Dessiner dans », « Pipette » et « Nommage des pièces » sont partagés avec les autres formes
([Cuboïde](cuboid.md)) ; dans une pièce ouverte, les trois derniers disparaissent.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Premier point | → ← ↑ | Dessiner perpendiculairement à l'axe rouge, vert ou bleu (↑ : à plat) |
| Premier point | ↓ | Dessiner dans le plan de la face visée |
| Premier point | Option maintenue | Le premier point au centre de la face visée |
| Premier point | Option maintenue, puis Maj | Le contour de la face visée devient celui du prisme |
| Premier point | Cmd | Basculer « Depuis un coin » |
| Points | → ← ↑ | Bloquer le côté sur l'axe rouge, vert ou bleu ; ↓ le libère |
| Points | Maj maintenue | Garder la direction proposée |
| Points | Maj, appui bref | Poser un guide du dernier point vers le pointeur |
| Points | Option | Basculer « Inversé » |
| Points | Tab | Passer au « Tracé » suivant |
| Points | tirer depuis le dernier point | Un arc tangent, posé au relâcher |
| Points | double-clic, ou Entrée sans valeur | Fermer le contour |
| Points | Échap | Abandonner l'arc en cours, sinon retirer le dernier point |
| Hauteur | Maj maintenue, double-clic | Reprendre la dernière épaisseur |
| Hauteur | Option maintenue | Monter jusqu'à la première face rencontrée |
| Hauteur | Option, appui bref | Basculer « Hauteur centrée » |
| Hauteur | Échap | Revenir aux points, tous gardés |

À partir de trois points, le pointeur s'accroche à un point déjà posé quand il en passe près,
et un clic dessus ferme le contour. Il s'aligne aussi sur les points posés, le long des axes.

## Bon à savoir

- Le plan du contour se décide avec les premiers points : celui de la face visée, du sol, ou
  le plan vertical qui passe par les deux premiers ; à partir de trois points, il est fixé.
  Une flèche au premier point le fixe d'emblée.
- « Il faut au moins trois points pour fermer le contour ».
- « Le contour se croise : impossible de le fermer » : deux côtés se coupent.
- « Un arc tangent ne peut pas repartir en arrière » : son extrémité est droit derrière le
  côté précédent.
- « Cette face a des bords ni droits ni en arc (ellipse, courbe libre) : pas prise en charge » :
  la face prise entière (Option puis Maj) a un bord courbe qui n'est pas un arc de cercle.
- « Prisme vide : hauteur nulle » : l'épaisseur vaut zéro.
- « Le décalage ne laisse rien de la forme » : un « Décalage » négatif plus grand que la
  demi-largeur du contour.
- « Le décalage ferait se croiser le contour » : le « Décalage » fermerait une encoche ou
  pincerait un étranglement ; un contour ne peut pas devenir deux morceaux.

## Voir aussi

- [Cuboïde](cuboid.md), [Cylindre](cylinder.md) : les formes simples.
- [Tournage](turn.md) : un contour tourné autour d'un axe plutôt qu'épaissi.
- [Le principe de modélisation](modelling.md) : pièces, solides, profils.
