# Les cotes

Une cote mesure le modèle à travers une vue de la feuille. Cette page dit ce que toutes les cotes ont en
commun ; chaque outil du groupe « Coter » a la sienne :

- [Cote](dim-linear.md) : une longueur, entre deux points ou deux arêtes ;
- [Cotes cumulées](dim-run.md) : plusieurs points depuis une même origine ;
- [Rayon](dim-radius.md) et [Diamètre](dim-diameter.md) : un cercle, un arc ou un arrondi ;
- [Flèche d'arc](dim-rise.md) : le creux d'un bord cintré ;
- [Angle](dim-angle.md) : l'angle entre deux arêtes ;
- [Chanfrein](dim-chamfer.md) : la distance et l'angle d'un chanfrein ;
- [Annotation](dim-note.md) : un texte au bout d'une flèche.

Où : onglet « Annoter », groupe « Coter », dans l'espace de travail « Mise en plan ».

## Ce qu'on peut coter

Les outils ne prennent que ce que la vue montre : dans une vue « Arêtes visibles et cachées », les arêtes
cachées, dessinées en pointillé, se cotent aussi ; dans une vue « Arêtes visibles », « Rendu »
ou « Hybride », seulement les
sommets, les arêtes et les contours visibles, et les centres d'un cercle ou d'un polygone dont
une arête se voit. Une arête en partie cachée se prend par sa partie
visible.

## Dans une vue en biais ou en perspective

Une cote donne la vraie mesure, quelle que soit l'échelle de la vue, et suit le modèle quand il
change. Dans une vue isométrique (ou d'une autre direction en biais), où le papier raccourcit
les longueurs, la cote se pose le long d'un axe du modèle (« Cote selon un axe »), ses lignes
d'attache le long d'un autre, selon le pointeur, ou alignée ; elle donne la longueur vraie, et
une cote d'angle l'angle vrai : 90° au coin d'un cube.

![Des cotes le long des axes, sur une vue isométrique](../images/fr/annotate-07-iso.png)

Une vue en perspective se cote de la même façon, le long des axes du modèle : ses cotes fuient
avec lui, leurs lignes vers les mêmes points que les arêtes, leurs textes et leurs flèches
gardant leur taille sur le papier. Les contours des cylindres et des cônes ne s'y prennent pas.
Une vue passée de parallèle à perspective garde ses cotes, et l'inverse. Une cote dont un point
passe derrière l'œil de la vue n'est plus dessinée : ses infos disent « hors champ ».

![La même vue en perspective, ses cotes et le diamètre du trou](../images/fr/annotate-09-perspective.png)

## La taille et la place du texte

La hauteur du texte des cotes se choisit pour toute la mise en plan : « Texte des cotes », dans
les infos sur l'entité du document (le nom du document, cliqué dans le navigateur). Une cote
peut avoir la sienne : « Taille », dans ses infos ; ses flèches suivent.

Une cote trop courte pour ses flèches les met dehors, pointées vers l'intérieur ; un texte qui ne
tient pas entre les flèches s'écrit après elles, sur la ligne prolongée.

![Une cote de 10 sur le chanfrein, flèches dehors et texte après](../images/fr/annotate-10-short.png)

Dans les infos d'une cote linéaire ou d'une flèche d'arc, « Texte » choisit où va son texte : « Avant »,
« Au milieu » ou « Après » sa ligne, dans le sens où il se lit (à gauche ou à droite, en bas ou en haut), et
« Flèches », « Intérieures » ou « Extérieures ». « Automatique » revient au choix de Skraft.

![La même cote, son texte passé avant elle](../images/fr/annotate-11-place.png)

## Déplacer une cote

Une cote se sélectionne, se déplace et s'efface comme une vue.

Une cote sélectionnée a une poignée : au milieu de sa ligne, la tirer éloigne la ligne de ce
qu'elle mesure ou l'en rapproche ; sur le texte d'une cote de rayon ou de diamètre, au milieu de
l'arc d'une cote d'angle, elle les déplace. Quand on la pose comme quand on la tire, la ligne s'aimante sur
celle d'une cote voisine parallèle, pour les aligner, sinon sur la grille de la feuille.

Pendant qu'on tire la poignée, ou juste après l'avoir lâchée, taper une « Distance » dans les « Mesures »
place la cote à cette distance, en millimètres de papier ([Taper des valeurs](values.md)).

## Quand le modèle change

Une cote suit ce qu'elle mesure. Si ce qu'elle mesurait n'existe plus, elle passe en rouge avec un « ? »,
et ses infos sur l'entité disent « Orpheline » : la supprimer et coter à nouveau.

Supprimer une vue supprime ses cotes.
