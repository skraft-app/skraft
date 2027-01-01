# Les matières

Chaque pièce peut avoir une matière : celle qu'elle montre dans la vue, et celle que lira la
« Liste des pièces ». Le panneau « Matières » les rassemble, en trois onglets : les
« Matériaux » dont les pièces sont faites, les « Revêtements » collés sur leurs faces (placages,
chants), et les « Finitions ».

## Créer une matière

Dans le panneau « Matières », cliquer le bouton `+`.

![Le panneau « Matières » : `+` crée une matière](../images/fr/paint-01-panel.png)

La boîte « Nouveau matériau » s'ouvre, son nom déjà proposé et sélectionné : il suffit de taper
pour le remplacer. On y règle la matière avant qu'elle n'existe, sa couleur ou sa texture
comprises, puis « Créer » l'ajoute à la liste ; « Annuler » ne crée rien.

Un clic sur la nouvelle matière la choisit : c'est celle que « Peindre » posera. « Infos sur
l'entité » en montre l'essentiel (nom, catégorie, aspect) et le bouton « Modifier… ».

![La nouvelle matière, choisie](../images/fr/paint-02-material.png)

## Modifier une matière

La boîte d'une matière s'ouvre d'un double-clic sur elle dans le panneau, par « Modifier » dans
son menu (clic droit), par « Modifier… » dans « Infos sur l'entité », ou par le crayon d'un
groupe de la [liste des pièces](parts.md). Elle se renomme aussi
par « Renommer » dans le même menu, ou avec F2.

Rien ne change tant que la boîte est ouverte : « Valider » applique tout ce qui y a été fait,
et une seule annulation le défait ; « Annuler » ou Échap n'appliquent rien. Une valeur qui ne se
lit pas est entourée de rouge, son onglet porte un signe, et « Valider » reste grisé tant qu'elle
n'est pas corrigée.

La boîte a deux pages : « Générales » et « Apparence ».

## Générales

En haut, le **Nom**, une **Description** de quelques lignes (une référence, une essence) et une
**URL** (la page du fournisseur, que le bouton à droite du champ ouvre dans le navigateur) :
toutes deux facultatives. Puis la **Catégorie**.

La « Catégorie » d'un matériau dit sous quelle forme il s'achète : « Générique » pour ce qui se
compte à la pièce (du verre, une pièce imprimée), « Panneau » pour une plaque (contreplaqué,
tôle, plexiglas), « Profilé » pour une barre (tasseau, tube, profilé alu), « Bois massif » pour
un plateau brut. Un revêtement est « Générique », « Placage » ou « Chant » ; une finition,
« Couche » ou « Séquence » (plusieurs couches l'une sur l'autre, sous « Couches »).

Sous la catégorie, ses réglages se rangent en onglets ; le `?` au bout d'une ligne dit à quoi
elle sert.

### Formats

Les dimensions standard, celles que l'on trouve dans le commerce :

- **Épaisseurs** d'un panneau, **Épaisseurs brutes** d'un bois massif, **Formats** d'un panneau
  ou d'un placage (longueur x largeur), **Sections** d'un profilé (largeur x épaisseur),
  **Longueurs**, **Largeurs** d'un chant. Une valeur par ligne : `+` en ajoute une, `−` la
  retire, `×` l'efface. Dans une ligne, `x` passe de la longueur à la largeur.
- **Épaisseur** d'un placage ou d'un chant : une seule, deux épaisseurs font deux matières.
- **Sens du fil** : les pièces ont un fil le long de leur longueur, celui du bois ou d'un décor.

![Un panneau et ses dimensions standard](../images/fr/materials-01-standards.png)

Une nouvelle catégorie part des **valeurs par défaut** de celle-ci : au début, celles
d'OpenCutList. Au bout de la ligne des onglets, le menu « Préréglages » enregistre les valeurs du
matériau dans « Mes valeurs par défaut » de sa catégorie, ou dans un préréglage nommé
("CP du fournisseur A"), et les lui rend d'un clic ; « Valeurs d'origine » reprend celles
d'OpenCutList.

### Attributs

