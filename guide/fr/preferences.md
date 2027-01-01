# Les préférences

Les « Préférences » règlent Skraft à sa main : la langue, les unités, la souris, les couleurs,
les raccourcis. On les ouvre par leur bouton, à droite de la barre de titre, ou par ⌘, (Ctrl+,
hors du Mac).

Un réglage changé s'applique aussitôt et se garde sans rien valider. Fermer la fenêtre, par sa croix
ou par Échap, n'annule rien. Tous sont ceux de l'utilisateur, les mêmes pour tous les documents, sauf ceux
de l'onglet « Modèle », enregistrés dans le document.

## Général

- « Langue » : celle de l'interface. « Celle du système (Français) » suit la langue de
  l'ordinateur.
- « Rouvrir les documents au lancement » : Skraft retrouve à son ouverture les documents
  enregistrés qui étaient ouverts quand on l'a quitté.
- « Vérifier les mises à jour » : au lancement, au plus une fois par jour, Skraft demande le
  numéro de la dernière version. Aucune donnée personnelle ni aucun document n'est envoyé.
- « Afficher les actualités » : [les nouvelles de Skraft](support.md#les-actualités), sur la page
  d'accueil.
- « Mémoire de l'historique » : la place que peuvent prendre, ensemble, les étapes à annuler et à
  rétablir de tous les documents ouverts. Au-delà, les plus anciennes sont oubliées. L'augmenter
  permet de revenir plus loin en arrière sur de gros modèles ; la baisser ménage un ordinateur
  qui a peu de mémoire.
- « Pilotage distant » et « Port du pilotage distant » : laisser un script ou un assistant d'IA
  [piloter Skraft](advanced.md#le-pilotage-distant).

La version web n'a ni la réouverture des documents, ni les mises à jour, ni le pilotage distant.

## Modèle

Ces réglages sont ceux du document affiché : ils sont enregistrés avec lui, et les changer
s'annule comme toute autre modification. Sans document ouvert, l'onglet est vide.

![L'onglet « Modèle » des préférences](../images/fr/preferences-01-model.png)

**« Affichage »** choisit ce que montre la vue :

- « Grille », « Axes », « Guides », « Silhouettes » et « Arêtes tangentes » :
  voir [La vue](view.md).
- « Masquer le reste du modèle » : quand on édite une pièce ou un module, ce qui l'entoure
  disparaît au lieu d'être estompé.
- « Masquer le reste de la pièce » : de même, quand on édite un profil ou une composition, pour
  le reste de la pièce.
- « Voir le résultat combiné » : quand on édite les corps d'une pièce, la pièce terminée est
  dessinée à leur place.

**« Unités »** choisit comment s'écrivent les dimensions :

- « Longueurs » : l'unité du document. C'est aussi celle d'une
  [valeur tapée](values.md) sans unité.
- « Décimales » : le nombre de chiffres après la virgule, de 0 à 6. Seul l'affichage est arrondi :
  le modèle garde ses dimensions exactes.
- « Afficher l'unité » : "12,5 mm" plutôt que "12,5".
- « Exemple » : une longueur écrite avec les réglages choisis ; le signe ~ devant elle dit
  qu'elle est arrondie.
- « Symbole monétaire » : celui des prix des [matières](materials.md) et des coûts, à taper
  librement : €, CHF, zł. Skraft ne convertit pas les montants : changer de symbole ne change que
  ce qui est écrit.
- « Coûts » : avec ou sans centimes. Un prix que vous avez tapé garde toujours les siens.

La place du symbole et la façon de séparer les milliers suivent les réglages de votre système.

Pour retrouver ces réglages dans les prochains documents, cliquer « Utiliser pour les nouveaux
modèles ». Les documents existants ne changent pas. À l'inverse, « Reprendre les réglages par
défaut » donne au document affiché les réglages des nouveaux modèles.

## Navigation

La souris et le trackpad dans la vue 3D : le style de navigation, repris d'un autre logiciel, puis
chaque geste.

![L'onglet « Navigation » des préférences](../images/fr/preferences-02-navigation.png)

- **« Style de navigation »** : « Basé sur » choisit le logiciel dont on reprend les habitudes, et
  « Pivot de l'orbite » ce autour de quoi la vue tourne.
- **« Souris »** et **« Trackpad »** : les gestes, un par un, et leur sens.
  [Régler la souris](view.md#régler-la-souris) les détaille.
- **« Vitesses »** : celles de l'« Orbite » et du « Zoom ». « Cible du zoom », « vers le curseur »,
  zoome sur ce que montre le pointeur ; décochée, vers le centre de la vue.

« Valeurs par défaut », en bas de l'onglet, remet toute la navigation comme au premier lancement.

## Interface

![L'onglet « Interface » des préférences](../images/fr/preferences-03-interface.png)

- « Thème » : « Clair », « Sombre », ou « Système » pour suivre l'ordinateur.
- « Palette » : les couleurs de l'interface, au choix « Marine », « Chaud » ou « Graphite ».
- « Zoom de l'interface » : la taille des textes et des boutons, de 75 à 200 %. Au clavier :
  ⌘+ et ⌘− (Ctrl hors du Mac), et ⌘0 pour revenir à 100 %. Dans la version web, ces touches sont
  celles du navigateur.
- « Libellés du ruban » : le nom des outils sous leur icône.
- « Panneaux » : ceux que montre l'espace de travail affiché. Chaque espace de travail garde les
  siens.

## Rendu

![L'onglet « Rendu » des préférences](../images/fr/preferences-04-render.png)

- « Qualité » : « Lissée » donne les plus belles images ; « Légère » demande bien moins à la carte
  graphique, avec des arêtes moins lisses et des textures moins fines. À choisir si la vue est
  lente ou si Skraft manque de mémoire graphique.
- « Statistiques de rendu » : ce que coûte le dessin de la vue, dans un de ses coins
  ([Pour aller plus loin](advanced.md)).

## Raccourcis

Toutes les commandes, rangées par menu, chacune avec son raccourci. Le champ de recherche les
trouve par leur nom ou par leur raccourci.

1. Cliquer une commande : « Taper le raccourci » s'affiche à la place de ses touches.
2. Taper le nouveau raccourci. Échap laisse l'ancien ; ⌫ l'enlève, et la commande n'en a plus.

   ![Une commande qui attend son raccourci](../images/fr/preferences-05-shortcuts.png)

Une flèche apparaît sur la ligne d'un raccourci changé : la cliquer remet celui d'origine. Un
signe d'avertissement signale un raccourci que deux commandes se partagent ; le survoler dit
laquelle est l'autre. La touche d'« Effacer » est fixe : elle ne se change pas.
