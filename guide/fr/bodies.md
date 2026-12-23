# Grouper et dégrouper

Une pièce ouverte montre ses corps : ses bruts et ses usinages. Le « Navigateur » les liste
sous la pièce. Ici, une traverse percée de deux trous : un brut et deux usinages.

![Les corps de la traverse dans le « Navigateur »](../images/fr/bodies-01-navigator.png)

Des corps peuvent être réunis en une **composition** : ils se déplacent ensemble, se copient
ensemble, et un usinage dans une composition n'enlève de matière qu'aux bruts de sa composition.

1. Dans la pièce ouverte, sélectionner les corps à grouper : ici les deux trous, d'un
   rectangle tiré vers la droite autour d'eux. Il ne prend que ce qu'il contient entièrement :
   les trous, pas le brut ([Sélectionner](select.md)).

   ![Les deux trous pris par un rectangle, le brut laissé](../images/fr/bodies-07-window.png)

2. Dans l'onglet « Composer », groupe « Composants », choisir « Grouper » (raccourci G).

   ![« Grouper » dans le groupe « Composants » du ruban](../images/fr/bodies-02-tool.png)

Les deux trous forment maintenant une composition.

![La composition dans le « Navigateur »](../images/fr/bodies-03-grouped.png)

« Grouper » est la même commande partout : hors d'une pièce, elle réunit les pièces
sélectionnées en un [module](modelling.md#grouper-les-pièces-en-modules) ; sur une feuille, les
éléments en une [composition](annotate.md#les-compositions). « Dégrouper », à côté, défait ce
que « Grouper » a fait : une composition sélectionnée rend ses corps à la pièce, un module
ses pièces. Les deux sont aussi au clic droit, dans la vue, sur ce qui est sélectionné
([Le menu d'une pièce](view.md#le-menu-dune-pièce)).

Pour sortir un seul corps d'une composition, l'ouvrir d'un double-clic, puis faire un clic droit
sur le corps dans le « Navigateur » et choisir « Sortir de la composition ». Le corps revient au
niveau de la pièce.

![Un trou sorti de la composition](../images/fr/bodies-04-moved-out.png)

Un usinage composé qui contient lui-même un usinage ne se dégroupe pas : une poche creusée
autour d'un îlot, par exemple. L'usinage intérieur épargne de la matière à la pièce ; dégroupé,
il en enlèverait comme la poche, et la forme changerait. « Dégrouper » est alors grisé, et son
infobulle dit pourquoi.

![« Dégrouper » grisé sur une poche qui épargne un îlot](../images/fr/bodies-06-ungroup-refused.png)

Un arrondi, un chanfrein ou un effilement contient aussi des corps : ceux qu'il modifie. Au clic
droit, « Retirer l'arrondi » (« Retirer le chanfrein », « Retirer l'effilement ») l'enlève et les
garde. « Effacer la branche », dans le « Navigateur », efface au contraire le corps avec tout ce
qu'il contient ; une composition la propose aussi.

## Voir un corps depuis le « Navigateur »

Pièce fermée, déplier sa ligne dans le « Navigateur » liste ses corps. Survoler l'un d'eux le
dessine dans la vue, à travers la pièce : rempli de la couleur de ce qu'il est, rouge pour un
usinage, la matière de la pièce pour un brut ; ses arêtes en trait plein là où elles se voient,
en tirets là où la matière les cache. Une composition montre ce qu'elle donne, un « Profil »
seulement son contour.

![Un trou survolé dans le « Navigateur », dessiné à travers la traverse](../images/fr/bodies-05-hover.png)

Pièce ouverte, ses corps sont déjà dessinés : le survol d'une ligne marque le corps dans la vue.

## Reconnaître un corps qui suit

Certains corps ne se modifient pas là où ils sont : ils suivent autre chose. Pièce ouverte, leurs
arêtes sont en pointillés ; dans le « Navigateur », leur signe porte un cadenas. La couleur et
l'icône disent ce qu'ils suivent :

- **violet, un corps généré** : [Panneauter](paneling.md), [Trancher](slice.md) ou
  [Rogner](trim.md) l'a tiré d'une pièce source. Déplier sa ligne montre cette source, sur un
  fond violet : la modifier refait toutes les pièces qui en sont tirées. Son icône est celle de
  l'outil, un seul morceau rempli ; survoler la ligne dit combien de pièces viennent de la source ;
- **vert, une empreinte** : [Empreindre](imprint.md) l'a creusée à la forme d'une autre pièce du
  modèle. C'est cette pièce qu'il faut modifier.

![Un panneau dans le « Navigateur », sa source dépliée](../images/fr/paneling-07-navigator.png)

Dans la vue, une étiquette de la même couleur, reliée par un trait, montre chacun de ces corps :

![Un panneau ouvert, son étiquette violette](../images/fr/paneling-08-tag.png)

- la survoler éclaire le corps et dit ce qu'il suit ;
- la cliquer sélectionne le corps, Maj l'ajoute à la sélection ou l'en retire ;
- un clic droit ouvre son menu, avec « Rompre le lien » pour une empreinte, « Détacher » pour un corps généré.

Les étiquettes s'effacent dès qu'on prend un autre outil que « Sélectionner ».
