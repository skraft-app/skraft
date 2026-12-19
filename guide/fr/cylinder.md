# Cylindre

Le « Cylindre » dessine une pièce ronde : un pied, une cheville, un tourillon. On place le
centre de sa base, puis on donne son rayon et sa hauteur.

Où : onglet « Construire », groupe « Dessiner ». Raccourci : C.

## Pas à pas

1. Choisir « Cylindre ».

   ![« Cylindre » dans le groupe « Dessiner » du ruban](../images/fr/cylinder-01-tool.png)

2. Cliquer le centre de la base, sur le sol ou sur une face.
3. Cliquer le bord pour le rayon, ou le taper. On peut taper le rayon et la hauteur d'un coup,
   séparés par un point-virgule : `20;700`, puis Entrée, pour un pied de 40 de diamètre et
   700 de haut.
4. Sinon, monter la souris pour la hauteur et cliquer, ou la taper.

   ![Le geste : le centre cliqué, la base qui suit la souris, puis 20;700 tapé](../images/fr/cylinder-04-gesture.png)

   ![Un pied de 40 de diamètre et 700 de haut](../images/fr/cylinder-02-leg.png)

Comme le « Cuboïde », le cylindre est une pièce, dont la longueur est la plus grande mesure : un
pied a pour longueur sa hauteur, et pour largeur et épaisseur son diamètre ; un disque plus
large que haut, comme une assise, a pour longueur et largeur son diamètre, et pour épaisseur sa
hauteur. Dessiné dans une pièce ouverte, il en devient un solide, qui ajoute ou
enlève de la matière ([Le principe de modélisation](modelling.md)).

On peut aussi tirer au lieu de cliquer : appuyer au centre, glisser, relâcher au bord.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **La base** (« Rayon », ou « Diamètre » selon la « Mesure ») : `20`.
- **La base et la hauteur d'un coup** : `20;700`. Le cylindre est fait aussitôt.
- **La hauteur** (« Hauteur ») : `700`.
- **Le décalage**, à tout moment : `3x`.
- **Depuis un coin** : les distances du centre au coin, `20` le long d'une arête, `20;30` sur
  une face.
- **Juste après le cylindre** : une autre hauteur, `500`, le refait à sa place ; `25;500` refait
  son rayon (ou son diamètre) et sa hauteur. Il garde le nom qu'on vient de lui donner, et une
  seule étape est à annuler.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban. Toutes, sauf « Depuis un coin », se
gardent d'une fois sur l'autre.

![Les options du « Cylindre », numérotées comme ci-dessous](../images/fr/cylinder-03-options.png)

1. **« Décalage »** : agrandit le rayon de cette longueur, ou le réduit si elle est négative.
   Le cercle tracé reste en pointillés, le cylindre fait apparaît en trait plein.
2. **« Mesure » : « Rayon »** : la longueur de la base se mesure du centre au bord.
3. **« Mesure » : « Diamètre »** : on clique toujours le centre puis le bord, mais la longueur
   affichée va d'un bord à l'autre, en passant par le centre, et ce qu'on tape est le
   diamètre.
4. **« Hauteur centrée »** : le cylindre s'étend autant de part et d'autre de la base ; la
   hauteur tapée est la hauteur entière.
5. **« Depuis un coin »** : le centre se mesure depuis le coin le plus proche du pointeur : on
   tape ses distances à ce coin.
6. **« Dessiner dans »** : le cylindre va dans le module de la pièce visée au premier clic.
7. **« Pipette »** : le cylindre prend la matière de la pièce visée au premier clic.
8. **« Nommage des pièces »** : demande le nom du cylindre dès qu'il est fait.

« Décalage », « Hauteur centrée », « Dessiner dans », « Pipette » et « Nommage des pièces » sont
partagés avec les autres formes qui les ont ([Cuboïde](cuboid.md)). Dans une pièce ouverte,
les trois derniers disparaissent.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Centre | → ← ↑ | Dessiner perpendiculairement à l'axe rouge, vert ou bleu (↑ : à plat) |
| Centre | ↓ | Dessiner dans le plan de la face visée |
| Centre | Option maintenue | Le centre au centre de la face visée |
| Centre | Option maintenue, puis Maj | Le disque de la face visée devient la base |
| Centre | Cmd | Basculer « Depuis un coin » |
| Bord | double-clic | Reprendre la dernière hauteur : le cylindre est fait |
| Hauteur | Maj maintenue | Reprendre la dernière hauteur |
| Hauteur | Option maintenue | Monter jusqu'à la première face rencontrée |
| Hauteur | Option, appui bref | Basculer « Hauteur centrée » |
| Toutes | Tab | Passer du « Rayon » au « Diamètre », et retour |
| Toutes | Échap | Revenir d'une étape |
| Toutes | Entrée | Appliquer la valeur tapée |

Le rayon s'accroche aux axes rouge, vert et bleu qui passent par le centre : il s'affiche alors
en pointillés dans la couleur de l'axe. La hauteur s'accroche à celle d'un point ou d'une face
parallèle visés.

## Bon à savoir

- La base se pose sur la face visée par le centre, ou sur le sol ; elle garde ce plan pendant
  qu'on donne le rayon.
- « Cylindre vide : une dimension est nulle » : le rayon ou la hauteur vaut zéro ; rien n'est
  fait.
- « Rayon nul » : le rayon donné vaut zéro.
- « Le décalage ne laisse rien de la forme » : un « Décalage » négatif plus grand que le rayon.

## Voir aussi

- [Cuboïde](cuboid.md), [Prisme](prism.md) : les autres formes, avec les mêmes options
  partagées.
- [Prisme régulier](regular-prism.md) : le même geste, pour une pièce hexagonale, octogonale
  ou à n'importe quel nombre de côtés.
- [Tournage](turn.md) : pour un pied fuselé ou mouluré plutôt que droit.
- [Taper des valeurs](values.md) : unités, calculs, listes.
