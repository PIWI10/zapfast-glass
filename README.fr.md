<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="Logo de ZapFast Glass">
</p>

<h1 align="center">ZapFast Glass : WhatsApp natif, en verre sombre</h1>

<p align="center">🇬🇧 <a href="README.md">English version</a></p>

> [!NOTE]
> **ZapFast Glass est un fork non officiel de [ZapFast](https://github.com/crmne/zapfast)**, le client WhatsApp natif de Carmine Paolino. Il change l'apparence de l'application et rien d'autre. Pour l'application elle-même (fonctions, guides), va sur le projet d'origine. **Signale les problèmes de ce build [ici](https://github.com/PIWI10/zapfast-glass/issues)**, et à ZapFast seulement après les avoir reproduits sur un build officiel.

## Ce que Glass change

ZapFast a déjà son propre verre : son style de bulles Messages floute l'en-tête de la discussion avec un vrai flou et, sous macOS, Windows et Hyprland, laisse voir le bureau à travers la fenêtre. Un thème JSON peut aussi donner à la fenêtre une couleur translucide. Ce sont des palettes et des matières : un thème, c'est 21 couleurs, et la mise en page ne change pas.

Glass redessine la mise en page elle-même, pour les palettes sombres qui utilisent les bulles WhatsApp, donc il vit dans le code (`src/ui/chrome.rs`, `src/theme.rs`) :

- **Des cartes de verre flottantes.** Le rail, la liste des discussions, l'en-tête, la zone de saisie et les panneaux latéraux sont des cartes translucides avec un reflet et un liseré, posées sur un fond graphite peint où passent quelques halos très légers. La fenêtre reste opaque et rien n'est flouté : l'effet dépoli est fait de couches superposées, donc il est le même quels que soient le compositeur et la carte graphique.
- **Des bulles graphite neutres.** Tes messages sont un dégradé ardoise (`#2b2f36`), ceux des autres du verre blanc. Chaque extrémité du dégradé est assombrie jusqu'à ce que le texte se lise à 4,6:1 au moins, un peu au-dessus du niveau AA des WCAG.
- **Des contrôles plus ronds et plus discrets.** Champs, menus et boîtes de dialogue sont des voiles blancs sur la carte du dessous, avec des rayons plus grands et plus d'air dans les bulles.
- **Aucune teinte propre.** Glass s'applique à toute palette sombre qui utilise les bulles WhatsApp et reste gris neutre quelle que soit la couleur d'accent. Les palettes claires et le style de bulles Messages gardent l'apparence de ZapFast.

Tout le reste est ZapFast : même code de protocole, même archive chiffrée, mêmes réglages, raccourcis et langues. Le patch d'interface tient en **un seul commit** au-dessus de la release d'origine (15 fichiers source, environ 1 500 lignes), avec ses propres tests ; la suite de tests d'origine continue de garder l'apparence normale. Les autres commits du fork n'ajoutent que ses propres fichiers : captures, installeur, workflow de release et cette note.

![ZapFast Glass sur une conversation](docs/glass/glass.png)

| Réglages | Infos du contact | Communautés |
|---|---|---|
| ![Réglages](docs/glass/settings.png) | ![Infos du contact](docs/glass/info.png) | ![Une communauté](docs/glass/communities.png) |

Les captures montrent les discussions fictives du mode démo, pas de vraies conversations.

## Installer ZapFast Glass

**Linux x86_64, en une commande** (glibc 2.36 ou plus récent : Debian 12, Ubuntu 22.10, Fedora 37, Arch) :

```sh
curl -fsSL https://raw.githubusercontent.com/PIWI10/zapfast-glass/glass/packaging/glass/install.sh | bash
```

Le script télécharge la dernière [release](https://github.com/PIWI10/zapfast-glass/releases), vérifie son SHA-256 et installe pour ton utilisateur seulement, sans root : le binaire `~/.local/bin/zapfast-glass`, une icône et une entrée **ZapFast Glass** dans le lanceur d'applications. Tu peux aussi télécharger l'archive toi-même, la décompresser et lancer `./install.sh`.

**Depuis les sources** (tout Linux, et le moyen de compiler pour une autre architecture) :

```sh
# Arch Linux
sudo pacman -S --needed rust alsa-lib pipewire clang libxkbcommon wayland cmake perl
# Debian 13, Ubuntu 24.04 ou plus récent (avec Rust depuis https://rustup.rs)
sudo apt install build-essential cmake perl clang libclang-dev libasound2-dev libpipewire-0.3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev

git clone https://github.com/PIWI10/zapfast-glass
cd zapfast-glass
packaging/glass/install.sh        # compile avec cargo, puis installe comme ci-dessus
```

Ouvre ensuite **ZapFast Glass** et associe ton téléphone comme l'explique le [README d'origine](README.md#link-your-phone). Pour regarder sans compte WhatsApp, lance la démo : `cargo run --features demo -- --demo`.

`packaging/glass/install.sh --uninstall` retire le binaire, l'icône et l'entrée du lanceur. Tes discussions et tes réglages restent.

### À savoir

- **Un compte, deux applications.** Glass s'installe à côté du ZapFast officiel et utilise le même compte, les mêmes discussions et les mêmes réglages (`~/.config/zapfast`, `~/.local/state/zapfast`). Tu peux passer de l'un à l'autre sans réassocier le téléphone, mais **ne lance jamais les deux en même temps** : quitte l'un (`zapfast quit` ou `zapfast-glass quit`) avant d'ouvrir l'autre.
- **Les mises à jour sont manuelles.** L'outil de mise à jour de ZapFast ne remplace que les téléchargements portables officiels (il cherche `zapfast-portable.txt` à côté de l'exécutable), donc il n'écrase jamais une installation Glass. Relance la commande d'installation quand une nouvelle release `glass-*` paraît.
- **La recherche de GIF demande ta propre clé GIPHY**, comme tout build fait sans la clé du projet d'origine.
- Glass est toujours dessiné avec la police Inter embarquée, pour laquelle ses espacements sont réglés : les Réglages ne proposent donc pas de choix de police.
- Seul Linux est testé et publié. Le patch ne touche que du code d'interface commun : macOS et Windows ne sont pas exclus, ils n'ont pas été essayés.

## Suivre ZapFast

| Branche ou tag | Base |
|---|---|
| `glass` (par défaut) | ZapFast **v0.22.0**, la dernière release publiée |
| tags `glass-<version>` | les builds publiés de ce fork (`glass-0.21.3` est le précédent) |

Passer à une nouvelle release d'origine se fait en un rebase, puisqu'un seul commit touche au code de ZapFast :

```sh
git remote add upstream https://github.com/crmne/zapfast   # une fois
git fetch upstream --tags
git rebase --onto vX.Y.Z vA.B.C glass                       # de l'ancienne release à la nouvelle
cargo test --locked --all-features --lib                    # la suite d'origine et les tests de Glass
```

Le passage de la 0.21.3 à la 0.22.0, une release qui a ajouté les pages Communautés et Actus et redessiné les contrôles, a laissé des conflits dans sept fichiers source, de quelques lignes chacun. Les nouvelles pages ont pris l'apparence verre sans modification.

## Crédits et licence

ZapFast est © Carmine Paolino et ses contributeurs, sous [licence MIT](LICENSE). Les changements de Glass sont © 2026 PIWI10 et publiés sous la même licence. Les mentions des composants tiers sont dans [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Ce fork n'est affilié ni au mainteneur de ZapFast, ni à WhatsApp, ni à Meta. WhatsApp est une marque de son propriétaire. Le même [risque pour le compte](https://zapfast.rocks/what-is-zapfast/#account-safety) s'applique qu'avec ZapFast.
