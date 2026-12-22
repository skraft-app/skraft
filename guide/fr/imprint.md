# Empreindre

« Empreindre » creuse dans une pièce la forme d'une autre qui la traverse, et garde le lien : si
la pièce qui empreint bouge ou change, l'empreinte suit. C'est la façon de faire un logement,
une rainure ou une mortaise qui reste juste. La pièce **A** est celle qu'on creuse, la pièce
**B** celle dont la forme s'imprime.

Ici, une tablette qui entre de 10 dans un montant.

1. Dans l'onglet « Composer », groupe « Composants », choisir « Empreindre ».

   ![« Empreindre » dans le groupe « Composants » du ruban](../images/fr/imprint-01-tool.png)

2. Cliquer la pièce A traversée : le montant.
3. Cliquer la pièce B qui empreint sa forme : la tablette.
4. Une fenêtre dit ce qui sera fait, et permet de laisser du jeu autour (« Jeu d'ouverture ») et
   au fond (« Jeu de profondeur »). Cliquer « Empreindre ».

   ![La fenêtre « Empreindre »](../images/fr/imprint-02-dialog.png)

Le montant a maintenant un logement, ici vu la tablette masquée :

![Le logement de la tablette dans le montant](../images/fr/imprint-03-housing.png)

Si l'on remonte la tablette de 100, son logement remonte avec elle :

![Le logement a suivi la tablette](../images/fr/imprint-04-moved.png)

Le logement est un usinage lié : il ne se modifie pas directement, il suit la tablette. Dans le
« Navigateur », les deux bouts du lien portent l'icône de l'outil, en vert : à gauche du nom sur
la ligne du logement, dont le signe est cadenassé ; à droite sur celle de la tablette. Un nombre
à côté de celle-ci dit combien d'exemplaires elle creuse, à partir de deux.

![Le logement et la tablette dans le « Navigateur »](../images/fr/imprint-05-navigator.png)

Quand on ouvre le montant, le logement est en pointillés, et une étiquette verte le montre du
doigt ([Reconnaître un corps qui suit](bodies.md#reconnaître-un-corps-qui-suit)).

![Le montant ouvert, l'étiquette de l'empreinte](../images/fr/imprint-06-tag.png)

Pour rendre le logement indépendant, faire un clic droit :

- sur sa ligne ou son étiquette, « Rompre le lien » : il devient un usinage ordinaire ;
- sur la ligne de la tablette, « Rompre les liens » : tous les usinages qu'elle a creusés le
  deviennent, sauf ceux qu'une autre pièce creuse aussi.

Les formes restent telles quelles.

Pour creuser une forme une fois pour toutes, sans lien, utiliser plutôt
[Soustraire](difference.md) avec « Conserver B ».

## Bon à savoir

- « Empreindre » prend des pièces entières : l'outil n'est pas disponible dans une pièce
  ouverte, dont on ne prend que les corps.
