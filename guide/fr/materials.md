# Les matières

Chaque pièce peut avoir une matière : celle qu'elle montre dans la vue, et celle que lira la
« Liste des pièces ». Le panneau « Matières » les rassemble, en trois onglets : les
« Matériaux » dont les pièces sont faites, les « Revêtements » collés sur leurs faces (placages,
chants), et les « Finitions ».

## Créer une matière

Dans le panneau « Matières », cliquer le bouton `+`.

![Le panneau « Matières » : `+` crée une matière](../images/fr/paint-01-panel.png)

La nouvelle matière apparaît dans la liste. Un clic la choisit : c'est celle que « Peindre »
posera. Elle se renomme d'un double-clic, et ses réglages s'affichent dans « Infos sur
l'entité ».

![La nouvelle matière, choisie](../images/fr/paint-02-material.png)

## Catégorie et dimensions standard

La « Catégorie » d'un matériau dit sous quelle forme il s'achète : « Générique » pour ce qui se
compte à la pièce (du verre, une pièce imprimée), « Panneau » pour une plaque (contreplaqué,
tôle, plexiglas), « Profilé » pour une barre (tasseau, tube, profilé alu), « Bois massif » pour
un plateau brut. Un revêtement est « Générique », « Placage » ou « Chant ».

Choisie, la catégorie montre ses dimensions standard, celles que l'on trouve dans le commerce :

- **Épaisseurs** d'un panneau, **Épaisseurs brutes** d'un bois massif, **Formats** d'un panneau
  ou d'un placage (longueur x largeur), **Sections** d'un profilé (largeur x épaisseur),
  **Longueurs**, **Largeurs** d'un chant. Plusieurs valeurs se séparent par `;` :
  `18;22`, `2440 x 1220; 2500 x 1250`.
- **Épaisseur** d'un placage ou d'un chant : une seule, deux épaisseurs font deux matières.
- **Surcote** : ce qui s'ajoute à la pièce pour la débiter, pour chacune de ses dimensions.
- **Sens** : les pièces ont un sens le long de leur longueur, le fil du bois ou un décor.

![Un panneau et ses dimensions standard](../images/fr/materials-01-standards.png)

Une nouvelle catégorie part des **valeurs par défaut** de celle-ci : au début, celles
d'OpenCutList. Sur la ligne « Valeurs par défaut », le premier bouton enregistre les valeurs du
matériau comme valeurs par défaut de sa catégorie, le second les lui rend.

## Peindre

Pour poser une matière sur les pièces : [Peindre](paint.md). Pour reprendre celle d'une pièce :
[Prélever](sample.md).
