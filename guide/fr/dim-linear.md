# Cote

« Cote » donne une longueur sur une vue : entre deux points, d'un point à une arête, ou entre deux arêtes
parallèles.

Où : onglet « Annoter », groupe « Coter », dans l'espace de travail « Mise en plan ». Pas de raccourci par
défaut.

## Pas à pas

1. Choisir « Cote ».

   ![« Cote » dans le groupe « Coter » du ruban](../images/fr/annotate-tools-01-dim-linear.png)

2. Cliquer un premier sommet de la vue. Un trait pointillé le relie au pointeur.
3. Cliquer le second sommet.
4. Amener le pointeur là où ira la cote : au-dessus ou en dessous, elle est horizontale ; à gauche ou à
   droite, verticale ; entre les deux, alignée sur les points. Cliquer pour la poser.

   ![Une cote entre deux coins de la vue de face](../images/fr/annotate-01-linear.png)

L'outil reste actif, pour poser la cote suivante.

**D'une arête.** Loin de tout sommet, le clic prend une arête droite. D'un sommet à une arête, ou entre
deux arêtes parallèles, la cote donne la distance perpendiculaire ; l'arête est prolongée d'un trait quand
il le faut. Le contour d'un cylindre ou d'un cône vu de côté se prend comme une arête droite.

**D'un centre.** Un disque rose marque le centre d'un cercle, d'un arc ou d'un polygone régulier (un
triangle, un pentagone, un hexagone… pas un carré). Entre deux centres, la cote donne un entre-axe ; du centre
d'un prisme régulier à l'un de ses coins, son rayon.

![Un entre-axe du trou au poteau, et le rayon du poteau](../images/fr/annotate-13-centres.png)

## Les options

Elles sont dans les infos sur l'entité, la cote sélectionnée.

- **« Texte »** : « Avant », « Au milieu » ou « Après » sa ligne ; « Automatique » laisse Skraft choisir.
- **« Flèches »** : « Intérieures » ou « Extérieures » ; « Automatiques » laisse Skraft choisir.
- **« Taille »** : la hauteur de son texte ; « Mise en plan » reprend celle de toutes les cotes.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Second clic, pose | Échap | Abandonner la cote commencée et revenir au premier clic |
| Toutes | Espace | Terminer et revenir à « Sélectionner » |

## Bon à savoir

- Les deux points sont pris dans la même vue.
- Dans une vue en biais ou en perspective, la cote suit un axe du modèle et donne [la longueur
  vraie](dimensions.md#dans-une-vue-en-biais-ou-en-perspective).
- « Ces deux pièces sont écartées par la vue éclatée : mesurez-les dans une vue qui ne l'est pas » : dans une
  [vue éclatée](drawing.md#éclater-une-vue), la distance entre deux pièces écartées serait fausse.

## Voir aussi

- [Les cotes](dimensions.md) : leur taille, leur poignée, les vues en biais et en perspective.
- [Cotes cumulées](dim-run.md) : plusieurs points depuis une même origine.
- [Diamètre](dim-diameter.md) : le diamètre d'une tige vue de côté.
