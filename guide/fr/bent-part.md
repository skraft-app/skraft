# Une pièce cintrée

Une pièce cintrée dans un panneau est comptée comme le panneau à débiter pour la faire : sa longueur,
sa largeur et son épaisseur sont celles de la feuille à plat, avant cintrage. Elle rejoint ainsi le
groupe des autres pièces de la même épaisseur, et son [calepinage](cutting-diagram.md). Une icône bleue
au bout du nom le signale ; survolée, elle rappelle la place que prend la pièce une fois cintrée.
Ses axes disent toujours laquelle est la longueur : [Réorienter](reorient.md) l'échange avec la
largeur.

![Un panneau cintré et un panneau droit, tous deux de 19 : le premier est donné à plat](../images/fr/parts-19-bent.png)

La longueur est prise au milieu de l'épaisseur, pour une pièce faite d'une seule feuille. Pour une pièce
faite de plusieurs plis collés sur un moule, indiquer son [nombre de
couches](glued-layers.md). Pour un panneau rainuré au dos, la longueur est à corriger
par une [surcote](allowance.md).

Le calepinage la marque de la même icône et la dessine à plat, avec ses découpes, et ses fichiers [DXF et
SVG](export-diagram.md) aussi :

- **En trait plein**, ce qui peut se faire dans la feuille à plat, avant le cintrage : un perçage
  d'équerre à la surface, une rainure qui suit la courbe.
- **En hachures ou en tirets**, ce qui se fait ou se reprend après le cintrage. Une fenêtre découpée tout
  droit à travers le panneau cintré n'a pas ses bords d'équerre une fois à plat : elle est dessinée au plus
  étroit, pour qu'il reste du bois à reprendre. Une rainure tout droit dans la courbe n'a pas la même
  profondeur partout, et des bouts qui ne sont pas d'équerre à la surface sont à recouper.

![Un panneau cintré et son calepinage : le perçage en trait plein, la fenêtre, la rainure et les bouts hachurés](../images/fr/parts-20-bent-shapes.png)

Gardent les dimensions de la boîte qui les contient : une pièce en bois massif, taillée dans la masse,
et un panneau que Skraft ne sait pas dérouler, comme un cône ou un tube fermé. Pour ce panneau,
l'icône le dit.
