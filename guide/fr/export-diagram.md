# Exporter le calepinage en DXF ou en SVG

Pour une CNC, une FAO ou une découpe laser, un calepinage de panneaux s'enregistre avec ses pièces en
place, leurs contours et leurs usinages.

1. Dans la barre de titre du calepinage, cliquer l'icône d'export (« Exporter le calepinage ») et
   choisir « DXF » ou « SVG ».

   ![Le menu de l'icône d'export : « PDF », « DXF » et « SVG »](../images/fr/parts-16-export-menu.png)

2. Choisir ce que les fichiers contiennent, sur quels calques et dans quelles couleurs. La boîte est
   celle de l'[export d'une pièce](export-flat.md#toutes-les-options), avec les réglages et les
   préréglages du format choisi.

   ![La boîte avant d'exporter le calepinage : une ligne par sorte de tracé](../images/fr/parts-17-export-layers.png)

3. Cliquer « Exporter ».

Il y a un fichier par panneau ; des panneaux identiques n'en font qu'un, avec leur nombre dans son nom :
"Panneau 01 (x2).svg". Un seul fichier s'enregistre où l'on veut ; plusieurs vont dans un nouveau
dossier, à l'endroit choisi. Dans le navigateur, ils sont réunis dans un fichier zip.

Trois lignes s'ajoutent à celles des pièces :

| Tracé | Ce que c'est | Calque au départ |
|---|---|---|
| « Panneau » | Le bord du panneau | `PANNEAU` |
| « Chutes » | Les chutes gardées | `CHUTE` |
| « Coupes » | Les traits de scie, une ligne en leur milieu | `COUPE` |

« Chutes », « Coupes » et « Texte » sont décochés au départ. Le texte d'une pièce est ici son repère,
celui du calepinage.

- **La face écrite** est celle des [formes des pièces](diagram-shapes.md). Avec « Rectangle », les
  pièces sont écrites sans leur forme ni leurs usinages.
- **« Débord calculé »** : de combien prolonger, au-delà du bord, une rainure, une poche ou une découpe
  dessinée jusqu'au bord seulement. Au plus l'espacement entre les pièces, pour ne pas entamer la
  voisine.
- **Un usinage dessiné plus loin que l'espacement** y est arrêté, pour la même raison. Seul un perçage
  reste entier.
- **Le zéro du fichier** est au coin en bas à gauche du panneau.
- **Ce qui est hachuré sur le calepinage** va sur le calque « Relief », à part de ce qui se découpe à plat.
- « Fichiers à vérifier » s'affiche quand des pièces ont des usinages sur l'autre face, un usinage
  arrêté à l'espacement, un perçage qui le dépasse, ou une forme qui n'a pas pu être lue, en tout ou en
  partie.
- Les barres ne s'exportent qu'en PDF.
