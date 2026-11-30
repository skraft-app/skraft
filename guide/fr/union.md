# Unir

« Unir » fait une seule pièce de plusieurs : deux planches assemblées en L, un pied et sa
semelle. La pièce **A** est celle qu'on garde, la pièce **B** celle qui s'y ajoute. Le résultat
n'efface rien : B devient un brut de A, qu'on retrouve en ouvrant la pièce, et qu'on peut encore
déplacer ou supprimer.

Où : onglet « Construire », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

Ici, deux planches qui se croisent en L.

![Deux planches qui se croisent](../images/fr/union-01-boards.png)

1. Choisir « Unir ».

   ![« Unir » dans le groupe « Remodeler » du ruban](../images/fr/union-02-tool.png)

2. Cliquer la pièce A, puis la pièce B : les deux ne font plus qu'une.

   ![Une seule pièce en L](../images/fr/union-03-joined.png)

La pièce obtenue est faite de deux bruts : on peut encore les déplacer un à un en l'ouvrant.

Pour plusieurs pièces A, ou plusieurs pièces B, les cliquer avec Maj, puis Entrée. La barre
d'étapes, en bas de la vue, dit où l'on en est : « Choisir la pièce A à modifier », puis
« Choisir les pièces outils B ».

## Taper les cotes

« Unir » ne prend pas de valeur tapée : tout se fait au clic.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options d'« Unir », numérotées comme ci-dessous](../images/fr/union-04-options.png)

1. **« Portée » : « Tous les exemplaires »** : la pièce A elle-même change, et tous ses
   exemplaires avec elle.
2. **« Portée » : « Celui-ci »** : seul l'exemplaire cliqué change ; il devient une pièce à
   part.
3. **« Conserver A »** : garde la pièce A telle quelle, et met le résultat dans une nouvelle
   pièce.
4. **« Conserver B »** : garde les pièces B après l'opération.
5. **« Supprimer les inutilisées »** : supprime les pièces B qui n'ont plus d'exemplaire après
   l'opération, même nommées.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Pièce A, pièces B | Maj + clic | Ajouter ou retirer une pièce |
| Pièce A, pièces B | Entrée | Valider les pièces choisies avec Maj |
| Toutes | Tab | Passer à l'autre « Portée » |
| Toutes | Échap | Revenir d'une étape |

## Bon à savoir

- « Valider (Entrée) pour passer à la sélection de B » : plusieurs pièces A sont choisies ;
  Entrée passe aux pièces B.
- « Valider (Entrée) pour appliquer l'opération » : plusieurs pièces B sont choisies ; Entrée
  fait l'union.
- La sélection en cours ne compte pas : l'outil fait toujours choisir A, puis B.

## Voir aussi

- [Soustraire](difference.md), [Intersecter](intersection.md) : les autres opérations entre
  pièces.
- [Le principe de modélisation](modelling.md) : bruts, usinages, intersections.
