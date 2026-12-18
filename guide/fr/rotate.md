# Faire pivoter

« Faire pivoter » tourne une pièce ou un module autour d'un axe, d'un angle cliqué ou tapé,
ou en pose une copie tournée. Copié, il peut aussi en disposer plusieurs en cercle.

Où : onglet « Construire », groupe « Manipuler ». Raccourci : Q.

## Pas à pas

1. Choisir « Faire pivoter ».

   ![« Faire pivoter » dans le groupe « Manipuler » du ruban](../images/fr/rotate-01-tool.png)

2. Cliquer la pièce à faire pivoter. Si des pièces sont déjà sélectionnées, l'outil les prend.
3. Cliquer le centre de rotation. Le rapporteur se pose sur la face visée ; les flèches
   choisissent son axe : → ← ↑ pour les axes rouge, vert et bleu. Ici, ↑ pour tourner à plat.

   ![Le rapporteur au coin de la planche : la planche tourne avec la souris](../images/fr/rotate-02-protractor.png)

4. Cliquer l'origine de l'angle : un point dans la direction d'où l'on part.
5. Cliquer l'angle, ou le taper en degrés : `90`, puis Entrée. La pièce tourne dans le sens
   où la souris a tourné. Dans le rapporteur, l'angle accroche tous les 15° ; au-delà, il suit
   les points et les arêtes visés.

   ![La planche tournée d'un quart de tour](../images/fr/rotate-03-turned.png)

Une fois la pièce prise, sa boîte s'affiche en pointillés. Ses coins se prennent comme centre.
La face de la boîte sous la souris offre son centre, l'axe perpendiculaire à la face, et quatre
poignées, des flèches courbes : un clic sur l'une va droit à l'angle, le centre au milieu de la
face et l'origine à la poignée. Une flèche du clavier qui bloque l'axe retire les poignées.

La pièce reste sélectionnée : un nouveau clic est un nouveau centre, pour la tourner encore.
Échap la lâche, et l'outil attend une autre pièce.

Juste après, un autre angle tapé refait la rotation à sa place, dans le même sens : `45` après
un quart de tour donne un huitième de tour, en une seule étape à annuler. Cela vaut tant
qu'aucune autre pièce n'est sélectionnée et qu'aucun nouveau centre n'est cliqué.

Pour tourner une copie, l'original restant en place, taper la touche de copie (Option sur Mac,
Ctrl ailleurs) avant l'angle. Juste après, `5x` en fait cinq copies au même angle, et `/6`
répartit six copies sur l'angle donné, la dernière à l'angle entier. Six chaises autour d'une
table ronde : une copie à `60`, puis `5x`.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **L'angle** (« Angle ») : `90`, en degrés, dans le sens où la souris a tourné depuis
  l'origine ; `-90` tourne dans l'autre sens. L'angle affiché suit la souris au-delà du
  demi-tour : `200°`, pas `-160°`. Avant que la souris ait tourné, le sens est l'inverse des
  aiguilles d'une montre autour de l'axe.
- **Après une rotation** (« Angle ») : un autre angle refait la rotation, dans le même sens.
- **Après une copie** : un autre angle refait la copie, `5x` en fait cinq au même angle, `/6`
  six copies sur l'angle.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban.

![Les options de « Faire pivoter », numérotées comme ci-dessous](../images/fr/rotate-04-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur, sans entrer dans ses modules.
3. **« Copier »** : tourner une copie au lieu de la pièce. La touche de copie la bascule.

## Les touches

Sur Mac, la touche de copie est Option ; ailleurs, Ctrl.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Toutes | Tab | Passer de « Contexte » à « Pièces », et retour |
| Centre | → ← ↑ | Tourner autour de l'axe rouge, vert ou bleu |
| Centre, angle | Option | Basculer « Copier » |
| Toutes | Échap | Revenir au centre ; au centre, lâcher la sélection |
| Toutes | Entrée | Appliquer la valeur tapée |

## Bon à savoir

- Sans flèche, l'axe de rotation est perpendiculaire à la face visée par le centre.
- « Cliquer à distance du centre pour l'origine de l'angle » : l'origine cliquée est sur le
  centre ; il faut un point à côté pour donner la direction de départ.
- Tournée, la pièce reste sélectionnée pour enchaîner ; copiée, la sélection est lâchée.

## Voir aussi

- [Déplacer](move.md) : déplacer au lieu de tourner.
- [Retourner](flip.md) : retourner en miroir au lieu de tourner.
- [Réorienter](reorient.md) : changer les axes d'une pièce sans la bouger.
- [Taper des valeurs](values.md) : unités, calculs, listes.
