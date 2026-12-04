# La bibliothèque

Le panneau « Bibliothèque » montre les pièces et les assemblages du document, chacun avec le
nombre de ses exemplaires dans le modèle. Il est masqué au départ : on l'affiche par la
[« Palette de commandes »](palette.md) : « Panneau Bibliothèque ». Sur une feuille de la
[mise en plan](annotate.md#les-compositions), le même panneau montre les compositions.

Deux onglets, « Pièces » et « Assemblages », chacun avec le nombre de ce qu'il montre. Dans
chacun, « Dans le modèle » liste ce qui est placé ; « Inutilisés », ce qui ne l'est plus : une
pièce effacée ou remplacée reste là, prête à être reposée.

![La bibliothèque : deux pièces dans le modèle](../images/fr/library-01-panel.png)

Le champ « Rechercher » ne garde que les noms qui contiennent ce qui est tapé, sans tenir compte
des majuscules ni des accents : `etag` trouve « Étagère ». À sa droite, « Vignettes » montre
chaque pièce en image, « Liste » une ligne par pièce.

## Placer une pièce

Glisser une pièce ou un assemblage de la bibliothèque dans la vue en pose un exemplaire de plus :
il suit le pointeur, tenu par l'origine de ses axes, avec les inférences de
[« Déplacer »](move.md) ; un clic le pose, Échap y renonce. Il est posé dans l'assemblage ouvert,
s'il y en a un, sinon dans le modèle.

![Un exemplaire de plus du grand bloc, tiré de la bibliothèque](../images/fr/library-02-placed.png)

## Gérer les pièces

Un clic sur une pièce la choisit : les « Infos sur l'entité » la montrent, son nom, sa matière,
ses dimensions, à modifier là. Un double-clic, ou « Modifier » dans son menu (clic droit), ouvre
[sa boîte](parts.md#modifier-une-pièce) : son nom, sa matière, sa provenance, sa description.

Le menu propose aussi :

- « Sélectionner les exemplaires » : sélectionne dans la vue tous les exemplaires de la pièce ;
- « Remplacer la sélection » : les exemplaires sélectionnés dans la vue deviennent des
  exemplaires de cette pièce, chacun à sa place ;
- « Renommer », ou F2 sur la pièce choisie : la renomme sur place ;
- « Supprimer » : supprime la pièce et tous ses exemplaires.

![« Remplacer la sélection » : le petit bloc remplacé par le grand, inutilisé](../images/fr/library-03-replaced.png)

« Purger », en tête des « Inutilisés », ou « Purger les inutilisés » dans la « Palette de
commandes », retire du document tout ce qui n'est plus utilisé.

![Après la purge](../images/fr/library-04-purged.png)

Tant qu'une pièce est ouverte, la bibliothèque est grisée : la fermer pour placer ou gérer les
pièces. L'assemblage ouvert, et ceux qui le contiennent, sont grisés aussi : on ne les pose pas
en eux-mêmes.
