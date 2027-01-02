# Mesurer une distance

« Mesurer une distance » donne la distance entre deux points, et trace des guides : des lignes ou des cercles
de construction, en pointillés, et des points guides, en petites croix, sur lesquels tous les
outils s'accrochent ensuite. Un guide aide
à placer une pièce ou un perçage à une distance précise d'une arête.

Où : onglet « Inspecter », groupe « Mesurer ». Raccourci : T.

## Pas à pas

1. Choisir « Mesurer une distance ».

   ![« Mesurer une distance » dans le groupe « Mesurer » du ruban](../images/fr/measure-01-tool.png)

2. Pour un guide parallèle, cliquer une arête, ailleurs qu'à ses bouts, son milieu ou ses
   tiers : l'arête passe en magenta.
3. Amener la souris du côté où ira le guide : il suit, sa distance à l'arête écrite.

   ![Le guide suit la souris, parallèle à l'arête](../images/fr/measure-02-guide.png)

4. Cliquer pour le poser, ou taper la distance : `100`, puis Entrée.

Pour mesurer, cliquer un point ailleurs que sur une arête : un coin, par exemple. Amener la
souris sur le second point : la distance s'affiche, et aussi dans les « Mesures ». Cliquer finit
la mesure et pose un point guide au second point ; taper une distance, `250` puis Entrée, le
pose à cette distance du premier, dans la direction de la souris. Échap termine la mesure sans rien poser.

![La mesure d'un coin à l'autre du plateau](../images/fr/measure-03-length.png)

## Taper les cotes

Les valeurs s'écrivent dans les « Mesures », sans cliquer nulle part, et Entrée les applique
([Taper des valeurs](values.md)).

- **Le décalage d'un guide** (« Décalage ») : `100`, du côté où est la souris.
- **Le rayon d'un cercle centré** (« Rayon ») : `40`.
- **Un point guide** (« Longueur ») : `250`, du premier point vers la souris, en « Auto » comme
  en « Ligne ».
- **Juste après le guide** : une autre valeur le refait à sa place, en une seule étape à
  annuler. Par exemple, après un décalage de `100`, taper `150` : le guide passe à 150 de
  l'arête, du même côté ; une valeur négative le met de l'autre côté. Un point guide se refait
  à la nouvelle distance, dans la même direction. Une ligne par deux points cliqués ne se
  refait pas : rien n'y est tapé.

## Les options

L'option s'affiche dans la carte de l'outil, sous le ruban, et se garde d'une fois sur l'autre.

![L'option « Guide » de « Mesurer une distance », numérotée comme ci-dessous](../images/fr/measure-04-options.png)

1. **« Guide » : « Auto »** : selon ce qui est cliqué : parallèle à une arête, concentrique à un
   arc ; ailleurs, une mesure et un point guide. C'est le réglage par défaut.
2. **« Guide » : « Ligne »** : parallèle à une arête, tangente à un arc, ou passant par deux
   points cliqués ailleurs ; une distance tapée y pose un point guide seul. Partie d'un sommet,
   la ligne va librement vers la souris ; Cmd passe aux parallèles de ses arêtes.
3. **« Guide » : « Cercle »** : concentrique à un arc, ou centré sur le point cliqué ailleurs, la
   souris donnant son rayon.

## Les touches

Sur Mac, Cmd ; ailleurs, Alt.

| Étape | Touche | Effet |
|---|---|---|
| Toutes | Tab | Passer au « Guide » suivant, même entre les deux clics |
| Second clic | Cmd, appui bref | Là où plusieurs arêtes ou guides se croisent, ou à un sommet, passer au guide suivant |
| Second clic | Échap | Revenir au premier clic |
| Second clic | Entrée | Appliquer la valeur tapée |

Là où des arêtes ou des guides se croisent, chacun propose son guide : la barre d'état nomme
celui que le clic prendra (guide tangent, guide parallèle…), et Cmd passe au suivant.

## Bon à savoir

- Un guide appartient à ce qui est ouvert quand on le trace : le modèle, un module, ou une
  pièce ouverte, dont il suit les déplacements. Ceux de ce qui est ouvert et de tout ce qu'il
  contient s'affichent en plein ; les autres, au-dessus ou à côté, s'estompent.
- Un guide se sélectionne, se déplace et s'efface comme une pièce. « Supprimer les guides »
  (groupe « Mesurer ») efface d'un coup ceux de ce qui est ouvert et de tout ce qu'il contient,
  et « Guides », dans la barre de vue ou la [« Palette de commandes »](palette.md), les masque
  sans les effacer.
- Le guide est mesuré à angle droit de son arête ; dans le vide, la souris se lit dans le plan
  horizontal du premier point.
- « Pointer le côté où décaler le guide » : la valeur tapée ne dit pas de quel côté ; amener la
  souris de ce côté.
- « Points confondus : pas de guide » : le second point d'un guide par deux points, ou d'un
  point guide, est le premier.
- « Pointer la direction où poser le point guide » : la souris est sur le premier point ; la
  déplacer dans la direction voulue.
- « Le cercle n'aurait plus de rayon : pas de guide » : le décalage ramène le cercle à son
  centre.

## Voir aussi

- [Mesurer un angle](measure-angle.md) : l'angle entre deux arêtes ou deux faces, et un guide à un
  angle donné.
- [Mesurer une longueur](measure-length.md) : la longueur d'une arête, le périmètre d'une face.
- [Plan de coupe](section.md) : voir l'intérieur des pièces.
- [Taper des valeurs](values.md) : unités, calculs, listes.
