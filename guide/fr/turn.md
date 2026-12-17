# Tournage

Le « Tournage » dessine une pièce de révolution, comme sur un tour : un pied fuselé, un bouton,
une poignée. On trace l'axe de rotation, puis la moitié du profil d'un côté de l'axe ; la pièce
est ce profil tourné d'un tour complet.

Où : onglet « Construire », groupe « Dessiner ». Raccourci : L.

## Pas à pas

1. Choisir « Tournage ».

   ![« Tournage » dans le groupe « Dessiner » du ruban](../images/fr/turn-01-tool.png)

2. Cliquer les deux points de l'axe : ici, au sol puis 600 plus haut.
3. Cliquer le premier point du demi-profil, à côté de l'axe. Son plan est celui qui passe par
   l'axe et ce point : en vue de face, c'est le plan face à soi.
4. Cliquer les points suivants, comme pour le « Prisme », jusqu'à revenir sur l'axe, puis fermer
   le profil : clic sur un point déjà posé, double-clic ou Entrée.

   ![Le geste : l'axe, puis le demi-profil point par point jusqu'à l'axe, et Entrée](../images/fr/turn-04-gesture.png)

   ![Un pied tourné : 30 de rayon sur 350, puis fuselé jusqu'à 12](../images/fr/turn-02-leg.png)

Pendant le tracé, les coins s'arrondissent et les côtés se cintrent avec leurs poignées, le rond
et le losange, comme pour le [Prisme](prism.md).

La pièce est faite dès que le profil est fermé : pas de hauteur à donner. Un profil qui ne
touche pas l'axe donne un anneau ou un bol. Dessinée dans une pièce ouverte, elle en devient un
solide, qui ajoute ou enlève de la matière ([Le principe de modélisation](modelling.md)).

Avant le premier point du profil, sa distance à l'axe s'affiche en pointillés, avec le cercle
qu'il parcourra. Pendant le tracé, le reflet du profil de l'autre côté de l'axe s'affiche en
pointillés.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **L'axe** (« Axe ») : sa longueur, `600`, dans la direction de la souris.
- **Un côté droit** (« Longueur ») : `30`, dans la direction de la souris depuis le dernier
  point ; ou un point, `[30;0;350]` ou `<0;0;350>`.
- **Un congé** (« Congé ») et **un côté cintré** (« Flèche », ou un rayon suivi de `r`), leur
  poignée tenue : comme pour le [Prisme](prism.md).
- **Le congé**, à tout moment : `5r`.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban.

![Les options du « Tournage », numérotées comme ci-dessous](../images/fr/turn-03-options.png)

1. **« Congé »** : arrondit d'un rayon tous les coins du profil. Un coin arrondi par son rond
   garde son propre rayon.
2. **« Inversé »** : les nouveaux points s'ajoutent avant le premier au lieu d'après le dernier.
3. **« Dessiner dans »** : la pièce va dans le module de la pièce visée au premier point de
   l'axe.
4. **« Pipette »** : la pièce prend la matière de la pièce visée au premier point de l'axe.
5. **« Nommage des pièces »** : demande le nom de la pièce dès qu'elle est faite.

Le « Tournage » n'a ni « Décalage » ni « Hauteur centrée ». « Dessiner dans », « Pipette » et « Nommage des pièces » sont partagés avec les
autres formes ; dans une pièce ouverte, ils disparaissent.

## Les touches

Sur Mac, la touche de copie est Option ; ailleurs, Ctrl.

| Étape | Touche | Effet |
|---|---|---|
| Axe | → ← ↑ | Bloquer l'axe sur l'axe rouge, vert ou bleu |
| Axe, second point | Échap | Reprendre le premier point |
| Premier point du profil | Échap | Reprendre l'axe |
| Points | → ← ↑ | Bloquer le côté sur l'axe rouge, vert ou bleu ; ↓ le libère |
| Points | Maj maintenue | Garder la direction proposée |
| Points | Maj, appui bref | Poser un guide du dernier point vers le pointeur |
| Points | Option | Basculer « Inversé » (sans losange tenu) |
| Points | clic ou glisser sur un rond | Arrondir le coin |
| Points | clic ou glisser sur un losange | Cintrer le côté |
| Losange tenu | Option, appui bref | Mesurer et taper la flèche ou le rayon |
| Points | double-clic, ou Entrée sans valeur | Fermer le profil : la pièce est faite |
| Points | Échap | Lâcher la poignée tenue, sinon retirer le dernier point |

Les points du profil s'accrochent à l'axe et à son origine, et aux points déjà posés.

## Bon à savoir

- Le plan du profil passe par l'axe et le premier point. Cliqué dans le vide, ce point est pris
  à l'horizontale du début de l'axe. Un premier point posé sur l'axe laisse le plan libre
  jusqu'au premier point qui s'en écarte.
- Le profil reste d'un seul côté de l'axe : il peut le toucher, pas le traverser.
- « Le demi-profil traverse l'axe : impossible de le tourner ».
- « Il faut au moins trois points pour fermer le contour ».
- « Le contour se croise : impossible de le fermer » : deux côtés se coupent.
- « Le contour revient sur lui-même en un coin sans angle (un arc tangent à son voisin) :
  impossible de le fermer ».

## Voir aussi

- [Prisme](prism.md) : le même tracé de contour, épaissi au lieu d'être tourné.
- [Modifier un profil](profile.md) : le demi-profil se modifie après coup, comme celui d'un
  prisme.
- [Cylindre](cylinder.md) : pour une pièce ronde toute droite.
- [Le principe de modélisation](modelling.md) : pièces, solides, profils.
