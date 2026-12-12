# ScreensaverWulf

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

Écran de veille libre NeowulF pour **Linux et Windows**, avec des recettes de paquet pour **NetBSD et FreeBSD**. Huit scènes animent un titre personnalisable et un sous-titre facultatif en caractères de bloc. Le moteur portable SDL2 partage ses scènes avec le moteur Wayland d’origine pour Omarchy.

## Installation

| Plateforme | Paquet | Installation |
| --- | --- | --- |
| Arch Linux x86_64 | `.pkg.tar.zst` | `sudo pacman -U ./screensaverwulf-*.pkg.tar.zst` |
| Debian amd64, i386, arm64, armel, armhf, ppc64el, riscv64, s390x | `.deb` | `sudo apt install ./screensaverwulf_<version>_<arch>.deb` |
| Windows 7, 10 et 11 | `.msi` | Choisir le programme x86 ou x64 adapté. Windows 7 a ses propres paquets. |
| NetBSD et FreeBSD | Recettes natives | La compilation et la validation sur les systèmes cibles restent à faire. |

Les programmes d’installation et leurs sommes SHA-256 sont disponibles dans les [versions GitHub](https://github.com/n-e-o-w-u-l-f/ScreensaverWulf/releases). Un paquet Windows ARM64 natif et une compilation IA-64 restent à faire.

## Texte et styles

Sous Linux, ouvrir **ScreensaverWulf Settings** ou exécuter `screensaverwulf --configure`. Sous Windows, sélectionner le programme parmi les écrans de veille, puis ouvrir ses paramètres. Le titre accepte un mot de 13 lettres au maximum. Le sous-titre facultatif accepte 36 caractères visibles et sa taille de base vaut la moitié de celle du titre.

Les styles Fraktur, Condensé et Monospace se choisissent indépendamment. L’aperçu se met à jour pendant la saisie. Pour activer Tannenberg, placer une copie autorisée de la police à côté de `text.conf` sous le nom `TannenbergFettUNZ1.ttf`. La configuration est enregistrée pour l’utilisateur courant dans `$XDG_CONFIG_HOME/screensaverwulf/` (habituellement `~/.config/screensaverwulf/`) ou `%APPDATA%\screensaverwulf\`.

## Compilation reproductible

Compiler avec `cargo build --locked --release --manifest-path portable/Cargo.toml`. Les recettes sont dans [packaging](packaging/). Le [guide allemand](README.de.md) détaille les dépendances, les commandes de construction et le moteur Omarchy natif. La version a été vérifiée sur Arch, sous Debian et QEMU, ainsi que sous Wine pour les programmes d’installation Windows.

Licence : [MIT](LICENSE). Licences des polices : [assets/fonts](assets/fonts).
