# Peindre

« Peindre » pose sur les pièces la matière choisie dans le panneau « Matières » : le matériau
dont une pièce est faite, le revêtement collé sur une face, ou une finition.

Où : onglet « Construire », groupe « Apparence ». Raccourci : B.

## Pas à pas

1. Dans le panneau « Matières », choisir la matière : un clic sur sa vignette
   ([Les matières](materials.md)).

   ![La matière choisie dans le panneau « Matières »](../images/fr/paint-02-material.png)

2. Choisir « Peindre ».

   ![« Peindre » dans le groupe « Apparence » du ruban](../images/fr/paint-03-tool.png)

3. Cliquer les pièces à peindre.

   ![Le plateau peint](../images/fr/paint-04-painted.png)

Ce qu'un clic peint dépend de l'onglet de la matière :

- un « Matériau » va sur la pièce entière : la pièce cliquée, toutes les pièces d'un module
  cliqué, ou toute la sélection si la pièce cliquée en fait partie ;
- un « Revêtement » va sur la face cliquée, sur tous les exemplaires de sa pièce ;
- une « Finition » va sur l'une ou l'autre : l'option « Sélection » propose alors « Faces » en
  plus de « Contexte » et « Pièces ».

Choisir « Aucune » dans le panneau, puis cliquer une pièce, lui retire sa matière.

## Taper les cotes

« Peindre » ne prend pas de valeur tapée : tout se fait au clic.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Peindre », numérotées comme ci-dessous](../images/fr/paint-05-options.png)

1. **« Sélection » : « Contexte »** : un clic peint la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic peint la pièce sous le pointeur, à toute
   profondeur.
3. **« Portée » : « Tous les exemplaires »** : la pièce elle-même prend la matière, et tous ses
   exemplaires avec elle ; survolée, une pièce copiée affiche leur nombre.
4. **« Portée » : « Celui-ci »** : seuls les exemplaires peints changent ; ils deviennent une
   pièce à part.

Avec une « Finition », « Sélection » a un troisième choix, « Faces » : un clic peint la face sous le
pointeur.
La « Portée » est grisée sur une pièce qui n'a qu'un exemplaire, et quand on peint des faces :
une face se peint sur tous les exemplaires de sa pièce.

## Les touches

Sur Mac, l'autre touche est Cmd ; ailleurs, Alt.

| Étape | Touche | Effet |
|---|---|---|
| Peindre | Cmd maintenue | Prélever : un clic prend la matière sous le pointeur ; relâcher revient à « Peindre » |
| Peindre | glisser | Rectangle : vers la droite, les pièces qu'il contient ; vers la gauche, celles qu'il touche |
| Peindre, avec une « Finition » | Tab | Passer de « Contexte » à « Pièces », puis à « Faces » |
| Peindre, avec une autre matière | Tab | Passer à l'autre choix de la « Portée », ou de la « Sélection » si elle est grisée |

## Bon à savoir

- La matière d'une pièce est celle que lit la « Liste des pièces » ; une matière peinte sur une
  face ne la change pas.
- Hors de l'élément ouvert, un clic ne peint rien : « Hors de l'élément en cours d'édition ».

## Voir aussi

- [Les matières](materials.md) : créer et régler les matières.
- [Prélever](sample.md) : peindre avec la matière d'une pièce.
