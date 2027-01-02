# Nouvelle vue

« Nouvelle vue » pose sur la feuille une vue du modèle entier, ou des pièces choisies.

Où : onglet « Feuille », groupe « Vue », dans l'espace de travail « Mise en plan ». Pas de raccourci par
défaut.

## Pas à pas

1. Choisir « Nouvelle vue ». Une boîte demande ce que la vue montre.

   ![« Nouvelle vue » dans le groupe « Vue » du ruban](../images/fr/drawing-tools-02-add-view.png)

2. Sans rien cocher, c'est tout le modèle ; [les deux listes](#les-options) servent à n'en garder qu'une
   partie. La sélection de la vue 3D arrive cochée.

   ![Ce que montre la nouvelle vue](../images/fr/drawing-03-picker.png)

3. « Placer » : le cadre de la vue suit le pointeur sur la feuille, à la plus grande échelle normalisée qui
   tient dans la moitié du papier.

   ![La vue suit le pointeur](../images/fr/drawing-04-place.png)

4. Cliquer pour la poser. C'est une vue de face ; sa direction se change dans
   [sa barre](view-settings.md), son échelle et son nom dans les infos sur l'entité.

Sur la feuille, une vue ne montre que son dessin. Le pointeur au-dessus, l'outil « Sélectionner »
actif, son cadre apparaît en pointillés avec son nom ; sélectionnée, son cadre est plein, avec son
nom et son échelle. Une vue vide garde un cadre en pointillés pâles, pour qu'on la retrouve.

## Les options

La boîte a deux listes, et la vue montre ce qui est retenu par les deux :

- « Dans le modèle » : les modules et les pièces, comme dans le navigateur ;
- « Groupes de pièces » : les groupes de la liste des pièces, par matériau et dimension. Un groupe se
  déplie pour n'y prendre que certaines pièces.

Cocher le caisson de gauche dans l'une et le contreplaqué de 18 dans l'autre montre les pièces de
18 du caisson de gauche. Une liste où rien n'est coché ne retire rien. « 5 sur 11 », au bout d'une
ligne, compte les pièces que l'autre liste laisse passer.

Pour montrer un module sans son fond, cocher le module, le déplier et décocher le fond.

La phrase sous les listes dit ce que la vue montrera. Un module ou un groupe coché suit le modèle : une
pièce qu'on y ajoute rejoint la vue. Des pièces cochées une à une restent les seules montrées.

Quand un seul module, ou une seule pièce, est coché, « Dans ses axes » le montre bien droit et « À sa
place » le laisse tourné comme dans le modèle.

« Contenu », dans les infos d'une vue, rouvre la boîte pour changer ce qu'elle montre.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Placement | Échap | Abandonner la vue |

## Bon à savoir

- Une vue montre le modèle tel qu'il est, et suit ses changements.
- Il faut une feuille : sans elle, le bouton est grisé. « Nouvelle présentation » en crée une.

## Voir aussi

- [Vue projetée](project-view.md) : les vues de dessus et de côté, alignées sur celle-ci.
- [Régler une vue](view-settings.md) : sa direction, son cadre, son échelle.
- [Le style d'une vue](view-style.md) : arêtes, rendu ou les deux.
- [Mettre en plan](parts.md#mettre-en-plan) : une feuille avec ses vues et ses cotes, d'un coup.
