# Mettre en plan

L'icône de feuille, dans la barre de titre de la liste, prépare une feuille avec les pièces de la
liste. Le bouton « Mettre en plan » d'un groupe, à côté de son « Calepinage », ne prend que ce groupe.

![Les réglages de la mise en plan](../images/fr/layout-01-box.png)

- « Pièces » : « Tout le modèle », les pièces affichées ou les pièces cochées. Ce choix n'apparaît que
  si la liste laisse des pièces de côté ou si des pièces sont cochées.
- « Vues » : « Isométrique », « Trois vues », ou « Trois vues et isométrique ».
- « Cotes », avec trois vues : « Encombrement », « Encombrement et usinages »
  ([Coter les usinages](dimension-machinings.md)) ou « Aucune ». La vue isométrique n'est pas cotée.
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
vue](view-settings.md), [l'éclater](explode-view.md), déplacer un repère ou une cote,
choisir les colonnes.

La feuille d'un groupe entier suit le modèle : une pièce ajoutée au groupe y apparaît. Si des pièces du
groupe sont cochées, ou si la liste n'en affiche qu'une partie (une sélection dans la vue, une
recherche), la feuille ne montre que celles-là et n'en ajoute pas d'autres. La boîte le rappelle.

## Une feuille par pièce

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
