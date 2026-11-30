# Unir, soustraire, empreindre

Ces outils combinent des pièces entre elles. Les pièces **A** sont celles qu'on modifie, les
pièces **B** celles qui les modifient. Le résultat n'efface rien : ce que B apporte devient un
solide de A, qu'on retrouve en ouvrant la pièce et qu'on peut encore déplacer ou supprimer.

## Soustraire

« Soustraire » enlève une pièce d'une autre : un trou, une encoche, une mortaise. Ici, un
cylindre qui traverse une planche.

![Une planche et un cylindre qui la traverse](../images/fr/subtract-01-parts.png)

1. Dans l'onglet « Construire », groupe « Remodeler », choisir « Soustraire ».

   ![« Soustraire » dans le groupe « Remodeler » du ruban](../images/fr/subtract-02-tool.png)

2. Cliquer la pièce A à modifier : la planche.
3. Survoler la pièce B : elle apparaît comme l'usinage qu'elle deviendra.

   ![Le cylindre, en B, montré comme l'usinage qu'il deviendra](../images/fr/subtract-03-picking.png)

4. La cliquer : la planche est percée.

   ![La planche percée](../images/fr/subtract-04-drilled.png)

Le cylindre n'est plus une pièce du modèle : il est devenu un « Usinage » de la planche. Pour
garder les pièces B, cocher « Conserver B » dans les options ; « Conserver A » met le résultat
dans une nouvelle pièce et garde l'originale.

## Unir

« Unir » fait une seule pièce de plusieurs. Ici, deux planches qui se croisent en L.

![Deux planches qui se croisent](../images/fr/union-01-boards.png)

1. Dans le groupe « Remodeler », choisir « Unir ».

   ![« Unir » dans le groupe « Remodeler » du ruban](../images/fr/union-02-tool.png)

2. Cliquer la pièce A, puis la pièce B.

   ![Une seule pièce en L](../images/fr/union-03-joined.png)

La pièce obtenue est faite de deux bruts : on peut encore les déplacer un à un en l'ouvrant.

Pour plusieurs pièces A ou B, les cliquer avec Maj, puis Entrée. « Intersecter » fonctionne de
la même façon : la pièce A ne garde que ce qui est aussi dans les pièces B.

## Empreindre

« Empreindre » creuse dans une pièce la forme d'une autre qui la traverse, et garde le lien :
si la pièce qui empreint bouge ou change, l'empreinte suit. C'est la façon de faire un
logement, une rainure ou une mortaise qui reste juste. Ici, une tablette qui entre de 10 dans
un montant.

1. Dans l'onglet « Assembler », groupe « Composants », choisir « Empreindre ».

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
rendre indépendant, rompre son lien d'un clic droit.
