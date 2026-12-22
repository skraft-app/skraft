# Rogner

« Rogner » coupe des pièces par un plan et n'en garde qu'un côté : mettre une planche à
longueur, retirer un bout, araser ce qui dépasse. La pièce reste la même, raccourcie : même
nom, mêmes exemplaires, sans module autour. Sa coupe reste liée à la pièce d'origine, qui
devient sa pièce source : on peut encore déplacer le plan, ou modifier la source, et la pièce suit.

Où : onglet « Construire », menu ▾ du groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Rogner ». Sa
   punaise l'ajoute aux boutons du groupe.

   ![« Rogner » dans le menu du groupe « Remodeler » du ruban](../images/fr/trim-01-tool.png)

2. Cliquer la pièce à rogner. Si des pièces sont déjà sélectionnées, l'outil les prend et passe
   à l'étape suivante.
3. Cliquer la face de référence : le plan lui sera parallèle. Elle peut être n'importe où dans
   le modèle ; ici, le bout de la planche, cerné de magenta au survol.
4. Déplacer le pointeur : le plan suit, parallèle à la référence, avec sa distance. Un clic le
   pose à cet endroit, ou on tape la distance : `250`, puis Entrée.

   ![Un plan à 250 du bout de la planche](../images/fr/trim-03-plane.png)

5. Déplacer le pointeur du côté à garder : la pièce s'affiche telle qu'elle sera, une flèche
   montre le côté gardé. Un clic rogne.

   ![Le côté droit gardé, la flèche partant du plan](../images/fr/trim-04-side.png)

![La planche rognée à 750](../images/fr/trim-05-trimmed.png)

La planche est toujours la même pièce, longue maintenant de 750, dans la « Liste des pièces ».
Elle garde un corps "Fragment", en pointillés quand on ouvre la pièce : c'est la part de la
source qu'elle garde. Un repère violet, à droite de sa ligne dans le navigateur, le rappelle
([Reconnaître un corps qui suit](bodies.md#reconnaître-un-corps-qui-suit)).

Le rognage reste modifiable : le clic droit sur la pièce, dans le navigateur ou dans la vue,
propose « Modifier le rognage » ou « Éditer la pièce source » ; de même, une fois la pièce
ouverte, un double-clic sur son corps "Fragment". Le premier reprend
« Rogner » sur la source entière, son plan affiché et une flèche vers le côté gardé : on tape
une autre distance, on clique le plan pour le déplacer, ou une face de la source pour une autre
référence ; un clic hors du cadre pointillé, ou Entrée, applique les changements, Échap les
abandonne, Annuler aussi (un second Annuler défait ce qui précédait). Le second ouvre la source pour la modifier comme une pièce, avec tous les outils ;
la pièce rognée suit. « Détacher », dans le menu du clic droit sur la pièce, la rend
indépendante de sa source.

« Retirer le rognage », dans le même menu, rend à la pièce sa forme d'avant : elle garde son nom
et sa place, et perd ce qu'on lui a ajouté depuis.

## Taper les cotes

([Taper des valeurs](values.md))

- **La distance** (« Distance ») : `250`, la distance du plan à la face de référence.
- **Juste après la coupe** : une autre distance, `400`, la refait à sa place, du même côté,
  sans redemander le côté, en une seule étape à annuler. Maj reprend ensuite cette distance.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Rogner », numérotées comme ci-dessous](../images/fr/trim-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Référence » : « Face »** : le plan est parallèle à une face cliquée.
4. **« Référence » : « 3 points »** : le plan est parallèle au plan passant par trois points
   cliqués. Le tracé apparaît dès le premier point, puis le triangle ; le troisième point valide
   le plan.
5. **« Axes » : « Modèle »** : les flèches prennent les axes du modèle.
6. **« Axes » : « Contexte »** : les axes du module ou de la pièce ouverte.
7. **« Axes » : « Exemplaire »** : les axes propres de la pièce.
8. **« Portée » : « Celui-ci »** : seul l'exemplaire rogné change ; les autres gardent la
   pièce entière.
9. **« Portée » : « Tous les exemplaires »** : tous les exemplaires de la pièce sont rognés.

## Les touches

Sur Mac, l'autre touche est Cmd ; ailleurs, Alt.

| Étape | Touche | Effet |
|---|---|---|
| Choix des pièces | clic | Prendre une pièce, ou toutes celles d'un module |
| Choix des pièces | Maj | Ajouter ou retirer une pièce de la sélection |
| Choix des pièces | glisser | Prendre les pièces dans un rectangle (→ contenues, ← touchées) |
| Référence | clic | Prendre la face, ou placer un point (« 3 points ») |
| Référence | → ← ↑ | Partir du bout de la sélection, le long de l'axe rouge, vert ou bleu |
| Référence (« 3 points ») | → ← ↑, ↓ | Bloquer le point suivant sur un axe, le débloquer |
| Référence (« 3 points ») | Échap | Retirer le dernier point |
| Plan | clic | Poser le plan, puis choisir le côté |
| Plan | → ← ↑, ↓ | Changer d'axe, revenir au plan choisi |
| Plan | Maj | Reprendre la dernière distance |
| Plan | autre touche | Basculer la « Portée » |
| Côté | clic | Garder le côté du pointeur |
| Toutes | Tab | Passer à l'autre « Référence » |
| Toutes | Échap | Revenir à l'étape précédente |
| Rognage modifié | Entrée, clic hors du cadre | Appliquer les changements |

## Bon à savoir

- « Rogner » prend une pièce entière : l'outil n'est pas disponible dans une pièce ouverte, dont
  on ne prend que les corps.
- « Le plan ne traverse aucune pièce » : le plan passe à côté de la sélection.
- « Ce point ne forme pas de plan avec les précédents » : en « 3 points », le point est aligné
  avec les deux premiers.
- « Aucune face sous le curseur » : le clic n'a pas touché de face à prendre comme référence.
- Les pièces prises entièrement du côté retiré disparaissent, même dans un module : elles
  s'effacent avec le rognage, et un seul Annuler les rend.
- Le plan reste à sa place dans la pièce, à la distance tapée : il ne suit pas la pièce quand
  elle s'allonge.
- Un module se rogne comme ses pièces : chacune est rognée.
- Des copies d'une même pièce rognées au même endroit le restent : elles gardent la même pièce.
  Une copie prise que le plan ne traverse pas garde sa forme.

## Voir aussi

- [Trancher](slice.md) : couper une pièce en morceaux, tous gardés.
- [Étirer](stretch.md) : allonger une pièce, ou la source d'un rognage.
- [Le principe de modélisation](modelling.md) : les pièces et leurs corps.
