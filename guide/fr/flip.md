# Retourner

« Retourner » retourne une pièce ou un module sur place, en miroir : son image par un plan qui
passe par son centre. Une sélection de plusieurs pièces se retourne d'un bloc, ou chacune sur
elle-même.

Où : onglet « Construire », groupe « Manipuler ».

## Pas à pas

1. Choisir « Retourner ».

   ![« Retourner » dans le groupe « Manipuler » du ruban](../images/fr/flip-01-tool.png)

2. Choisir la « Direction » : l'axe perpendiculaire au plan de symétrie. Les flèches du clavier
   la choisissent aussi : → rouge, ← vert, ↑ bleu.
3. Survoler la pièce à retourner : le plan de symétrie s'affiche, dans la couleur de l'axe. Si
   des pièces sont déjà sélectionnées, l'outil les prend : le plan passe par le centre de leur
   boîte commune.

   ![Une planche et un taquet sélectionnés : le plan rouge passe au milieu de la planche](../images/fr/flip-03-plane.png)

4. Cliquer : la pièce ou la sélection se retourne. Le taquet passe à l'autre bout de la
   planche.

   ![La planche et son taquet retournés : le taquet à l'autre bout](../images/fr/flip-04-flipped.png)

Sans sélection, un clic retourne la pièce sous le pointeur, sans la sélectionner : un nouveau
clic sur elle la remet comme avant. Avec une sélection, un clic n'importe où la retourne, puis
la lâche : l'outil attend la pièce suivante. Échap lâche la sélection sans la retourner.

## Taper les cotes

« Retourner » ne prend pas de valeur tapée : un clic retourne.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Retourner », numérotées comme ci-dessous](../images/fr/flip-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur, sans entrer dans ses modules.
3. **« Direction » : « Rouge »** : retourner le long de l'axe rouge.
4. **« Direction » : « Vert »** : retourner le long de l'axe vert.
5. **« Direction » : « Bleu »** : retourner le long de l'axe bleu.
6. **« Axes » : « Modèle »** : les axes du modèle.
7. **« Axes » : « Contexte »** : les axes du module ouvert, ou de la pièce ouverte pour ses
   corps.
8. **« Axes » : « Exemplaire »** : les axes de chaque pièce ou module. Chacun se retourne alors
   sur lui-même, par son propre centre, et la « Direction » se lit dans ses dimensions :
   « Lo » dans sa longueur, « La » dans sa largeur, « Ép » dans son épaisseur.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Toutes | → ← ↑ | « Direction » : rouge, vert, bleu |
| Toutes | Tab | « Direction » suivante |
| Toutes | Échap | Lâcher la sélection |

## Bon à savoir

- Retourner ne change que la place de la pièce, jamais sa définition : ses autres exemplaires
  ne bougent pas.
- Une pièce retournée est en miroir : la [liste des pièces](parts.md) la compte sur une ligne à
  part, sauf si elle est cochée « Symétrique ».
- Pour une copie en miroir, l'original restant en place, c'est l'option « Symétrie » de
  [Copier en ligne](copy-line.md).
- En « Exemplaire », avec plusieurs pièces, les lignes de construction sélectionnées ne bougent
  pas.

## Voir aussi

- [Copier en ligne](copy-line.md) : une copie symétrique, à côté de l'original.
- [Faire pivoter](rotate.md) : tourner au lieu de retourner.
- [Réorienter](reorient.md) : changer les axes d'une pièce sans la bouger.
