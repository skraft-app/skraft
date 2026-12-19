# Répartir

« Répartir » espace régulièrement des copies entre deux points : des barreaux entre deux
poteaux, des étagères entre un fond et un dessus. La pièce elle-même prend la première place,
ses copies les suivantes.

Où : onglet « Construire », groupe « Manipuler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Répartir ».

   ![« Répartir » dans le groupe « Manipuler » du ruban](../images/fr/distribute-01-tool.png)

2. Cliquer la pièce à répartir. Si des pièces sont déjà sélectionnées, l'outil les prend.
3. Cliquer le premier point de mesure : ici la face intérieure d'un poteau.
4. Taper le nombre de pièces : `5x`.
5. Amener la souris sur la face intérieure de l'autre poteau : les cinq barreaux s'affichent
   entre les deux points, avec la distance mesurée. Cliquer pour les poser.

   ![Les cinq barreaux en aperçu, 920 entre les poteaux](../images/fr/distribute-02-preview.png)

   ![Cinq barreaux répartis entre deux poteaux](../images/fr/distribute-03-slats.png)

Juste après, taper un autre nombre, d'autres espacements ou une autre distance refait la
répartition à sa place.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **Le nombre de pièces** : `5x` pour cinq pièces en tout ; `/5` pour cinq intervalles, soit
  quatre pièces.
- **La distance** (« Distance ») : `920`, le second point le long de la ligne de mesure.
- **Des espacements** : `30;50` fixe les deux premiers écarts, le reste se répartit ;
  `;;30` fixe le dernier.
- **Juste après la répartition** : une autre valeur la refait à sa place, entre les mêmes
  points, en une seule étape à annuler : `7x` après `5x` met sept barreaux au lieu de cinq. Cela vaut tant que rien d'autre n'a été fait ni sélectionné ; Échap ou une annulation y
  met fin. La répartition suivante reprend le nombre tapé.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Répartir », numérotées comme ci-dessous](../images/fr/distribute-04-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Mesure » : « Entre les pièces »** : les intervalles sont égaux entre les pièces et les
   deux points. C'est le réglage par défaut.
4. **« Mesure » : « Centre à centre »** : les points de mesure sont les centres de la première
   et de la dernière pièce.
5. **« Axes » : « Modèle »** : répartir le long des axes du modèle.
6. **« Axes » : « Contexte »** : le long des axes du module qui contient la pièce.
7. **« Axes » : « Exemplaire »** : le long des axes de la pièce elle-même, même tournée.

## Les touches

Sur Mac, la touche de copie est Option ; ailleurs, Ctrl.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Premier point | double-clic | Répéter la dernière répartition sur cette pièce |
| Premier et second point | → ← ↑ | Bloquer la ligne de mesure sur l'axe rouge, vert ou bleu |
| Second point | Option maintenue | Aller jusqu'au prochain obstacle, sans le viser |
| Second point | Maj + `+`, Maj + `−` | Une pièce de plus, une de moins |
| Toutes | Tab | Passer à l'autre « Mesure » |
| Second point | Échap | Reprendre le premier point |
| Toutes | Entrée | Appliquer la valeur tapée |

## Bon à savoir

- Pendant la répartition, la pièce répartie s'affiche en fantôme à sa première place, ses
  copies aux suivantes.
- « /1 : il faut au moins 2 intervalles » : `/1` ne laisse aucune place à répartir.
- « Aucune répartition à répéter » : le double-clic au premier point ne trouve aucune
  répartition faite auparavant.
- La répartition faite, la sélection est lâchée.

## Voir aussi

- [Copier en ligne](copy-line.md) : des copies à pas fixe, depuis la pièce.
- [Copier en grille](copy-grid.md) : des copies en lignes et en colonnes.
