# L'écran de Skraft

Toutes les pages du guide renvoient aux zones de cette fenêtre. On les voit ici avec l'outil
« Cuboïde » actif et un cuboïde dessiné.

![La fenêtre de Skraft et ses zones numérotées](../images/fr/screen-01-window.png)

1. **Le ruban.** À gauche, l'espace de travail : « Modélisation » pour dessiner, « Liste des
   pièces » pour les compter, « Mise en plan » pour les feuilles à imprimer. À droite, les
   onglets « Construire », « Composer », « Inspecter » et « Exporter », et dans chacun les outils par
   groupes : « Dessiner », « Manipuler », « Remodeler »… Un outil allumé est l'outil en cours.
   Quand il n'est pas en vue, ce qui le contient s'allume à sa place : le nom de son groupe
   s'il n'est que dans le menu du groupe, le nom de son onglet si un autre onglet est affiché.
2. **Les options de l'outil.** Ce que l'outil en cours permet de régler : pour le « Cuboïde », son
   « Décalage », son « Congé » et ses autres options. Elles changent avec l'outil. Quand la
   fenêtre est trop étroite pour toutes les montrer, celles qui ne tiennent pas passent dans le
   menu "»" au bout de la barre.
3. **« Infos sur l'entité ».** Ce qui est sélectionné : son nom, ses dimensions, sa matière, et
   de quoi les modifier.
4. **« Matières ».** Les « Matériaux », les « Revêtements » et les « Finitions » à appliquer aux
   pièces.
5. **« Navigateur ».** Le contenu du modèle : ses pièces et ses modules, en arbre. Cliquer
   une ligne sélectionne ce qu'elle désigne dans la vue. Un trait de couleur longe le bord gauche,
   du nom du fichier jusqu'à l'endroit où l'on travaille (le module où l'on est entré, la pièce
   ouverte). Une ligne se déplace en la tirant, par exemple une pièce sur la ligne d'un module
   pour l'y ranger. Pendant qu'on la tire, approcher le haut ou le bas de la liste la fait
   défiler, et s'arrêter un instant sur une ligne repliée la déplie.
6. **La barre de vue.** Les vues standard, le « Zoom étendu » qui montre tout le modèle, la
   « Projection parallèle », le « Rayon X » qui laisse voir l'intérieur des pièces et « Afficher la
   coupe » ; à son pied, dans une pièce ouverte, les réglages de ce niveau, comme « Masquer le
   reste du modèle ».
7. **La barre d'état.** À gauche, ce que l'outil en cours attend : quoi cliquer, quelles
   touches l'aident. À droite, les « Mesures » : la valeur qu'on tape au clavier s'y écrit,
   sans avoir à cliquer dedans.
8. **La [« Palette de commandes »](palette.md).** Retrouve n'importe quelle commande par son nom.
9. **[« Soutenir »](support.md).** Pour soutenir le développement de Skraft par un don.
10. **La marque du pilotage distant.** Pâle tant qu'il est arrêté ; un clic ouvre son menu, qui
   le met en route pour un script ou un [assistant d'IA](ai-assistant.md) ([Le pilotage
   distant](advanced.md#le-pilotage-distant)).
11. **Les [« Préférences »](preferences.md).** Les réglages de l'application, rangés en onglets : « Général »,
    « Modèle », « Navigation », « Interface », « Rendu » et « Raccourcis ».

Au centre, la **vue** montre le modèle en 3D, avec ses trois axes : rouge, vert et bleu (la
verticale). Les panneaux des zones 3 à 5 se replient d'un clic sur leur titre et se déplacent
en tirant ce titre.

En bas au centre s'affichent les **messages** : une pièce créée, une opération refusée, un
fichier enregistré. Un clic en ferme un ; la plupart s'en vont seuls. Une boîte de dialogue
ouverte passe devant tout l'écran, qu'elle voile, sauf ces messages : ils restent lisibles
par-dessus.

En haut, la barre de titre porte aussi le menu « Fichier », annuler et rétablir, et un onglet
par document ouvert. Le menu « Fichier » ouvre aussi ce guide : « Guide d'utilisation ».

## Les « Infos sur l'entité »

La carte montre ce qui est sélectionné, et permet de le modifier. Son titre dit ce que c'est, ses
dimensions et, dessous, le nombre de ses exemplaires quand il y en a plusieurs.

![Les « Infos sur l'entité » d'une pièce placée deux fois](../images/fr/screen-02-entity-info.png)

Pour une pièce, un module ou un corps, un trait sépare deux parties :

- **au-dessus, ce que tous les exemplaires partagent** : le nom, le matériau, la provenance, la
  finition, le rayon d'un arrondi… Un changement s'y voit sur chacun d'eux ;
- **sous le titre « Exemplaire », ce qui est propre à celui qui est sélectionné** : son « Nom
  d'exemplaire », et sa « Position » ou, pour un corps, son « Rôle ».

Le « Rôle » d'un corps est « Usinage » (il enlève de la matière), « Brut » (il en ajoute) ou
« Intersection » (seule la matière qu'il recouvre est gardée). Il est grisé quand le corps suit une
autre pièce ; son infobulle dit pourquoi.

Pour une pièce ou un module, la partie du haut se termine par son « Volume » et, quand toutes ses
matières ont une masse volumique, sa « Masse ». Pour mesurer plusieurs pièces ensemble, utiliser
[Mesurer un volume](measure-volume.md).

La carte s'agrandit d'elle-même pour montrer tout son contenu, quand la fenêtre est assez haute.
Pour fixer sa hauteur, tirer son bord bas ; un double-clic sur ce bord l'ajuste à ce qu'elle affiche
et la laisse de nouveau s'agrandir.

## L'ordre du « Navigateur »

À chaque niveau de l'arbre, les modules viennent avant les pièces et, dans une pièce, les
compositions avant les autres corps. Au départ, chaque sorte suit l'ordre de création.

Le bouton à droite de la recherche, « Trier par nom », range chaque sorte par ordre alphabétique :

1. par le nom du module, de la pièce ou du corps : les exemplaires d'une même pièce restent ainsi
   ensemble ;
2. puis par le nom de l'exemplaire. Ceux qui n'en ont pas viennent en dernier.

Les nombres se suivent dans leur ordre : 2 vient avant 10. Un nouveau clic revient à l'ordre de
création. Seul l'affichage change, pas le modèle.
