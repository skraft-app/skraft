# Prisme régulier

Le « Prisme régulier » dessine une pièce dont la base est un polygone régulier : un pied
hexagonal, un poteau octogonal, une cale triangulaire. On place le centre de sa base, on
clique un sommet ou le milieu d'un côté, puis on donne sa hauteur. Le nombre de côtés est une
option : 6 au départ.

Où : onglet « Construire », groupe « Dessiner », entre « Cylindre » et « Prisme ». Pas de
raccourci.

## Pas à pas

1. Choisir « Prisme régulier ».

   ![« Prisme régulier » dans le groupe « Dessiner » du ruban](../images/fr/regular-prism-01-tool.png)

2. Cliquer le centre de la base, sur le sol ou sur une face.
3. Cliquer un sommet : le polygone tourne avec la souris. Ou taper le rayon, du centre au
   sommet ; avec la hauteur d'un coup, séparés par un point-virgule : `30;450`, puis Entrée,
   pour un pied de table basse hexagonal de 60 d'un sommet à l'autre et 450 de haut.
4. Sinon, monter la souris pour la hauteur et cliquer, ou la taper.

   ![Le geste : le centre cliqué, l'hexagone qui suit la souris, puis 30;450 tapé](../images/fr/regular-prism-03-gesture.png)

   ![Un pied hexagonal de 450 de haut](../images/fr/regular-prism-04-leg.png)

Le prisme régulier est une pièce comme les autres : sa longueur est sa hauteur, sa largeur et
son épaisseur celles de sa base. Son contour reste modifiable après coup, en ouvrant la pièce
([Modifier un profil](profile.md)) ; déplacer un sommet le rend irrégulier. Dessiné dans une
pièce ouverte, il en devient un solide, qui ajoute ou enlève de la matière
([Le principe de modélisation](modelling.md)).

### Mesurer sur plats

Un pied ou un écrou hexagonal se mesure souvent d'un côté à l'autre, « sur plats ». Avec
« Point » sur « Milieu », le point cliqué est le milieu d'un côté ; avec « Mesure » sur
« Diamètre », la longueur tapée va d'un côté au côté opposé. Ici, un poteau octogonal de 80 sur
plats, ses arêtes arrondies d'un « Congé » de 4 : `8s`, `4r`, puis le centre et `80;300`.

![Le pied hexagonal et, à côté, un poteau octogonal de 80 sur plats, ses arêtes arrondies](../images/fr/regular-prism-05-flats.png)

### Mesurer par le côté

Avec « Mesure » sur « Côté », la longueur tapée est celle d'un côté : le polygone se construit
autour. Pendant le geste, le côté mesuré s'affiche en gras, avec sa longueur. « Point » ne fait
alors que tourner le polygone : un sommet, ou le milieu d'un côté, sous la souris. Ici, un
plateau à sept côtés de 200 et 18 d'épaisseur : `7s`, puis le centre et `200;18`.

![Le plateau à sept côtés pendant le geste : le côté mesuré en gras, sa longueur affichée](../images/fr/regular-prism-06-side.png)

### Dessiner depuis un côté

Avec « Base » sur « Côté », les deux premiers clics sont les bouts d'un côté, puis un troisième
dit de quel côté du segment construire le polygone : sur l'arête d'une pièce, cliquer ses deux
sommets y pose le polygone. Après le premier bout, le pointeur suit les axes rouge, vert et bleu
qui en partent, comme pour le premier côté d'un « Prisme » ; les flèches bloquent la direction.
On peut aussi taper la longueur du côté, `200`, ou la longueur et la hauteur d'un coup,
`200;18` : le polygone se pose alors du côté où il recouvre la face, sinon à gauche du segment.
« Mesure » et « Point » ne servent pas ici : elles restent grisées dans la barre. Ici, un
plateau à sept côtés sur le bord avant d'une planche.

![Le geste : les deux bouts du côté sur le bord de la planche, le polygone qui suit la souris, puis la hauteur](../images/fr/regular-prism-07-from-side.png)

Dans la mise en plan, le centre d'un prisme régulier se cote comme un sommet : du centre à un
coin, la « Cote » donne son rayon ([Coter et annoter une feuille](annotate.md#les-cotes)).

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **La base** : `30`. Ce qu'elle mesure dépend de la « Mesure » et du « Point », que la case
  des « Mesures » rappelle : « Rayon », « Diamètre », « Au plat », « Sur plats » ou « Côté ».
- **La base et la hauteur d'un coup** : `30;450`. Le prisme est fait aussitôt.
- **La hauteur** (« Hauteur ») : `450`.
- **Le nombre de côtés**, à tout moment : `8s`, de 3 à 999.
- **Le congé**, à tout moment : `4r`.
- **Le décalage**, à tout moment : `3x`.
- **Depuis un coin** : les distances du centre au coin, `20` le long d'une arête, `20;30` sur
  une face.
- **Juste après le prisme** : une autre hauteur, `400`, le refait à sa place ; `35;400` refait
  sa base et sa hauteur. Il garde le nom qu'on vient de lui donner, et une seule étape est à
  annuler.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban. Toutes, sauf « Depuis un coin », se
gardent d'une fois sur l'autre.

![Les options du « Prisme régulier », numérotées comme ci-dessous](../images/fr/regular-prism-02-options.png)

1. **« Côtés »** : le nombre de côtés du polygone, de 3 à 999.
2. **« Décalage »** : écarte les côtés de cette longueur, ou les rapproche si elle est
   négative. Le polygone tracé reste en pointillés, celui qui est fait apparaît en trait plein.
3. **« Congé »** : arrondit tous les sommets de ce rayon.
4. **« Mesure » : « Rayon »** : la longueur de la base se mesure du centre au point cliqué.
5. **« Mesure » : « Diamètre »** : le double, en passant par le centre : d'un sommet à l'autre,
   ou d'un côté à l'autre.
6. **« Mesure » : « Côté »** : la longueur d'un côté.
7. **« Point » : « Sommet »** : le point cliqué est un sommet.
8. **« Point » : « Milieu »** : le point cliqué est le milieu d'un côté.
9. **« Base » : « Centre »** : le premier clic est le centre de la base.
10. **« Base » : « Côté »** : les deux premiers clics sont les bouts d'un côté, puis on choisit
    de quel côté construire ; « Mesure » et « Point » sont alors grisées.
11. **« Hauteur centrée »** : le prisme s'étend autant de part et d'autre de la base ; la hauteur
   tapée est la hauteur entière.
12. **« Depuis un coin »** : le centre (ou le premier bout du côté) se mesure depuis le coin le
    plus proche du pointeur : on tape ses distances à ce coin.
13. **« Dessiner dans »** : le prisme va dans le module de la pièce visée au premier clic.
14. **« Pipette »** : le prisme prend la matière de la pièce visée au premier clic.
15. **« Nommage des pièces »** : demande le nom du prisme dès qu'il est fait.

« Décalage », « Hauteur centrée », « Dessiner dans », « Pipette » et « Nommage des pièces » sont
partagés avec les autres formes qui les ont ([Cylindre](cylinder.md)). Dans une pièce ouverte,
les trois derniers disparaissent.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Centre | → ← ↑ | Dessiner perpendiculairement à l'axe rouge, vert ou bleu (↑ : à plat) |
| Centre | ↓ | Dessiner dans le plan de la face visée |
| Centre | Option maintenue | Le centre au centre de la face visée |
| Centre | Option maintenue, puis Maj | Le disque de la face visée donne la base : son bord passe par les sommets, ou par le milieu des côtés |
| Centre | Cmd | Basculer « Depuis un coin » |
| Second bout du côté | → ← ↑ | Bloquer la direction du côté sur l'axe rouge, vert ou bleu (↓ : la libérer) |
| Bord | double-clic | Reprendre la dernière hauteur : le prisme est fait |
| Hauteur | Maj maintenue | Reprendre la dernière hauteur |
| Hauteur | Option maintenue | Monter jusqu'à la première face rencontrée |
| Hauteur | Option, appui bref | Basculer « Hauteur centrée » |
| Toutes | Tab | Passer à la « Mesure » suivante : « Rayon », « Diamètre », « Côté » ; avec « Base » sur « Côté », revenir à « Centre » |
| Toutes | Échap | Revenir d'une étape |
| Toutes | Entrée | Appliquer la valeur tapée |

Le point du bord s'accroche aux axes rouge, vert et bleu qui passent par le centre : il
s'affiche alors en pointillés dans la couleur de l'axe, et le polygone a un sommet, ou le milieu
d'un côté, sur cet axe. La hauteur s'accroche à celle d'un point ou d'une face parallèle visés.

## Bon à savoir

- Les axes de la pièce suivent ceux du dessin : un hexagone dessiné un sommet sur l'axe rouge a
  sa largeur d'un sommet à l'autre, le long de cet axe.
- « Prisme vide : une dimension est nulle » : la base ou la hauteur vaut zéro ; rien n'est
  fait.
- « Rayon nul » : la longueur tapée pour la base vaut zéro.
- « Le décalage ne laisse rien de la forme » : un « Décalage » négatif qui rapproche les côtés
  jusqu'au centre.
- « Congé trop grand : moins que la distance du centre au plat » : un congé aussi grand ne
  laisserait plus de côté ; l'étape reste là, pour le réduire.

## Voir aussi

- [Cylindre](cylinder.md) : le même geste, pour une pièce ronde.
- [Prisme](prism.md) : un contour libre, tracé point par point.
- [Modifier un profil](profile.md) : déplacer les sommets et les côtés, arrondir après coup.
- [Taper des valeurs](values.md) : unités, calculs, listes.
