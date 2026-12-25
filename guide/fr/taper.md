# Effiler

« Effiler » incline des faces d'une pièce, en gardant le contour d'une face fixe : les côtés
d'un moule, d'une pièce à démouler, d'un plateau qui s'affine vers le bas.

Où : onglet « Construire », menu ▾ du groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Effiler ». Sa
   punaise l'ajoute aux boutons du groupe.

   ![« Effiler » dans le menu du groupe « Remodeler » du ruban](../images/fr/taper-01-tool.png)

2. Cliquer la face fixe : une face plane, qui garde son contour. La pente part d'elle, et une
   flèche montre de quel côté. Un double-clic sur elle la prend avec toutes les faces qui la
   bordent : il ne reste qu'à valider.
3. La pièce s'affiche alors en filaire, avec un point sur chaque face qu'on peut incliner, et
   un point magenta sur la face fixe. Cliquer les points des faces à incliner, ou glisser d'un
   point à l'autre pour en prendre plusieurs. Un double-clic sur un point prend toutes les
   faces qui bordent la face fixe.

   ![Le dessus du bloc, face fixe, ses quatre côtés pris par leurs points, et l'aperçu](../images/fr/taper-02-faces.png)

4. Taper le retrait : `3`, puis Entrée. Le résultat s'affiche avant d'être appliqué. On peut
   aussi tirer le point bleu au pied d'une face : la pente suit la souris.

   ![Le point bleu au pied de la face avant, et le retrait de 3](../images/fr/taper-05-grip.png)

5. Entrée applique l'effilement.

   ![Le bloc aux côtés effilés, 3 de retrait à leur pied](../images/fr/taper-03-tapered.png)

Toutes les faces choisies doivent être d'un même corps. Pendant le choix, la face fixe est
cernée de magenta, comme son point et la flèche qui part d'elle ; les points des faces prises
sont bleus, les autres gris. Un clic sur le point magenta relâche la face fixe, avec ses
faces : on en choisit une autre.

### Angle ou retrait

La pente se mesure de deux façons, au choix de l'option « Mesure » :

- **Le retrait** (par défaut) : de combien les faces rentrent à leur bout le plus éloigné de
  la face fixe. L'effilement le garde : si la pièce est étirée plus haute, l'angle diminue et
  le pied garde son retrait.
- **L'angle** : l'inclinaison des faces. L'effilement le garde : si la pièce est étirée plus
  haute, le retrait grandit, jusqu'à ce que les faces se rejoignent.

Passer de l'un à l'autre ne change pas la pente : la valeur est convertie à la hauteur des
faces.

### La pente la plus forte

Dès que les faces sont prises, la plus forte pente qui se construit encore s'affiche après la
valeur, par exemple « 100 max » : au-delà, les faces se rejoindraient. Un clic dessus la prend.
Pour un retrait, c'est souvent la moitié de la largeur : les faces se rejoignent alors en une
arête.

### Le point de la pente

Le point bleu au pied d'une face (celle sous le pointeur) montre la pente : avec l'angle,
l'arc entre la place d'origine de la face et la face inclinée ; avec le retrait, sa valeur sur
le trait qui va du pied de la face au point (juste après le point quand le trait est trop court).
On le tire pour changer la pente :

- il avance par pas de 0,5° ou de 1 mm, ou s'accroche à un sommet, un point ou un croisement,
  une arête ou une face d'une autre pièce, comme les poignées d'« Étirer » ;
- il s'arrête à la plus forte pente qui se construit, et devient un demi-cercle ;
- une valeur tapée pendant qu'on le tire prend sa place et le relâche ; Échap remet la pente
  d'avant.

### L'effilement après coup

L'effilement reste modifiable : on le retrouve en ouvrant la pièce, où son angle ou son
retrait se change dans les infos sur l'entité, et « Modifier » en reprend le choix des faces.
Un double-clic sur lui propose aussi « Modifier l'effilement », ou « Éditer le corps » pour
atteindre ce qu'il incline. Pendant la modification, un clic dans le vide hors du cadre
pointillé valide et referme l'effilement.

Pour revenir aux faces droites : pièce ouverte, faire un clic droit sur l'effilement et choisir
« Retirer l'effilement ». Le corps retrouve sa forme d'avant, dans tous ses exemplaires de la
pièce.

Un effilement gardé par son angle peut devenir trop pentu quand la pièce est étirée : il est
alors en erreur, et ses infos sur l'entité proposent la plus forte pente qui se construit,
« Prendre 20,5° ».

## Taper les cotes

- **Le retrait** (« Retrait ») : `3`, ou **l'angle** (« Angle ») : `3` en degrés, selon la
  mesure choisie, à tout moment pendant le choix des faces ([Taper des valeurs](values.md)).
  Positif, les faces se resserrent en s'éloignant de la face fixe ; négatif, elles s'évasent.
  La valeur s'affiche avec son signe (`-40` pour des faces évasées) : la retaper telle quelle
  redonne la même pente.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options d'« Effiler », numérotées comme ci-dessous](../images/fr/taper-04-options.png)

1. **« Mesure » : Angle** : la pente se donne et se garde par son angle.
2. **« Mesure » : Retrait** : la pente se donne et se garde par le retrait au pied des faces.
3. **« Retrait »** (ou **« Angle »**) : la valeur de la pente. Son `×` remet 2 mm (ou 3°).
4. **« 35° max »**, par exemple : la plus forte pente qui se construit ; un clic la prend.

Quand la pièce a plusieurs exemplaires, la **« Portée »** dit lesquels changent : « Tous les
exemplaires » (par défaut) effile la pièce elle-même ; « Celui-ci » ne change que l'exemplaire
cliqué, qui devient une pièce à part. Dans une pièce ouverte, la « Portée » est
celle de la pièce, dans la carte de gauche.

## Les touches

Sur Mac, l'autre touche est Cmd ; ailleurs, Alt.

| Étape | Touche | Effet |
|---|---|---|
| Choix de la face fixe | clic | Prendre la face fixe |
| Choix de la face fixe | double-clic | Prendre la face fixe et toutes les faces qui la bordent |
| Choix des faces | clic sur un point | Prendre la face, ou la retirer si elle est prise |
| Choix des faces | glisser sur les points | Prendre les faces, ou les retirer si la première est prise |
| Choix des faces | double-clic sur un point | Prendre toutes les faces qui bordent la face fixe |
| Choix des faces | clic sur le point magenta | Relâcher la face fixe, avec ses faces, pour en choisir une autre |
| Choix des faces | glisser le point bleu, ou cliquer puis déplacer | Changer la pente à la souris |
| Point bleu tiré | Échap | Remettre la pente d'avant |
| Choix des faces | Tab | Passer de l'angle au retrait, ou l'inverse |
| Choix des faces | Cmd, appui bref | Basculer la « Portée » : « Celui-ci » |
| Choix des faces | Entrée | Appliquer l'effilement |
| Choix des faces | Échap | Retirer les faces choisies, puis la face fixe |

## Bon à savoir

- « La face fixe doit être plane » : une face courbe ne peut pas servir de face fixe.
- Seules les faces d'équerre avec la face fixe ont un point. Une face déjà inclinée, comme le
  flanc d'un cône, n'en a pas : les angles ne s'ajoutent pas.
- « trop pentu : 36,8° max, soit 29,9 mm de retrait » : une pente qui ferait se rejoindre les
  faces est refusée, avec la plus forte qui passe.
- « Usinage lié à Tablette : ses faces suivent Tablette, rompez le lien pour les modifier » :
  les faces d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Chanfreiner](chamfer.md) : couper une arête en biais plutôt qu'incliner une face.
- [Arrondir](round.md) : arrondir une arête.
- [Étirer](stretch.md) : allonger une pièce, l'effilement par son retrait suivant.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
