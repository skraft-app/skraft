# Copier en ligne

« Copier en ligne » aligne des copies le long d'une direction, à intervalles réguliers : des
barreaux, des lattes, des étagères. Les copies d'une pièce sont des exemplaires de la même
pièce : elles changent ensemble.

Où : onglet « Construire », groupe « Manipuler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Copier en ligne ».

   ![« Copier en ligne » dans le groupe « Manipuler » du ruban](../images/fr/copy-line-01-tool.png)

2. Dans les options, choisir la « Mesure » : ce que mesure la distance tapée. Ici « Centre à
   centre », le pas entre deux copies.
3. Cliquer la pièce à copier. Si des pièces sont déjà sélectionnées, l'outil les prend.
4. Amener la souris dans la direction voulue (→ bloque l'axe rouge) : la copie suit, sa
   distance écrite.

   ![Le geste : la pièce cliquée, →, la copie qui suit la souris, 100 tapé, puis 4x](../images/fr/copy-line-05-gesture.png)

   Taper la distance : `100`, puis Entrée. Une copie se pose.
5. Taper le nombre de copies voulu : `4x`, puis Entrée. Il y en a maintenant quatre, au même
   pas. `/4` en mettrait quatre sur la distance tapée.

   ![Cinq barreaux, 100 de pas](../images/fr/copy-line-04-slats.png)

Juste après, taper une autre distance ou un autre nombre refait les copies à leur place.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **La distance** (« Distance ») : `100`, mesurée comme le dit la « Mesure ».
- **Le nombre de copies** : `4x` pour quatre copies au pas donné, `/4` pour quatre copies sur
  la distance donnée.
- **Juste après les copies** : une autre valeur les refait à leur place, depuis la même pièce,
  dans la même direction, en une seule étape à annuler : `/4` après `4x` met les quatre copies
  sur la distance. Cela vaut tant que rien d'autre n'a été fait ni sélectionné ; Échap ou une annulation y
  met fin. Les copies suivantes reprennent le nombre tapé.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Copier en ligne », numérotées comme ci-dessous](../images/fr/copy-line-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Mesure » : « Bord à bord »** : la distance va de l'arrière de l'original à l'avant de la
   dernière copie.
4. **« Mesure » : « Centre à centre »** : elle va du centre de l'original au centre de la
   dernière copie ; avec une copie, c'est le pas.
5. **« Mesure » : « Entre les pièces »** : elle mesure l'écart entre l'original et la première
   copie, jusqu'à la dernière.
6. **« Axes » : « Modèle »** : copier le long des axes du modèle.
7. **« Axes » : « Contexte »** : le long des axes du module qui contient la pièce.
8. **« Axes » : « Exemplaire »** : le long des axes de la pièce elle-même, même tournée.
9. **« Symétrie »** : une seule copie, symétrique de l'original.

## Les touches

Sur Mac, la touche de copie est Option ; ailleurs, Ctrl.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Placement | → ← ↑ | Bloquer la direction sur l'axe rouge, vert ou bleu |
| Placement | Maj + `+`, Maj + `−` | Une copie de plus, une de moins |
| Placement | Option, appui bref | Basculer « Symétrie » |
| Toutes | Tab | Passer à la « Mesure » suivante |
| Toutes | Échap | Revenir d'une étape ; au début, lâcher la sélection |
| Toutes | Entrée | Appliquer la valeur tapée |

Sans flèche, la direction suit l'axe le plus proche de la souris à l'écran, ou celui de la face
de la boîte de la pièce que la souris traverse.

## Bon à savoir

- Les copies partent du centre de la boîte de la pièce ; leurs boîtes s'affichent en
  pointillés pendant le placement.
- La souris s'arrête à la distance minimale, celle où les copies se touchent.
- « 50 est inférieure à la distance minimale de 120 » : la distance tapée ferait se chevaucher
  les copies.
- « La copie symétrique ne vaut que pour une seule copie » : la « Symétrie » ne s'applique pas
  à plusieurs copies.
- Les copies faites, la sélection est lâchée.

## Voir aussi

- [Retourner](flip.md) : retourner une pièce en miroir, sur place.
- [Copier en grille](copy-grid.md) : des copies en lignes et en colonnes.
- [Répartir](distribute.md) : des copies espacées entre deux points.
- [Déplacer](move.md) : une copie, ou une rangée, depuis un point choisi.
