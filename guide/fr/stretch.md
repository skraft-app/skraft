# Étirer

« Étirer » allonge ou raccourcit une pièce le long d'un de ses axes, sans déformer ce qui doit
garder sa taille : des trous près des bouts restent à la même distance des bouts, un tenon
garde sa longueur.

Où : onglet « Construire », groupe « Remodeler ». Raccourci : S.

## Pas à pas

Ici, une traverse de 600 percée d'un trou près de chaque bout.

![La traverse et ses deux trous](../images/fr/stretch-01-rail.png)

1. Choisir « Étirer ».

   ![« Étirer » dans le groupe « Remodeler » du ruban](../images/fr/stretch-02-tool.png)

2. Cliquer la pièce. Si des pièces sont déjà sélectionnées, l'outil les prend. Une poignée
   apparaît sur chaque face de sa boîte, de la couleur de l'axe, et un plan de coupe la
   traverse en son milieu : c'est là que la matière s'allonge.

   ![La poignée rouge du bout droit, sous le pointeur, et le plan de coupe](../images/fr/stretch-03-grips.png)

3. Cliquer la poignée rouge du bout à tirer, ici celui de droite, puis déplacer le pointeur :
   la longueur suit l'axe rouge, le bout opposé reste en place, et la pièce étirée s'affiche en
   traits avec sa longueur.

   ![Le geste : la poignée cliquée, le bout qui suit le pointeur, puis 800 tapé](../images/fr/stretch-09-drag.png)
4. Taper la nouvelle longueur : `800`, puis Entrée. Avec la « Mesure » « Hors-tout », c'est la
   longueur totale ; avec « Décalage », ce dont la pièce s'allonge.

   ![La traverse étirée à 800 : chaque trou est resté à 50 de son bout](../images/fr/stretch-04-stretched.png)

Les plans de coupe partagent la pièce en tronçons : plus un tronçon est loin du bout
fixe, plus il se décale, et seule la matière qui traverse un plan s'allonge. On peut déplacer un
plan en le tirant, en ajouter (touche de copie maintenue) ou en retirer (l'autre touche
maintenue). Une poignée entre deux plans déplace la matière qui est entre eux, la longueur
totale gardée.

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **La longueur** : `800`, la « Cote hors-tout » avec la « Mesure » « Hors-tout », ou ce dont
  la pièce s'allonge (« Décalage ») avec « Décalage ».
- **Une poignée entre deux plans** : la distance dont la matière se déplace.
- **Juste après l'étirement** : une autre mesure, `700`, le refait depuis la pièce d'avant, en
  une seule étape à annuler. La longueur de départ remet la pièce comme avant. Pendant le
  calcul, la pièce reste affichée telle quelle, un arc tournant sur sa poignée.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options d'« Étirer », numérotées comme ci-dessous](../images/fr/stretch-05-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur ; plusieurs pièces doivent être dans un même module.
3. **« Mesure » : « Hors-tout »** : la valeur est la longueur totale de la pièce le long de
   l'axe.
4. **« Mesure » : « Décalage »** : la valeur est ce dont la face tirée se déplace.
5. **« Axes » : « Modèle »** : étirer le long des axes du modèle.
6. **« Axes » : « Contexte »** : le long des axes du module qui contient la pièce.
7. **« Axes » : « Exemplaire »** : le long des axes de la pièce elle-même, même tournée ;
   c'est le réglage par défaut.
8. **« Centré »** : les deux bouts s'écartent d'autant.

Quand la pièce a plusieurs exemplaires, une option de plus s'affiche, la « Portée » : « Tous
les exemplaires » étire la pièce elle-même, et tous ses exemplaires changent ; « Celui-ci »
n'étire que les exemplaires choisis, qui deviennent une pièce à part.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la pièce | Maj + clic | Ajouter ou retirer une pièce ; relâcher Maj pour la suite |
| Choix de la pièce | glisser | Rectangle : vers la droite, ce qu'il contient ; vers la gauche, ce qu'il touche |
| Poignées | → ← ↑ | Bloquer l'axe rouge, vert ou bleu |
| Poignées | Option maintenue | Cliquer pour ajouter un plan de coupe |
| Poignées | Cmd maintenue | Cliquer un plan de coupe pour le supprimer |
| Poignées | glisser un plan de coupe | Le déplacer ; jusqu'au bord de la pièce, le supprimer |
| Poignées, étirement | Cmd, appui bref | Basculer la « Portée » : « Celui-ci » |
| Étirement | Option | Basculer « Centré » |
| Étirement | Maj, double-clic | Reprendre la dernière cote |
| Poignée intérieure | Maj maintenue | Prendre le point de départ ailleurs |
| Toutes | Tab | Passer à l'autre « Mesure » |
| Toutes | Échap | Revenir d'une étape ; au début, lâcher la sélection |
| Toutes | Entrée | Appliquer la valeur tapée |