La **Masse volumique** et le **Prix** d'un matériau ou d'un revêtement. Chacun a d'abord sa
valeur par défaut, qui vaut pour toutes ses dimensions. Le `+` ajoute une ligne pour une
dimension qui a sa propre valeur : on la choisit dans la liste (une épaisseur, une section, ou
une épaisseur avec un format), puis on tape la valeur. L'unité se choisit dans la pastille au
début du champ : au m², au m³, au mètre, à la pièce (quand la dimension dit quel panneau ou
quelle barre), ou leurs équivalents impériaux ; une masse volumique en kg ou en livres. Les
lignes se réordonnent en les glissant par leur poignée.

![Un prix par défaut, et un autre pour une épaisseur](../images/fr/materials-02-prices.png)

La « Liste des pièces » en déduit la masse et le coût de chaque groupe. Le symbole
monétaire est celui du modèle, choisi dans ses [réglages](preferences.md).

### Options de débit

Les **Surcotes** : ce qui s'ajoute à la pièce pour la débiter, pour chacune de ses dimensions.
Une pièce peut en avoir une [de plus, à elle](parts.md#ajouter-une-surcote-à-une-pièce).

## Apparence

La **Couleur** de la matière, et sa **Texture** : une image (PNG, JPEG) choisie d'un clic dans
le cadre « Ajouter », ou glissée depuis le Finder ou l'Explorateur et déposée sur la fenêtre :
le cadre s'allume, « Déposer l'image », et l'image va à la matière de la boîte ouverte, sinon à
celle qu'affiche « Infos sur l'entité ». Avec une texture, la couleur devient la couleur moyenne de l'image,
verrouillée tant que l'image reste. Sur l'image, un bouton la tourne d'un quart de tour (le fil
dans l'autre sens), un autre la retire. Sous l'image d'une matière qui a un **Sens du fil**,
une flèche montre où va ce fil sur les pièces, le long de leur longueur : on tourne l'image
pour y mettre le sien. Sa **Taille réelle**, largeur x hauteur, dit la surface
que couvre l'image sur les pièces.

### Là où la matière est coupée

Un panneau et un bois massif peuvent montrer autre chose là où ils sont coupés. Au départ, ils
n'ont rien de particulier : une coupe a l'aspect du reste de la pièce.

![Un mélaminé sur aggloméré, un contreplaqué et un bois massif](../images/fr/materials-04-cuts.png)

- L'« Âme » d'un panneau se voit sur ses chants, dans ses rainures, ses poches et ses perçages :
  « Aggloméré », « MDF », « Contreplaqué ». Un chant plaqué la cache : ceux qui restent à plaquer
  se repèrent d'un coup d'œil.
- Le « Bois de bout » d'un bois massif se voit là où le fil est coupé : aux extrémités, sur un
  onglet, dans un perçage. « Cernes » en montre les cernes.

« Autre » part d'une simple couleur, à changer, ou à remplacer par une image à soi. La couleur,
la texture et la « Taille réelle » se règlent comme celles de la surface ; l'image se répète à
cette taille.

![L'âme d'un panneau, sous son aspect](../images/fr/materials-03-core.png)

Avec une image, une ligne de plus apparaît :

- **Fonds de poche**, pour un panneau : « Texture » montre l'image aussi au fond des poches et des
  rainures, ce qui convient à une âme homogène comme l'aggloméré ; « Couleur moyenne » y laisse
  une couleur unie, ce qui convient aux plis d'un contreplaqué.
- **Teinte**, pour un bois massif : avec « Celle de la surface », les cernes prennent la couleur
  du bois, un peu plus foncée, et la suivent si elle change ; « Celle de l'image » garde l'image
  telle quelle, pour une vraie photo.

Un panneau cintré montre aussi son âme, sur ses chants et dans ses découpes. Les plis d'un
contreplaqué n'y sont pas dessinés : ses chants prennent la couleur moyenne de l'âme.

### Une couche

Une couche a aussi son **Mode** (« Couvrant » ou « Teintant ») et son **Intensité**.

## Peindre

Pour poser une matière sur les pièces : [Peindre](paint.md). Pour reprendre celle d'une pièce :
[Prélever](sample.md).
