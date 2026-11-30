# Mesurer

« Mesurer » donne la distance entre deux points, et trace des guides : des lignes ou des cercles
de construction, en pointillés, sur lesquels tous les outils s'accrochent ensuite. Un guide aide
à placer une pièce ou un perçage à une distance précise d'une arête.

Où : onglet « Inspecter », groupe « Mesurer ». Raccourci : T.

## Pas à pas

1. Choisir « Mesurer ».

   ![« Mesurer » dans le groupe « Mesurer » du ruban](../images/fr/measure-01-tool.png)

2. Pour un guide parallèle, cliquer une arête, ailleurs qu'à ses bouts, son milieu ou ses
   tiers : l'arête passe en magenta.
3. Amener la souris du côté où ira le guide : il suit, sa distance à l'arête écrite.

   ![Le guide suit la souris, parallèle à l'arête](../images/fr/measure-02-guide.png)

4. Cliquer pour le poser, ou taper la distance : `100`, puis Entrée.

Pour mesurer, cliquer un point ailleurs que sur une arête : un coin, par exemple. Amener la
souris sur le second point : la distance s'affiche, et aussi dans les « Mesures ». Cliquer finit
la mesure, Échap la reprend.

![La mesure d'un coin à l'autre du plateau](../images/fr/measure-03-length.png)

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **Le décalage d'un guide** (« Décalage ») : `100`, du côté où est la souris.
- **Le rayon d'un cercle centré** (« Rayon ») : `40`.
- **Une mesure** (« Longueur ») : la valeur s'affiche ; taper une longueur ne change rien au
  modèle.

## Les options

L'option s'affiche dans la carte de l'outil, sous le ruban, et se garde d'une fois sur l'autre.

![L'option « Guide » de « Mesurer », numérotée comme ci-dessous](../images/fr/measure-04-options.png)

1. **« Guide » : « Aucun »** : mesurer seulement, d'où que l'on parte.
2. **« Guide » : « Auto »** : selon ce qui est cliqué : parallèle à une arête, concentrique à un
   arc ; ailleurs, une mesure. C'est le réglage par défaut.
3. **« Guide » : « Ligne »** : parallèle à une arête, tangente à un arc, ou passant par deux
   points cliqués ailleurs.
4. **« Guide » : « Cercle »** : concentrique à un arc, ou centré sur le point cliqué ailleurs, la
   souris donnant son rayon.

## Les touches

Sur Mac, la touche de copie est Option et l'autre touche Cmd ; ailleurs, Ctrl et Alt.

| Étape | Touche | Effet |
|---|---|---|
| Toutes | Tab | Passer au « Guide » suivant, même entre les deux clics |
| Toutes | Option, appui bref | Passer à « Aucun », ou en revenir au dernier choisi |
| Premier clic | Cmd, appui bref | Là où plusieurs arêtes ou guides se croisent, passer au guide suivant |
| Second clic | Échap | Revenir au premier clic |
| Second clic | Entrée | Appliquer la valeur tapée |

Là où des arêtes ou des guides se croisent, chacun propose son guide : la barre d'état nomme
celui que le clic prendra (guide tangent, guide parallèle…), et Cmd passe au suivant.

## Bon à savoir

- Un guide se sélectionne, se déplace et s'efface comme une pièce. « Supprimer les guides »
  (groupe « Mesurer ») les efface tous d'un coup, et « Guides », dans la barre de vue ou la
  [« Palette de commandes »](palette.md), les masque sans les effacer.
- Le guide est mesuré à angle droit de son arête ; dans le vide, la souris se lit dans le plan
  horizontal du premier point.
- « Pointer le côté où décaler le guide » : la valeur tapée ne dit pas de quel côté ; amener la
  souris de ce côté.
- « Points confondus : pas de guide » : le second point d'un guide par deux points est le
  premier.
- « Le cercle n'aurait plus de rayon : pas de guide » : le décalage ramène le cercle à son
  centre.

## Voir aussi

- [Plan de coupe](section.md) : voir l'intérieur des pièces.
- [Taper des valeurs](values.md) : unités, calculs, listes.
