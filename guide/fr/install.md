# Installer Skraft

Skraft s'utilise de deux façons : dans un navigateur, sans rien installer, ou comme une
application installée sur l'ordinateur (macOS, Windows, Linux). Les deux font la même chose ;
l'application installée est plus rapide sur les gros modèles et travaille sans connexion.

## Dans le navigateur

Ouvrez [try.skraft.app](https://try.skraft.app) : Skraft se charge dans la page. Il lui faut un
navigateur qui connaît WebGPU, l'accès des pages web à la carte graphique : Chrome, Edge ou
Safari récents. Si le navigateur ne le connaît pas, la page de chargement le dit.

Les fichiers s'ouvrent depuis l'ordinateur ; enregistrer un document le télécharge.

Sur une carte graphique modeste, souvent intégrée au processeur, Skraft peut manquer de mémoire
graphique, ou la carte ne plus répondre : il le dit et propose « Recharger en mode léger ». Ce mode prend bien moins de
mémoire, au prix d'arêtes non lissées et de textures moins fines ; il se règle aussi dans les
« Préférences », onglet « Rendu », « Qualité » : « Lissée » ou « Légère », appliquée aussitôt.

## Sur l'ordinateur

Chaque version de Skraft est publiée sur la
[page des versions](https://github.com/skraft-app/skraft/releases) : sous la plus récente,
dans "Assets", téléchargez le fichier de votre système.

| Système | Fichier |
|---|---|
| macOS, puce Apple (M1 et suivantes) | `Skraft-<version>-macos-arm64.dmg` |
| macOS, processeur Intel | `Skraft-<version>-macos-x86_64.dmg` |
| Windows | `Skraft-<version>-windows-x86_64.msi` |
| Linux | `Skraft-<version>-linux-x86_64.AppImage` |

Les installateurs ne sont pas encore signés par un éditeur reconnu : au premier lancement, le
système prévient qu'il ne connaît pas Skraft. C'est attendu ; voici comment passer outre.

### macOS

1. Ouvrez le fichier `.dmg` et glissez Skraft dans le dossier "Applications".
2. Lancez Skraft depuis "Applications". Si macOS refuse de l'ouvrir, allez dans "Réglages
   Système", puis "Confidentialité et sécurité" : en bas, cliquez "Ouvrir quand même".

Il faut macOS 11 (Big Sur) ou plus récent.

### Windows

1. Lancez le fichier `.msi` et suivez l'installateur.
2. Si Windows affiche "Windows a protégé votre ordinateur", cliquez "Informations
   complémentaires", puis "Exécuter quand même".

Pour essayer Skraft sans l'installer, prenez plutôt le fichier `.zip` : décompressez-le et
lancez `Skraft.exe`.

Il faut Windows 10 ou plus récent. Sous Windows 7 ou 8, l'installateur refuse de s'installer
et `Skraft.exe` ne démarre pas ; Skraft reste utilisable dans le navigateur.

Il faut aussi une carte graphique compatible avec Direct3D 12, le cas de la plupart depuis 2012
environ, et son pilote à jour. Sans elle, Windows fait dessiner le processeur : Skraft
fonctionne, mais l'affichage est plus lent, et un message le dit au lancement, avec un bouton
« Passer en qualité légère ».

### Linux

L'AppImage est l'application entière, en un seul fichier, sans installation. Rendez-la
exécutable, puis lancez-la :

```sh
chmod +x Skraft-*.AppImage
./Skraft-*.AppImage
```

Elle tourne sur les distributions de 2022 et plus récentes (Ubuntu 22.04, Debian 12, Fedora…).

Il lui faut le pilote Vulkan de la carte graphique, ou à défaut OpenGL 4.3 au moins. Si la vue
3D affiche à la place un message sur la carte graphique, installez ce pilote (sur Ubuntu,
Debian ou Linux Mint, avec une carte Intel ou AMD : `sudo apt install mesa-vulkan-drivers`),
puis relancez Skraft.

## Mettre à jour

Téléchargez la nouvelle version de la même façon et installez-la par-dessus l'ancienne (sous
Linux, remplacez l'AppImage). Les fichiers `.skraft` ne bougent pas. Le numéro de la version
installée est dans « À propos de Skraft », au menu « Fichier ».

## Vérifier un fichier téléchargé

Chaque version publie aussi un fichier `SHA256SUMS`, l'empreinte de chacun de ses fichiers.
Pour s'assurer qu'un fichier est bien celui que Skraft a publié, téléchargez-le à côté et, dans
un terminal :

```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

## Compiler Skraft soi-même

Skraft est un logiciel libre : son code est sur
[GitHub](https://github.com/skraft-app/skraft). Pour le compiler, suivez la section
[Building from source](https://github.com/skraft-app/skraft#building-from-source) de sa
présentation (en anglais) : les outils à installer, puis une commande pour l'application et une
pour la version du navigateur.
