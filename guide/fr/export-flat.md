# Exporter en DXF ou en SVG

« Exporter en DXF » et « Exporter en SVG » enregistrent une pièce vue d'un côté, à plat : son contour
et ses usinages, rangés par profondeur. Les deux outils s'utilisent de la même façon ; seul le
fichier change :

- **DXF** : pour une CNC, une FAO ou un logiciel de DAO ;
- **SVG** : pour une découpe laser, une CNC portative ou un logiciel de dessin.

Où : onglet « Exporter », groupe « Pièce 2D ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Exporter en DXF » ou « Exporter en SVG ».

   ![« Exporter en DXF » et « Exporter en SVG » dans le groupe « Pièce 2D » du ruban](../images/fr/export-flat-01-tool.png)

2. Viser la face plane d'une pièce : la pièce est vue de ce côté. Le contour et les usinages se
   dessinent sur elle, chacun à sa profondeur, comme ils seront dans le fichier.

   ![Un panneau vu de dessus : son contour en bleu, ses usinages à leur profondeur, le début de leurs débords en tirets](../images/fr/export-flat-02-preview.png)

3. Cliquer : le système demande où enregistrer le fichier. Il porte le nom de la pièce et celui
   du côté, "Pièce#1 - DESSUS.dxf".

L'outil reste actif, pour un autre côté ou une autre pièce.

La bulle donne les dimensions de la pièce de ce côté et compte ses perçages, ses poches et ses
découpes. Les deux flèches montrent le zéro du fichier : la rouge son axe X, la verte son axe Y. X
suit la longueur de la pièce ; près d'une arête, il suit l'arête.

## Taper les cotes

Une valeur tapée règle le « Débord calculé ».

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options des deux outils, numérotées comme ci-dessous](../images/fr/export-flat-03-options.png)

1. **« Débord calculé »** : de combien prolonger, au-delà du bord, une rainure, une poche ou une
   découpe dessinée jusqu'au bord seulement. À 0, elle s'arrête au bord.
2. **« Origine de la pièce »** : le zéro du fichier est à l'origine de la pièce, au lieu du coin en
   bas à gauche du contour. Un SVG y porte en plus un petit triangle rouge, visible aussi sur la
   pièce : la Shaper Origin y place son origine.
3. **« Plus… »** : ouvrir la boîte « Options d'export », qui contient toutes les options, ces deux-là
   comprises.

### Toutes les options

Le DXF et le SVG ont chacun leurs réglages et leurs préréglages. En plus des options de la carte, la
boîte règle :

- **« Unité »** : celle des nombres du fichier.
- **« Profondeurs »**, pour le DXF : « À plat », tout à la même hauteur, ou « En Z », chaque contour à
  sa profondeur sous le dessus de la pièce.
- **« Tracé du contour »** : « Avant usinage », le contour suit la pièce avant qu'elle soit usinée, et
  une entaille dans son bord a son propre tracé, avec son débord ; « Pièce finie », le contour suit la
  pièce terminée, entailles comprises, comme pour une découpe laser.
- **« Calques »** : ce que le fichier contient, sur quels calques et dans quelles couleurs.

« Appliquer » garde ces réglages pour tous les documents. Pour passer d'une machine à l'autre, les
enregistrer dans le menu « Préréglages », en haut de la boîte.

### Les calques

Chaque machine et chaque logiciel attend ses propres noms de calques, parfois ses propres couleurs.
La boîte a une ligne par sorte de tracé.

![La boîte « Options d'export » d'un SVG : les réglages du fichier, puis une ligne par sorte de tracé](../images/fr/export-flat-04-layers.png)

