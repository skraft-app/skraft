# Chanfreiner

« Chanfreiner » coupe les arêtes d'une pièce en biais : les bouts d'un plateau, le bord d'une
tablette, à 45° ou à une autre pente. Il se manie comme « Arrondir ».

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
ouverte. Le chanfrein reste modifiable : on le retrouve en ouvrant la pièce, où son profil et
ses distances se changent, et « Choisir les arêtes » en reprend le choix.

### Un chanfrein plus long d'un côté

Avec le profil « Deux distances », le chanfrein retire une distance d'une face et une autre de
la seconde : 10 sur le dessus, 4 sur le chant, par exemple.

1. Dans la carte de l'outil, choisir « Deux distances », puis taper « Distance 2 » : `4`.
2. Cliquer l'arête **sur la face qui prend la distance 1** : le pointeur sur le dessus, tout près
   de l'arête.
3. Taper la distance 1 : `10`. Un trait part de l'arête le long de chaque face, de la longueur
   qu'il mesure, avec sa valeur : on voit quelle face prend quoi avant de valider. Survolée,
   une arête pas encore choisie montre déjà les traits du côté que le clic prendra.

   ![Les deux traits : 10 le long du dessus, 4 le long du chant](../images/fr/chamfer-04-sides.png)

4. Le côté n'est pas le bon : Cmd (sur Mac ; Alt ailleurs) l'inverse pour l'arête survolée, ou
   pour la dernière choisie. Entrée applique le chanfrein.

Un double-clic prend toute la suite d'arêtes qui se prolongent, du côté de l'arête cliquée. Avec
« Distance et angle », le second trait suit la pente donnée et porte l'angle.

## Taper les cotes

- **La distance** (« Distance », ou « Distance 1 » avec deux distances) : `10`, ce que le
  chanfrein retire de chaque face de l'arête, ou de la face de la distance 1, à tout moment
  pendant le choix des arêtes ([Taper des valeurs](values.md)).

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Chanfreiner », numérotées comme ci-dessous](../images/fr/chamfer-03-options.png)

1. **« Profil » : « Égal »** : la même distance sur les deux faces, un chanfrein à 45° entre
   deux faces d'équerre.
2. **« Profil » : « Deux distances »** : une distance sur chaque face ; « Distance 1 » sur la
   face cliquée près de l'arête, « Distance 2 » sur l'autre, qui s'affiche après la première.
3. **« Profil » : « Distance et angle »** : une distance sur la face cliquée près de l'arête,
   et l'« Angle » du chanfrein avec elle, qui s'affiche après la distance.
4. **« Distance »** : la distance des chanfreins.

Tab passe d'un profil à l'autre. Dans les champs, Entrée ou un clic ailleurs valide la valeur
tapée, Échap la remet.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix des arêtes | clic | Ajouter une arête, ou retirer une arête déjà choisie |
| Choix des arêtes | double-clic | Prendre toute la suite d'arêtes qui se prolongent sans cassure |
| Choix des arêtes | Cmd (Mac), Alt | Avec deux distances, ou une distance et un angle : inverser le côté de l'arête survolée, ou de la dernière choisie |
| Choix des arêtes | Tab | Passer au profil suivant |
| Choix des arêtes | Entrée | Appliquer le chanfrein |
| Choix des arêtes | Échap | Retirer toutes les arêtes choisies |

## Bon à savoir

- Les arêtes d'un autre corps ou d'une autre pièce ne s'ajoutent pas au choix en cours.
- Quand le pointeur est pile sur l'arête, ou sur une face vue par la tranche, le côté pris est
  la face tournée vers soi : Cmd ou Alt l'inverse au besoin.
- En rouvrant un chanfrein pour reprendre ses arêtes, chacune garde son côté. Seules celles
  qu'on clique à nouveau montrent leurs traits.
- « Usinage lié à Tablette : ses arêtes suivent Tablette, rompez le lien pour les modifier » :
  les arêtes d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Arrondir](round.md) : arrondir l'arête plutôt que la couper.
- [Coter et annoter une feuille](annotate.md) : coter un chanfrein.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
