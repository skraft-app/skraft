# Panneauter

« Panneauter » double les faces d'une pièce de panneaux d'une épaisseur : un caisson dessiné
comme un simple volume devient ses côtés, son dessus, son dessous et son fond. Les panneaux
restent liés au volume d'origine, qui devient leur pièce source : on peut encore changer les faces
prises, l'épaisseur ou les assemblages, ou modifier la source, et les panneaux suivent.

Où : onglet « Construire », menu ▾ du groupe « Remodeler ». Pas de raccourci par défaut. Il
est aussi parmi les outils rapides, proposés après chaque création.

## Pas à pas

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Panneauter ».
   Sa punaise l'ajoute aux boutons du groupe.

   ![« Panneauter » dans le menu du groupe « Remodeler » du ruban](../images/fr/paneling-01-tool.png)

2. Cliquer la pièce à panneauter, à toute profondeur : l'outil prend une pièce, jamais un
   module. Si une pièce est déjà sélectionnée, l'outil la prend et passe à l'étape suivante. Ses arêtes s'affichent en filaire, et un point gris marque chaque
   face plane ; la face sous le pointeur se teinte de magenta.

   ![Le volume du caisson, un point sur chacune de ses faces](../images/fr/paneling-03-dots.png)

3. Cliquer les points des faces à doubler, ou glisser d'un point à l'autre : ils passent au
   magenta, et les panneaux s'affichent tels qu'ils seront. **L'ordre compte** : avec un joint
   plat, le premier panneau passe, le suivant vient en butée contre lui. Ici le dessus, le
   dessous, les deux côtés, puis le fond ; la face avant reste ouverte. Un point cliqué à
   nouveau laisse sa face.

   ![Le dessus et le dessous passent, les côtés entre eux, le fond entre les côtés](../images/fr/paneling-04-panels.png)

4. Taper l'épaisseur si besoin : `19`, puis Entrée.
5. Entrée, ou le ✓ de la barre d'étapes, panneaute.

   ![Le caisson : cinq panneaux](../images/fr/paneling-05-made.png)

Le volume est devenu un module "Panneautage#1" qui contient ses panneaux, chacun une pièce de
la « Liste des pièces » : ici le dessus et le dessous, de même forme, sont deux exemplaires
d'une même pièce, de même pour les côtés. Chaque panneau garde un corps "Panneau", en
pointillés quand on ouvre la pièce, et un repère violet, à droite de sa ligne dans le navigateur,
rappelle qu'il suit sa source ([Reconnaître un corps qui suit](bodies.md#reconnaître-un-corps-qui-suit)).

Le panneautage reste modifiable : le clic droit sur un panneau, dans le navigateur ou dans la
vue, propose « Modifier le panneautage » ou « Éditer la pièce source », sur le module aussi ; de même, une fois le panneau ouvert, un double-clic sur son corps
"Panneau". C'est aussi le chemin vers un panneau que sa source ne peut plus faire (sa face
disparue) : vide dans la vue, il garde sa ligne dans le navigateur. Le
premier reprend « Panneauter » sur la source, ses points et ses panneaux affichés : on prend ou
laisse des faces, on change l'épaisseur, la direction ou les assemblages ; un clic hors du
cadre pointillé, ou Entrée, applique les changements, Échap les abandonne, Annuler aussi (un
second Annuler défait ce qui précédait). Le second ouvre la source pour la modifier comme une pièce, avec tous les outils ; les panneaux, masqués pendant
qu'elle est ouverte, suivent, avec leurs assemblages. Étirer le module étire de même la source : pendant le geste,
la source étirée s'affiche en tirets. Étirer un panneau seul le détache d'abord, puis l'étire
comme une pièce, dans tous les sens, épaisseur comprise ; l'outil le signale sur la poignée.
« Détacher », dans le menu du clic droit sur un panneau,
le rend indépendant de sa source.

