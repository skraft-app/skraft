# Réorienter

Chaque pièce a ses propres axes : sa longueur suit son axe rouge, sa largeur son axe vert, son
épaisseur son axe bleu. C'est ce que lit la « Liste des pièces », et pour du bois massif, c'est
le sens du fil : il suit la longueur. « Réorienter » change ces axes sans bouger la pièce.

Où : onglet « Construire », menu ▾ du groupe « Remodeler » ; dans la « Liste des pièces »,
onglet « Liste », groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Réorienter ». Sa
   punaise l'ajoute aux boutons du groupe.

   ![« Réorienter » dans le menu du groupe « Remodeler » du ruban](../images/fr/reorient-01-tool.png)

2. Choisir le « Mode », dans les options (voir plus bas) : ici « Longueur ↔ Largeur ».
3. Survoler la pièce : l'outil montre ses axes, une flèche le long de sa longueur, et en
   magenta ce qu'un clic changera.

   ![Un panneau de 600 × 300 : sa longueur, le long de la flèche, va sur 600](../images/fr/reorient-03-panel.png)

4. Cliquer la pièce.

Le panneau n'a pas bougé, mais sa longueur fait maintenant 300 et sa largeur 600 : le fil, et
la « Liste des pièces », suivent son petit côté.

## Taper les cotes

« Réorienter » ne prend pas de valeur tapée : chaque mode se fait d'un clic.

## Les options

Elles s'affichent dans les cartes de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Réorienter », numérotées comme ci-dessous](../images/fr/reorient-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur.
3. **« Mode » : « Longueur ↔ Largeur »** : permute la longueur et la largeur.
4. **« Mode » : « Face ↔ Dos »** : retourne la pièce dans ses axes : sa face devient son dos.
5. **« Mode » : « Adapter »** : viser une face, puis cliquer une arête : l'axe bleu se met sur la
   normale de la face, l'axe rouge le long de l'arête.
6. **« Mode » : « Origine »** : cliquer un point : l'origine des axes de la pièce y va.

## Les touches

Sur Mac, l'autre touche est Cmd ; ailleurs, Alt.

| Mode | Touche | Effet |
|---|---|---|
| Tous | Tab | Passer au « Mode » suivant |
| « Longueur ↔ Largeur », « Adapter » | Cmd maintenue | Inverser le sens de l'axe |
| « Adapter » | Maj maintenue | Garder la face visée, et prendre une arête n'importe où |
| « Origine » | Maj maintenue | Garder la pièce visée, et placer l'origine n'importe où |

## Bon à savoir

- Un module se réoriente comme une pièce.
- Un [panneau cintré](bent-part.md) est lu à plat, comme dans la liste : sa face est celle du
  panneau, même quand il est posé sur son chant.
- « La pièce a déjà ces axes » : le clic ne changerait rien.
- « Viser une face plane » : en mode « Adapter », la face visée est courbe.
- « 3 exemplaires partageant la même définition seront modifiés » : la pièce a d'autres
  exemplaires, qui changent avec elle.
- « Axes obliques : les plans de coupe et blocages d'étirement sont réinitialisés » : les
  nouveaux axes ne tombent pas sur les anciens ; les réglages d'« Étirer » de la pièce
  repartent de zéro.

## Voir aussi

- [Étirer](stretch.md) : allonger une pièce le long de ses axes.
- [L'orientation des pièces](parts-orientation.md) : échanger longueur et largeur depuis la liste.
- [La liste des pièces](parts.md) : les dimensions que lisent les axes.
