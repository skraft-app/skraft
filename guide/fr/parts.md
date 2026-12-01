# La liste des pièces

L'espace de travail « Liste des pièces » compte les pièces du modèle : ce qui est posé, en quelle
matière, de quelles dimensions, en combien d'exemplaires. C'est le premier pas vers une liste de
débit.

1. Le premier bouton du ruban, qui porte le nom de l'espace de travail, ouvre leur liste :
   choisir « Liste des pièces ».

   ![« Liste des pièces » dans le menu des espaces de travail](../images/fr/parts-01-switch.png)

2. Le tableau s'affiche à gauche, la vue 3D à droite. On fait glisser leur séparation pour
   donner plus de place à l'un ou à l'autre ; un double-clic la remet au milieu.

   ![Une petite étagère : deux montants, trois tablettes, un dessus](../images/fr/parts-02-list.png)

## Ce que compte le tableau

Une ligne par pièce, quel que soit le nombre de ses copies : les deux montants d'une étagère sont
une seule ligne, avec 2 dans la colonne « Qté ». Les colonnes :

- « Nom » : le nom de la pièce ;
- « Matériau » : sa matière, ou « Aucun » ;
- « Longueur », « Largeur », « Épaisseur » : ses dimensions, le long de ses axes rouge, vert et
  bleu ;
- « Qté » : combien de fois elle est posée dans le modèle, les pièces masquées comprises.

Ce qu'on indique dans la « Provenance » d'une pièce ou d'un assemblage, dans les « Infos sur
l'entité », change ce qui est compté :

- « Fabriqué » : la pièce est une ligne ; un assemblage fabriqué n'en est pas une, ses pièces le
  sont ;
- « Acheté » : une seule ligne, sans détailler ce qu'il contient (une coulisse de tiroir est un
  article) ;
- « Existant » : aucune ligne (un mur, un appareil déjà là).

## Les groupes

Les lignes se rangent par matière et par dimension standard, comme on les achète : les pièces de
18 d'un panneau ensemble, celles de 22 à part. L'en-tête d'un groupe donne la matière et sa
dimension (CP Bouleau · 18), ce qu'il faut acheter (la surface d'un panneau, le volume d'un
bois massif, la longueur d'un profilé) et le nombre de pièces. Un clic sur l'en-tête replie ou
déplie le groupe. Les articles achetés, puis les pièces sans matière, viennent à la fin.

La dimension standard vient de la [catégorie de la matière](materials.md) : l'épaisseur d'un
panneau, la section d'un profilé, l'épaisseur brute d'un bois massif (la plus petite qui couvre la
pièce et sa surcote). Une pièce dont la dimension n'est pas dans la liste forme son propre groupe,
marqué d'un triangle : le bouton « Ajouter » ajoute cette dimension aux standards de la matière.

![Le dessus, de 25, hors standard : « Ajouter » l'ajoute aux épaisseurs du panneau](../images/fr/parts-05-groups.png)

Un triangle devant le nom d'une pièce signale une épaisseur plus grande que sa largeur : ses axes
sont sans doute à reprendre avec [Réorienter](reorient.md).

## Trier

Un clic sur le titre d'une colonne trie les lignes de chaque groupe par elle, un second clic dans
l'autre sens. Une petite flèche à côté du titre dit lequel. Les noms et les matières se rangent de A à Z, les
nombres du plus grand au plus petit.

![Trié par quantité : les tablettes en tête](../images/fr/parts-03-sorted.png)

## Retrouver une pièce dans le modèle

Un clic sur une ligne sélectionne toutes les copies de cette pièce dans la vue. Dans l'autre sens,
une pièce sélectionnée dans la vue allume sa ligne.

![La ligne des tablettes cliquée : les trois tablettes sélectionnées](../images/fr/parts-04-selected.png)