Pour revenir au volume de départ, même longtemps après : « Retirer le panneautage », dans le même
menu, sur un panneau ou sur le module.

![Le menu du clic droit sur un panneau, « Retirer le panneautage » sous « Modifier le panneautage »](../images/fr/paneling-09-remove.png)

Le volume reprend sa place, tel que sa source est maintenant. Les panneaux s'en vont, avec les
usinages qu'on leur a ajoutés, et avec eux ce qu'on en a tiré ensuite, un côté tranché par
exemple. Un panneau détaché reste ; un message le rappelle. Annuler rend le tout.

## Taper les cotes

([Taper des valeurs](values.md))

- **L'épaisseur** (« Épaisseur ») : `19`, l'épaisseur des panneaux ; `19x` aussi. Elle se tape
  à tout moment : avant de prendre la pièce, elle règle l'épaisseur des prochains panneaux ;
  la pièce prise, avant ou après les faces. Elle reste pour les panneautages suivants.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Panneauter », numérotées comme ci-dessous](../images/fr/paneling-02-options.png)

1. **« Épaisseur »** : l'épaisseur des panneaux, 18 au départ.
2. **« Direction » : « Intérieure »** : les panneaux dans le volume, son extérieur conservé.
3. **« Direction » : « Extérieure »** : les panneaux hors du volume, son intérieur conservé.
4. **« Assemblage » : « Joint plat »** : à chaque arête, le premier panneau pris passe, le
   suivant vient en butée.
5. **« Assemblage » : « Coupe d'onglet »** : à chaque arête, les deux panneaux sont coupés sur
   la bissectrice. Changer d'assemblage remet les arêtes basculées d'un clic.
6. **« Portée » : « Celui-ci »** : seul l'exemplaire panneauté change ; les autres gardent le
   volume.
7. **« Portée » : « Tous les exemplaires »** : tous les exemplaires de la pièce sont
   panneautés.
8. **« Réutiliser les pièces »** : les panneaux de forme identique sont des exemplaires d'une
   même pièce.
9. **« Pose en miroir »** : avec la précédente, les panneaux symétriques l'un de l'autre, les
   côtés en vis-à-vis d'un caisson, sont aussi une même pièce, posée en miroir.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | clic | Prendre la pièce |
| Choix de la pièce | Maj | Ajouter ou retirer une pièce de la sélection |
| Faces | clic sur un point | Prendre la face, ou la laisser si elle est prise |
| Faces | glisser sur les points | Prendre les faces dans l'ordre, ou les laisser si la première est prise |
| Faces | touche de copie | Prendre toutes les faces de forme identique, allumées au survol |
| Faces | clic sur une arête | Basculer son assemblage : joint plat ou coupe d'onglet |
| Faces | Maj sur un point | Toutes les arêtes entre cette face et les faces prises, basculées d'un clic |
| Faces | autre touche | Basculer la « Portée » |
| Faces | Tab | Passer à l'autre « Direction » |
| Faces | Entrée | Panneauter |
| Faces | Échap | Laisser les faces, revenir au choix de la pièce |
| Panneautage modifié | Entrée, clic hors du cadre | Appliquer les changements |
| Panneautage modifié | Échap | Abandonner les changements |

## Bon à savoir

- « Panneauter » prend une pièce entière : l'outil n'est pas disponible dans une pièce ouverte, dont
  on ne prend que les corps.
- « Cette pièce n'a pas de face plane à panneauter » : seules les faces planes portent un
  point ; une face courbe, un cylindre ou un arrondi, n'en a pas, mais borde ses voisines.
- « Aucune face à panneauter » : Entrée sans face prise.
- « L'épaisseur doit être positive » : une épaisseur nulle ou négative tapée.
- Un panneau que le calcul ne parvient pas à faire manque à l'aperçu et sa pastille passe au
  rouge ; survolée, elle dit « Ce panneau ne peut pas être calculé avec ces réglages ». Tant
  qu'une pastille est rouge, la validation est refusée : « Un panneau ne peut pas être calculé :
  changer l'épaisseur, l'ordre des faces ou les joints ».