Supprimer le dernier plan de coupe d'un axe bloque l'étirement le long de cet axe : un cadenas
s'affiche au bout de l'axe ; le cliquer le débloque.

## Bon à savoir

- Dans une pièce ouverte, « Étirer » prend les corps : ceux déjà sélectionnés, sinon ceux que
  l'on clique. Échap lâche le corps pris, pour en choisir un autre. Pour étirer la pièce entière
  avec ses plans de coupe, sortir de la pièce.
- Les plans de coupe se gardent avec la pièce : ils sont à la même place la fois suivante.
- Un tronçon ne se comprime pas au-delà de 1 mm avant de toucher le suivant.
- « 120 est inférieure à la longueur minimale de 200 » : la longueur tapée écraserait des
  tronçons.
- « 120 dépasse la compression maximale de 80 » : le « Décalage » tapé raccourcit plus que la
  pièce ne le peut.
- « Longueur invalide : -100 » : avec la « Mesure » « Hors-tout », la longueur tapée est
  négative.
- « Bloqué : un corps tourné ne s'étire que le long de son axe ».
- « Aucune matière n'est entièrement entre ces deux plans de coupe : la poignée n'a rien à
  déplacer ».
- Pendant l'étirement, tout ce que l'outil touche s'affiche en traits, tel que l'étirement le
  fera.
- Un corps dessiné dans Skraft (« Cuboïde », « Cylindre », « Prisme ») garde son profil quand on
  l'étire : « Profil » le modifie encore ensuite. Un côté cintré traversé par un plan de coupe
  reste un arc de cercle : étiré le long de sa corde, il garde sa flèche ; le long de sa flèche,
  il se bombe d'autant. Un congé garde son rayon.

  ![Une étagère au côté cintré étirée à 520, en traits : l'arc s'allonge et garde sa flèche](../images/fr/stretch-06-arc.png)

- Comprimer un côté cintré a une limite : sa corde ne peut pas devenir plus courte que deux fois
  sa flèche, ni sa flèche s'aplatir. La poignée s'arrête là, et une bulle orange dit pourquoi :
  « Au-delà de 60, 1 corps perdrait son profil » (« Au-delà de 60, 2 corps perdraient leur
  profil »). Une longueur tapée au-delà est refusée.

  ![La poignée arrêtée : au-delà, le côté cintré ne serait plus un arc](../images/fr/stretch-07-limit.png)

- Un plan de coupe qui traverse un demi-cercle (le bout arrondi d'une rainure, un cylindre en
  travers), ou un étirement de biais, fait perdre son profil au corps, quelle que soit la
  longueur. La bulle orange le dit dès le survol de la poignée, avant d'étirer : « 1 corps
  perdra son profil : il ne pourra plus être modifié avec l'outil Profil » (« 2 corps perdront
  leur profil : ils ne pourront plus être modifiés avec l'outil Profil »). Le corps s'étire alors
  comme une forme libre : ses arcs deviennent des ellipses.

  ![La poignée rouge d'un cylindre survolée : la bulle prévient](../images/fr/stretch-08-warning.png)

- Les pièces faites par un générateur ([Trancher](slice.md), [Rogner](trim.md),
  [Panneauter](paneling.md)) suivent leur source : étirer le module des panneaux, ou une pièce
  rognée, étire la source, et les pièces sont refaites. Un plan de coupe qui ne les traverse pas
  les déplace seulement. Mais étirer un panneau seul, ou un morceau seul, sans les autres pièces
  de la même source, le détache d'abord de son générateur, puis l'étire comme une pièce ; de même
  un panneau tiré dans son épaisseur, que le panneautage fixe, ou un morceau entre deux plans
  tiré le long des plans. La
  bulle orange le dit dès le survol de la poignée : « 1 pièce sera détachée de son générateur :
  elle ne suivra plus sa source » (« 2 pièces seront détachées de leur générateur : elles ne
  suivront plus leur source »). Les pièces déjà détachées ne suivent pas non plus quand on
  étire leur source : la bulle le rappelle, « 1 pièce détachée de ce générateur ne suivra pas :
  elle restera telle quelle » (« 2 pièces détachées de ce générateur ne suivront pas : elles
  resteront telles quelles »).

## Voir aussi

- [Réorienter](reorient.md) : changer les axes d'une pièce, donc ce que « Étirer » allonge.
- [Le principe de modélisation](modelling.md) : pièces, exemplaires, « Rendre unique ».
