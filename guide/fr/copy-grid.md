# Copier en grille

« Copier en grille » pose les copies en lignes et en colonnes, dans un plan : des carreaux, des
cases, des pieds. Les copies d'une pièce sont des exemplaires de la même pièce : elles changent
ensemble.

Où : onglet « Construire », groupe « Manipuler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Copier en grille ».

   ![« Copier en grille » dans le groupe « Manipuler » du ruban](../images/fr/copy-grid-01-tool.png)

2. Dans les options, choisir la « Mesure » : ce que mesurent les pas tapés. Ici « Centre à
   centre », le pas entre deux copies.
3. Cliquer la pièce à copier. Si des pièces sont déjà sélectionnées, l'outil les prend.
4. Amener la souris dans la diagonale où ira la grille : la copie en diagonale suit, et les
   flèches montrent les deux directions.

   ![La copie en diagonale suit la souris](../images/fr/copy-grid-02-preview.png)

   Taper les deux pas, séparés par un point-virgule : `120;120`, puis Entrée.
5. Taper le nombre de copies par côté : `3x;2x`, puis Entrée. Trois de plus le long du premier
   côté, deux le long du second.

   ![Douze carreaux : quatre sur trois, 120 de pas](../images/fr/copy-grid-03-tiles.png)

Juste après, taper d'autres pas ou d'autres nombres refait les copies à leur place.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **Les deux distances** (« Dimensions ») : `120;120`, mesurées comme le dit la « Mesure ».
- **Le nombre de copies par côté** : `3x;2x` au pas donné, `/3;/2` sur les distances données,
  ou un mélange, `3x;/4`. Une place vide vaut une copie ; `3x=` en met trois de chaque côté.
- **Juste après les copies** : d'autres pas ou d'autres nombres les refont à leur place, depuis
  la même pièce, en une seule étape à annuler : `2x=` après `3x;2x` en met deux de chaque côté. Cela vaut tant que rien d'autre n'a été fait ni sélectionné ; Échap ou une annulation y
  met fin. Les copies suivantes reprennent le nombre tapé.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Copier en grille », numérotées comme ci-dessous](../images/fr/copy-grid-04-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Mesure » : « Bord à bord »** : chaque distance va de l'arrière de l'original à l'avant
   de la dernière copie.
4. **« Mesure » : « Centre à centre »** : du centre de l'original au centre de la dernière
   copie ; avec une copie par côté, c'est le pas.
5. **« Mesure » : « Entre les pièces »** : l'écart entre l'original et la première copie,
   jusqu'à la dernière.
6. **« Axes » : « Modèle »** : copier le long des axes du modèle.
7. **« Axes » : « Contexte »** : le long des axes du module qui contient la pièce.
8. **« Axes » : « Exemplaire »** : le long des axes de la pièce elle-même, même tournée.
9. **« Symétrie »** : une copie par côté, symétriques de l'original.

## Les touches

Sur Mac, la touche de copie est Option ; ailleurs, Ctrl.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Placement | → ← ↑ | La grille dans le plan perpendiculaire à l'axe rouge, vert ou bleu |
| Placement | Maj + `+`, Maj + `−` | Une copie de plus, une de moins, de chaque côté |
| Placement | Option, appui bref | Basculer « Symétrie » |
| Toutes | Tab | Passer à la « Mesure » suivante |
| Toutes | Échap | Revenir d'une étape ; au début, lâcher la sélection |
| Toutes | Entrée | Appliquer la valeur tapée |

Sans flèche, la grille est à plat, dans le plan perpendiculaire à l'axe bleu.

## Bon à savoir

- Les copies partent du centre de la boîte de la pièce ; les boîtes des quatre coins de la
  grille s'affichent en pointillés pendant le placement.
- La souris s'arrête à la distance minimale, celle où les copies se touchent.
- « 50 est inférieure à la distance minimale de 120 » : la distance tapée ferait se chevaucher
  les copies.
- « La copie symétrique ne vaut que pour une seule copie » : la « Symétrie » ne s'applique
  qu'avec une copie par côté.
- Les copies faites, la sélection est lâchée.

## Voir aussi

- [Copier en ligne](copy-line.md) : des copies dans une seule direction.
- [Répartir](distribute.md) : des copies espacées entre deux points.