- Un panneau ne sort pas de la pièce : si un chanfrein plus petit que l'épaisseur le laisserait
  dépasser, il est coupé au ras de la face suivante (direction « Intérieure »). Vers
  l'extérieur, il n'y entre pas : en face d'une paroi trop proche, il est entaillé.
- Deux panneaux sans arête commune ne se chevauchent pas, par exemple derrière un arrondi plus
  serré que l'épaisseur. En « Joint plat », le premier pris passe et le suivant bute contre lui ;
  en « Coupe d'onglet », les deux sont coupés à mi-chemin et peuvent rester une même pièce.
- « Ce panneau serait plus mince que l'épaisseur demandée : la pièce ou un autre panneau ne lui
  laisse pas la place » : sur une pastille rouge, deux panneaux de 18 dans une pièce large de 30,
  ou un panneau de 40 dans une rainure de 30, par exemple. Réduire l'épaisseur ou laisser l'une des faces.
- Une pastille rouge dès l'arrivée sur la pièce, avant tout calcul : survolée, elle dit « Cette
  face ne peut pas être panneautée : la pièce ne la distingue pas d'une autre face ». Cela
  arrive à une face coupée en deux, par une rainure par exemple : ses deux morceaux restent la
  même face pour la pièce. Cliquer la pastille ne prend pas la face.
- Un panneau détaché (« Détacher », ou un panneau étiré seul) garde sa face prise quand on
  rouvre le panneautage, mais sa pastille est creuse, barrée d'une croix, et son panneau n'est pas dessiné ; survolée,
  elle dit « Panneau détaché : cette face règle encore les joints des autres, mais son panneau
  n'est plus fait. La laisser, puis la reprendre, refait un panneau ». Valider ne le refait pas.
- Un panneau déplacé garde son décalage : le panneautage ou la pièce source ouverts depuis ce
  panneau s'affichent à la place des autres, et le volume y revient si on retire le panneautage.
- Les trous d'une face sont ignorés : son panneau est plein.
- Une face courbe qui prolonge sa voisine en douceur, un arrondi, la borde d'équerre, là où
  elle commence : un côté s'arrête au début de l'arrondi.
- Une face cintrée qui rencontre sa voisine en angle, la façade bombée d'un caisson ou le
  flanc d'une part de cylindre, la borde exactement : le chant du panneau suit la courbe, qu'elle
  soit bombée ou creuse.

  ![Un caisson à façade bombée : le dessus et le dessous suivent la façade, le chant avant des côtés sa courbe](../images/fr/paneling-06-bow.png)

- Le long d'un arrondi ou d'un cercle, le chant du panneau est exactement courbe. Il suit ses
  voisins : si le panneau passe sous les chants des côtés, son arrondi s'élargit de l'épaisseur,
  s'il bute contre eux, il se resserre, sans marche au raccord. Un arc qui rencontre un côté en
  angle garde le contour de la pièce : le dessus d'un caisson bombé, fait après ses côtés, suit
  la façade sans reculer. Le couvercle d'un cylindre est un disque affleurant.
- Les pièces sont numérotées dans l'ordre des faces prises ("Pièce#1", "Pièce#2"…), et le sont
  de nouveau quand on modifie le panneautage ou qu'un panneau prend sa propre pièce ; une pièce
  qu'on a renommée garde son nom.
- Des panneaux de même forme le restent tant que la source ne les rend pas différents ; si
  elle change, ils se séparent en pièces distinctes.

## Voir aussi

- [Trancher](slice.md) : couper une pièce en morceaux, tous liés à leur source.
- [Rogner](trim.md) : couper une pièce et n'en garder qu'un côté.
- [Étirer](stretch.md) : allonger le module et toute sa source, ou un panneau seul, détaché.
- [Le principe de modélisation](modelling.md) : les pièces et leurs corps.
