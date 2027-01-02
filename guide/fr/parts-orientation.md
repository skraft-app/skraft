# L'orientation des pièces

La longueur d'une pièce n'est pas toujours son plus grand côté : c'est le sens du fil. Une façade
de tiroir dont le fil est vertical a une longueur plus petite que sa largeur, et le calepinage la place
en conséquence. La liste montre ce sens pour chaque pièce, et permet de le changer sans bouger
la pièce dans le modèle.

Passer le pointeur sur une ligne montre, dans la vue, une flèche blanche le long de la longueur.

## Échanger la longueur et la largeur

Au bout du nom de la pièce, une double flèche dit où va sa longueur :

- couchée : sur son grand côté ;
- debout : sur son petit côté. Si la matière a un fil, la pièce est alors en travers du fil.

1. Cliquer la double flèche : la longueur et la largeur s'échangent.

   ![Quatre pièces : deux signalées, une le long de son grand côté, une le long du petit](../images/fr/parts-orientation-01-list.png)

2. Cliquer de nouveau la remet comme avant.

La liste se trie aussitôt avec les nouvelles dimensions. Si la pièce change de place, sa ligne
s'éclaire un instant, et la liste défile jusqu'à elle quand elle n'est plus visible.

Une pièce carrée n'a pas de flèche, ni un profilé, dont la longueur est celle de la barre.

## Une pièce plus épaisse que large

Un triangle orange remplace la flèche quand l'épaisseur de la pièce dépasse sa largeur : ses
dimensions sont sans doute mal lues. C'est souvent le cas d'une pièce importée d'un autre
logiciel. Un clic sur le triangle ouvre son menu.

![Le menu d'une pièce signalée : les dimensions proposées, puis les autres choix](../images/fr/parts-orientation-02-menu.png)

- Le premier choix met la longueur sur le plus grand côté (« Longueur sur le plus grand côté ») et
  donne les dimensions qu'aura la pièce. Quand la longueur n'est pas déjà le plus grand côté, un
  second choix la garde et n'échange que la largeur et l'épaisseur (« Longueur inchangée »).
- « Réorienter dans la vue » lance l'outil [Réorienter](reorient.md), pour choisir une face et
  une arête.
- « Ignorer l'alerte d'orientation » garde la pièce comme elle est : le triangle disparaît.
- « Réorienter les 2 pièces signalées », quand il y en a plusieurs, met la longueur de chacune sur
  son plus grand côté. Une seule annulation les remet toutes.

## Retrouver l'alerte

L'alerte ignorée se rétablit dans [la boîte de la pièce](edit-part.md), page « Axes » : décocher
« Ignorer l'alerte d'orientation ». Changer les axes de la pièce la rétablit aussi.

![La page « Axes » de la boîte d'une pièce](../images/fr/parts-orientation-03-box.png)

## Voir aussi

- [Réorienter](reorient.md) : tous les réglages des axes, dans la vue.
- [Trier et numéroter](sort-parts.md) : l'ordre des pièces dans la liste.
- [Calepiner un groupe](cutting-diagram.md) : les pièces placées dans le sens du fil.
