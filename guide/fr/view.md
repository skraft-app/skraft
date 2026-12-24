# La vue

La vue montre le modèle en 3D. On y tourne, on zoome et on se déplace à la souris ou au
trackpad, selon le style de navigation choisi dans les « Préférences ».

## Tourner, zoomer, se déplacer

Avec le style de navigation par défaut, celui de SketchUp :

| Geste | Effet |
|---|---|
| Glisser avec le bouton du milieu | Tourner autour du point visé (orbite) |
| ⌥ + glisser avec le bouton du milieu (Ctrl hors du Mac) | Tourner librement (orbite libre) |
| Maj + glisser avec le bouton du milieu | Se déplacer (panoramique) |
| Molette | Zoomer vers le curseur |
| Double-clic du bouton du milieu | Recentrer sur le point visé |
| Deux doigts sur le trackpad | Orbite ; avec Maj, panoramique ; avec ⌥ (Alt), orbite libre |
| Pincer sur le trackpad, ou ⌃ ou ⌘ + deux doigts (Ctrl hors du Mac) | Zoomer |

L'orbite garde la verticale du modèle debout à l'écran. Elle n'a pas de butée : en continuant
au-delà du dessus, on passe par-dessus le modèle et la vue se retrouve à l'envers.

L'orbite libre fait tourner la vue autour de ses propres axes : elle penche, par exemple pour
regarder bien en face une pièce posée de biais. On peut enfoncer ⌥ ou la relâcher en cours de
geste pour passer de l'une à l'autre. Ensuite, l'orbite ordinaire redresse peu à peu la vue en
tournant ; une vue standard la redresse d'un coup.

![La vue penchée par l'orbite libre](../images/fr/view-08-free-orbit.png)

## Régler la souris

Dans les « Préférences », onglet « Navigation », le réglage « Comme » reprend les habitudes de
SketchUp, Fusion 360, SolidWorks, Onshape, Rhino ou Blender. Celui d'Onshape tourne librement
au bouton droit, et garde la verticale avec Alt (⌥).

Chaque geste se change ensuite. Le dessin de la souris relie chaque bouton à ses gestes : le
bouton du milieu, le bouton droit, et les deux boutons de côté, « Bouton 4 » et « Bouton 5 ».
Le bouton gauche reste aux outils. On clique un bouton sur le dessin, ou son onglet sous le
dessin. Chaque geste du bouton y tient sur une ligne, où l'on choisit les touches à tenir (⇧,
⌃, ⌥, ⌘ sur Mac ; Maj, Ctrl, Alt ailleurs), le déclencheur (« Glisser », « Clic » ou
« Double-clic ») et ce qu'il fait (« Orbite », « Panoramique », « Zoom étendu », « Vue
précédente »…). « Ajouter un geste » en ajoute une ligne, la croix la supprime.
Dès qu'un geste change, le style devient « Personnalisé (Onshape) », par
exemple ; « Rétablir Onshape » revient à l'original.

Le sens du zoom s'inverse à part pour chacun : « Molette », « inverser le sens » pour la
souris ; dans la partie « Trackpad », la même case sur la ligne « ⌃ / ⌘ + deux doigts »
(« Ctrl + deux doigts » hors du Mac). Pincer garde toujours son sens.

Pour tester sa souris, on appuie sur l'un de ses boutons, le pointeur au-dessus du dessin : le
bouton reçu s'allume et devient celui qu'on règle. Si rien ne s'allume, Skraft ne reçoit pas ce
bouton. Si un raccourci clavier arrive à sa place, la ligne sous le dessin le dit :

