# Fichiers et documents

## La page d'accueil

Au lancement, la page d'accueil propose un « Nouveau document », d'« Ouvrir un fichier » ou
d'« Importer un fichier STEP ou SKP », et liste les « Fichiers récents ». On y revient d'un clic sur le logo de Skraft, en haut à gauche de la barre de titre, ou par
« Page d'accueil », dans la [« Palette de commandes »](palette.md).

![La page d'accueil](../images/fr/files-01-start.png)

## Le menu « Fichier »

![Le menu « Fichier »](../images/fr/files-02-menu.png)

- « Nouveau » ouvre un document vide dans un nouvel onglet.
- « Ouvrir » ouvre un fichier Skraft (`.skraft`), ou ceux que contient une archive `.zip`. Un
  modèle ouvert depuis une archive n'a pas encore de fichier à lui : « Enregistrer » demande où
  l'écrire.
- « Importer » ouvre un fichier STEP, que lisent les logiciels de CAO, ou SketchUp (`.skp`), avec
  ses modules. Ce qui est masqué dans SketchUp, directement ou par son tag, arrive masqué : on
  l'affiche depuis le « Navigateur » ([La vue](view.md)), et il ne compte pas dans la « Liste
  des pièces » tant qu'il reste masqué. Les surcotes, le nombre de couches et le réglage
  « Symétrique » donnés à une pièce dans OpenCutList viennent avec elle. Comme dans OpenCutList,
  la plus grande dimension d'une pièce devient sa longueur et la plus petite son épaisseur, sauf si
  ses axes y sont verrouillés ; « Réorienter » permet d'en changer ensuite.
- « Enregistrer » et « Enregistrer sous » écrivent le document dans un fichier `.skraft`. Certains
  sites, dont GitHub, refusent cette extension : pour y joindre un modèle, compressez d'abord son
  fichier en `.zip` depuis le Finder ou l'Explorateur de fichiers.
- « Fermer l'onglet » ferme le document ; s'il a des changements non enregistrés, Skraft
  propose de les enregistrer.
- « À propos de Skraft » donne la version et la licence, et « Guide d'utilisation » ouvre ce
  guide.
- « Quitter » ferme Skraft.

Le menu liste aussi les derniers fichiers ouverts, à rouvrir d'un clic.

Leurs raccourcis (⌘ sur Mac, Ctrl ailleurs) :

| Commande | Raccourci |
|---|---|
| « Nouveau » | ⌘N ou ⌘T |
| « Ouvrir » | ⌘O |
| « Importer » | ⌘I |
| « Exporter » | ⌘E |
| « Enregistrer » | ⌘S |
| « Enregistrer sous » | ⇧⌘S |
| « Fermer l'onglet » | ⌘W |

## La sauvegarde automatique

Skraft sauvegarde de lui-même les documents modifiés, quelques secondes après chaque
changement, à part : le fichier du document n'est écrit que par « Enregistrer ». Si Skraft se
ferme sans que ces documents soient enregistrés — un arrêt sur une erreur, l'ordinateur éteint,
l'onglet du navigateur fermé —, il les propose au lancement suivant, dans « Récupérer le travail
non enregistré » : la liste des documents et le moment de leur dernière sauvegarde.

- « Récupérer » les rouvre, avec leurs changements non enregistrés, à enregistrer ensuite.
- « Ignorer » les abandonne.
- Un clic à côté de la boîte remet la question au lancement suivant.

Après un arrêt sur une erreur, la boîte en donne la cause, et « Signaler l'erreur » copie son
rapport et ouvre un signalement prérempli sur GitHub, à compléter et envoyer vous-même (un compte GitHub
est demandé). Ce
signalement est public : votre nom et ceux de vos fichiers sont retirés du rapport, mais
relisez-le avant de l'envoyer. Les
toutes dernières secondes de travail avant l'arrêt peuvent manquer.

## Exporter

« Exporter » écrit le modèle, ou une partie, pour un autre logiciel : en STEP, avec les solides
exacts ; en SKP pour SketchUp ; en STL ou en 3MF pour l'impression 3D. Ces trois derniers
coupent les surfaces courbes en facettes, plus ou moins fines selon « Facettes ».

Pour imprimer, le 3MF est le plus complet : chaque pièce y est un objet à sa place, avec sa
couleur, que le logiciel de découpe (le slicer) déplace ou oriente à part ; les mesures y
sont en millimètres. Le STL met tout dans un seul maillage, sans couleur ; les logiciels de
découpe le lisent en millimètres.

La boîte rouvre sur le format du dernier export. Le menu « Préréglages » garde des formats
nommés ("STL pour l'imprimante", "SKP pour le client") à reprendre d'un clic, et « Mes valeurs
par défaut ».

![La boîte « Exporter »](../images/fr/files-03-export.png)

## Les onglets

Chaque document ouvert a son onglet dans la barre de titre ; un point après le nom signale des
changements non enregistrés. Le `+` ouvre un nouveau document. « Onglet suivant » et « Onglet
précédent » passent de l'un à l'autre, au clavier Ctrl+Tab et Ctrl+Maj+Tab, sur Mac aussi.

![Deux documents ouverts](../images/fr/files-04-tabs.png)

« Rechercher des mises à jour » dit si une version plus récente est sortie.
