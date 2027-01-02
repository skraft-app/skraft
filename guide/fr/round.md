# Arrondir

« Arrondir » casse les arêtes d'une pièce en quart de cercle, comme une fraise à arrondir : un
plateau aux bords adoucis, un pied aux angles arrondis.

Où : onglet « Construire », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Arrondir ».

   ![« Arrondir » dans le groupe « Remodeler » du ruban](../images/fr/round-01-tool.png)

2. Cliquer les arêtes à arrondir, ici les deux grandes arêtes du dessus d'un plateau. Un
   clic prend aussi les arêtes qui prolongent celle cliquée sans cassure.
3. Taper le rayon : `6`, puis Entrée. Le résultat s'affiche avant d'être appliqué.

   ![Les deux arêtes choisies, l'arrondi en aperçu](../images/fr/round-02-edges.png)

4. Entrée applique l'arrondi.

   ![Le plateau aux arêtes arrondies](../images/fr/round-03-rounded.png)

Sur un plateau aux angles arrondis, un seul clic prend ainsi tout le contour du dessus. Les
arêtes qu'un clic prendrait s'allument au survol. Pour n'en prendre qu'une, ou n'en retirer
qu'une, garder Maj enfoncée en cliquant.

![Tout le contour s'allume au survol d'une de ses arêtes](../images/fr/round-05-tangent.png)

Toutes les arêtes choisies doivent être d'une même pièce, ou d'un même corps dans une pièce
ouverte. L'arrondi reste modifiable : on le retrouve en ouvrant la pièce, où son rayon se
change dans les infos sur l'entité, et « Modifier » en reprend le choix des arêtes. Un
double-clic sur lui propose aussi « Modifier l'arrondi », ou « Éditer le corps » pour
atteindre ce qu'il arrondit. Pendant la modification, un clic hors du cadre
pointillé, ou Entrée, applique les changements et referme l'arrondi ; Échap les abandonne.

Pour revenir aux arêtes vives : pièce ouverte, faire un clic droit sur l'arrondi et choisir
« Retirer l'arrondi ». Le corps retrouve sa forme d'avant, dans tous ses exemplaires de la pièce.

## Taper les cotes

- **Le rayon** (« Rayon ») : `6`, à tout moment pendant le choix des arêtes
  ([Taper des valeurs](values.md)).

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options d'« Arrondir », numérotées comme ci-dessous](../images/fr/round-04-options.png)

1. **« Rayon »** : le rayon des arrondis, un arc de cercle tangent aux deux faces, comme
   celui d'une fraise à arrondir. Son `×` remet 2 mm.
2. **« Portée » : « Tous les exemplaires »** : l'outil arrondit la pièce elle-même, et tous ses
   exemplaires changent ; les autres sont colorés pendant le choix des arêtes.
3. **« Portée » : « Celui-ci »** : seul l'exemplaire cliqué change ; il devient une pièce à
   part.

La « Portée » est grisée sur une pièce qui n'a qu'un exemplaire. Dans une pièce ouverte,
c'est celle de la pièce, dans la carte de gauche.

## Les touches

Sur Mac, l'autre touche est Cmd ; ailleurs, Alt.

| Étape | Touche | Effet |
|---|---|---|
| Choix des arêtes | clic | Ajouter une arête et celles qui la prolongent, ou les retirer si elles sont déjà choisies |
| Choix des arêtes | Maj + clic | Ajouter ou retirer une seule arête |
| Choix des arêtes | Cmd, appui bref | Basculer la « Portée » : « Celui-ci » |
| Choix des arêtes | Entrée | Appliquer l'arrondi |
| Choix des arêtes | Échap | Retirer toutes les arêtes choisies |
| Arrondi modifié | Entrée, clic hors du cadre | Appliquer les changements |
| Arrondi modifié | Échap | Abandonner les changements |

## Bon à savoir

- Les arêtes d'un autre corps ou d'une autre pièce ne s'ajoutent pas au choix en cours.
- « Usinage lié à Tablette : ses arêtes suivent Tablette, rompez le lien pour les modifier » :
  les arêtes d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Chanfreiner](chamfer.md) : couper l'arête en biais plutôt que l'arrondir.
- [Rayon](dim-radius.md) : coter un arrondi sur une feuille.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