![Un raccourci reçu à la place d'un bouton](../images/fr/view-12-mouse-shortcut.png)

C'est alors le pilote de la souris qui l'envoie à la place du bouton : c'est le cas de certaines
souris de CAO (3Dconnexion, Logitech…), dont le logiciel règle les boutons application par
application. Dans ce logiciel, faire envoyer à Skraft un clic du bouton du milieu, ou les
boutons "Précédent" et "Suivant" du navigateur pour les boutons de côté. Skraft ne reconnaît
pas d'autres boutons que ces cinq-là.

## La barre de vue

La barre de vue, contre le bord gauche de la vue, rassemble ses réglages ; on la passe au bord
droit en la tirant par sa poignée. Le premier bouton
ouvre les « Vues standard » : « Dessus », « Face », « Droite », « Arrière », « Gauche » et
« Iso ». Les suivants : le « Zoom étendu », la « Projection parallèle », le « Rayon X » et
« Afficher la coupe ». Le dernier bouton ▾ en ajoute d'autres, à épingler dans la barre ; une
ligne survolée dit, en bas de sa liste, ce que fait la commande.

Au pied de la barre, sous un trait, n'apparaissent que les réglages du niveau ouvert :
« Masquer le reste du modèle » dans une pièce ouverte ou un module, « Masquer le reste de la
pièce » dans une composition ou un profil, « Voir le résultat combiné » dans une pièce ou une
composition. Ailleurs, ils sont grisés dans la liste du ▾, qui dit où ils agissent.

![Le pied de la barre dans une pièce ouverte](../images/fr/view-11-bar-level.png)

Les vues standard et les cadrages sont aussi dans l'onglet « Inspecter », groupe « Vue », du
ruban, avec leurs raccourcis (⌘ sur Mac, Ctrl ailleurs) :

| Commande | Raccourci |
|---|---|
| « Dessus » | ⌘1 |
| « Face » | ⌘2 |
| « Droite » | ⌘3 |
| « Arrière » | ⌘4 |
| « Gauche » | ⌘5 |
| « Iso » | ⌘6 |
| « Zoom étendu » | Maj+Z |
| « Masquer le reste du modèle » | W |
| « Masquer le reste de la pièce » | Maj+W |

![La barre de vue : « Vues standard » en haut](../images/fr/view-01-bar.png)

La vue de dessus et la vue de face :

![Vue de dessus](../images/fr/view-02-top.png)

![Vue de face](../images/fr/view-03-front.png)

## Cadrer

« Zoom étendu » (Maj+Z) cadre tout le modèle. « Zoom sélection » ne cadre que la sélection,
sans changer la direction de la vue : dans un grand modèle, on va ainsi droit à une petite
pièce. On le trouve dans le groupe « Vue » du ruban, le ▾ de la barre de vue, la
[« Palette de commandes »](palette.md),
et au clic droit sur une ligne du « Navigateur », qui choisit cette ligne si elle n'est pas
déjà sélectionnée. Sans sélection, il est grisé.

![Le cylindre cadré par « Zoom sélection »](../images/fr/view-05-zoom-selection.png)

## Masquer le reste

Quand on modifie une pièce ou un module, le reste du modèle s'estompe. « Masquer le reste du
modèle » (W) le fait disparaître.

Dans une pièce ouverte, on descend encore d'un niveau en ouvrant une
[composition](bodies.md) ou un [profil](profile.md) : le reste de la pièce s'estompe à son
tour. Autour d'une composition, les autres corps de la pièce restent visibles en transparence,
plus pâles, et les outils s'accrochent toujours à leurs points et à leurs arêtes. « Masquer le
reste de la pièce » (Maj+W), au pied de la barre de vue, le fait disparaître. Autour d'un profil ouvert, il ne reste alors que son contour.

Les deux réglages sont enregistrés avec le document. Ensemble, le « Zoom étendu » cadre ce qui
reste affiché.

## Voir le résultat combiné

Une pièce ouverte montre ses [corps](bodies.md) en transparence : les bruts très clairs, les
usinages en rouge. C'est ce qu'il faut pour les choisir, mais on voit mal la pièce qu'ils font.
Ici, une planche avec une poche et une rainure.

![Les corps de la planche ouverte](../images/fr/view-09-bodies.png)

« Voir le résultat combiné », au pied de la barre de vue, montre à leur place la pièce qu'ils
forment, pleine, dans sa matière, sans sortir de la pièce : on continue d'y dessiner des corps,
de les sélectionner, de les déplacer. Le corps sous le pointeur, ou sélectionné, apparaît
par-dessus en transparence, ses arêtes cachées en pointillés ; celui qu'on dessine aussi, à
travers la matière. Un usinage qui échoue reste dessiné, en rouge plein.

![La planche en résultat combiné, la poche sous le pointeur](../images/fr/view-10-combined.png)

Dans une [composition](bodies.md) ouverte, c'est le résultat de la composition seule qui est
montré. Le réglage est enregistré avec le document.

## Ce que la vue montre

Dans le ▾ de la barre de vue ou la [« Palette de commandes »](palette.md) :

- « Grille » montre une grille au sol ;
- « Axes » montre ou masque les axes ;
- « Guides » montre ou masque les guides ;
- « Silhouettes » trace le contour apparent des faces courbes, comme le flanc d'un cylindre.

**Les arêtes tangentes** séparent deux faces qui se prolongent sans angle : un arrondi et les
faces qu'il raccorde, par exemple. Elles sont dessinées atténuées, dans un ton à peine plus
sombre que la pièce, pour ne pas faire croire à une arête vive.

![Un plateau aux bords arrondis, les arêtes des arrondis atténuées](../images/fr/view-14-tangent-edges.png)

« Préférences », onglet « Modèle », « Arêtes tangentes » : « Visibles » (comme les autres
arêtes), « Atténuées » (par défaut) ou « Masquées ». Masquées, elles restent atténuées sur ce
qu'on voit en transparence — les corps d'une pièce ouverte, « Rayon X » —, sans quoi un arrondi
perdrait sa forme. Le réglage est enregistré avec le document.

**La grille** est posée sur le sol de ce qu'on modifie, autour de l'endroit regardé, et
s'efface vers ses bords. Ses divisions suivent les unités du document : de dix en dix en
métrique (1, 10, 100 mm…) ; en pouces et en pieds, par quarts de pouce jusqu'au pouce (1/16",
1/4", 1"), puis le pied, et de dix en dix au-delà (1', 10'…). En zoomant, une division plus fine
apparaît en fondu quand ses carreaux deviennent assez grands, et la plus grosse s'estompe en
reculant.

