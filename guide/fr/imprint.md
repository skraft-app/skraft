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

Le logement est un usinage lié : il ne se modifie pas directement, il suit la tablette. Pour le
rendre indépendant, « Rompre le lien » dans le menu de sa ligne du « Navigateur » (clic droit).

Pour creuser une forme une fois pour toutes, sans lien, utiliser plutôt
[Soustraire](difference.md) avec « Conserver B ».

## Bon à savoir

- « Empreindre » prend des pièces entières : l'outil n'est pas disponible dans une pièce
  ouverte, dont on ne prend que les corps.
