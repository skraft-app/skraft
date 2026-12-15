# Intersecter

« Intersecter » ne garde de la pièce **A** que ce qui est aussi dans la pièce **B** : un quart de
disque tiré d'une planche et d'un disque, un profil découpé dans un bloc. B devient une
intersection de A, qu'on retrouve en ouvrant la pièce, et qu'on peut encore déplacer ou
supprimer.

Où : onglet « Construire », menu ▾ du groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

Ici, une planche de 300 × 300 posée sur le quart d'un disque de 300 de rayon.

![Une planche et un disque qui se recouvrent sur un quart](../images/fr/intersection-01-parts.png)

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Intersecter ». Sa
   punaise l'ajoute aux boutons du groupe.

   ![« Intersecter » dans le menu du groupe « Remodeler » du ruban](../images/fr/intersection-02-tool.png)

2. Cliquer la pièce A, la planche, puis la pièce B, le disque : il ne reste que ce qui est
   dans les deux.

   ![Le quart de disque qui reste](../images/fr/intersection-03-quarter.png)

Pour plusieurs pièces A, ou plusieurs pièces B, les cliquer avec Maj, puis Entrée. La barre
d'étapes, en bas de la vue, dit où l'on en est : « Choisir les pièces A à modifier », puis
« Choisir les pièces outils B ».

## Taper les cotes

« Intersecter » ne prend pas de valeur tapée : tout se fait au clic.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options d'« Intersecter », numérotées comme ci-dessous](../images/fr/intersection-04-options.png)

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
  fait l'intersection.
- La sélection en cours ne compte pas : l'outil fait toujours choisir A, puis B.
- L'outil prend des pièces entières : il n'est pas disponible dans une pièce ouverte, dont on
  ne prend que les corps.

## Voir aussi

- [Unir](union.md), [Soustraire](difference.md) : les autres opérations entre pièces.
- [Le principe de modélisation](modelling.md) : bruts, usinages, intersections.
