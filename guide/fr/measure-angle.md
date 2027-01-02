# Mesurer un angle

« Mesurer un angle » donne l'angle entre deux arêtes, entre deux faces, entre une arête et une
face, ou entre trois points. Il trace aussi un guide à un angle donné d'une arête : une ligne en
pointillés sur laquelle tous les outils s'accrochent ensuite.

Où : onglet « Inspecter », groupe « Mesurer ».

## Pas à pas

1. Choisir « Mesurer un angle ».

   ![« Mesurer un angle » dans le groupe « Mesurer » du ruban](../images/fr/measure-angle-01-tool.png)

2. Cliquer une première arête droite : elle passe en magenta.
3. Amener la souris sur une seconde arête : l'angle s'affiche déjà. Cliquer pour le garder à
   l'écran. L'angle qui le complète est écrit à côté, plus pâle : 45° pour la coupe, 135° de
   l'autre côté.

   ![L'angle entre deux arêtes d'une planche coupée d'onglet](../images/fr/measure-angle-02-edges.png)

La mesure reste affichée jusqu'au clic suivant, qui en commence une autre, ou jusqu'à Échap. Rien
ne s'ajoute au modèle.

Une arête n'est pas seule à pouvoir se cliquer : un guide ou un axe du modèle aussi.

### Entre deux faces

Cliquer deux faces planes. Si elles se touchent le long d'une arête droite d'une même pièce,
l'angle est celui de la matière : 45° pour cette pointe, plus de 180° dans un creux.

Entre deux pièces qui se touchent, l'angle s'affiche là où les deux faces se rejoignent, du côté
visible : 90° entre un plateau et le bloc posé dessus.

L'angle est le même tout le long de la ligne où les deux faces se rejoignent : il suit donc la
souris sur la seconde face, et le clic le fixe.

![L'angle entre la face avant et la face coupée](../images/fr/measure-angle-03-faces.png)

Une arête puis une face, ou l'inverse, donnent l'angle entre l'arête et la face.

### Entre trois points

Cliquer un sommet, qui devient celui de l'angle, puis un point de chaque côté.

### Placer l'angle sur un point précis

L'angle s'affiche là où les deux arêtes se croisent. Pour le placer ailleurs, garder l'arête avec
Maj :

1. Amener la souris sur l'arête, et maintenir Maj : l'arête reste prise quand la souris la
   quitte.
2. Pointer un sommet, un milieu ou un croisement, et cliquer. Relâcher Maj.

   ![L'arête avant gardée par Maj, le coin arrière visé](../images/fr/measure-angle-04-kept.png)

Cela marche pour le premier élément comme pour le second, avec une arête comme avec une face.
L'angle ne change pas : seul son emplacement change, et le guide tapé ensuite passe par ce point.

### Tracer un guide à un angle donné

1. Cliquer l'arête d'où part l'angle. Pour que le guide passe par un point précis, garder l'arête
   avec Maj et cliquer ce point.
2. Amener la souris du côté où ira le guide.
3. Taper l'angle : `30`, puis Entrée.

   ![Un guide à 30° de l'arête avant, par le coin arrière](../images/fr/measure-angle-05-guide.png)

Après un clic sur deux arêtes, l'angle tapé trace le guide dans leur plan, par leur croisement,
en partant de la première.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **Un guide** (« Angle ») : `30`, en degrés, depuis le premier côté, dans le sens de l'angle
  affiché ; `-30` tourne dans l'autre sens.
- **Juste après le guide** : un autre angle le refait à sa place, en une seule étape à annuler.

## Les options

« Mesurer un angle » n'a pas d'option.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix d'une arête ou d'une face | Maj maintenue | Garder ce qui est sous la souris, et viser un point précis |
| Point d'un côté | Maj maintenue | Rester sur la ligne d'accroche affichée |
| Point d'un côté | → ← ↑ | Rester sur l'axe rouge, vert ou bleu |
| Toutes | Échap | Revenir au début |
| Second clic, angle affiché | Entrée | Tracer le guide à l'angle tapé |

## Bon à savoir

- Deux arêtes qui ne se croisent pas ont quand même un angle : il s'affiche sur la première, là
  où elle passe au plus près de la seconde. Un pointillé fin les relie.
- Si le sommet de l'angle est hors de l'écran ou sous un panneau, l'angle s'affiche là où la
  première arête a été cliquée. Un pointillé fin part vers le vrai sommet, par où passe le guide
  tapé.
- « Cliquer une arête droite, une face plane ou un sommet » : il n'y a rien à mesurer sous la
  souris.
- « Pas d'angle sur une face courbe : viser une face plane, une arête droite ou un sommet » : le
  message s'affiche dès que la souris passe sur une face courbe, et le curseur devient un sens
  interdit.
- « C'est le même élément : en cliquer un autre » : le second clic est sur l'arête ou la face
  déjà cliquée.
- « Ce point est le sommet de l'angle : cliquer plus loin » : un côté se donne par un autre point
  que le sommet.
- « Une face ne donne pas de direction au guide : partir d'une arête ou d'un sommet » : un angle
  a été tapé après une face.
- Un guide se sélectionne, se déplace et s'efface comme une pièce. « Supprimer les guides » les
  efface d'un coup.

## Voir aussi

- [Mesurer une distance](measure.md) : les longueurs, et les guides parallèles ou en cercle.
- [Faire pivoter](rotate.md) : tourner une pièce d'un angle donné.
- [Taper des valeurs](values.md) : unités, calculs, listes.