| Tracé | Ce que c'est | Calque au départ |
|---|---|---|
| « Contour » | Le tour de la pièce | `CONTOUR` |
| « Découpe » | Ce qui traverse la pièce sans être un perçage | `DECOUPE` |
| « Perçage traversant » | Un perçage de part en part | `PERCAGE_15.0_TRAVERSANT` |
| « Perçage borgne » | Un perçage qui s'arrête dans la pièce | `PERCAGE_15.0_11.0` |
| « Poche » | Une rainure ou un autre creux à fond plat | `POCHE_11.0` |
| « Relief » | Ce qui n'a pas une seule profondeur (pentes, fraisures, arrondis), ce qui est caché ou percé dans un chant | `RELIEF` |
| « Texte » | Le nom de la pièce, en son milieu | `TEXTE` |

- **La case** : décochée, le tracé n'est pas dans le fichier, et il ne se dessine plus sur la pièce.
  « Texte » est décoché au départ.
- **« Nom du calque »** : les badges « Diamètre » et « Profondeur » y sont remplacés par ceux de
  l'usinage, un calque pour chaque valeur. Le « + » du champ en place un au curseur ; il s'efface
  comme une lettre. Sans badge, tous vont sur le même calque : `TOURILLON`.
- **« Trait »** : cliquer la pastille pour choisir la couleur, sa croix pour la retirer.
- **« Remplissage »**, pour le SVG : la couleur de l'intérieur. Certaines machines, comme la Shaper
  Origin, y lisent le type de coupe.

## Les touches

Sur Mac, l'autre touche est Cmd ; ailleurs, Alt.

| Étape | Touche | Effet |
|---|---|---|
| Visée | Tab | Activer ou désactiver « Origine de la pièce » |
| Visée | Cmd maintenue | Inverser le sens de X |
| Visée | Maj maintenue | Garder la face visée, et prendre une arête ou une ligne n'importe où pour X |

## Bon à savoir

- Dans le nom d'un calque, les accents sont retirés et les espaces deviennent `_` : certaines
  machines les refusent.
- Un DXF n'a que 255 couleurs : chaque trait prend la plus proche.
- **Un usinage dessiné donne un contour.** Trois perçages qui se chevauchent sont trois cercles.
  Pour n'en faire qu'une forme, ouvrir la pièce, sélectionner les trois et les
  [grouper](bodies.md).
- **Un usinage dessiné plus grand que la pièce garde son débord** : l'outil passe au-delà du bord,
  comme il a été dessiné. Un perçage qui déborde reste un cercle entier. Une pièce liée qui creuse sa
  place dans une autre (une étagère dans sa rainure) est arrêtée au bord, puis prolongée du
  « Débord calculé ».
- **Des tirets blancs et noirs** montrent sur la pièce où commence un débord.
- **Pour garder une entaille dans le contour**, ouvrir la pièce, sélectionner l'entaille et le brut
  qu'elle creuse, et les [grouper](bodies.md) : le groupe compte comme un brut.
- **Une poche au-dessus d'un creux plus profond** ne passe sur lui que du « Débord calculé ». À 0, elle
  le recouvre en entier.
- « Viser une face plane » : la face visée est courbe.
- « Cette pièce ne peut pas être projetée de ce côté » : viser une autre de ses faces.
- « Les faces en rouge ne sont pas lues : le contour peut être faux autour d'elles » : vérifier le
  fichier à ces endroits avant de l'usiner.
- « Le contour du brut ne peut pas être lu : celui de la pièce finie est écrit » : les entailles du
  bord sont dans le contour.
- « Une partie creusée par en dessous est cachée de ce côté » : cet usinage ne se fait pas d'en
  haut, il est sur le calque « Relief ».
- « Les perçages dans les chants ne se voient pas de ce côté » : ils sont sur le calque « Relief ».
- « Un débord entamerait la pièce : il est laissé de côté » : la poche s'arrête au bord.
- « Le débord ne peut pas être négatif » : taper 0 pour n'en avoir aucun.

## Voir aussi

- [Grouper et dégrouper](bodies.md) : réunir des usinages en un seul contour.
- [La liste des pièces](export-diagram.md) : exporter tout un
  calepinage, les pièces en place sur leurs panneaux.
- [Fichiers et documents](files.md) : exporter le modèle en 3D.
