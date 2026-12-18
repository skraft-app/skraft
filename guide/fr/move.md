# Déplacer

« Déplacer » déplace une pièce ou un module d'un point à un autre, ou en pose une copie.
Copié, il peut aussi en aligner une rangée d'un coup.

Où : onglet « Construire », groupe « Manipuler ». Raccourci : M.

## Pas à pas

1. Choisir « Déplacer ».

   ![« Déplacer » dans le groupe « Manipuler » du ruban](../images/fr/move-01-tool.png)

2. Cliquer la pièce à déplacer. Si des pièces sont déjà sélectionnées, l'outil les prend et
   cette étape est sautée.
3. Cliquer le point de départ : un coin, le milieu d'une arête, un point d'une face.
4. Cliquer la destination, ou taper la distance : `200`, puis Entrée. La pièce suit la souris,
   et la distance s'affiche.

   ![La planche suit la souris le long de l'axe vert](../images/fr/move-03-moving.png)

La pièce reste sélectionnée : un nouveau clic est un nouveau point de départ, pour la déplacer
encore. Échap la lâche, et l'outil attend une autre pièce.

Juste après, une autre distance tapée refait le déplacement à sa place, dans la même
direction : `300` après `200`, et la pièce est à 300 de son départ, en une seule étape à
annuler. Cela vaut tant qu'aucune autre pièce n'est sélectionnée et qu'aucun nouveau point de
départ n'est cliqué.

Pour copier au lieu de déplacer, taper la touche de copie (Option sur Mac, Ctrl ailleurs) avant
la destination. Juste après, `4x` aligne quatre copies au même pas, et `/4` en met quatre sur
la distance donnée. Les copies d'une pièce sont des exemplaires de la même pièce : elles
changent ensemble ([Le principe de modélisation](modelling.md)).

![Une planche copiée à 150 de pas, puis `4x` : cinq planches](../images/fr/move-04-row.png)

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **La distance** (« Distance ») : `200`, dans la direction de la souris.
- **Un point** : `[0;200;0]` dans les axes du contexte, `<0;200;0>` depuis le point de départ.
- **Après un déplacement** (« Distance ») : une autre distance refait le déplacement.
- **Après une copie** : une autre distance refait la copie, `4x` en fait quatre au même pas,
  `/4` quatre copies sur la distance.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban.

![Les options de « Déplacer », numérotées comme ci-dessous](../images/fr/move-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur, sans entrer dans ses modules.
3. **« Copier »** : copier au lieu de déplacer. La touche de copie la bascule.

## Les touches

Sur Mac, la touche de copie est Option ; ailleurs, Ctrl.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Toutes | Tab | Passer de « Contexte » à « Pièces », et retour |
| Point de départ | → ← ↑ | Bloquer le déplacement sur l'axe rouge, vert ou bleu |
| Point de départ, destination | Option | Basculer « Copier » |
| Destination | Maj maintenue | Garder la direction proposée |
| Toutes | Échap | Revenir d'une étape ; au départ, lâcher la sélection |
| Toutes | Entrée | Appliquer la valeur tapée |

On peut aussi tirer : appuyer au point de départ, glisser, relâcher à la destination.

## Bon à savoir

- Déplacée, la pièce reste sélectionnée pour enchaîner ; copiée, la sélection est lâchée.
- Une pièce copiée en plusieurs exemplaires change partout : pour en faire une pièce à part,
  « Rendre unique ».
- Dans une pièce ouverte, « Déplacer » déplace ses solides.

## Voir aussi

- [Faire pivoter](rotate.md) : tourner au lieu de déplacer.
- [Copier en ligne](copy-line.md), [Copier en grille](copy-grid.md), [Répartir](distribute.md) :
  plusieurs copies réglées d'un coup.
- [Éditer](editing.md) : couper, copier, coller.
