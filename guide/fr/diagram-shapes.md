# Les formes des pièces

Sur un panneau, chaque pièce est dessinée avec sa vraie forme : son contour, ses découpes et,
plus foncés, ses perçages et ses rainures qui ne traversent pas. Le rectangle où elle est débitée
reste visible autour, plus pâle. Sous « Affichage », dans l'onglet « Configuration » des réglages,
« Formes des pièces » choisit ce qui est dessiné :

- « Face » : la pièce vue du dessus de son épaisseur ;
- « Contre-face » : la pièce retournée, vue du dessous ;
- « Rectangle » : le rectangle de débit seul.

![Une équerre et une planche percée dessinées dans leur rectangle de débit](../images/fr/parts-15-shapes.png)

Ce qu'un outil ne peut pas creuser d'en haut à une seule profondeur est **hachuré, bordé de tirets** : une
pente, une fraisure, un arrondi, une rainure ou un perçage dans un chant. Au survol de la pièce, l'infobulle
dit ce que sont ces hachures et leurs profondeurs. Elle prévient aussi quand la pièce est « Aussi usinée sur
l'autre face, non dessinée ici » : « Contre-face » montre alors ces usinages.

Un triangle rouge dans le coin d'une pièce signale un dessin incomplet : une partie de sa forme n'a pas pu
être lue, ou des usinages sont à faire après le collage de ses
[couches](glued-layers.md). L'infobulle dit lequel des deux. Vérifier ces usinages dans
la vue 3D.

Ce choix ne change que le dessin, à l'écran, à l'impression et dans les [fichiers DXF et
SVG](export-diagram.md) : les pièces sont toujours placées
par leur rectangle. Une pièce dont la forme se calcule encore, ou ne peut pas l'être, est dessinée
par son rectangle.
