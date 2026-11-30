# Chanfreiner

« Chanfreiner » coupe les arêtes d'une pièce en biais : les bouts d'un plateau, le bord d'une
tablette. Il se manie comme « Arrondir ».

Où : onglet « Construire », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Chanfreiner ».

   ![« Chanfreiner » dans le groupe « Remodeler » du ruban](../images/fr/chamfer-01-tool.png)

2. Cliquer les arêtes à chanfreiner. Un double-clic prend toute une suite d'arêtes qui se
   prolongent.
3. Taper la distance : `10`, puis Entrée. Le résultat s'affiche avant d'être appliqué.
4. Entrée applique le chanfrein.

   ![Le plateau aux bouts chanfreinés](../images/fr/chamfer-02-chamfered.png)

Toutes les arêtes choisies doivent être d'une même pièce, ou d'un même corps dans une pièce
ouverte. Le chanfrein reste modifiable : on le retrouve en ouvrant la pièce, où sa distance se
change, et « Choisir les arêtes » en reprend le choix.

## Taper les cotes

- **La distance** (« Distance ») : `10`, ce que le chanfrein retire de chaque face de l'arête,
  à tout moment pendant le choix des arêtes ([Taper des valeurs](values.md)).

## Les options

![L'option de « Chanfreiner »](../images/fr/chamfer-03-options.png)

1. **« Distance »** : la distance des chanfreins, gardée pour les suivants.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix des arêtes | clic | Ajouter une arête, ou retirer une arête déjà choisie |
| Choix des arêtes | double-clic | Prendre toute la suite d'arêtes qui se prolongent sans cassure |
| Choix des arêtes | Entrée | Appliquer le chanfrein |
| Choix des arêtes | Échap | Retirer toutes les arêtes choisies |

## Bon à savoir

- Les arêtes d'un autre corps ou d'une autre pièce ne s'ajoutent pas au choix en cours.
- « Usinage lié à Tablette : ses arêtes suivent Tablette, rompez le lien pour les modifier » :
  les arêtes d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Arrondir](round.md) : arrondir l'arête plutôt que la couper.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
