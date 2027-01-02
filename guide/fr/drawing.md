# La mise en plan

L'espace de travail « Mise en plan » pose le modèle sur des feuilles à imprimer : des vues de face, de
dessus, de côté, cotées, avec un cartouche. Le modèle n'y change pas : une vue le montre tel qu'il
est, et suit ses changements.

## Passer à la mise en plan

Le premier bouton du ruban, qui porte le nom de l'espace de travail, ouvre la liste des espaces
de travail : choisir « Mise en plan ».

![La liste des espaces de travail](../images/fr/drawing-01-workspace.png)

La vue 3D laisse place à la table où sont posées toutes les feuilles. Le ruban a trois onglets :

- « Feuille » : les présentations, les vues et leur style, les repères et la nomenclature ;
- « Annoter » : [les cotes, les textes et les formes](annotate.md) ;
- « Composer » : grouper des éléments, pour [les poser ailleurs](annotate.md#les-compositions).

![Le ruban de la mise en plan](../images/fr/drawing-02-ribbon.png)

## Présentations et feuilles

Les feuilles sont rangées en présentations : un jeu de feuilles pour quelqu'un, l'atelier ou un
client, numérotées à part. « Nouvelle présentation » en crée une, avec une feuille A4 en paysage ;
« Nouvelle feuille » ajoute une feuille à la présentation affichée, du format de sa dernière
feuille. Le « Format », l'« Orientation », la « Grille » et la « Bordure » (sa « Marge », son
« Trait ») d'une feuille se règlent dans les infos sur l'entité. Ceux d'une présentation disent
de quel côté vont ses vues projetées : « Projection » « Européenne » (la vue de dessus sous la
vue de face) ou « Américaine » (au-dessus).

