# Chanfreiner

« Chanfreiner » coupe les arêtes d'une pièce en biais, la même distance sur chaque face, comme
une fraise à chanfreiner : les bouts d'un plateau, le bord d'une tablette. Il se manie comme
« Arrondir ».

Où : onglet « Construire », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Chanfreiner ».

   ![« Chanfreiner » dans le groupe « Remodeler » du ruban](../images/fr/chamfer-01-tool.png)

2. Cliquer les arêtes à chanfreiner. Un clic prend aussi les arêtes qui prolongent celle
   cliquée sans cassure.
3. Taper la distance : `10`, puis Entrée. Le résultat s'affiche avant d'être appliqué.
4. Entrée applique le chanfrein.

   ![Le plateau aux bouts chanfreinés](../images/fr/chamfer-02-chamfered.png)

Les arêtes qu'un clic prendrait s'allument au survol. Pour n'en prendre qu'une, ou n'en
retirer qu'une, garder Maj enfoncée en cliquant.

Toutes les arêtes choisies doivent être d'une même pièce, ou d'un même corps dans une pièce
ouverte. Le chanfrein reste modifiable : on le retrouve en ouvrant la pièce, où sa distance se
change dans les infos sur l'entité, et « Modifier » en reprend le choix des arêtes. Un
double-clic sur lui propose aussi « Modifier le chanfrein », ou « Éditer le corps » pour
atteindre ce qu'il chanfreine. Pendant la modification, un clic hors du cadre
pointillé, ou Entrée, applique les changements et referme le chanfrein ; Échap les abandonne.

Pour revenir aux arêtes vives : pièce ouverte, faire un clic droit sur le chanfrein et choisir
« Retirer le chanfrein ». Le corps retrouve sa forme d'avant, dans tous ses exemplaires de la
pièce.

## Taper les cotes

- **La distance** (« Distance ») : `10`, ce que le chanfrein retire de chaque face de l'arête, à
  tout moment pendant le choix des arêtes ([Taper des valeurs](values.md)).

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Chanfreiner », numérotées comme ci-dessous](../images/fr/chamfer-03-options.png)

1. **« Distance »** : la distance des chanfreins, la même sur les deux faces : un chanfrein à
   45° entre deux faces d'équerre. Son `×` remet 2 mm.
2. **« Portée » : « Tous les exemplaires »** : l'outil chanfreine la pièce elle-même, et tous ses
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
| Choix des arêtes | Entrée | Appliquer le chanfrein |
| Choix des arêtes | Échap | Retirer toutes les arêtes choisies |
| Chanfrein modifié | Entrée, clic hors du cadre | Appliquer les changements |
| Chanfrein modifié | Échap | Abandonner les changements |

## Bon à savoir

- Les arêtes d'un autre corps ou d'une autre pièce ne s'ajoutent pas au choix en cours.
- « Usinage lié à Tablette : ses arêtes suivent Tablette, rompez le lien pour les modifier » :
  les arêtes d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Arrondir](round.md) : arrondir l'arête plutôt que la couper.
- [Chanfrein](dim-chamfer.md) : coter un chanfrein sur une feuille.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
