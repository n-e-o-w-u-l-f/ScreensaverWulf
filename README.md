# ScreensaverWulf

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

Open-source NeowulF screensaver for **Linux and Windows**, with package recipes for **NetBSD and FreeBSD**. Eight animated scenes turn a custom heading and optional subtitle into block-character art. The portable SDL2 renderer shares its scene code with the original Omarchy Wayland renderer.

## Installation

| Platform | Package | Installation |
| --- | --- | --- |
| Arch Linux x86_64 | `.pkg.tar.zst` | `sudo pacman -U ./screensaverwulf-*.pkg.tar.zst` |
| Debian amd64, i386, arm64, armel, armhf, ppc64el, riscv64, s390x | `.deb` | `sudo apt install ./screensaverwulf_<version>_<arch>.deb` |
| Windows 7, 10 and 11 | `.msi` | Choose the x86 or x64 installer for your version. Windows 7 has separate packages. |
| FreeBSD and NetBSD | Native package recipes | Build and verification on the target system are pending. |

Download the installers and `SHA256SUMS` from the [release page](https://github.com/n-e-o-w-u-l-f/ScreensaverWulf/releases). Windows 11 itself uses a 64-bit OS architecture. A native Windows ARM64 package and an IA-64 build are pending.

## Text and styles

On Linux, open **ScreensaverWulf Settings** or run `screensaverwulf --configure`. On Windows, select ScreensaverWulf in **Screen Saver Settings** and open its settings. Choose one line or two. The heading accepts one word of up to 13 letters. The subtitle accepts up to 36 visible characters and uses half the heading's base font size.

Choose Fraktur, Condensed or Monospace independently for each line. The live preview shows the block artwork as you type. If you have a licensed Tannenberg Fett UNZ1 font, place it next to `text.conf` as `TannenbergFettUNZ1.ttf` to enable that style. Settings are saved per user under `$XDG_CONFIG_HOME/screensaverwulf/` (usually `~/.config/screensaverwulf/`) or `%APPDATA%\screensaverwulf\`.

```sh
screensaverwulf --configure
screensaverwulf --windowed
```

Run `screensaverwulf` for full screen on Unix. A key, click or mouse movement dismisses it. On X11, XScreenSaver can supply the host window and manage activation on idle. The portable Wayland renderer currently starts manually. The original Omarchy Wayland renderer is documented in the [German README](README.de.md).

## Reproducible releases

Package recipes live under [packaging](packaging/). Build the portable renderer with `cargo build --locked --release --manifest-path portable/Cargo.toml`. Build dependencies and package commands are listed in the [German README](README.de.md). The preview was checked on Arch, in Debian and QEMU, and with the Windows installers under Wine. Native Windows and BSD runtime checks are pending.

Upstream reference: [Omarchy screensaver](https://github.com/omacom/omarchy-screensaver/tree/b3026b63999908bf424eae62194aa95df5e4d24c). License: [MIT](LICENSE). Font licenses: [assets/fonts](assets/fonts).