Quand le « Format » ou l'« Orientation » change, les éléments gardent leur taille et leur échelle, et se
replacent sur le nouveau papier. On peut [choisir comment](annotate.md#placer-un-élément) pour chacun.

Une seule feuille est active, celle qu'on modifie : un clic sur une autre la rend active. Un
double clic sur une autre feuille la rend active et la cadre ; sur le papier vide de la feuille
active, il la cadre ; hors des feuilles, il cadre toute la table.

Pour se déplacer sur la table, tirer avec le bouton du milieu ou le bouton droit ; la molette
zoome vers le curseur. Sur un trackpad, glisser deux doigts fait défiler la table dans tous les
sens, et pincer zoome, comme deux doigts avec ⌘ (Ctrl ailleurs que sur Mac).

## Le navigateur

Le « Navigateur » liste le document, ses présentations, leurs feuilles et ce qu'elles portent.
Un clic sur une feuille la rend active ; sur un élément, le sélectionne, en entrant dans les
compositions qui le contiennent. Comme en modélisation, un trait de couleur longe le bord gauche
devant le chemin actif : le document, la présentation et la feuille actives, les compositions où
l'on est entré. Un double clic, ou F2, renomme une présentation, une feuille ou une vue.

- Une feuille se déplace en tirant sa ligne, vers une autre place ou une autre présentation ;
  avec la touche de copie (Option sur Mac, Ctrl ailleurs), c'est une copie qui y va.
- Un élément tiré sur la ligne d'une autre feuille y passe, à la même place du papier.
- Pendant qu'on tire une ligne, approcher le haut ou le bas de la liste la fait défiler, et
  s'arrêter un instant sur une ligne repliée la déplie.
- Au bout de la ligne d'un élément : l'œil le masque, le cadenas le verrouille (« Verrouiller »,
  il ne se sélectionne plus), et les flèches le passent au-dessus ou en dessous du suivant.
- Le menu d'une présentation (clic droit) : « Enregistrer comme modèle » et « Supprimer la
  présentation » ; celui d'une feuille : « Supprimer la feuille ».
- Le « + » au bout de la ligne du document crée une présentation : vierge (« Présentation
  vierge ») ou d'un [modèle](annotate.md#les-modèles-de-feuilles). Celui d'une présentation lui
  ajoute une feuille.

## Poser une vue

1. « Nouvelle vue » (groupe « Vue ») demande ce que la vue montre. Sans rien cocher, c'est tout le
   modèle ; [les deux listes](#choisir-ce-quune-vue-montre) servent à n'en garder qu'une partie. La
   sélection de la vue 3D arrive cochée.

   ![Ce que montre la nouvelle vue](../images/fr/drawing-03-picker.png)

2. « Placer » : le cadre de la vue suit le pointeur sur la feuille, à la plus grande échelle
   normalisée qui tient dans la moitié du papier.

   ![La vue suit le pointeur](../images/fr/drawing-04-place.png)

3. Cliquer pour la poser. C'est une vue de face ; sa direction se change dans
   [sa barre](#régler-une-vue), son échelle et son nom dans les infos sur l'entité.

Sur la feuille, une vue ne montre que son dessin. Le pointeur au-dessus, l'outil « Sélectionner »
actif, son cadre apparaît en pointillés avec son nom ; sélectionnée, son cadre est plein, avec son
nom et son échelle. Une vue vide garde un cadre en pointillés pâles, pour qu'on la retrouve.

## Choisir ce qu'une vue montre

La boîte a deux listes, et la vue montre ce qui est retenu par les deux :

- « Dans le modèle » : les modules et les pièces, comme dans le navigateur ;
- « Groupes de pièces » : les groupes de la liste des pièces, par matériau et dimension. Un groupe se
  déplie pour n'y prendre que certaines pièces.

Cocher le caisson de gauche dans l'une et le contreplaqué de 18 dans l'autre montre les pièces de
18 du caisson de gauche. Une liste où rien n'est coché ne retire rien. « 5 sur 11 », au bout d'une
ligne, compte les pièces que l'autre liste laisse passer.

Pour montrer un module sans son fond, cocher le module, le déplier et décocher le fond.

La phrase sous les listes dit ce que la vue montrera. Un module ou un groupe coché suit le modèle : une
pièce qu'on y ajoute rejoint la vue. Des pièces cochées une à une restent les seules montrées.

Quand un seul module, ou une seule pièce, est coché, « Dans ses axes » le montre bien droit et « À sa
place » le laisse tourné comme dans le modèle.

« Contenu », dans les infos d'une vue, rouvre la boîte pour changer ce qu'elle montre.

## Les vues projetées

« Vue projetée », la vue de base sélectionnée : le pointeur d'un côté de la vue montre, en
pointillés, la vue projetée de ce côté, alignée sur elle. Un clic la pose ; d'autres clics en
posent d'autres, Espace termine.

![La vue de dessus, sous la vue de face](../images/fr/drawing-05-project.png)

Une vue projetée reste alignée sur sa vue de base : déplacer la vue de base l'emmène, et elle ne
se déplace que le long de son côté. Elle prend le style de sa vue de base. Les arêtes cachées
sont en pointillés gris.

![Trois vues du bloc percé](../images/fr/drawing-06-views.png)

La vue de base doit être une vue droite : de face, de dessus ou d'un autre côté. On ne projette rien
d'une vue isométrique, en perspective ou tournée à la main. Une vue dont on a tiré des vues projetées
reste droite.

## Le style d'une vue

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

Cocher « Bordure », au même endroit, trace un trait sur [le cadre](#le-cadre) de la vue. « Trait » est son
épaisseur. La bordure suit le cadre quand il change de taille.

**Les arêtes tangentes** — entre un arrondi et les faces qu'il raccorde — sont dessinées en
trait fin et gris, pour ne pas faire croire à une arête vive ; une arête tangente vue par la
tranche reste un contour, en trait fort. « Arêtes tangentes », dans les infos sur l'entité de la
vue : « Visibles » (comme les autres arêtes, cachées comprises), « Atténuées » (par défaut :
en trait fin, les cachées omises) ou « Masquées ». Une vue projetée prend le réglage de sa vue de
base quand elle est créée.

![Un bloc aux arêtes verticales arrondies : en vue de face, les arêtes tangentes en trait fin](../images/fr/drawing-13-tangent-edges.png)

### Les traits d'axe

« Traits d'axe », dans les infos sur l'entité d'une vue, trace l'axe de ses trous : une croix sur un trou vu
de face, un trait le long d'un trou vu de côté si la vue montre les arêtes cachées. Une vue isométrique ou en
perspective n'en montre pas.

## Régler une vue

Sélectionner une vue affiche sa barre. Ses boutons agissent tout de suite :

- les directions, avec les mêmes icônes que la vue 3D ;
- la perspective, ou la vue parallèle ;
- « Tout montrer » et « Ajuster le cadre », quand [le cadre](#le-cadre) est libre.

Si des vues sont projetées de celle-ci, seules les directions droites sont proposées, sans perspective. Une
vue projetée n'a pas de barre : elle suit sa vue de base.

### Orienter une vue à la souris

Dans la barre, « Orienter » donne la souris à la vue. Un double clic sur la vue, ou « Orienter la vue »
dans le ruban, fait la même chose. La vue tourne là où elle est, ses vues projetées, ses repères et ses cotes
la suivent. Le reste de la feuille s'estompe.

![Une vue tournée sur la feuille, le reste estompé, avec sa barre](../images/fr/drawing-08-frame.png)

- Glisser sur la vue la fait tourner. Si des vues en sont projetées, elle ne tourne pas : glisser déplace
  ce qu'elle montre dans son cadre.
- La molette l'agrandit ou la réduit.
- Le bouton droit fait glisser ce qu'elle montre dans son cadre.
- Maj et glisser déplacent le point de vue.

Les autres boutons de la souris et le trackpad font comme dans la vue 3D, selon votre style de
navigation ([La vue](view.md)). En dehors de la vue, la molette zoome toujours sur la feuille.

Pour terminer, cliquer de nouveau sur « Orienter », appuyer sur Entrée ou Échap, ou cliquer à côté. Il n'y
a rien à valider : chaque geste s'annule séparément. Un double clic sur une vue projetée oriente sa vue de
base.

### Le cadre

Le « Cadre » d'une vue, dans ses infos sur l'entité, est « Automatique » ou « Libre ».

- « Automatique », comme à la création : il entoure toujours ce que montre la vue, et s'adapte quand
  on la tourne ou l'agrandit. « Marge » est l'espace laissé autour : 2 mm pour une nouvelle vue.
- « Libre » : c'est une fenêtre qui ne bouge plus. Il le devient quand on tire une des poignées à ses
  coins, ou quand on fait glisser ce qu'il montre. Pratique pour ne montrer qu'un détail.

Dans la barre, « Tout montrer » garde ce cadre et change l'échelle pour que tout y tienne.
« Ajuster le cadre » garde l'échelle et rend le cadre de nouveau automatique.

### L'échelle

L'« Échelle » d'une vue change sans paliers, à la molette ou en tirant une poignée avec Maj. Pour une
échelle précise, la taper dans les infos sur l'entité ("1:7,5") ou choisir une échelle normalisée
dans la liste du champ. Celle qui est affichée est toujours exacte. Une vue en perspective est « Sans
échelle ».

## Éclater une vue

« Éclaté », dans les infos sur l'entité d'une vue, écarte ses pièces les unes des autres pour montrer
comment elles s'assemblent. Le modèle, lui, ne change pas. À 0, la vue n'est pas éclatée. Le réglage n'apparaît
que si la vue montre au moins deux pièces.

![L'étagère éclatée, ses repères et sa nomenclature](../images/fr/layout-03-exploded.png)

Le lien au bout du curseur (« Régler chaque axe à part ») donne un curseur à chaque axe, X, Y et Z :
pour n'écarter les pièces qu'en hauteur, par exemple. Une pièce ou un module acheté reste d'un seul
tenant.

Une cote entre deux pièces écartées disparaît, parce qu'elle donnerait une mesure fausse. Elle revient
quand « Éclaté » est à 0.

## Repérer les pièces

« Repères » (groupe « Pièces ») pose autour de la vue sélectionnée le numéro de chaque pièce, relié à
elle par un trait. Ce sont les numéros de la [liste des pièces](parts.md#numéroter-les-pièces). Ils
suivent le modèle.

![Les infos sur l'entité des repères](../images/fr/layout-04-marks.png)

Un clic sur un repère les sélectionne tous. Leurs infos sur l'entité règlent :

- « Texte » : « Numéro », ou « Numéro et nom » ;
- « Un par pièce » : un seul repère pour les exemplaires d'une même pièce, au lieu d'un sur chacun ;
- « Couleur » : la bulle prend la couleur du matériau ;
- « Groupes » : ne garder que les repères de certains groupes de la liste des pièces ;
- « Taille » : la hauteur du texte sur le papier, 3 mm au départ.

Une bulle se déplace en la tirant ; « Replacer » les remet toutes à leur place automatique.

Quand deux pièces différentes de la vue portent le même numéro, les infos l'indiquent :
« En double ». Le bouton à côté numérote les pièces à la suite dans toute la liste.

## Poser la nomenclature

« Nomenclature » (groupe « Pièces ») pose un tableau des pièces que montre la vue sélectionnée, avec
les mêmes numéros que ses repères. Cliquer sur la feuille pour placer son coin haut gauche.

Dans ses infos sur l'entité, « Colonnes » choisit celles qu'on affiche, « Par groupe » fait un
tableau par groupe de la liste des pièces (un matériau et son épaisseur), et « Groupes » n'en garde que
certains.

La vue, ses cotes, ses repères et sa nomenclature vont ensemble : en sélectionner un entoure les autres
de pointillés. « Contenu », dans les infos de chacun, change les pièces de la vue, et tout suit.

Pour obtenir d'un coup une feuille avec ses vues, ses cotes, ses repères et sa nomenclature, partir de la
[liste des pièces](parts.md#mettre-en-plan).

## Imprimer

« Exporter en PDF » écrit la présentation affichée dans un fichier PDF, une page par feuille,
à l'échelle : imprimé à 100 %, un 1:2 mesure la moitié du vrai.

« Imprimer », à côté (raccourci Cmd+P sur Mac, Ctrl+P ailleurs, et dans le menu Fichier), envoie
ce même PDF à l'impression : la fenêtre d'impression du système s'ouvre, avec l'aperçu, le choix
de l'imprimante, du nombre de copies et des pages. Une feuille plus grande que le papier de
l'imprimante est réduite pour tenir ; les autres sont imprimées à leur taille, donc à l'échelle.
Dans le navigateur, c'est la fenêtre d'impression du navigateur ; sous Linux, le PDF s'ouvre dans
la visionneuse, qui l'imprime.
