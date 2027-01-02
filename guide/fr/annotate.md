# Coter et annoter une feuille

Sur une feuille, les cotes lisent le modèle à travers les vues ; les formes et les textes
s'ajoutent au papier. Tous se sélectionnent, se déplacent et s'effacent comme les vues.

## Les cotes

Le groupe « Coter », dans l'onglet « Annoter », a huit outils. Chacun se termine par Espace, Échap revient d'un pas.

- « Cote » : cliquer deux sommets d'une vue — un trait pointillé relie le premier au pointeur —,
  puis où poser la cote : horizontale, verticale ou alignée, selon le pointeur. Loin de tout
  sommet, elle prend une arête droite : d'un sommet à une arête, ou entre deux arêtes
  parallèles, elle mesure la distance perpendiculaire, l'arête prolongée d'un trait quand il le
  faut. Le contour d'un cylindre ou d'un cône vu de côté se prend comme une arête droite.

  ![Une cote entre deux coins de la vue de face](../images/fr/annotate-01-linear.png)

  Elle prend aussi un centre, marqué d'un disque rose : celui d'un cercle ou d'un arc, et celui
  d'un polygone régulier (un triangle, un pentagone, un hexagone… pas un carré). Entre deux
  centres, elle donne un entre-axe ; du centre d'un prisme régulier à l'un de ses coins, son
  rayon.

  ![Un entre-axe du trou au poteau, et le rayon du poteau](../images/fr/annotate-13-centres.png)

- « Rayon » et « Diamètre » : cliquer une arête circulaire, puis où poser la cote. Vue de face,
  la cote part de son centre ; vue de biais, en ellipse, elle se pose au bout d'une ligne de
  repère vers le cercle. Ils prennent aussi un arrondi vu de côté, dans n'importe quelle vue : cliquer l'une de ses
  arêtes droites, puis où poser la cote, au bout d'une ligne de repère.

  « Diamètre » cote aussi un cylindre vu de côté, une tige ou un manche, sans vue de bout :
  cliquer l'un de ses deux contours, puis où poser la cote. Elle va d'un contour à l'autre et se
  lit « Ø 24 ».

  ![Une tige vue de côté : son diamètre, et sa distance au bloc](../images/fr/annotate-12-outline.png)

