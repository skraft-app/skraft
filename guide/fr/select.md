# Sélectionner

« Sélectionner » prend des pièces et des modules dans la vue, pour agir dessus ensuite :
les déplacer, les copier, les effacer, régler leur matière dans « Infos sur l'entité ». C'est
l'outil où l'on revient après chaque autre.

Où : groupe « Sélection », à gauche du ruban, dans tous les onglets. Raccourci : Espace.

## Pas à pas

1. Choisir « Sélectionner », ou taper Espace.

   ![« Sélectionner » dans le groupe « Sélection » du ruban](../images/fr/select-01-tool.png)

2. Cliquer une pièce : elle est sélectionnée, ses arêtes en bleu.

   ![La planche du milieu sélectionnée](../images/fr/select-03-picked.png)

3. Pour en prendre plusieurs, tirer un rectangle. Tiré vers la droite, il prend ce qu'il
   contient entièrement ; tiré vers la gauche, ce qu'il touche.

   ![Vu de dessus, un rectangle tiré vers la droite a pris les deux premières planches](../images/fr/select-04-window.png)

Maj + clic ajoute une pièce à la sélection, ou l'en retire. Un clic dans le vide vide la
sélection.

Un double-clic sur un module y entre : ses pièces se prennent alors une à une. Un double-clic
sur une pièce l'ouvre, pour travailler sur ses solides. Un clic hors de l'élément ouvert, ou un
double-clic dans le vide, en ressort d'un niveau ([Le principe de modélisation](modelling.md)).

## Taper les cotes

« Sélectionner » ne prend pas de valeur tapée.

## Les options

L'option s'affiche dans la carte du contexte, sous le ruban, et se garde d'une fois sur l'autre.
Elle vaut pour tous les outils qui prennent des pièces.

![L'option « Sélection », numérotée comme ci-dessous](../images/fr/select-02-options.png)

1. **« Sélection » : « Contexte »** : un clic prend la pièce ou le module sous le pointeur,
   au niveau du contexte ouvert : dans le modèle, un module se prend en entier.
2. **« Sélection » : « Pièces »** : un clic prend la pièce sous le pointeur, à toute
   profondeur, sans entrer dans ses modules. Une liste, sous le pointeur, permet alors de
   remonter à l'un des modules qui la contiennent.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Toutes | Maj + clic | Ajouter ou retirer une pièce |
| Toutes | glisser vers la droite | Fenêtre : prendre ce que le rectangle contient entièrement |
| Toutes | glisser vers la gauche | Capture : prendre ce que le rectangle touche |
| Toutes | double-clic | Entrer dans un module, ouvrir une pièce, ou en sortir |
| Toutes | Tab | Passer de « Contexte » à « Pièces », et retour |

## Bon à savoir

- Un guide proche du pointeur se prend avant la pièce qui est dessous.
- Dans une pièce ouverte, le clic et le rectangle prennent ses corps, bruts comme usinages,
  de la même façon ([Grouper et dégrouper](bodies.md)).
- « Tout sélectionner » (⌘A) prend tout ce qui est au niveau ouvert ([Éditer](editing.md)).
- Changer l'option « Sélection » vide la sélection.

## Voir aussi

- [Effacer](erase.md) : effacer d'un clic.
- [Éditer](editing.md) : couper, copier, coller, effacer la sélection.
- [Le principe de modélisation](modelling.md) : modules, pièces ouvertes.
