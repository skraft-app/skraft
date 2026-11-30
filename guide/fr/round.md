# Arrondir

« Arrondir » casse les arêtes d'une pièce en quart de cercle : un plateau aux bords adoucis, un
pied aux angles arrondis.

Où : onglet « Construire », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Arrondir ».

   ![« Arrondir » dans le groupe « Remodeler » du ruban](../images/fr/round-01-tool.png)

2. Cliquer les arêtes à arrondir, ici les deux grandes arêtes du dessus d'un plateau. Un
   double-clic prend toute une suite d'arêtes qui se prolongent.
3. Taper le rayon : `6`, puis Entrée. Le résultat s'affiche avant d'être appliqué.

   ![Les deux arêtes choisies, l'arrondi en aperçu](../images/fr/round-02-edges.png)

4. Entrée applique l'arrondi.

   ![Le plateau aux arêtes arrondies](../images/fr/round-03-rounded.png)

Toutes les arêtes choisies doivent être d'une même pièce, ou d'un même corps dans une pièce
ouverte. L'arrondi reste modifiable : on le retrouve en ouvrant la pièce, où son rayon se
change, et « Choisir les arêtes » en reprend le choix.

## Taper les cotes

- **Le rayon** (« Rayon ») : `6`, à tout moment pendant le choix des arêtes
  ([Taper des valeurs](values.md)).

## Les options

![L'option d'« Arrondir »](../images/fr/round-04-options.png)

1. **« Rayon »** : le rayon des arrondis, gardé pour les suivants.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix des arêtes | clic | Ajouter une arête, ou retirer une arête déjà choisie |
| Choix des arêtes | double-clic | Prendre toute la suite d'arêtes qui se prolongent sans cassure |
| Choix des arêtes | Entrée | Appliquer l'arrondi |
| Choix des arêtes | Échap | Retirer toutes les arêtes choisies |

## Bon à savoir

- Les arêtes d'un autre corps ou d'une autre pièce ne s'ajoutent pas au choix en cours.
- « Usinage lié à Tablette : ses arêtes suivent Tablette, rompez le lien pour les modifier » :
  les arêtes d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Chanfreiner](chamfer.md) : couper l'arête en biais plutôt que l'arrondir.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
