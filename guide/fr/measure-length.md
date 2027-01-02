# Mesurer une longueur

« Mesurer une longueur » donne la longueur d'une arête, droite ou courbe, le total de plusieurs
arêtes, ou le périmètre d'une face. Pour la distance entre deux points, utiliser
[Mesurer une distance](measure.md).

Où : onglet « Inspecter », groupe « Mesurer ».

## Pas à pas

1. Choisir « Mesurer une longueur ».

   ![« Mesurer une longueur » dans le groupe « Mesurer » du ruban](../images/fr/measure-length-01-tool.png)

2. Cliquer une arête : elle passe en magenta et sa longueur s'affiche. Les arêtes qui la prolongent
   sans angle sont prises avec elle : ici, l'avant du plateau, ses deux arrondis et ses côtés.

   ![La longueur du bord arrondi d'un plateau](../images/fr/measure-length-02-edge.png)

3. Pour un périmètre, cliquer la face, loin de ses bords : tout son contour est pris, celui de ses
   trous aussi.

   ![Le périmètre du dessus du plateau](../images/fr/measure-length-03-perimeter.png)

La mesure reste affichée jusqu'au clic suivant, qui en commence une autre, ou jusqu'à Échap. Rien ne
s'ajoute au modèle.

### Additionner plusieurs arêtes

Maj + clic ajoute une arête ou le contour d'une face ; un second Maj + clic les retire. Seul le total
s'affiche, avec le nombre d'arêtes.

On peut aussi appuyer et glisser : toutes les arêtes croisées par la souris sont prises.

## Taper les cotes

« Mesurer une longueur » ne prend pas de valeur tapée.

## Les options

« Mesurer une longueur » n'a pas d'option.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix d'une arête ou d'une face | Maj + clic | Ajouter à la mesure, ou retirer |
| Choix d'une arête ou d'une face | glisser | Mesurer les arêtes croisées |
| Glisser | Maj au départ | Ajouter les arêtes croisées, ou les retirer si la première était déjà prise |
| Glisser | Échap | Abandonner, et revenir à la mesure d'avant |
| Mesure affichée | Échap | Effacer la mesure |

## Bon à savoir

- La longueur s'affiche dans l'unité du modèle, puis en mètres à partir de 1 m.
- Une arête compte une seule fois, même entre deux faces mesurées ensemble : le total est la longueur
  de ce qui est en magenta.
- Une arête prolongée par un arrondi se mesure toujours avec lui.
- « Mesure en cours » : le calcul prend un peu de temps sur une forme complexe ; le résultat s'affiche
  dès qu'il est prêt.
- « La mesure a échoué » : Skraft n'a pas pu mesurer une des arêtes.

## Voir aussi

- [Mesurer une distance](measure.md) : d'un point à un autre, et les guides.
- [Mesurer une surface](measure-area.md) : l'aire d'une face ou d'une pièce.
