# La liste des pièces

L'espace de travail « Liste des pièces » compte les pièces du modèle : ce qui est posé, en quelle
matière, de quelles dimensions, en combien d'exemplaires. C'est le premier pas vers une liste de
débit.

1. Le premier bouton du ruban, qui porte le nom de l'espace de travail, ouvre leur liste :
   choisir « Liste des pièces ».

   ![« Liste des pièces » dans le menu des espaces de travail](../images/fr/parts-01-switch.png)

2. Le tableau s'affiche à gauche, la vue 3D à droite. On fait glisser leur séparation pour
   donner plus de place à l'un ou à l'autre ; un double-clic la remet au milieu.

   ![Une petite étagère : deux montants, trois tablettes, un dessus](../images/fr/parts-02-list.png)

## Ce que compte le tableau

Une ligne par pièce, quel que soit le nombre de ses copies : les deux montants d'une étagère sont
une seule ligne, avec 2 dans la colonne « Qté ». Les colonnes :

- « Nom » : le nom de la pièce ;
- « Qté » : combien de fois elle est posée dans le modèle, les pièces masquées non comptées. Pour une
  pièce [en plusieurs couches](#coller-une-pièce-en-plusieurs-couches), le nombre de morceaux à débiter ;
- « Longueur », « Largeur », « Épaisseur » : ses dimensions, le long de ses axes rouge, vert et
  bleu ;
- « Débit » et « Capable », au-dessus des dimensions, dès qu'une pièce du groupe a une
  [surcote](#ajouter-une-surcote-à-une-pièce) : « Débit », ce qu'il faut couper, surcote comprise ;
  « Capable », les dimensions de la pièce finie. Une dimension de débit est en gras quand elle diffère de
  celle de la pièce.

Ce qu'on indique dans la « Provenance » d'une pièce ou d'un module, dans [sa
boîte](#modifier-une-pièce) ou dans les « Infos sur l'entité », change ce qui est compté :

- « Fabriqué » : la pièce est une ligne ; un module fabriqué n'en est pas une, ses pièces le
  sont ;
- « Acheté » : une seule ligne, dans « Articles à acheter », sans détailler ce qu'il contient (une
  coulisse de tiroir est un article) ; une pièce achetée y va aussi, hors du groupe de sa
  matière et de ses calepinages ;
- « Existant » : aucune ligne (un mur, un appareil déjà là).

Une pièce posée en miroir, par la « Symétrie » de [Copier en ligne](copy-line.md) ou par
[Retourner](flip.md), est une autre pièce : le côté gauche d'un caisson n'est pas son côté
droit dès qu'il est rainuré ou plaqué d'un seul chant. Ses exemplaires en miroir forment leur
propre ligne, avec leur propre repère, sous le même nom ; une icône bleue au bout du nom le
signale. Une pièce dont l'image en miroir est la même, cochée « Symétrique » dans [sa
boîte](#modifier-une-pièce), garde une seule ligne. Il en va de même d'un article acheté.

![Un côté de caisson et sa copie en miroir : deux lignes, la seconde marquée](../images/fr/parts-09-mirrored.png)

### Une pièce cintrée

Une pièce cintrée dans un panneau est comptée comme le panneau à débiter pour la faire : sa longueur,
sa largeur et son épaisseur sont celles de la feuille à plat, avant cintrage. Elle rejoint ainsi le
groupe des autres pièces de la même épaisseur, et son [calepinage](#le-calepinage). Une icône bleue
au bout du nom le signale ; survolée, elle rappelle la place que prend la pièce une fois cintrée.
Ses axes disent toujours laquelle est la longueur : [Réorienter](reorient.md) l'échange avec la
largeur.

![Un panneau cintré et un panneau droit, tous deux de 19 : le premier est donné à plat](../images/fr/parts-19-bent.png)

La longueur est prise au milieu de l'épaisseur, pour une pièce faite d'une seule feuille. Pour une pièce
faite de plusieurs plis collés sur un moule, indiquer son [nombre de
couches](#coller-une-pièce-en-plusieurs-couches). Pour un panneau rainuré au dos, la longueur est à corriger
par une [surcote](#ajouter-une-surcote-à-une-pièce).

Le calepinage la marque de la même icône et la dessine à plat, avec ses découpes, et ses fichiers [DXF et
SVG](#exporter-le-calepinage-en-dxf-ou-en-svg) aussi :

- **En trait plein**, ce qui peut se faire dans la feuille à plat, avant le cintrage : un perçage
  d'équerre à la surface, une rainure qui suit la courbe.
- **En hachures ou en tirets**, ce qui se fait ou se reprend après le cintrage. Une fenêtre découpée tout
  droit à travers le panneau cintré n'a pas ses bords d'équerre une fois à plat : elle est dessinée au plus
  étroit, pour qu'il reste du bois à reprendre. Une rainure tout droit dans la courbe n'a pas la même
  profondeur partout, et des bouts qui ne sont pas d'équerre à la surface sont à recouper.

![Un panneau cintré et son calepinage : le perçage en trait plein, la fenêtre, la rainure et les bouts hachurés](../images/fr/parts-20-bent-shapes.png)

Gardent les dimensions de la boîte qui les contient : une pièce en bois massif, taillée dans la masse,
et un panneau que Skraft ne sait pas dérouler, comme un cône ou un tube fermé. Pour ce panneau,
l'icône le dit.

## Les groupes

Les pièces se rangent par matière et par dimension standard, comme on les achète : celles de 18
d'un panneau ensemble, celles de 22 à part. Chaque groupe a son propre tableau, bordé à gauche de
la couleur de sa catégorie. Son titre donne la matière et sa dimension (CP Bouleau / 18). Ses
colonnes sont celles de sa catégorie : l'épaisseur d'un panneau et la
section d'un profilé sont dans le titre, un profilé n'a que sa longueur, un article acheté que sa
quantité. Ils se suivent dans l'ordre du [tri](#trier) ; les pièces sans matériau, puis les
articles à acheter, viennent à la fin.

En tête de liste, le « Récapitulatif » reprend chaque groupe sur une ligne : son nombre de pièces
et ce qu'il faut acheter, la surface d'un panneau, le volume d'un bois massif, la longueur d'un
profilé, surcotes comprises. Quand ses matières ont un [prix ou une masse
volumique](materials.md), il donne aussi la masse et le coût de chaque groupe, et leur total.
Chaque ligne est bordée de la couleur de sa catégorie, comme son tableau, et commence par
l'icône du type de sa matière, dans sa colonne, puis par sa couleur ;
le titre de chaque tableau les reprend après son œil. Un clic sur la ligne, ou
sur sa flèche, amène à son tableau, qui s'éclaire un instant pour qu'on le repère ; un groupe
masqué est d'abord montré de nouveau. Le crayon, sur la ligne ou dans la barre du calepinage,
ouvre la [boîte de la matière](materials.md) pour en changer les formats, les surcotes ou les
prix sans quitter la liste. L'œil, à côté du crayon ou au début du titre du tableau, masque le
groupe ; il n'en reste que le titre, grisé, et un second clic le montre de nouveau. L'œil au
début du titre du « Récapitulatif » le masque de même.

La dimension standard vient de la [catégorie de la matière](materials.md) : l'épaisseur d'un
panneau, la section d'un profilé, l'épaisseur brute d'un bois massif (la plus petite qui couvre la
pièce et sa surcote). Une pièce dont la dimension n'est pas dans la liste forme son propre groupe,
sa dimension en orange suivie d'un triangle dans le « Récapitulatif ». Son titre écrit la dimension en couleur
d'alerte, suivie d'« Épaisseur non standard » ou de « Section non standard » : le « + » au bout
de cette alerte ajoute la dimension aux standards de la matière.

![Le dessus, de 25, hors standard : le « + » l'ajoute aux épaisseurs du panneau](../images/fr/parts-05-groups.png)

Un triangle orange au bout du nom d'une pièce signale une épaisseur plus grande que sa largeur :
ses axes sont sans doute à reprendre avec [Réorienter](reorient.md), dans le groupe « Remodeler »
du ruban : le tableau suit aussitôt ses nouvelles dimensions.

## Le calepinage

Le titre du tableau d'un panneau ou d'un profilé porte, à droite, le bouton « Calepinage »,
précédé de l'icône du calepinage. Il ouvre d'abord les réglages du calepinage de ce groupe :

- le type : « Guillotine », des pièces débitées dans un panneau par des coupes qui le traversent,
  « Rectangle », des pièces posées librement sur le panneau, découpées sans le traverser (une
  CNC, un laser), ou « Barre », des longueurs dans des barres (un profilé, ou un panneau débité
  en bandes) ;
- l'onglet « Matériau » : les « Panneaux standards » ou les « Barres standards » à utiliser, une
  ligne par taille, et combien il y en a (vide : autant qu'il faut). Cliquer une ligne pour
  changer de taille ; « + » et « − » ajoutent et retirent une ligne. Puis les « Chutes de
  panneau » ou les « Chutes de barre » : gratuites, elles sont utilisées en premier. Leurs
  tailles se tapent d'un trait, comme `1850x900x2` : la longueur, la largeur, la quantité ; la
  touche `+` passe à une nouvelle ligne, `-` retire celle-ci ;
- l'onglet « Configuration » : l'« Espacement » entre les pièces (le trait de scie), la
  « Marge » aux bords (le rognage), pour la guillotine le nombre de « Niveaux » de coupes, le
  sens des « Premières coupes » et le « Tri des niveaux », puis, pour la guillotine et la barre,
  les « Chutes gardées » : « Toutes », « Au moins » une taille (une « Longueur minimale » pour
  la barre), ou « Aucune ». Sous « Affichage », l'« Origine » : le coin du panneau d'où le calepinage est
  mesuré et dessiné (le bout d'une barre), sauf pour la barre les « Formes des pièces »
  ([plus bas](#les-formes-des-pièces)), et pour la guillotine la « Mise en évidence » des
  « Premières coupes », qui les garde éclairées.

Le « Tri des niveaux » range, à chaque niveau de coupe, les bandes et les pièces côte à côte :
« Par taille décroissante », les plus grandes d'abord, ou « Par densité décroissante », les plus
remplies d'abord. Une bande se mesure par ses pièces, pas par la chute qu'elle contient ; les
chutes passent à la fin, et une bande dont la chute longe le bord du panneau y reste, pour que
cette chute reste entière. Le tri ne change ni les coupes ni les chutes, seulement leur ordre.

Le groupe garde ses réglages. Le menu « Préréglages » les enregistre dans « Mes valeurs par
défaut », que reprend un groupe qui n'a pas les siens, ou dans un préréglage nommé ("Scie sur
table", "CNC"), à reprendre d'un clic ; les formats et les chutes, eux, restent ceux du
groupe.

![Les réglages du calepinage des pièces de 18](../images/fr/parts-06-settings.png)

« Calepinage », au pied des réglages, lance le calepinage, qui glisse par-dessus la liste. À
gauche, une colonne de vignettes ; à droite, en grand, celle qui est choisie. Les flèches du
clavier passent de l'une à l'autre quand la souris est sur le calepinage. Quand la liste est
étroite, les vignettes passent en bandeau au-dessus.

La première vignette, choisie à l'ouverture, est le « Récapitulatif » : le rendement et le nombre
de panneaux ou de barres. En grand, il montre le « Stock » (pour chaque format et chaque chute :
combien sont disponibles, utilisés et restants, « — » quand on en prend autant qu'il faut), puis
le « Résultat » : le rendement, les chutes gardées, les coupes et, si la matière a un prix, le
coût. Si le stock ne suffit pas pour toutes les pièces, le calepinage place ce qu'il peut et le
récapitulatif liste les « Pièces non placées », avec leur « Raison » : « Plus grande que tous les
formats » ou « Stock épuisé ». Ajouter des formats ou des quantités dans ses réglages.

Viennent ensuite les panneaux ou les barres : d'abord les chutes de panneau ou de barre, puis
les formats dans l'ordre de l'onglet « Matériau », chacun du plus rempli au moins rempli. Les
panneaux identiques n'ont qu'une vignette, avec leur nombre (« ×2 ») dans le coin ; sous chaque
vignette, son numéro et son rendement. Tous sont à la même échelle, vignettes comme grand dessin :
on voit d'un coup d'œil qu'une chute est plus petite qu'un panneau.

En grand, le panneau a sa taille écrite à l'extérieur, le long des côtés de l'origine ; dessous,
son format et son rendement, puis le tableau de ses « Pièces », avec leur quantité sur ce
panneau. Une petite croix marque l'origine, un cadre en pointillé ce que laisse la marge. Chaque
pièce a la couleur de son repère, la même que dans la colonne « N° » ; ses
cotes de débit longent les bords du côté de l'origine, à leur bout opposé, en gras quand une
surcote les change. Les chutes gardées sont hachurées, avec leurs cotes. Survolée, une ligne du
tableau éclaire ses pièces sur le panneau et dans la vue 3D.

Les traits de scie sont dessinés à l'épaisseur de la lame : les deux coupes de rive du côté de
l'origine quand il y a une « Marge », puis les coupes du calepinage. Survolé, un trait s'éclaire et dit ce qu'il est (« Coupe de
rive », « Première coupe », « Coupe · niveau 2 »…), sa position depuis l'origine, sa longueur et
le trait de scie. Survolée, une pièce s'éclaire dans la vue 3D : celle-là seulement, pas les
autres exemplaires (une par panneau, quand la vignette en compte plusieurs identiques). Un clic sur une pièce ouvre [sa boîte](#modifier-une-pièce). Dans la barre de titre du calepinage,
le crayon ouvre la boîte de la matière, « Calepinage » rouvre les réglages pour un autre calepinage et
« Fermer » ramène à la liste. En
« Rectangle », le calepinage ne dit que où poser les pièces : ni coupes ni chutes, le chemin de l'outil
est l'affaire de la FAO.

Le calepinage part des formats de la matière et de ses prix ([Les matières](materials.md)). Il est
calculé une fois : rouvert sans que ses pièces ni ses réglages aient changé, il s'affiche
aussitôt.

![Le calepinage des pièces de 18 : les vignettes à gauche, le panneau choisi en grand, ses pièces dessous](../images/fr/parts-07-diagram.png)

### Les formes des pièces

Sur un panneau, chaque pièce est dessinée avec sa vraie forme : son contour, ses découpes et,
plus foncés, ses perçages et ses rainures qui ne traversent pas. Le rectangle où elle est débitée
reste visible autour, plus pâle. Sous « Affichage », dans l'onglet « Configuration » des réglages,
« Formes des pièces » choisit ce qui est dessiné :

- « Face » : la pièce vue du dessus de son épaisseur ;
- « Contre-face » : la pièce retournée, vue du dessous ;
- « Rectangle » : le rectangle de débit seul.

![Une équerre et une planche percée dessinées dans leur rectangle de débit](../images/fr/parts-15-shapes.png)

Ce qu'un outil ne peut pas creuser d'en haut à une seule profondeur est **hachuré, bordé de tirets** : une
pente, une fraisure, un arrondi, une rainure ou un perçage dans un chant. Au survol de la pièce, l'infobulle
dit ce que sont ces hachures et leurs profondeurs. Elle prévient aussi quand la pièce est « Aussi usinée sur
l'autre face, non dessinée ici » : « Contre-face » montre alors ces usinages.

Un triangle rouge dans le coin d'une pièce signale un dessin incomplet : une partie de sa forme n'a pas pu
être lue, ou des usinages sont à faire après le collage de ses
[couches](#coller-une-pièce-en-plusieurs-couches). L'infobulle dit lequel des deux. Vérifier ces usinages dans
la vue 3D.

Ce choix ne change que le dessin, à l'écran, à l'impression et dans les [fichiers DXF et
SVG](#exporter-le-calepinage-en-dxf-ou-en-svg) : les pièces sont toujours placées
par leur rectangle. Une pièce dont la forme se calcule encore, ou ne peut pas l'être, est dessinée
par son rectangle.

## Imprimer le calepinage

Dans la barre de titre du calepinage, l'icône d'imprimante (« Imprimer le calepinage ») et
« PDF », dans le menu de l'icône d'export (« Exporter le calepinage »), ouvrent d'abord une boîte
de réglages :

- « Papier » : A4, A3 ou Letter ;
- « Orientation » : « Paysage », où les panneaux et les barres sont au plus grand, ou
  « Portrait », qui laisse plus de place à la liste des pièces ;
- « Couleurs » : « Couleurs », chaque pièce dans la couleur de son repère comme à l'écran, ou
  « Noir et blanc », les pièces en simple contour, économe en encre.

Par défaut, A4 paysage en couleurs (Letter quand le document est en pouces) ; la boîte reprend
ensuite le dernier choix, et ses « Préréglages » en gardent d'autres. « Imprimer » ouvre la
fenêtre d'impression du système ; « Exporter » demande où enregistrer le fichier PDF.

![La boîte avant d'imprimer le calepinage](../images/fr/parts-09-print.png)

La première page porte en tête le titre du calepinage, le nom du document, la date et l'unité ;
chaque page rappelle en bas le document et son numéro. La première page commence par une ligne
de chiffres : le rendement, les formats utilisés, les chutes gardées, les coupes, le nombre de
pièces. Les « Pièces non placées » suivent, s'il y en a, en rouge.

Viennent ensuite les panneaux ou les barres, chacun dans un cadre, dessinés comme à l'écran :
les cotes placées selon l'origine, les traits de scie, les premières coupes en rose si le
calepinage les met en évidence. En haut du cadre, son numéro parmi tous (« 3 / 4 ») ; des
panneaux identiques n'apparaissent qu'une fois, numérotés ensemble (« 1 … 2 / 4 ») avec leur
nombre dans le coin (« × 2 »). À côté du dessin en paysage, dessous en portrait, le tableau de
ses pièces ; en bas du cadre, son rendement et, s'il y en a, ce que veulent dire les hachures et le
triangle, et les pièces usinées aussi sur l'autre face. Un panneau occupe une page ; les barres se suivent
tant qu'elles tiennent. Tous sont à la même échelle.

Les pages sont faites pour l'atelier : encre noire sur fond blanc, sans aplat gris, des marges
de 5 mm.

## Exporter le calepinage en DXF ou en SVG

Pour une CNC, une FAO ou une découpe laser, un calepinage de panneaux s'enregistre avec ses pièces en
place, leurs contours et leurs usinages.

1. Dans la barre de titre du calepinage, cliquer l'icône d'export (« Exporter le calepinage ») et
   choisir « DXF » ou « SVG ».

   ![Le menu de l'icône d'export : « PDF », « DXF » et « SVG »](../images/fr/parts-16-export-menu.png)

2. Choisir ce que les fichiers contiennent, sur quels calques et dans quelles couleurs. La boîte est
   celle de l'[export d'une pièce](export-flat.md#toutes-les-options), avec les réglages et les
   préréglages du format choisi.

   ![La boîte avant d'exporter le calepinage : une ligne par sorte de tracé](../images/fr/parts-17-export-layers.png)

3. Cliquer « Exporter ».

Il y a un fichier par panneau ; des panneaux identiques n'en font qu'un, avec leur nombre dans son nom :
"Panneau 01 (x2).svg". Un seul fichier s'enregistre où l'on veut ; plusieurs vont dans un nouveau
dossier, à l'endroit choisi. Dans le navigateur, ils sont réunis dans un fichier zip.

Trois lignes s'ajoutent à celles des pièces :

| Tracé | Ce que c'est | Calque au départ |
|---|---|---|
| « Panneau » | Le bord du panneau | `PANNEAU` |
| « Chutes » | Les chutes gardées | `CHUTE` |
| « Coupes » | Les traits de scie, une ligne en leur milieu | `COUPE` |

« Chutes », « Coupes » et « Texte » sont décochés au départ. Le texte d'une pièce est ici son repère,
celui du calepinage.

- **La face écrite** est celle des [formes des pièces](#les-formes-des-pièces). Avec « Rectangle », les
  pièces sont écrites sans leur forme ni leurs usinages.
- **« Débord calculé »** : de combien prolonger, au-delà du bord, une rainure, une poche ou une découpe
  dessinée jusqu'au bord seulement. Au plus l'espacement entre les pièces, pour ne pas entamer la
  voisine.
- **Un usinage dessiné plus loin que l'espacement** y est arrêté, pour la même raison. Seul un perçage
  reste entier.
- **Le zéro du fichier** est au coin en bas à gauche du panneau.
- **Ce qui est hachuré sur le calepinage** va sur le calque « Relief », à part de ce qui se découpe à plat.
- « Fichiers à vérifier » s'affiche quand des pièces ont des usinages sur l'autre face, un usinage
  arrêté à l'espacement, un perçage qui le dépasse, ou une forme qui n'a pas pu être lue, en tout ou en
  partie.
- Les barres ne s'exportent qu'en PDF.

## Trier

La roue dentée, au bout de la barre de titre de la liste, ouvre ses « Options ». Leur onglet
« Tri » règle l'ordre des groupes et celui des pièces de chaque groupe, comme dans
OpenCutList :

- « Tri des groupes » : « Type de la matière », « Nom de la matière », « Largeur standard »,
  « Épaisseur standard » ;
- « Tri des pièces » : « Épaisseur », « Longueur », « Largeur », « Quantité », « Nom ».

La première propriété de la liste range, les suivantes départagent les égales. Glisser une
propriété la déplace ; le bouton au bout de sa case la trie dans l'autre sens, croissant ou
décroissant. Au départ, les groupes vont par type et par nom, les plus épais d'abord, et les
pièces des plus épaisses, longues et larges aux plus fines. Les dimensions se comparent telles
qu'elles s'affichent : une épaisseur de 18,0004 vaut 18 quand le document montre les millimètres
entiers. Les pièces sans matériau, puis les articles à acheter, restent en dernier.

Les titres des colonnes ne trient pas.

« Valider » applique les options au document : elles sont enregistrées avec lui, et « Annuler »
revient aux précédentes. Les « Préréglages » gardent des options pour les reprendre ; un document
dont on n'a pas réglé les options suit « Mes valeurs par défaut ».

![Les options de la liste : le tri des groupes et celui des pièces](../images/fr/parts-03-sort.png)

## Numéroter les pièces

La colonne « N° » donne à chaque pièce un repère, le même dans la liste, à l'impression et sur les
calepinages. Les repères suivent l'ordre du tri. L'onglet « Numérotation » des « Options » les
règle :

- « Repères » : « Lettres » (A, B, C… puis AA, AB) ou « Chiffres » (1, 2, 3…) ;
- « Suite » : « Par groupe », chaque groupe recommence au début ; « Continue », une seule suite
  pour toute la liste.

![L'onglet « Numérotation » : des chiffres, en une seule suite](../images/fr/parts-18-numbering.png)

Par groupe, deux pièces de matières différentes peuvent porter le même repère, A par exemple. En
continu, chaque ligne a le sien, et sa propre couleur sur les calepinages.

Ajouter une pièce ou changer ses dimensions peut décaler les repères des suivantes.

## La liste d'une sélection

Ce qui est sélectionné dans la vue limite la liste à ses pièces : leurs lignes, leurs quantités,
leurs groupes et leurs calepinages ne comptent que les exemplaires sélectionnés. Une ligne le
rappelle en tête de liste. Rien de sélectionné, la liste compte tout le modèle.

![Les trois tablettes sélectionnées dans la vue : la liste ne compte qu'elles](../images/fr/parts-04-selection.png)

Dans l'autre sens, passer le pointeur sur une ligne marque dans la vue tous les exemplaires de
cette pièce.

## Chercher une pièce

Le champ de recherche, en haut de la liste, ne garde que les pièces dont le nom ou la matière
contient chaque mot tapé, sans tenir compte des majuscules ni des accents : "chene mont" garde
les montants en chêne. Comme une sélection, la recherche vaut pour toute la liste : le
« Récapitulatif », les totaux, l'impression et les calepinages ne comptent que ces pièces. Une
ligne le rappelle en tête de liste. Échap ou la croix au bout du champ l'effacent.

Avec une sélection ou une recherche, chaque pièce garde son repère, celui qu'elle a dans la liste
de tout le modèle : ses calepinages portent les mêmes repères que la liste complète.

!["Pièce#2" cherchée : la liste ne garde qu'elle, avec son repère B](../images/fr/parts-11-search.png)

## Cocher des pièces

Au bout du nom de chaque pièce, après le crayon, une case la coche (« Cocher la pièce »), sans
la sélectionner dans la vue. On coche les pièces d'un seul groupe à la fois : cocher une pièce
d'un autre groupe décoche celles du premier. Un double-clic sur une case coche ou décoche tout
le groupe.

La case au bout de l'en-tête « Nom » coche toutes les pièces du groupe (« Cocher toutes les
pièces du groupe »), ou les décoche quand certaines le sont déjà. Un tiret dans la case dit
qu'une partie seulement du groupe est cochée.

Les lignes cochées prennent la couleur de la sélection. Passer le pointeur sur l'une d'elles les
éclaire toutes et marque dans la vue tous leurs exemplaires.

![Les montants et les tablettes cochés : la case de l'en-tête « Nom » l'est aussi, l'icône du bouton « Calepinage » cochée](../images/fr/parts-12-checked.png)

Cliquer une ligne cochée, ou son crayon (« Modifier les 2 pièces cochées »), ouvre une seule
boîte pour toutes les pièces cochées, « Propriétés · 2 pièces ». Un bandeau le rappelle en haut
(« Ces modifications s'appliquent aux 2 pièces cochées. »). La boîte montre la valeur que les
pièces ont en commun, sinon « Plusieurs valeurs » ; ce qu'on choisit ou tape s'applique à
chacune, et une description ou une URL qu'on ne touche pas garde celle de chaque pièce.
« Valider » applique le tout en une seule étape, qu'une annulation défait d'un coup. Le nom, la
vue 3D et les propriétés restent propres à chaque pièce : on les modifie une par une.

![Les propriétés des deux pièces cochées : le bandeau, leurs valeurs communes](../images/fr/parts-14-checked-box.png)

Quand des pièces d'un groupe sont cochées, l'icône de son bouton « Calepinage » prend une coche :
le calepinage ne place qu'elles. Un bandeau le rappelle en haut de chaque onglet de ses réglages
(« Ce calepinage se limite aux 2 pièces cochées. »), et son titre dit combien, à l'écran comme à
l'impression (« Calepinage · Matériau 1 / 18 · 2 pièces cochées »).

![Les réglages du calepinage des pièces cochées : le bandeau au-dessus des réglages](../images/fr/parts-13-checked-cutting.png)

Une nouvelle recherche ou une autre sélection dans la vue décoche tout : on coche parmi les
pièces que la liste montre.

## Mettre en plan

L'icône de feuille, dans la barre de titre de la liste, prépare une feuille avec les pièces de la
liste. Le bouton « Mettre en plan » d'un groupe, à côté de son « Calepinage », ne prend que ce groupe.

![Les réglages de la mise en plan](../images/fr/layout-01-box.png)

- « Pièces » : « Tout le modèle », les pièces affichées ou les pièces cochées. Ce choix n'apparaît que
  si la liste laisse des pièces de côté ou si des pièces sont cochées.
- « Vues » : « Isométrique », « Trois vues », ou « Trois vues et isométrique ».
- « Cotes », avec trois vues : « Encombrement », « Encombrement et usinages »
  ([plus bas](#coter-les-usinages)) ou « Aucune ». La vue isométrique n'est pas cotée.
- « Repères » : « Sur chaque exemplaire », « Un par pièce » ou « Aucun ».
- « Nomenclature » : « Un tableau », « Un tableau par groupe » ou « Aucune ».

Sous « Feuille » :

- « Feuilles » : « Une seule », ou [une par pièce](#une-feuille-par-pièce).
- « Titre » : le nom de la feuille, écrit en haut. Le vider pour ne pas avoir de titre.
- « Présentation », si le document en a déjà une : celle où va la feuille, ou « Nouvelle présentation ».
- « Format » et « Orientation » : le papier.

La boîte retrouve ses derniers réglages, papier compris. Ceux d'une feuille de plusieurs pièces et ceux d'une
feuille d'une seule pièce sont retenus à part. « Préréglages », en haut, en enregistre d'autres sous un nom.

« Mettre en plan » crée la feuille et l'ouvre dans l'espace de travail « Mise en plan ». Les vues sont
aussi grandes que possible, à une échelle normalisée, et les numéros sont ceux de la liste.

![La feuille obtenue : le titre, la vue, ses repères, sa nomenclature](../images/fr/layout-02-sheet.png)

Tout s'y modifie ensuite comme sur n'importe quelle feuille : [tourner la
vue](drawing.md#régler-une-vue), [l'éclater](drawing.md#éclater-une-vue), déplacer un repère ou une cote,
choisir les colonnes.

La feuille d'un groupe entier suit le modèle : une pièce ajoutée au groupe y apparaît. Si des pièces du
groupe sont cochées, ou si la liste n'en affiche qu'une partie (une sélection dans la vue, une
recherche), la feuille ne montre que celles-là et n'en ajoute pas d'autres. La boîte le rappelle.

### Une feuille par pièce

Pour l'atelier, choisir « Une par pièce » dans « Feuilles ». Chaque pièce a sa feuille, à son nom : vue de
dessus, de côté et de face, plus une vue isométrique, sa longueur, sa largeur et son épaisseur cotées,
et sa ligne de la nomenclature avec la quantité à fabriquer.

![La feuille du dessus : trois vues cotées et une vue isométrique](../images/fr/layout-05-part.png)

Les feuilles suivent l'ordre de la liste, et une seule annulation les retire toutes. Les composants
achetés n'en ont pas.

Une seule pièce, cochée ou sélectionnée dans la vue, donne la même feuille sans rien régler.

Les cotes sont celles qu'on pose à la main : on peut les déplacer ou les supprimer, et elles suivent la
pièce quand elle change. Celle d'une forme sans sommet ni arête circulaire à son extrémité, comme une
sphère, n'est pas posée.

### Coter les usinages

Pour percer ou rainurer une pièce d'après sa feuille, choisir « Encombrement et usinages » dans « Cotes ».

![« Encombrement et usinages » dans les réglages](../images/fr/machinings-01-box.png)

![Un panneau percé et rainuré, ses usinages cotés](../images/fr/machinings-02-sheet.png)

La feuille dit alors, en plus de la longueur, de la largeur et de l'épaisseur :

- **où** sont les trous, les rainures, les poches et les encoches, en
  [cotes cumulées](dim-run.md) depuis le coin en bas à gauche ;
- **quels trous vont par série** : au moins trois trous alignés à pas égal sont cotés une fois, "7 × 32 = 224" ;
- **ce que sont** ces usinages, une seule fois par sorte : "8 × Ø5 prof. 12".

Les perçages dans les chants sont cotés sur les vues de côté. Une encoche ou une ouverture rectangulaire n'a pas de texte : ses
côtés sont cotés.

À savoir :

- Seule une feuille d'une seule pièce a ces cotes. Pour en avoir une par pièce, choisir aussi « Une par pièce ».
- Un trou ajouté plus tard change le nombre écrit, mais pas les cotes cumulées : les reprendre à la main, ou
  refaire la feuille.
- Une forme que Skraft ne reconnaît pas, comme une encoche arrondie, n'est pas cotée.

## Imprimer la liste

Dans la barre de titre « Liste des pièces », l'icône d'imprimante (« Imprimer la liste des
pièces ») et l'icône d'export (« Exporter la liste des pièces en PDF ») ouvrent la même boîte que
pour le calepinage, avec ses propres réglages : A4 portrait par défaut, sans « Couleurs », et la
case « Un groupe par page ».

![La boîte avant d'imprimer la liste des pièces](../images/fr/parts-10-print-list.png)

La liste imprimée est celle de l'écran : seules les pièces de la sélection quand il y en a une,
sans les groupes ni le récapitulatif masqués par leur œil, dans l'ordre du tri. La première page
porte en tête le titre, le nom du document, la date et l'unité ; chaque page rappelle en bas le
document et son numéro. Viennent d'abord le « Récapitulatif », avec la ligne « Total » quand les
matières ont une masse ou un prix, puis chaque groupe dans un tableau encadré : en titre, la
pastille de couleur du matériau, son nom et son épaisseur, et à droite son nombre de pièces et
son total ; dessous, les colonnes de l'écran. Une pièce en miroir porte au bout de son nom la
même icône qu'à l'écran.

Les groupes se suivent ; un groupe qui tient sur une page n'est pas coupé, sinon il continue sur
la suivante, son titre suivi de « (suite) ». Avec « Un groupe par page », le récapitulatif est
seul sur la première page et chaque groupe commence la sienne : pour donner à chacun la liste de
son matériau ou de sa machine.

## Modifier une pièce

Un clic sur une ligne, ou sur le crayon au bout de son nom, ouvre la boîte de la pièce. Elle
s'ouvre aussi par « Modifier… » dans les « Infos sur l'entité », et dans la
[bibliothèque](library.md) d'un double-clic ou par « Modifier » dans son menu.

En haut, la pièce en 3D. On la tourne en glissant, on la déplace avec Maj, et les autres gestes
sont ceux de la vue 3D, réglés dans les préférences. Les boutons à gauche la montrent en vue
isométrique, de dessus, de face ou de droite ; "Tout voir", ou un double-clic, la recadre.

Dessous :

- « Nom » ;
- « Matériau », choisi dans la liste des matières, chacune avec l'icône de son type et sa
  couleur, et « Finition » ;
- « Provenance » : « Fabriqué », « Acheté » ou « Existant » ;
- « Symétrique » : la pièce est sa propre image en miroir, ses exemplaires en miroir comptent
  avec les autres ;
- « Description » et « URL », facultatives : ce qu'est la pièce, d'où elle vient.

Une page « Options de débit » s'ajoute quand la pièce est dans un bois massif, un panneau ou un profilé
([plus bas](#les-options-de-débit)), et une page « Propriétés » quand elle en a. La boîte s'ouvre sur la
dernière page choisie. Rien ne change tant que la boîte est
ouverte : « Valider » applique tout d'un coup, une seule annulation ; « Annuler » ou Échap
n'appliquent rien. Un module a la même boîte, sans matière ni finition.

![La boîte d'une tablette : sa vue 3D, son nom, sa matière](../images/fr/parts-08-box.png)

## Les options de débit

Une pièce n'est pas toujours débitée à ses dimensions finies : on la coupe un peu plus grande pour la
mettre à la cote ensuite, ou on la colle à partir de plusieurs morceaux. On la dessine finie, et on
l'indique dans sa boîte, page « Options de débit ». Le modèle ne change pas : seuls la liste et le
calepinage en tiennent compte.

![Les options de débit d'un dessus de 36 : deux couches, et 20 mm de plus en longueur](../images/fr/parts-21-cutting-options.png)

![Dans la liste, le dessus donne deux morceaux de 18, dans le même groupe que les côtés](../images/fr/parts-22-cutting-list.png)

### Ajouter une surcote à une pièce

« Surcote longueur », « Surcote largeur » et, pour un bois massif, « Surcote épaisseur » s'écrivent en deux
parties qui s'additionnent :

- **« Matière »** : la surcote de toutes les pièces de cette matière. Son crayon ouvre la [boîte de la
  matière](materials.md#options-de-débit) pour la changer ;
- **« Pièce »** : ce qu'on ajoute à cette pièce seulement.

Dans la liste, une icône bleue devant la dimension de débit signale une surcote propre à la pièce ;
survolée, elle en donne le détail. Un carré plein en son centre dit que la matière en ajoute une aussi.

Seules s'affichent les dimensions qui se coupent : l'épaisseur d'un panneau et la section d'un profilé
n'ont pas de surcote.

### Coller une pièce en plusieurs couches

Pour un dessus de 36 fait de deux panneaux de 18, dessiner le dessus en 36 et taper `2` dans « Nombre de
couches ». La liste donne alors ce qu'il faut couper :

- **L'épaisseur est celle d'une couche** : la pièce rejoint le groupe des panneaux de 18.
- **« Qté » compte les morceaux** : 2 pour un dessus, 4 pour deux. Un astérisque bleu rappelle que ce nombre est
  calculé ; survolé, il en donne le détail.
- **Les surcotes s'ajoutent à chaque morceau.**

La même icône que dans la boîte marque la pièce, au bout de son nom et sur le calepinage.

**Une pièce cintrée** se fait ainsi de plusieurs plis collés sur un moule. La couche la plus à l'extérieur du
cintrage est la plus longue : toutes sont débitées à cette longueur, pour les araser après le collage.

**Sur le calepinage et dans ses fichiers**, un morceau n'a que les découpes qui traversent toute la pièce. Une
rainure ou un perçage qui s'arrête dans l'épaisseur se fait une fois les couches collées : un triangle rouge le
rappelle. Les couches d'une pièce cintrée sont de simples rectangles.
