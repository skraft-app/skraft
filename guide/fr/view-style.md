# Le style d'une vue

Le groupe « Style » change les vues sélectionnées :

- « Arêtes visibles et cachées » : les arêtes seules, les cachées en pointillés ;
- « Arêtes visibles » : les arêtes que l'on voit, seules ; les pièces cachent ce qui est
  derrière elles ;
- « Rendu » : une image des pièces, comme dans la vue 3D ;
- « Hybride » : l'image, ses arêtes par-dessus.

![La vue de dessus en « Hybride »](../images/fr/drawing-07-hybrid.png)

![La vue de gauche en « Arêtes visibles » : le perçage ne s'y voit plus](../images/fr/drawing-07-visible-edges.png)

Une vue cache ce qui est dessous, sur le blanc du papier. Cocher « Fond transparent », dans ses
infos sur l'entité, le laisse voir : un cadre, un trait ou une autre vue qu'elle chevauche. Une
vue projetée prend le fond de sa vue de base quand elle est créée.

Cocher « Bordure », au même endroit, trace un trait sur [le cadre](view-settings.md#le-cadre) de la vue. « Trait » est son
épaisseur. La bordure suit le cadre quand il change de taille.

**Les arêtes tangentes** — entre un arrondi et les faces qu'il raccorde — sont dessinées en
trait fin et gris, pour ne pas faire croire à une arête vive ; une arête tangente vue par la
tranche reste un contour, en trait fort. « Arêtes tangentes », dans les infos sur l'entité de la
vue : « Visibles » (comme les autres arêtes, cachées comprises), « Atténuées » (par défaut :
en trait fin, les cachées omises) ou « Masquées ». Une vue projetée prend le réglage de sa vue de
base quand elle est créée.

![Un bloc aux arêtes verticales arrondies : en vue de face, les arêtes tangentes en trait fin](../images/fr/drawing-13-tangent-edges.png)

## Les traits d'axe

« Traits d'axe », dans les infos sur l'entité d'une vue, trace l'axe de ses trous : une croix sur un trou vu
de face, un trait le long d'un trou vu de côté si la vue montre les arêtes cachées. Une vue isométrique ou en
perspective n'en montre pas.