- « Flèche d'arc » : cliquer un arc, puis où poser la cote. Elle donne la flèche de l'arc, la distance du
  milieu de sa corde au sien : de quoi tracer une traverse cintrée, dont le rayon, de plusieurs
  mètres, ne sert à rien à l'atelier. La corde peut aller dans n'importe quel sens, et la vue être
  en biais. Un cercle entier n'a pas de flèche, et un arc vu par la tranche ne se prend pas.

  ![La flèche du bord cintré d'une traverse](../images/fr/annotate-14-rise.png)
- « Angle » : cliquer deux arêtes droites, puis où poser l'arc.
- « Chanfrein » : cliquer une arête d'un chanfrein, dans n'importe quelle vue, puis où poser la
  cote, au bout d'une ligne de repère. Elle donne sa distance et son angle, « 10 × 45° » ; un
  chanfrein à deux distances qui ne font pas un angle rond donne les deux, « 7 × 4 ».

  ![Un arrondi et un chanfrein cotés, dans les vues de face et de dessus](../images/fr/annotate-08-blends.png)
- « Cotes cumulées » et « Annotation » : [ci-dessous](#les-cotes-cumulées).

Les outils ne prennent que ce que la vue montre : dans une vue « Arêtes visibles et cachées », les arêtes
cachées, dessinées en pointillé, se cotent aussi ; dans une vue « Arêtes visibles », « Rendu »
ou « Hybride », seulement les
sommets, les arêtes et les contours visibles, et les centres d'un cercle ou d'un polygone dont
une arête se voit. Une arête en partie cachée se prend par sa partie
visible.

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

La hauteur du texte des cotes se choisit pour toute la mise en plan : « Texte des cotes », dans
les infos sur l'entité du document (le nom du document, cliqué dans le navigateur). Une cote
peut avoir la sienne : « Taille », dans ses infos ; ses flèches suivent.

Une cote trop courte pour ses flèches les met dehors, pointées vers l'intérieur ; un texte qui ne
tient pas entre les flèches s'écrit après elles, sur la ligne prolongée.

![Une cote de 10 sur le chanfrein, flèches dehors et texte après](../images/fr/annotate-10-short.png)

Dans les infos d'une cote linéaire ou d'une flèche d'arc, « Texte » choisit où va son texte : « Avant », « Au milieu »
ou « Après » sa ligne, dans le sens où il se lit (à gauche ou à droite, en bas ou en haut), et
« Flèches », « Intérieures » ou « Extérieures ». « Automatique » revient au choix de Skraft.

![La même cote, son texte passé avant elle](../images/fr/annotate-11-place.png)

Une cote sélectionnée a une poignée : au milieu de sa ligne, la tirer éloigne la ligne de ce
qu'elle mesure ou l'en rapproche ; sur le texte d'une cote de rayon ou de diamètre, au milieu de
l'arc d'une cote d'angle, elle les déplace. Quand on la pose comme quand on la tire, la ligne s'aimante sur
celle d'une cote voisine parallèle, pour les aligner, sinon sur la grille de la feuille.

### Les cotes cumulées

« Cotes cumulées » cote plusieurs points depuis une même origine, sur une seule ligne : pratique pour
tracer ou percer, parce que les erreurs ne s'ajoutent pas.

1. Cliquer l'origine, un sommet ou un centre d'une vue : un petit cercle la marque.
2. Cliquer les points à coter. Cliquer un point déjà coté le retire.
3. Cliquer à l'écart pour poser la ligne, horizontale ou verticale selon le pointeur. Elle s'aimante sur
   celle d'une cote voisine.

Pour reprendre des cotes cumulées déjà posées, choisir l'outil et cliquer leur ligne : on peut alors ajouter ou
retirer des points, puis reposer la ligne. Échap les laisse comme elles étaient.

![Des cotes cumulées reprises pour y ajouter le bord droit du panneau, à 720](../images/fr/machinings-03-run.png)

Un trait fin relie chaque valeur à son point quand il est à l'intérieur de la pièce : un trait d'axe jusqu'à un
centre, un trait continu jusqu'à un sommet.

Les valeurs n'ont pas de signe, sauf quand des points sont des deux côtés de l'origine : celles de gauche ou
du bas sont alors négatives. Cet outil ne prend rien dans une vue isométrique ou en perspective.

### Les annotations

« Annotation » écrit un texte au bout d'une flèche : cliquer ce qu'elle désigne (un sommet, un centre, une
arête ou un contour), puis où poser le texte.

- Sur un perçage, une rainure, une feuillure ou une poche, elle dit d'elle-même ce que c'est et combien la
  pièce en a, "8 × Ø5 prof. 12" par exemple. Elle suit le modèle.
- Ailleurs, écrire le « Texte » dans les infos sur l'entité. Entrée passe à la ligne, un clic ailleurs valide.

![Le texte d'une annotation, sur deux lignes](../images/fr/machinings-04-note-text.png)

![L'annotation sur la feuille](../images/fr/machinings-05-note.png)

Un texte écrit à la place de celui d'un usinage ne suit plus le modèle. Vider le champ remet celui de
l'usinage.

## Formes et textes

Le groupe « Dessiner » trace sur le papier : « Rectangle » (deux coins), « Cercle » (le centre,
puis un point du cercle), « Trait » (deux bouts), d'un clic à l'autre ou d'un seul glisser ; leurs
dimensions se tapent aussi dans les « Mesures ». « Texte » pose un texte d'un clic ; ses mots et
sa taille s'écrivent dans les infos sur l'entité.

Le pointeur s'aimante sur les coins, centres, bouts et milieux des éléments, sur les sommets des
vues, et sur la feuille elle-même : ses coins, les milieux de ses côtés, son centre, et de même
pour sa bordure. Sinon il s'aligne sur eux, un pointillé rouge ou vert le montrant, par exemple
sur le centre de la feuille pour y centrer un titre ; sinon il suit la grille de la feuille.

Sélectionné seul, un élément a des poignées, des petits carrés blancs : les coins et les milieux
des côtés d'un rectangle (avec Maj, un coin garde ses proportions), les bouts d'un trait, quatre
points d'un cercle pour son rayon, un coin d'un texte pour sa hauteur. Le petit disque au-dessus sert à
[le tourner](#tourner-un-élément).

Un texte peut montrer des champs, remplis au dessin : « Insérer un champ », dans ses infos,
ajoute le nom du document, la date, le nom ou le numéro de la feuille, le nombre de feuilles,
l'échelle, ou un « Nouveau champ » à soi, un client par exemple. Sa valeur se tape sous
« Valeurs », dans les infos du document, d'une présentation, d'une feuille ou d'un exemplaire de
composition : la plus proche du texte l'emporte.

![Un texte dans les infos sur l'entité](../images/fr/annotate-02-text.png)

![La feuille cotée, avec l'ébauche d'un cartouche](../images/fr/annotate-03-sheet.png)

## Placer un élément

« Position », en bas des infos sur l'entité, dit où est l'élément sélectionné : un texte, une forme, une vue,
une nomenclature ou une composition.

![La position et la rotation d'une composition](../images/fr/annotate-15-position.png)

Le petit cadre montre neuf points de l'élément : ses coins, les milieux de ses côtés et son centre. « X » et
« Y » donnent la distance entre le point utilisé et le même point de la feuille. Avec le coin bas droit, par
exemple, 10 et 10 placent l'élément à 10 mm du bord droit et à 10 mm du bas. Sur la feuille, un pointillé relie
les deux points. C'est aussi ce point qui suit la grille quand on déplace l'élément.

Skraft choisit ce point lui-même tant qu'« Ancrage automatique » est coché. Si la feuille change de format,
l'élément garde alors sa place dans l'espace libre : ce qui était centré reste centré.

Cliquer un des neuf points y ancre l'élément. Rien ne bouge, mais ensuite :

- si la feuille change de format, l'élément reste à la même distance de ce point de la feuille. Un cartouche
  ancré en bas à droite sert ainsi en A3 comme en A4 ;
- si l'élément change de taille, ce point reste en place. C'est utile pour un titre fait d'un champ, à garder
  centré.

Cocher de nouveau « Ancrage automatique » le détache. Dans tous les cas, les échelles et les tailles ne changent
pas avec le format.

### Tourner un élément

Sélectionner l'élément seul, puis tirer le petit disque au-dessus de lui : il tourne autour de son milieu. L'angle
s'aimante tous les 15° ; avec Maj, il ne prend que ces valeurs. Pour un angle précis, le taper dans les
« Mesures » ou dans « Rotation », sous la position.

Une vue tourne avec ses vues projetées, ses cotes et ses repères, qui ne tournent pas seuls. Un trait et un
cercle ne tournent pas non plus. Pour tourner plusieurs éléments ensemble, les grouper en
[composition](#les-compositions).

![Une vue tournée de 30° avec ses cotes, le disque au-dessus d'elle](../images/fr/annotate-16-turn.png)

## Les compositions

Une composition réunit des éléments pour les reposer ailleurs, comme un cartouche sur chaque
feuille. Sélectionner les éléments, par exemple d'un rectangle tiré de gauche à droite, puis
« Grouper » (onglet « Composer », groupe « Organiser », raccourci G) : elle apparaît dans la
« Bibliothèque », d'où on la glisse sur une autre feuille. « Placer sur la feuille », dans son
menu, la pose à la place de son premier exemplaire : un cartouche à son coin. Dans le
« Navigateur », « Placer une copie », au menu d'un exemplaire, en pose un autre à côté.

Un exemplaire [se place et se tourne](#placer-un-élément) comme les autres éléments. Pour qu'un cartouche reste dans son
coin quand le format change, l'ancrer à ce coin.

![La composition dans la bibliothèque](../images/fr/annotate-04-composition.png)

« Modifier la composition » (dans la [« Palette de commandes »](palette.md) ou le menu de
l'exemplaire, dans le « Navigateur »), ou un double clic dessus, l'ouvre : le reste de la feuille
pâlit, et ce qui y change change partout où elle est posée. Un clic à côté en sort, ou Échap :
un premier lâche la sélection s'il y en a une.

![Une composition ouverte](../images/fr/annotate-05-edit.png)

« Rendre unique » donne à un exemplaire sa propre copie de la composition, à modifier seule ;
« Dégrouper » remet ses éléments sur la feuille, tournés comme elle l'était.

## Les modèles de feuilles

« Enregistrer comme modèle » (menu « Fichier », ou menu de la présentation dans le
« Navigateur ») garde la présentation affichée, ses feuilles et leurs compositions
sans les vues, pour en repartir. Le « + » d'une présentation, dans le navigateur, propose une
« Feuille vierge » ou une feuille d'un modèle, ses feuilles proposées une à une quand il en a
plusieurs ; Skraft en fournit un, « A4 avec cartouche ». Le « + » de la ligne du document, en tête
du « Navigateur », repart aussi d'un modèle tout entier.

![Une feuille vierge ou d'un modèle](../images/fr/annotate-06-templates.png)
