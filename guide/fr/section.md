# Plan de coupe

Le « Plan de coupe » coupe la vue d'un plan, pour voir l'intérieur des pièces : un perçage, un
module, l'épaisseur d'un panneau. Les pièces ne changent pas : seule la vue est coupée, et
les faces coupées sont hachurées.

Où : onglet « Inspecter », groupe « Section ». Pas de raccourci par défaut.

## Pas à pas

1. Choisir « Plan de coupe ».

   ![« Plan de coupe » dans le groupe « Section » du ruban](../images/fr/section-01-tool.png)

2. Cliquer une face : le plan s'y pose, parallèle à elle.
3. Enfoncer le plan avec la souris et cliquer, ou taper la profondeur : `100`, puis Entrée.
   Ici, le plan traverse le perçage du bloc.

   ![Le bloc coupé à travers son perçage, ses faces coupées hachurées](../images/fr/section-02-cut.png)

« Afficher la coupe » masque ou rétablit la coupe sans perdre le plan. « Supprimer la coupe »
retire le plan : la vue est de nouveau entière. Toutes deux sont dans la [« Palette de
commandes »](palette.md).

## Taper les cotes

- **La profondeur** (« Profondeur ») : `100`, de combien le plan s'enfonce depuis la face
  cliquée ([Taper des valeurs](values.md)).
- **Juste après avoir posé le plan** : une autre profondeur, `60`, le déplace depuis la même
  face, en une seule étape à annuler.

## Les options

Le « Plan de coupe » n'a pas d'option.

## Les touches

| Étape | Touche | Effet |
|---|---|---|
| Profondeur | Entrée | Appliquer la profondeur tapée |
| Profondeur | Échap | Revenir au choix de la face |

## Bon à savoir

- Un seul plan coupe la vue à la fois : en poser un nouveau remplace l'ancien.
- La coupe est un réglage de la vue, pas une modification : elle ne change ni les pièces, ni la
  « Liste des pièces ».

## Voir aussi

- [Mesurer une distance](measure.md) : mesurer et tracer des guides.
- [La vue](view.md) : les autres réglages de la vue.
