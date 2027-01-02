# Cotes cumulées

« Cotes cumulées » cote plusieurs points depuis une même origine, sur une seule ligne : pratique pour
tracer ou percer, parce que les erreurs ne s'ajoutent pas.

Où : onglet « Annoter », groupe « Coter », dans l'espace de travail « Mise en plan ». Pas de raccourci par
défaut.

## Pas à pas

1. Choisir « Cotes cumulées ».

   ![« Cotes cumulées » dans le groupe « Coter » du ruban](../images/fr/annotate-tools-02-dim-run.png)

2. Cliquer l'origine, un sommet ou un centre d'une vue : un petit cercle la marque.
3. Cliquer les points à coter. Cliquer un point déjà coté le retire.
4. Cliquer à l'écart pour poser la ligne, horizontale ou verticale selon le pointeur. Elle s'aimante sur
   celle d'une cote voisine.

Pour reprendre des cotes cumulées déjà posées, choisir l'outil et cliquer leur ligne : on peut alors ajouter ou
retirer des points, puis reposer la ligne. Échap les laisse comme elles étaient.

![Des cotes cumulées reprises pour y ajouter le bord droit du panneau, à 720](../images/fr/machinings-03-run.png)

## Les options

Elles sont dans les infos sur l'entité, la cote sélectionnée.

- **« Taille »** : la hauteur de son texte ; « Mise en plan » reprend celle de toutes les cotes.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Points, pose | clic sur un point coté | Retirer ce point |
| Points, pose | Échap | Abandonner, ou laisser comme elles étaient les cotes reprises |
| Toutes | Espace | Terminer et revenir à « Sélectionner » |

## Bon à savoir

- Un trait fin relie chaque valeur à son point quand il est à l'intérieur de la pièce : un trait d'axe jusqu'à
  un centre, un trait continu jusqu'à un sommet.
- Les valeurs n'ont pas de signe, sauf quand des points sont des deux côtés de l'origine : celles de gauche ou
  du bas sont alors négatives.
- L'outil ne prend rien dans une vue isométrique ou en perspective.
- « Ces deux pièces sont écartées par la vue éclatée : mesurez-les dans une vue qui ne l'est pas » : les
  points doivent être sur des pièces que la [vue éclatée](drawing.md#éclater-une-vue) n'écarte pas.

## Voir aussi

- [Les cotes](dimensions.md) : leur taille, leur poignée, les vues en biais et en perspective.
- [Cote](dim-linear.md) : une seule longueur.
- [Coter les usinages](parts.md#coter-les-usinages) : des cotes cumulées posées toutes seules.
