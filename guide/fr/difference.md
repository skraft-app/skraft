# Soustraire

« Soustraire » enlève une pièce d'une autre : un trou, une encoche, une mortaise. La pièce **A**
est celle qu'on modifie, la pièce **B** celle qui la modifie. Le résultat n'efface rien : B
devient un « Usinage » de A, qu'on retrouve en ouvrant la pièce, et qu'on peut encore déplacer
ou supprimer.

Où : onglet « Construire », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

Ici, un cylindre qui traverse une planche.

![Une planche et un cylindre qui la traverse](../images/fr/difference-01-parts.png)

1. Choisir « Soustraire ».

   ![« Soustraire » dans le groupe « Remodeler » du ruban](../images/fr/difference-02-tool.png)

2. Cliquer la pièce A à modifier : la planche.
3. Survoler la pièce B : elle apparaît comme l'usinage qu'elle deviendra.

   ![Le cylindre, en B, montré comme l'usinage qu'il deviendra](../images/fr/difference-03-picking.png)

4. La cliquer : la planche est percée.

   ![La planche percée](../images/fr/difference-04-drilled.png)

Le cylindre n'est plus une pièce du modèle : il est devenu un « Usinage » de la planche.

Pour plusieurs pièces A, ou plusieurs pièces B, les cliquer avec Maj, puis Entrée. La barre
d'étapes, en bas de la vue, dit où l'on en est : « Choisir les pièces A à modifier », puis
« Choisir les pièces outils B ».

## Taper les cotes

« Soustraire » ne prend pas de valeur tapée : tout se fait au clic.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Soustraire », numérotées comme ci-dessous](../images/fr/difference-05-options.png)

1. **« Portée » : « Tous les exemplaires »** : la pièce A elle-même change : tous ses
   exemplaires sont percés.
2. **« Portée » : « Celui-ci »** : seul l'exemplaire cliqué change ; il devient une pièce à
   part.
3. **« Conserver A »** : garde la pièce A telle quelle, et met le résultat dans une nouvelle
   pièce.
4. **« Conserver B »** : garde les pièces B dans le modèle après l'opération ; A est creusée
   de la même façon.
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
  fait la soustraction.
- La sélection en cours ne compte pas : l'outil fait toujours choisir A, puis B.
- L'outil prend des pièces entières : il n'est pas disponible dans une pièce ouverte, dont on
  ne prend que les corps.

## Voir aussi

- [Unir](union.md), [Intersecter](intersection.md) : les autres opérations entre pièces.
- [Empreindre](imprint.md) : creuser une forme qui suit la pièce qui l'a faite.
- [Le principe de modélisation](modelling.md) : bruts, usinages, intersections.
