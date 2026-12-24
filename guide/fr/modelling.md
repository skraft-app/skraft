# Le principe de modélisation

Skraft dessine des **solides** : de vrais volumes fermés, pas des surfaces assemblées. Un trou
reste rond, une pièce connaît toujours son volume et ses dimensions exactes. Cette page
présente les quelques idées sur lesquelles tout repose, en construisant une petite étagère :
deux montants, trois tablettes et une découpe au pied des montants.

Pour se repérer dans la fenêtre : [L'écran de Skraft](screen.md).

Les longueurs sont en millimètres. Une valeur se tape au clavier pendant qu'un outil est en
cours, puis Entrée : on n'a pas besoin de cliquer dans une case.

## 1. Tout ce qu'on dessine est une pièce

Dans l'onglet « Construire », groupe « Dessiner », choisir « Cuboïde ».

![« Cuboïde » dans le groupe « Dessiner » du ruban](../images/fr/shelf-01-cuboid-tool.png)

Cliquer un premier coin sur le sol, taper `18;300` puis Entrée pour la base, puis `800` et
Entrée pour la hauteur.

![Le premier montant : 18 × 300 × 800](../images/fr/shelf-02-upright.png)

Ce rectangle en volume est déjà une **pièce** : un objet à part entière, avec sa longueur, sa
largeur et son épaisseur, que la « Liste des pièces » comptera. Il n'y a pas de géométrie libre
dans Skraft : pas de traits ni de faces isolés qu'il faudrait ensuite regrouper. Chaque forme
dessinée devient une pièce, et une pièce ne se mélange jamais avec sa voisine, même si elles se
touchent.

## 2. Les copies d'une pièce restent liées

Choisir « Déplacer », dans le groupe « Manipuler ».

![« Déplacer » dans le groupe « Manipuler » du ruban](../images/fr/shelf-03-move-tool.png)

Cliquer le montant, puis son coin au sol comme point de départ. Taper une fois la touche de
copie (Option sur Mac, Ctrl ailleurs) : on déplace maintenant une copie. Taper `<582;0;0>` et
Entrée : la copie se pose 582 plus loin sur l'axe rouge.

![Deux montants, deux exemplaires de la même pièce](../images/fr/shelf-04-two-uprights.png)

Ces deux montants ne sont pas deux pièces mais **deux exemplaires de la même pièce**. Tout ce
qu'on change dans l'un se retrouve dans l'autre, et la « Liste des pièces » compte une pièce en
quantité 2. On le verra à l'étape 5.

Écrire `<dx;dy;dz>` déplace de ces distances sur les axes rouge, vert et bleu. Une simple
longueur, comme `582`, déplace dans la direction où l'on a amené la souris.

## 3. Placer les tablettes

Dessiner un « Cuboïde » à côté, sur le sol : `564;280`, puis `18`. Avec « Déplacer », le prendre
par son coin avant gauche et le poser en cliquant le coin intérieur du premier montant, au sol.
Il reste sélectionné : cliquer de nouveau ce coin, taper `<0;0;80>`, et il monte de 80.

Pour les deux autres tablettes, cliquer encore son coin, taper la touche de copie puis
`<0;0;351>` : une copie apparaît 351 plus haut. Taper alors `2x` : il y a maintenant deux copies
au même intervalle.

![Trois tablettes entre les montants](../images/fr/shelf-05-shelves.png)

Les trois tablettes sont, elles aussi, trois exemplaires d'une même pièce.

## 4. Une pièce est faite de solides qui ajoutent et qui enlèvent

On veut une découpe au pied de chaque montant, à l'avant, pour loger une plinthe. Double-cliquer
le montant de gauche : la pièce **s'ouvre**. Le reste du modèle s'estompe, le montant apparaît
en transparence et ses propres axes remplacent ceux du modèle.

Dans une pièce ouverte, ce qu'on dessine ne crée pas une nouvelle pièce : la forme devient un
**solide de la pièce**. Choisir « Cuboïde », cliquer le coin avant du montant au sol, puis le
point à 18 de large et 80 de haut sur sa face avant. La hauteur suit alors le curseur :
l'enfoncer dans le montant, puis taper `60`. Une hauteur tapée garde le sens du curseur ;
`-60` irait de l'autre côté.

Pendant le tracé, la forme apparaît déjà dans la couleur de ce qu'elle fera, dès sa base : en
rouge, la couleur des usinages, puisqu'elle enlèvera de la matière.

![Le cuboïde enfoncé dans le montant, en rouge : il enlèvera de la matière](../images/fr/shelf-08-pushing.png)

![Le montant ouvert : le cuboïde dessiné est un usinage](../images/fr/shelf-08-machining.png)

Ce cuboïde est un « Usinage » : il **enlève** de la matière. Une pièce est ainsi faite de
solides de trois sortes :

- un « Brut » ajoute de la matière : c'est le premier solide de chaque pièce ;
- un « Usinage » en enlève : une découpe, un trou, une rainure ;
- une « Intersection » ne garde que ce qui est dedans.

Dans une pièce ouverte, le choix « Solide », dans les options de l'outil, dit ce que fera la
forme dessinée : « Enlever » (le choix de départ), « Ajouter » ou « Intersecter ». Le choix
vaut pour tous les outils de dessin et reste le même d'une ouverture de pièce à l'autre. La forme en cours de tracé en prend la couleur : rouge pour « Enlever », celle
de la pièce pour « Ajouter », le bleu-vert des intersections pour « Intersecter ». La petite
forme qui suit le pointeur avant le premier clic aussi : on voit ce que fera l'outil avant de
commencer.

![« Solide » dans les options du « Cuboïde » : « Enlever » est choisi](../images/fr/shelf-06-solid.png)

Ces solides restent là, chacun avec sa forme et sa place. Un usinage se déplace, se modifie ou
se supprime après coup ; le supprimer rebouche la découpe. Peu importe l'ordre dans lequel ils
ont été dessinés : chaque usinage enlève de la matière à tous les bruts de la pièce.

Pour refermer la pièce, cliquer à côté d'elle, ou taper Échap avec « Sélectionner » : un
premier Échap lâche la sélection s'il y en a une, le suivant referme la pièce. Échap fait de même
à chaque niveau : un module où l'on est entré, une composition, un profil.

## 5. Les copies suivent

![Les deux montants ont la découpe](../images/fr/shelf-09-copies.png)

La découpe a été dessinée dans un seul montant, mais les deux l'ont : ce sont deux exemplaires
de la même pièce. C'est ce qui permet de dessiner une fois ce qui se répète.

Quand un seul exemplaire doit changer, la « Portée », dans la carte sous le ruban, le décide
pendant que la pièce est ouverte : « Tous les exemplaires » (par défaut à chaque ouverture) ou
« Celui-ci », qui en fait une pièce à part.

![« Portée » : « Celui-ci » pour ne changer que cet exemplaire](../images/fr/shelf-07-scope.png)

« Faire une pièce à part » (onglet « Composer », groupe « Composants ») sépare l'exemplaire
sélectionné à tout moment.

## Grouper les pièces en modules

Pour garder l'étagère d'un seul tenant, sélectionner ses cinq pièces et choisir « Grouper » (onglet
« Composer », groupe « Composants », raccourci G). Un **module** regroupe des
exemplaires de pièces, ou d'autres modules ; il se déplace et se copie comme une pièce, et
ses copies restent liées de la même façon. Double-cliquer un module permet d'y entrer pour
travailler sur ses pièces ; « Dégrouper » le défait.

## Points et alignements

Quand un outil attend un point, le pointeur s'accroche à ce qu'il survole, et une bulle dit à
quoi : « Extrémité » sur un sommet, « Milieu » ou « Tiers » sur une arête, « Centre » d'un
cercle ou d'un polygone régulier (pas d'un carré), « Sur l'arête », « Sur la face », et « Sur la grille » quand rien n'est survolé et que la
[grille](view.md#ce-que-la-vue-montre) est montrée. Un point passe avant une arête, une arête
avant une face.

Depuis le point de départ d'un outil, le pointeur suit aussi les axes rouge, vert et bleu : un
pointillé de la couleur de l'axe le montre, avec « Sur l'axe rouge ».

**Points suivis.** Laisser le pointeur une demi-seconde sur un sommet, un milieu ou un centre,
sans cliquer : le point est **suivi**, entouré d'un anneau violet. En s'éloignant, le pointeur
s'aligne sur lui le long des axes, « Depuis le point, sur l'axe vert » : pratique pour poser un
coin à l'aplomb d'un autre sans le toucher. Deux points restent suivis à la fois, les plus
récents ; entre eux, un petit point violet marque le « Milieu des points suivis ». Ils
disparaissent avec Échap, au changement d'outil et à chaque opération faite.

**L'arête survolée passe avant les axes.** En glissant le long d'une arête qui part du point de
départ ou d'un point suivi, le pointeur reste « Sur l'arête » : il ne saute pas sur un axe qui
passe tout près. Là où l'axe d'un point suivi croise une autre arête, le pointeur s'arrête sur
le croisement : sur l'arête, et aligné sur le point.

**Bloquer une direction.** Pendant qu'une ligne est proposée, maintenir Maj la garde : le
pointeur ne la quitte plus, même en survolant autre chose. Les flèches bloquent un axe : → le
rouge, ← le vert, ↑ le bleu ; ↓ libère.

Survoler alors un sommet, un milieu, un croisement, une arête ou un guide à l'écart de la ligne **aligne** le
point dessus. Ce qui est visé porte sa marque, un pointillé violet le relie au point, et la
bulle nomme les deux : « Sur l'axe rouge, aligné sur l'extrémité ». Une arête ou un guide en
biais n'aligne rien. Là où un guide croise la ligne, le pointeur s'arrête sur le croisement.

## Pas d'historique, mais rien n'est figé

Chaque opération s'applique tout de suite : il n'y a pas d'arbre de construction à rejouer,
comme dans certains logiciels de CAO. Ce qui reste modifiable, c'est la pièce elle-même : ses
solides, leur forme et leur place. « Annuler » revient en arrière pas à pas.

## En bref

- Tout ce qu'on dessine est une **pièce**, avec ses dimensions.
- Les copies d'une pièce sont des **exemplaires** : ils changent ensemble.
- Une pièce est faite de **solides** : des bruts qui ajoutent, des usinages qui enlèvent ; on
  l'ouvre d'un double-clic pour les modifier.
- Les **modules** regroupent des pièces, et se copient comme elles.
- Le pointeur s'accroche aux points et aux arêtes, et s'aligne sur les **points suivis** :
  ceux qu'on a survolés une demi-seconde.
