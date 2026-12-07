# Arrondir

« Arrondir » casse les arêtes d'une pièce en quart de cercle, ou d'une courbe plus douce : un
plateau aux bords adoucis, un pied aux angles arrondis.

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
ouverte. L'arrondi reste modifiable : on le retrouve en ouvrant la pièce, où son profil et son
rayon se changent, et « Choisir les arêtes » en reprend le choix.

## Taper les cotes

- **Le rayon** (« Rayon ») : `6`, à tout moment pendant le choix des arêtes
  ([Taper des valeurs](values.md)).

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options d'« Arrondir », numérotées comme ci-dessous](../images/fr/round-04-options.png)

1. **« Profil » : « Circulaire »** : un arc de cercle tangent aux deux faces.
2. **« Profil » : « Continu »** : une courbe sans cassure de courbure avec les faces : plus plate
   près d'elles, plus serrée au milieu, elle adoucit l'arête au toucher et ne montre pas de
   reflet marqué à la jonction. Elle part des mêmes points sur les faces qu'un arrondi
   circulaire du même rayon et retire autant de matière.
3. **« Rayon »** : le rayon des arrondis.

Tab passe d'un profil à l'autre.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix des arêtes | clic | Ajouter une arête, ou retirer une arête déjà choisie |
| Choix des arêtes | double-clic | Prendre toute la suite d'arêtes qui se prolongent sans cassure |
| Choix des arêtes | Tab | Passer au profil suivant |
| Choix des arêtes | Entrée | Appliquer l'arrondi |
| Choix des arêtes | Échap | Retirer toutes les arêtes choisies |

## Bon à savoir

- Les arêtes d'un autre corps ou d'une autre pièce ne s'ajoutent pas au choix en cours.
- « Usinage lié à Tablette : ses arêtes suivent Tablette, rompez le lien pour les modifier » :
  les arêtes d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Chanfreiner](chamfer.md) : couper l'arête en biais plutôt que l'arrondir.
- [Coter et annoter une feuille](annotate.md) : coter le rayon d'un arrondi.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
