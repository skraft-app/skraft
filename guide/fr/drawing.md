# La mise en plan

L'espace de travail « Mise en plan » pose le modèle sur des feuilles à imprimer : des vues de face, de
dessus, de côté, cotées, avec un cartouche. Le modèle n'y change pas : une vue le montre tel qu'il
est, et suit ses changements.

## Passer à la mise en plan

Le premier bouton du ruban, qui porte le nom de l'espace de travail, ouvre la liste des espaces
de travail : choisir « Mise en plan ».

![La liste des espaces de travail](../images/fr/drawing-01-workspace.png)

Le ruban n'a plus qu'un onglet, « Feuille », et la vue 3D laisse place à la table où sont posées
toutes les feuilles.

![Le ruban de la mise en plan](../images/fr/drawing-02-ribbon.png)

## Présentations et feuilles

Les feuilles sont rangées en présentations : un jeu de feuilles pour quelqu'un, l'atelier ou un
client, numérotées à part. « Nouvelle présentation » en crée une, avec une feuille A4 en paysage ;
« Nouvelle feuille » ajoute une feuille à la présentation affichée, du format de sa dernière
feuille. Le « Format », l'« Orientation », la « Grille » et le « Cadre » (sa « Marge », son
« Trait ») d'une feuille se règlent dans les infos sur l'entité. Ceux d'une présentation disent
de quel côté vont ses vues projetées : « Projection » « Européenne » (la vue de dessus sous la
vue de face) ou « Américaine » (au-dessus).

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

1. « Nouvelle vue » (groupe « Vue ») demande ce que la vue montre : « Le modèle » entier, ou des
   pièces cochées dans la liste. La sélection de la vue 3D arrive cochée.

   ![Ce que montre la nouvelle vue](../images/fr/drawing-03-picker.png)

2. « Placer » : le cadre de la vue suit le pointeur sur la feuille, à la plus grande échelle
   normalisée qui tient dans la moitié du papier.

   ![La vue suit le pointeur](../images/fr/drawing-04-place.png)

3. Cliquer pour la poser. C'est une vue de face ; sa direction, son échelle et son nom se
   changent dans les infos sur l'entité.

Sur la feuille, une vue ne montre que son dessin. Le pointeur au-dessus, l'outil « Sélectionner »
actif, son cadre apparaît en pointillés avec son nom ; sélectionnée, son cadre est plein, avec son
nom et son échelle. Une vue vide garde un cadre en pointillés pâles, pour qu'on la retrouve.

## Les vues projetées

« Vue projetée », la vue de base sélectionnée, en projection parallèle : le pointeur d'un côté de la vue montre, en
pointillés, la vue projetée de ce côté, alignée sur elle. Un clic la pose ; d'autres clics en
posent d'autres, Espace termine.

![La vue de dessus, sous la vue de face](../images/fr/drawing-05-project.png)

Une vue projetée reste alignée sur sa vue de base : déplacer la vue de base l'emmène, et elle ne
se déplace que le long de son côté. Elle prend le style de sa vue de base. Les arêtes cachées
sont en pointillés gris.

![Trois vues du bloc percé](../images/fr/drawing-06-views.png)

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

**Les arêtes tangentes** — entre un arrondi et les faces qu'il raccorde — sont dessinées en
trait fin et gris, pour ne pas faire croire à une arête vive ; une arête tangente vue par la
tranche reste un contour, en trait fort. « Arêtes tangentes », dans les infos sur l'entité de la
vue : « Visibles » (comme les autres arêtes, cachées comprises), « Atténuées » (par défaut :
en trait fin, les cachées omises) ou « Masquées ». Une vue projetée prend le réglage de sa vue de
base quand elle est créée.

![Un bloc aux arêtes verticales arrondies : en vue de face, les arêtes tangentes en trait fin](../images/fr/drawing-13-tangent-edges.png)

## Cadrer une vue

« Cadrer la vue », ou un double clic sur une vue, montre ce qu'elle voit derrière son cadre, qui
ne bouge pas. Glisser fait tourner l'image, la molette zoome, le bouton droit (ou deux
doigts sur le trackpad) la décale, Maj et glisser déplace le point de vue ; la barre
du bas la remet dans une direction normalisée, en parallèle ou en perspective. « Tout montrer »
adapte l'échelle à ce qu'elle montre, « Ajuster le cadre » le cadre. « Valider » ou Entrée change
la vue, « Annuler » ou Échap la laisse. Sur une vue projetée, « Cadrer la vue » ouvre sa vue de
base.

Une vue sélectionnée a des poignées aux coins de son cadre : les tirer la recadre, l'image ne
bougeant pas ; avec Maj, elles changent son échelle, à la plus proche des échelles normalisées.

![La vue de face tournée dans « Cadrer la vue »](../images/fr/drawing-08-frame.png)

## Imprimer

« Exporter en PDF » écrit la présentation affichée dans un fichier PDF, une page par feuille,
à l'échelle : imprimé à 100 %, un 1:2 mesure la moitié du vrai.

« Imprimer », à côté (raccourci Cmd+P sur Mac, Ctrl+P ailleurs, et dans le menu Fichier), envoie
ce même PDF à l'impression : la fenêtre d'impression du système s'ouvre, avec l'aperçu, le choix
de l'imprimante, du nombre de copies et des pages. Une feuille plus grande que le papier de
l'imprimante est réduite pour tenir ; les autres sont imprimées à leur taille, donc à l'échelle.
Dans le navigateur, c'est la fenêtre d'impression du navigateur ; sous Linux, le PDF s'ouvre dans
la visionneuse, qui l'imprime.
