# Fichiers et documents

## La page d'accueil

Au lancement, la page d'accueil propose un « Nouveau document », d'« Ouvrir un fichier » ou
d'« Importer un fichier STEP ou SKP », et liste les « Fichiers récents ». On y revient par
« Page d'accueil », dans la [« Palette de commandes »](palette.md).

![La page d'accueil](../images/fr/files-01-start.png)

## Le menu « Fichier »

![Le menu « Fichier »](../images/fr/files-02-menu.png)

- « Nouveau » ouvre un document vide dans un nouvel onglet.
- « Ouvrir » ouvre un fichier Skraft (`.skraft`).
- « Importer » ouvre un fichier STEP, que lisent les logiciels de CAO, ou SketchUp (`.skp`), avec
  ses assemblages.
- « Enregistrer » et « Enregistrer sous » écrivent le document dans un fichier `.skraft`.
- « Fermer l'onglet » ferme le document ; s'il a des changements non enregistrés, Skraft
  propose de les enregistrer.
- « À propos de Skraft » donne la version et la licence, et « Guide d'utilisation » ouvre ce
  guide.
- « Quitter » ferme Skraft.

## Exporter

« Exporter » écrit le modèle, ou une partie, pour un autre logiciel : en STEP, avec les solides
exacts ; en SKP pour SketchUp ; en STL ou en 3MF pour l'impression 3D. Ces trois derniers
coupent les surfaces courbes en facettes, plus ou moins fines selon « Facettes ».

Pour imprimer, le 3MF est le plus complet : chaque pièce y est un objet à sa place, avec sa
couleur, que le logiciel de découpe (le slicer) déplace ou oriente à part ; les mesures y
sont en millimètres. Le STL met tout dans un seul maillage, sans couleur ; les logiciels de
découpe le lisent en millimètres.

La boîte rouvre sur le format du dernier export. Le menu « Préréglages » garde des formats
nommés (« STL pour l'imprimante », « SKP pour le client ») à reprendre d'un clic, et « Mes valeurs
par défaut ».

![La boîte « Exporter »](../images/fr/files-03-export.png)

## Les onglets

Chaque document ouvert a son onglet dans la barre de titre ; un point après le nom signale des
changements non enregistrés. Le `+` ouvre un nouveau document. « Onglet suivant » et « Onglet
précédent » passent de l'un à l'autre au clavier.

![Deux documents ouverts](../images/fr/files-04-tabs.png)

« Rechercher des mises à jour » dit si une version plus récente est sortie.
