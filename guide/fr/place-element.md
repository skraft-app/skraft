# Placer un élément

Un texte, une forme, une vue, une nomenclature ou une composition se place à la souris, ou au millimètre
dans les infos sur l'entité.

## Les accroches

Le pointeur s'aimante sur les coins, centres, bouts et milieux des éléments, sur les sommets des
vues, et sur la feuille elle-même : ses coins, les milieux de ses côtés, son centre, et de même
pour sa bordure. Sinon il s'aligne sur eux, un pointillé rouge ou vert le montrant, par exemple
sur le centre de la feuille pour y centrer un titre ; sinon il suit la grille de la feuille.

Il en va de même quand on déplace un élément, par ses coins, ses côtés ou son centre.

## La position

« Position », en bas des infos sur l'entité, dit où est l'élément sélectionné : un texte, une forme, une vue,
une nomenclature ou une composition.

![La position et la rotation d'une composition](../images/fr/annotate-15-position.png)

Le petit cadre montre neuf points de l'élément : ses coins, les milieux de ses côtés et son centre. « X » et
« Y » donnent la distance entre le point utilisé et le même point de la feuille. Avec le coin bas droit, par
exemple, 10 et 10 placent l'élément à 10 mm du bord droit et à 10 mm du bas. Sur la feuille, un pointillé relie
les deux points. C'est aussi ce point qui suit la grille quand on déplace l'élément.

Skraft choisit ce point lui-même tant qu'« Ancrage automatique » est coché. Si la feuille change de format,
l'élément garde alors sa place dans l'espace libre : ce qui était centré reste centré.

Cliquer un des neuf points y ancre l'élément. Rien ne bouge, mais ensuite :

- si la feuille change de format, l'élément reste à la même distance de ce point de la feuille. Un cartouche
  ancré en bas à droite sert ainsi en A3 comme en A4 ;
- si l'élément change de taille, ce point reste en place. C'est utile pour un titre fait d'un champ, à garder
  centré.

Cocher de nouveau « Ancrage automatique » le détache. Dans tous les cas, les échelles et les tailles ne changent
pas avec le format.

## Tourner un élément

Sélectionner l'élément seul, puis tirer le petit disque au-dessus de lui : il tourne autour de son milieu.
L'angle s'aimante tous les 15° ; avec Maj, il ne prend que ces valeurs. Pour un angle précis, le taper dans
les « Mesures » ou dans « Rotation », sous la position.

Une vue tourne avec ses vues projetées, ses cotes et ses repères, qui ne tournent pas seuls. Un trait et un
cercle ne tournent pas non plus. Pour tourner plusieurs éléments ensemble, les grouper en
[composition](compositions.md).

![Une vue tournée de 30° avec ses cotes, le disque au-dessus d'elle](../images/fr/annotate-16-turn.png)