Quand un outil attend un point et que le pointeur ne survole rien, le point s'accroche au
croisement le plus proche de la plus fine division dessinée : « Sur la grille ». Pour poser un
point librement au sol, masquer la grille.

**Le pas de la grille** s'affiche en bas à droite de la vue : « Grille : 10 mm », l'écart entre
deux croisements où le point s'accrocherait sous le pointeur. En perspective, le sol proche est
plus finement divisé que le sol lointain : le pas change en promenant le pointeur. Hors de la
grille, c'est le pas au milieu de la vue.

![La grille, le pointeur accroché à un de ses croisements, son pas en bas à droite](../images/fr/view-13-grid.png)

## Masquer une pièce

« Effacer », avec Maj maintenu, masque la pièce cliquée au lieu de l'effacer. Dans le
« Navigateur », l'œil au bout de sa ligne la masque ou la montre.

![Le cylindre masqué](../images/fr/view-04-hidden.png)

« Voir les éléments masqués » les montre en transparence, pour les retrouver : on peut alors
les cliquer comme les autres.

![Le cylindre masqué, vu en transparence](../images/fr/view-06-show-hidden.png)

Pour en faire réapparaître une, « Effacer » avec Maj maintenu la réaffiche : au survol, tant que
Maj est enfoncé, elle se montre déjà telle qu'elle reviendra. « Tout afficher » les rend toutes
visibles.

## Le menu d'une pièce

Un clic droit sur une pièce, dans la vue, ouvre son menu, quel que soit l'outil tant qu'il n'a
rien commencé :

- « Masquer », ou « Afficher » sur une pièce masquée ;
- « Grouper », quand plusieurs pièces sont sélectionnées ;
- « Aplatir » et « Dégrouper », sur un module ;
- « Effacer ».

Si la pièce fait partie de la sélection, le menu agit sur toute la sélection ; sinon, sur elle
seule. L'ouvrir ne change rien : la pièce reste surlignée tant qu'il est ouvert.

![Le menu du cylindre masqué, ouvert d'un clic droit](../images/fr/view-07-menu.png)

Sur une ligne du « Navigateur », le clic droit ouvre le même menu, avec en plus « Zoom
sélection » et « Renommer ». Sur un écran tactile, un appui long, relâché sans bouger, ouvre le
menu ; un appui long suivi d'un glissement trace un rectangle de sélection.

## Les panneaux

Les panneaux se montrent ou se masquent par la « Palette de commandes » : « Panneau Infos sur
l'entité », « Panneau Matières », « Panneau Navigateur » et « Panneau Bibliothèque ». Ils se
replient d'un clic sur leur titre et se déplacent en tirant ce titre.
