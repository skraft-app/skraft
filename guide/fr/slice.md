# Trancher

« Trancher » coupe des pièces par des plans parallèles et garde tous les morceaux : des lattes
dans un plateau, un panneau en morceaux. Pour ne garder qu'un côté, c'est [Rogner](trim.md). Les
morceaux restent liés à la pièce d'origine, qui
devient leur pièce source : on peut encore déplacer les plans, ou modifier la source, et les morceaux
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

![Les quatre morceaux, une même pièce posée quatre fois](../images/fr/slice-06-sliced.png)

La planche est devenue un module "Tranchage#1" qui contient ses quatre morceaux. Égaux, ils
sont une même pièce, "Pièce#1", posée quatre fois : elle compte pour quatre dans la « Liste
des pièces » (l'option « Réutiliser les pièces », plus bas). Ce module est un module ordinaire : on peut le dégrouper,
les morceaux restent liés à leur source. Chaque morceau garde un corps "Tranche", en pointillés quand
on ouvre la pièce : c'est la part de la source qui lui revient. Un repère violet, à droite de sa
ligne dans le navigateur, le rappelle
([Reconnaître un corps qui suit](bodies.md#reconnaître-un-corps-qui-suit)).

Le tranchage reste modifiable : le clic droit sur un morceau, dans le navigateur ou dans la vue,
propose « Modifier le tranchage » ou « Éditer la pièce source », sur le module aussi ; de même, une fois le morceau ouvert, un double-clic sur son corps "Tranche". Le premier
reprend « Trancher » sur la source entière, ses plans affichés : on les déplace, on change leur
nombre ou la face de référence ; un clic hors du cadre pointillé, ou Entrée, applique les
changements, Échap les abandonne, Annuler aussi (un second Annuler défait ce qui précédait).
Le second ouvre la source pour la modifier comme une pièce, avec tous les outils : un usinage, un étirement, un arrondi ; les morceaux, masqués pendant
qu'elle est ouverte pour ne pas la recouvrir, suivent. Étirer le module étire de même la
source ; étirer un morceau seul le détache d'abord, et l'outil le signale sur la poignée. Un arrondi ou un chanfrein posé sur un morceau
tient quand la source change. « Détacher », dans le menu du clic droit sur un morceau, le rend
indépendant de sa source. Le tranchage rouvert garde ses plans, mais ne refait pas le morceau
détaché, même si l'on ajoute un plan : sa longueur porte une pastille creuse barrée d'une croix, qui dit au
survol « Tranche détachée : ses plans restent, mais sa pièce n'est plus faite ; elle ne suit
plus la source. Retirer un de ses plans, puis le remettre, refait une tranche ».

« Retirer le tranchage », dans le même menu, sur un morceau ou sur le module, rend la planche
entière à sa place, telle que sa source est maintenant. Les morceaux s'en vont, avec ce qu'on
leur a ajouté ; un morceau détaché reste, un message le rappelle. Un panneau tranché redevient le
panneau de son [panneautage](paneling.md).

## Taper les cotes

([Taper des valeurs](values.md))

- **La distance** (« Distance ») : `300`, la distance du plan à la face de référence.
- **Plusieurs plans** : `5x` place cinq plans, `/5` coupe en cinq morceaux ; dans les deux
  cas, les morceaux sont égaux sur toute la sélection, depuis son bout le plus proche de la
  référence.
- **Des espacements** (« Espacements ») : `600;` donne au premier morceau 600, `;300` au
  dernier 300, `600;;300` les deux ; les autres se partagent le reste.
- **Juste après la tranche** : une autre valeur la refait à sa place, sur les mêmes pièces et
  depuis la même référence, en une seule étape à annuler. Par exemple, après `/4`, taper `/5` :
  la planche est coupée en cinq au lieu de quatre. Une distance après une répartition ne met
  qu'un plan, et `5x` après une distance répartit. La tranche suivante reprend ces valeurs.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Trancher », numérotées comme ci-dessous](../images/fr/slice-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Référence » : « Face »** : les plans sont parallèles à une face cliquée.
4. **« Référence » : « 3 points »** : les plans sont parallèles au plan passant par trois points
   cliqués. Le tracé apparaît dès le premier point, puis le triangle ; le troisième point valide
   le plan.
5. **« Axes » : « Modèle »** : les flèches prennent les axes du modèle.
6. **« Axes » : « Contexte »** : les axes du module ou de la pièce ouverte.
7. **« Axes » : « Exemplaire »** : les axes propres de la pièce.
8. **« Portée » : « Celui-ci »** : seul l'exemplaire tranché change ; les autres gardent la
   pièce entière.
9. **« Portée » : « Tous les exemplaires »** : tous les exemplaires de la pièce sont tranchés.
10. **« Réutiliser les pièces »** : les morceaux de forme identique sont des exemplaires d'une
    même pièce. Activée de base.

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
| Plan | clic | Trancher |
| Plan | → ← ↑, ↓ | Changer d'axe, revenir au plan choisi |
| Plan | Maj + / − | Un plan de plus ou de moins |
| Plan | autre touche | Basculer la « Portée » |
| Toutes | Tab | Passer à l'autre « Référence » |
| Toutes | Échap | Revenir à l'étape précédente |
| Tranchage modifié | Entrée, clic hors du cadre | Appliquer les changements |

## Bon à savoir

- « Trancher » prend une pièce entière : l'outil n'est pas disponible dans une pièce ouverte, dont
  on ne prend que les corps.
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
- Avec « Réutiliser les pièces », deux morceaux ne sont une même pièce que s'ils se superposent
  en les déplaçant ou en les tournant, jamais par symétrie : un morceau et son reflet dans un
  miroir sont deux pièces à fabriquer.
- Les morceaux se regroupent quand on tranche et quand on modifie le tranchage : passer d'une
  coupe à `/4` donne une seule pièce. Un morceau déjà retouché (un arrondi, un corps ajouté, un
  revêtement, une autre matière, une description) garde sa propre pièce. Si la source change
  et qu'un morceau ne ressemble plus aux autres, il prend sa propre pièce, et la garde.
- Après le tranchage, les pièces sont renumérotées dans l'ordre ("Pièce#1", "Pièce#2"…) ; une
  pièce qu'on a renommée garde son nom.
- Des copies d'une même pièce tranchées au même endroit le restent : leurs morceaux sont les
  mêmes pièces. Une copie prise que le plan ne traverse pas garde sa forme.

## Voir aussi

- [Rogner](trim.md) : couper une pièce et n'en garder qu'un côté.
- [Étirer](stretch.md) : allonger une pièce, ou la source d'un tranchage.
- [Arrondir](round.md) : arrondir les arêtes d'un morceau.
- [Le principe de modélisation](modelling.md) : les pièces et leurs corps.
