# Calepiner un groupe

Le titre du tableau d'un panneau ou d'un profilé porte, à droite, le bouton « Calepinage »,
précédé de l'icône du calepinage. Il ouvre d'abord les réglages du calepinage de ce groupe :

- le type : « Guillotine », des pièces débitées dans un panneau par des coupes qui le traversent,
  « Rectangle », des pièces posées librement sur le panneau, découpées sans le traverser (une
  CNC, un laser), ou « Barre », des longueurs dans des barres (un profilé, ou un panneau débité
  en bandes) ;
- l'onglet « Matériau » : les « Panneaux standards » ou les « Barres standards » à utiliser, une
  ligne par taille, et combien il y en a (vide : autant qu'il faut). Cliquer une ligne pour
  changer de taille ; « + » et « − » ajoutent et retirent une ligne. Puis les « Chutes de
  panneau » ou les « Chutes de barre » : gratuites, elles sont utilisées en premier. Leurs
  tailles se tapent d'un trait, comme `1850x900x2` : la longueur, la largeur, la quantité ; la
  touche `+` passe à une nouvelle ligne, `-` retire celle-ci ;
- l'onglet « Configuration » : l'« Espacement » entre les pièces (le trait de scie), la
  « Marge » aux bords (le rognage), pour la guillotine le nombre de « Niveaux » de coupes, le
  sens des « Premières coupes » et le « Tri des niveaux », puis, pour la guillotine et la barre,
  les « Chutes gardées » : « Toutes », « Au moins » une taille (une « Longueur minimale » pour
  la barre), ou « Aucune ». Sous « Affichage », l'« Origine » : le coin du panneau d'où le calepinage est
  mesuré et dessiné (le bout d'une barre), sauf pour la barre les « Formes des pièces »
  ([Les formes des pièces](diagram-shapes.md)), et pour la guillotine la « Mise en évidence » des
  « Premières coupes », qui les garde éclairées.

Le « Tri des niveaux » range, à chaque niveau de coupe, les bandes et les pièces côte à côte :
« Par taille décroissante », les plus grandes d'abord, ou « Par densité décroissante », les plus
remplies d'abord. Une bande se mesure par ses pièces, pas par la chute qu'elle contient ; les
chutes passent à la fin, et une bande dont la chute longe le bord du panneau y reste, pour que
cette chute reste entière. Le tri ne change ni les coupes ni les chutes, seulement leur ordre.

Le groupe garde ses réglages. Le menu « Préréglages » les enregistre dans « Mes valeurs par
défaut », que reprend un groupe qui n'a pas les siens, ou dans un préréglage nommé ("Scie sur
table", "CNC"), à reprendre d'un clic ; les formats et les chutes, eux, restent ceux du
groupe.

![Les réglages du calepinage des pièces de 18](../images/fr/parts-06-settings.png)
