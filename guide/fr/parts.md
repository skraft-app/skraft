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
- « Qté » : combien de fois elle est posée dans le modèle, les pièces masquées non comptées. Pour une
  pièce [en plusieurs couches](glued-layers.md), le nombre de morceaux à débiter ;
- « Longueur », « Largeur », « Épaisseur » : ses dimensions, le long de ses axes rouge, vert et
  bleu ;
- « Débit » et « Capable », au-dessus des dimensions, dès qu'une pièce du groupe a une
  [surcote](allowance.md) : « Débit », ce qu'il faut couper, surcote comprise ;
  « Capable », les dimensions de la pièce finie. Une dimension de débit est en gras quand elle diffère de
  celle de la pièce.

Ce qu'on indique dans la « Provenance » d'une pièce ou d'un module, dans [sa
boîte](edit-part.md) ou dans les « Infos sur l'entité », change ce qui est compté :

- « Fabriqué » : la pièce est une ligne ; un module fabriqué n'en est pas une, ses pièces le
  sont ;
- « Acheté » : une seule ligne, dans « Articles à acheter », sans détailler ce qu'il contient (une
  coulisse de tiroir est un article) ; une pièce achetée y va aussi, hors du groupe de sa
  matière et de ses calepinages ;
- « Existant » : aucune ligne (un mur, un appareil déjà là).

Une pièce posée en miroir, par la « Symétrie » de [Copier en ligne](copy-line.md) ou par
[Retourner](flip.md), est une autre pièce : le côté gauche d'un caisson n'est pas son côté
droit dès qu'il est rainuré ou plaqué d'un seul chant. Ses exemplaires en miroir forment leur
propre ligne, avec leur propre repère, sous le même nom ; une icône bleue au bout du nom le
signale. Une pièce dont l'image en miroir est la même, cochée « Symétrique » dans [sa
boîte](edit-part.md), garde une seule ligne. Il en va de même d'un article acheté.

![Un côté de caisson et sa copie en miroir : deux lignes, la seconde marquée](../images/fr/parts-09-mirrored.png)

## La liste d'une sélection

Ce qui est sélectionné dans la vue limite la liste à ses pièces : leurs lignes, leurs quantités,
leurs groupes et leurs calepinages ne comptent que les exemplaires sélectionnés. Une ligne le
rappelle en tête de liste. Rien de sélectionné, la liste compte tout le modèle.

![Les trois tablettes sélectionnées dans la vue : la liste ne compte qu'elles](../images/fr/parts-04-selection.png)

Dans l'autre sens, passer le pointeur sur une ligne marque dans la vue tous les exemplaires de
cette pièce, avec une flèche blanche le long de leur longueur.

## Chercher une pièce

Le champ de recherche, en haut de la liste, ne garde que les pièces dont le nom ou la matière
contient chaque mot tapé, sans tenir compte des majuscules ni des accents : "chene mont" garde
les montants en chêne. Comme une sélection, la recherche vaut pour toute la liste : le
« Récapitulatif », les totaux, l'impression et les calepinages ne comptent que ces pièces. Une
ligne le rappelle en tête de liste. Échap ou la croix au bout du champ l'effacent.

Avec une sélection ou une recherche, chaque pièce garde son repère, celui qu'elle a dans la liste
de tout le modèle : ses calepinages portent les mêmes repères que la liste complète.

!["Pièce#2" cherchée : la liste ne garde qu'elle, avec son repère B](../images/fr/parts-11-search.png)

## Voir aussi

- [Les groupes](parts-groups.md) : par matière et par dimension, avec le « Récapitulatif ».
- [L'orientation des pièces](parts-orientation.md) : choisir ce qui est la longueur.
- [Modifier une pièce](edit-part.md) : son nom, sa matière, sa provenance.
- [Calepiner un groupe](cutting-diagram.md) : débiter un groupe dans des panneaux ou des barres.
- [Mettre en plan](lay-out.md) : une feuille avec ses vues et ses cotes.
