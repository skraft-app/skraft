# Dépouiller

« Dépouiller » incline des faces d'une pièce d'un petit angle, en gardant le contour d'une face
fixe : les côtés d'un moule, d'une pièce à démouler, d'un plateau qui s'affine vers le bas.

Où : onglet « Construire », menu ▾ du groupe « Remodeler ». Pas de raccourci par défaut.

## Pas à pas

1. Cliquer le nom du groupe « Remodeler » pour ouvrir son menu, puis choisir « Dépouiller ». Sa
   punaise l'ajoute aux boutons du groupe.

   ![« Dépouiller » dans le menu du groupe « Remodeler » du ruban](../images/fr/draft-01-tool.png)

2. Cliquer la face fixe : une face plane, qui garde son contour. La pente part d'elle, et une
   flèche montre de quel côté. Un double-clic sur elle la prend avec toutes les faces qui la
   bordent : il ne reste qu'à valider.
3. Cliquer les faces à incliner, d'équerre avec la face fixe. Un double-clic sur l'une d'elles
   prend toutes les faces qui bordent la face fixe.

   ![Le dessus du bloc, face fixe, et ses quatre côtés à incliner](../images/fr/draft-02-faces.png)

4. Taper l'angle : `3`, puis Entrée. Le résultat s'affiche avant d'être appliqué.
5. Entrée applique la dépouille.

   ![Le bloc aux côtés dépouillés de 3°](../images/fr/draft-03-drafted.png)

Toutes les faces choisies doivent être d'un même corps. Pendant le choix, la face fixe est
en magenta, cernée d'un trait épais, comme la flèche qui part d'elle ; les faces à incliner en
bleu, cernées d'un trait fin. Un clic sur la face fixe la relâche, avec ses faces : on en choisit une autre.

La dépouille reste modifiable : on la retrouve en ouvrant la pièce, où son angle se change
dans les infos sur l'entité, et « Modifier » en reprend le choix des faces. Un double-clic sur
elle propose aussi « Modifier la dépouille », ou « Éditer le corps » pour atteindre ce qu'elle
incline. Pendant la modification, un clic dans le vide hors du cadre pointillé valide et
referme la dépouille.

## Taper les cotes

- **L'angle** (« Angle ») : `3`, à tout moment pendant le choix des faces
  ([Taper des valeurs](values.md)). Positif, les faces se resserrent en s'éloignant de la face
  fixe ; négatif, elles s'évasent.

## Les options

Elles s'affichent dans la carte de l'outil, sous le ruban, et se gardent d'une fois sur
l'autre.

![Les options de « Dépouiller », numérotées comme ci-dessous](../images/fr/draft-04-options.png)

1. **« Angle »** : l'angle de la dépouille, en degrés. Son `×` remet 3°.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Choix de la face fixe | clic | Prendre la face fixe |
| Choix de la face fixe | double-clic | Prendre la face fixe et toutes les faces qui la bordent |
| Choix des faces | clic | Ajouter une face, ou retirer une face déjà choisie |
| Choix des faces | double-clic | Prendre toutes les faces qui bordent la face fixe |
| Choix des faces | clic sur la face fixe | La relâcher, avec ses faces, pour en choisir une autre |
| Choix des faces | Entrée | Appliquer la dépouille |
| Choix des faces | Échap | Retirer les faces choisies, puis la face fixe |

## Bon à savoir

- « La face fixe doit être plane » : une face courbe ne peut pas servir de face fixe.
- « Cette face n'est pas d'équerre avec la face fixe » : seules les faces d'équerre avec elle
  s'inclinent. Une face déjà inclinée, comme le flanc d'un cône, est refusée : les angles ne
  s'ajoutent pas.
- « angle trop grand : 36,8° au plus » : un angle qui ferait se rejoindre les faces est
  refusé, avec le plus grand qui passe.
- « Usinage lié à Tablette : ses faces suivent Tablette, rompez le lien pour les modifier » :
  les faces d'un usinage lié, fait par « Empreindre », suivent leur pièce d'origine.

## Voir aussi

- [Chanfreiner](chamfer.md) : couper une arête en biais plutôt qu'incliner une face.
- [Arrondir](round.md) : arrondir une arête.
- [Le principe de modélisation](modelling.md) : les solides d'une pièce.
