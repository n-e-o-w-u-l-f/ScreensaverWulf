# ScreensaverWulf

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

Acht animierte NeowulF-Szenen. Der importierte Omarchy-Renderer stammt von [omarchy-screensaver](https://github.com/omacom/omarchy-screensaver/tree/b3026b63999908bf424eae62194aa95df5e4d24c). Der ursprüngliche Quellpatch liegt unter `packaging/neowulf.patch`. Der SDL2-Renderer in `portable/` nutzt dieselbe Szenenlogik und rendert die Zeichen als geometrische Formen.

## Installation

Die Pakete und SHA-256-Prüfsummen stehen auf der [Release-Seite](https://github.com/n-e-o-w-u-l-f/ScreensaverWulf/releases). Die Plattformtabelle unten nennt die passenden Paketformate.

## Starten

`screensaverwulf` öffnet auf Unix ein Vollbild. Tastendruck, Mausklick oder Mausbewegung schließen es. Mit `screensaverwulf --windowed` öffnet sich ein verschiebbares Fenster. Unter X11 kann XScreenSaver den Leerlaufstart und die Fenster pro Bildschirm übernehmen. Dazu den absoluten Programmpfad in die XScreenSaver-Programmliste aufnehmen. Auf Wayland sind diese Funktionen im portablen Renderer offen. Für Omarchy steht zusätzlich der ursprüngliche Wayland-Renderer zur Verfügung.

```sh
cargo build --locked --release
target/release/omarchy-launch-screensaver force --neowulf --input assets/neowulf.txt
```

## Text und Stil einstellen

Unter Linux und BSD **ScreensaverWulf-Einstellungen** im Anwendungsmenü öffnen oder `screensaverwulf --configure` ausführen. Unter Windows im Bildschirmschoner-Dialog **Einstellungen** wählen.

- **Eine Zeile** zeigt die Hauptzeile. **Zwei Zeilen** ergänzt einen zentrierten Untertitel.
- Die Hauptzeile nimmt ein Wort mit bis zu 13 Buchstaben an. Der Untertitel darf bis zu 36 sichtbare Zeichen einschließlich Leerzeichen und Satzzeichen enthalten. Die Grundschriftgröße des Untertitels ist halb so groß.
- **Fraktur**, **Kompakt** und **Monospace** stehen unabhängig für beide Zeilen zur Wahl. Die Live-Vorschau zeigt die aus Blockzeichen zusammengesetzte Schrift. Zeichen außerhalb der verfügbaren Schriften erscheinen als Fragezeichen.
- Wer eine eigene **Tannenberg Fett UNZ1**-Schriftdatei besitzt, kann sie als `TannenbergFettUNZ1.ttf` neben `text.conf` ablegen. Danach erscheint **Tannenberg** in beiden Stilwahlen. Die mitgelieferten Schriften und ihre Lizenzen liegen in [assets/fonts](assets/fonts).

**Speichern** übernimmt die Auswahl für die nächsten Starts. Die Datei liegt unter `$XDG_CONFIG_HOME/screensaverwulf/text.conf`, standardmäßig unter `~/.config/screensaverwulf/`. Windows verwendet `%APPDATA%\screensaverwulf\text.conf`.

## Pakete und Zielsysteme

| Ziel | Paket | Stand |
| --- | --- | --- |
| Arch Linux x86_64 | `.pkg.tar.zst` für pacman | Lokal gebaut und geprüft |
| Debian amd64 | `.deb` für APT | Paketbau und Prüfung in Debian 12 |
| Debian i386, armhf, arm64, ppc64el | `.deb` | Debian 12, Cross-Build und QEMU-Start |
| Debian armel, riscv64, s390x | `.deb` | Debian 13, Cross-Build und QEMU-Start |
| Windows 10 und 11 x86/x64/Arm64 | `.msi` mit `.scr` | x86/x64 per MinGW und wixl. Arm64-Rezept für WiX. Windows 11 nutzt x64 oder Arm64 als Betriebssystemarchitektur |
| Windows 7 x86/x64 | `.msi` | Separater Rust-Win7-Target. Laufzeitprüfung auf Windows 7 offen |
| NetBSD | `.tgz` für `pkg_add` | Natives Paketskript vorhanden. Build und Installation offen |
| FreeBSD | Paket für `pkg add` | Natives Paketskript vorhanden. Build und Installation offen |
| IA-64 (Itanium) | Offen | Der verwendete Rust-Compiler bietet hierfür kein Ziel |

Debian 13 unterstützt armel nur bei Upgrades und i386 als Ko-Architektur auf amd64. Für weitere CPU- und Betriebssystemkombinationen gelten die jeweiligen Ziel-ABIs und verfügbaren Toolchains. [Debian-Architekturen](https://www.debian.org/releases/trixie/) · [Rust-Zielplattformen](https://doc.rust-lang.org/rustc/platform-support.html)

## Paketbau

Auf Arch Linux mit installiertem `base-devel`, `cargo` und `sdl2-compat` im Checkout ausführen.

```sh
mkdir -p dist
PKGDEST="$PWD/dist" makepkg -D packaging/arch
sudo pacman -U dist/screensaverwulf-*.pkg.tar.zst
```

Auf Debian mit Cargo, CMake, `dpkg-dev` und `libsdl2-dev` bauen. CPack ermittelt die Laufzeitabhängigkeiten aus dem ABI des Buildsystems.

```sh
cargo build --locked --release --manifest-path portable/Cargo.toml
cmake -S packaging/debian -B build/deb \
  -DSCREENSAVERWULF_BINARY="$PWD/portable/target/release/screensaverwulf" \
  -DDEB_ARCH="$(dpkg --print-architecture)"
cpack --config build/deb/CPackConfig.cmake -B dist
sudo apt install ./dist/screensaverwulf_*.deb
```

Auf FreeBSD bzw. NetBSD SDL2 aus der jeweiligen Paketquelle installieren und den portablen Renderer nativ mit Cargo bauen. Die Paketskripte erwarten den Pfad zur fertigen Binärdatei und ein Ausgabe-Verzeichnis. Das FreeBSD-Paket lässt sich mit `pkg add`, das NetBSD-Paket mit `pkg_add` installieren.

```sh
cargo build --locked --release --manifest-path portable/Cargo.toml
# Je nach Zielsystem freebsd oder netbsd einsetzen.
sh packaging/freebsd/package.sh portable/target/release/screensaverwulf dist
```

Unter Windows den MSI-Installer der passenden Architektur verwenden. Die `.scr`-Datei lässt sich anschließend in den Windows-Bildschirmschonereinstellungen auswählen. Der Build bindet SDL2 statisch ein. Unter Debian erzeugt `packaging/windows/cross-package.sh` mit CMake, MinGW (GCC und G++), Rustup, wixl und msitools ein MSI für `x64`, `x86`, `win7-x64` oder `win7-x86`. Windows 7 nutzt dabei einen gesonderten Rust-Build mit Nightly und `rust-src`.

Der lizenzierte Upstream-Hinweis steht in [LICENSE](LICENSE).
