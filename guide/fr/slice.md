# Trancher

« Trancher » coupe des pièces par des plans parallèles : des lattes dans un plateau, un panneau
en morceaux, ou un bout qu'on retire. Les morceaux restent liés à la pièce d'origine, qui
devient leur source : on peut encore déplacer les plans, ou modifier la source, et les morceaux
suivent.

Où : onglet « Construire », menu ▾ du groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Trancher ». Sa
   punaise l'ajoute aux boutons du groupe.

   ![« Trancher » dans le menu du groupe « Remodeler » du ruban](../images/fr/slice-01-tool.png)

2. Cliquer la pièce à trancher. Si des pièces sont déjà sélectionnées, l'outil les prend et
   passe à l'étape suivante.
3. Cliquer la face de référence : les plans lui seront parallèles. Elle peut être n'importe où
   dans le modèle ; ici, le bout de la planche, cerné de magenta au survol.

   ![Le bout de la planche, cerné de magenta : la face de référence](../images/fr/slice-03-reference.png)

4. Déplacer le pointeur : un plan suit, parallèle à la référence, avec sa distance. Un clic
   tranche à cet endroit, ou on tape la distance : `300`, puis Entrée.

   ![Un plan à 300 du bout de la planche](../images/fr/slice-04-plane.png)

5. Pour plusieurs morceaux égaux, taper `/4`, puis Entrée : la planche est coupée en quatre.

   ![Trois plans coupent la planche en quatre morceaux de 250](../images/fr/slice-05-four.png)

![Les quatre morceaux, chacun une pièce](../images/fr/slice-06-sliced.png)

La planche est devenue un module "Tranchage#1" qui contient ses quatre morceaux, chacun une
pièce de la « Liste des pièces ». Ce module est un module ordinaire : on peut le dégrouper,
les morceaux restent liés à leur source. Chaque morceau garde un corps "Source#1", en pointillés quand
on ouvre la pièce : c'est la part de la source qui lui revient. Un repère bleu, à droite de sa
ligne dans le navigateur, le rappelle.

Le tranchage reste modifiable : on ouvre un morceau par un double-clic, puis un double-clic sur
son corps "Source#1" propose « Modifier le tranchage » ou « Éditer la source ». Le premier
reprend « Trancher » sur la source entière, ses plans affichés : on les déplace, on change leur
nombre ou la face de référence ; un clic hors du cadre pointillé, ou Entrée, applique les
changements, Échap les abandonne. Le second ouvre la source pour la modifier comme une pièce,
avec tous les outils : un usinage, un étirement, un arrondi ; les morceaux suivent. Étirer un
morceau, ou le module, étire de même la source. Un arrondi ou un chanfrein posé sur un morceau
tient quand la source change. « Détacher », dans le menu du clic droit sur un morceau, le rend
indépendant de sa source.

## Taper les cotes

([Taper des valeurs](values.md))

- **La distance** (« Distance ») : `300`, la distance du plan à la face de référence.
- **Plusieurs plans** : `5x` place cinq plans, `/5` coupe en cinq morceaux ; dans les deux
  cas, les morceaux sont égaux sur toute la sélection, depuis son bout le plus proche de la
  référence.
- **Des espacements** (« Espacements ») : `600;` donne au premier morceau 600, `;300` au
  dernier 300, `600;;300` les deux ; les autres se partagent le reste.

En mode « Couper », seule la distance se tape : on ne garde qu'un côté.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Trancher », numérotées comme ci-dessous](../images/fr/slice-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Mode » : « Trancher »** : tous les morceaux sont gardés.
4. **« Mode » : « Couper »** : un seul côté du plan est gardé ; après le plan, un clic choisit
   le côté. La pièce reste la même, raccourcie, sans module autour ; sa coupe reste modifiable
   de la même façon. Les pièces prises entièrement de l'autre côté du plan disparaissent, même
   dans un module.
5. **« Référence » : « Face »** : les plans sont parallèles à une face cliquée.
6. **« Référence » : « 3 points »** : les plans sont parallèles au plan passant par trois points
   cliqués. Le tracé apparaît dès le premier point, puis le triangle ; le troisième point valide
   le plan.
7. **« Axes » : « Modèle »** : les flèches prennent les axes du modèle.
8. **« Axes » : « Contexte »** : les axes du module ou de la pièce ouverte.
9. **« Axes » : « Exemplaire »** : les axes propres de la pièce.
10. **« Portée » : « Celui-ci »** : seul l'exemplaire tranché change ; les autres gardent la
    pièce entière.
11. **« Portée » : « Tous les exemplaires »** : tous les exemplaires de la pièce sont tranchés.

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
| Plan | clic | Trancher, ou (« Couper ») passer au choix du côté |
| Plan | → ← ↑, ↓ | Changer d'axe, revenir au plan choisi |
| Plan | Maj + / − | Un plan de plus ou de moins |
| Plan (« Couper ») | Maj | Reprendre la dernière distance |
| Plan | autre touche | Basculer la « Portée » |
| Toutes | Tab | Passer à l'autre « Mode » |
| Côté (« Couper ») | clic | Garder le côté du pointeur |
| Toutes | Échap | Revenir à l'étape précédente |
| Tranchage modifié | Entrée, clic hors du cadre | Appliquer les changements |

## Bon à savoir

- « Le plan ne traverse aucune pièce » : le plan passe à côté de la sélection.
- « Impossible de répartir 12 morceaux sur la sélection » : les espacements tapés dépassent la
  longueur de la sélection.
- « Le diviseur 1 est invalide » : `/` demande au moins deux morceaux.
- « Ce point ne forme pas de plan avec les précédents » : en « 3 points », le point est aligné
  avec les deux premiers.
- « Aucune face sous le curseur » : le clic n'a pas touché de face à prendre comme référence.
- Les plans restent à leur place dans la pièce, à la distance tapée, sauf un partage en
  morceaux égaux d'une seule pièce (`/4`) : il suit la pièce quand elle s'allonge.
- Un module se tranche comme ses pièces : chacune devient un tranchage.
- Des copies d'une même pièce tranchées au même endroit le restent : leurs morceaux sont les
  mêmes pièces. Une copie prise que le plan ne traverse pas garde sa forme.

## Voir aussi

- [Étirer](stretch.md) : allonger une pièce, ou la source d'un tranchage.
- [Arrondir](round.md) : arrondir les arêtes d'un morceau.
- [Le principe de modélisation](modelling.md) : les pièces et leurs corps.
