# Les groupes

Les pièces se rangent par matière et par dimension standard, comme on les achète : celles de 18
d'un panneau ensemble, celles de 22 à part. Chaque groupe a son propre tableau, bordé à gauche de
la couleur de sa catégorie. Son titre donne la matière et sa dimension (CP Bouleau / 18). Ses
colonnes sont celles de sa catégorie : l'épaisseur d'un panneau et la
section d'un profilé sont dans le titre, un profilé n'a que sa longueur, un article acheté que sa
quantité. Ils se suivent dans l'ordre du [tri](sort-parts.md#trier) ; les pièces sans matériau, puis les
articles à acheter, viennent à la fin.

En tête de liste, le « Récapitulatif » reprend chaque groupe sur une ligne : son nombre de pièces
et ce qu'il faut acheter, la surface d'un panneau, le volume d'un bois massif, la longueur d'un
profilé, surcotes comprises. Quand ses matières ont un [prix ou une masse
volumique](materials.md), il donne aussi la masse et le coût de chaque groupe, et leur total.
Chaque ligne est bordée de la couleur de sa catégorie, comme son tableau, et commence par
l'icône du type de sa matière, dans sa colonne, puis par sa couleur ;
le titre de chaque tableau les reprend après son œil. Un clic sur la ligne, ou
sur sa flèche, amène à son tableau, qui s'éclaire un instant pour qu'on le repère ; un groupe
masqué est d'abord montré de nouveau. Le crayon, sur la ligne ou dans la barre du calepinage,
ouvre la [boîte de la matière](materials.md) pour en changer les formats, les surcotes ou les
prix sans quitter la liste. L'œil, à côté du crayon ou au début du titre du tableau, masque le
groupe ; il n'en reste que le titre, grisé, et un second clic le montre de nouveau. L'œil au
début du titre du « Récapitulatif » le masque de même.

La dimension standard vient de la [catégorie de la matière](materials.md) : l'épaisseur d'un
panneau, la section d'un profilé, l'épaisseur brute d'un bois massif (la plus petite qui couvre la
pièce et sa surcote). Une pièce dont la dimension n'est pas dans la liste forme son propre groupe,
sa dimension en orange suivie d'un triangle dans le « Récapitulatif ». Son titre écrit la dimension en couleur
d'alerte, suivie d'« Épaisseur non standard » ou de « Section non standard » : le « + » au bout
de cette alerte ajoute la dimension aux standards de la matière.

![Le dessus, de 25, hors standard : le « + » l'ajoute aux épaisseurs du panneau](../images/fr/parts-05-groups.png)

Un triangle orange au bout du nom d'une pièce signale une épaisseur plus grande que sa largeur :
ses axes sont sans doute à reprendre avec [Réorienter](reorient.md), dans le groupe « Remodeler »
du ruban : le tableau suit aussitôt ses nouvelles dimensions.
