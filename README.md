# ScreensaverWulf

Acht animierte NeowulF-Szenen. Der importierte Omarchy-Renderer stammt von [omarchy-screensaver](https://github.com/omacom/omarchy-screensaver/tree/b3026b63999908bf424eae62194aa95df5e4d24c). Der ursprüngliche Quellpatch liegt unter `packaging/neowulf.patch`. Der SDL2-Renderer in `portable/` nutzt dieselbe Szenenlogik und rendert die Zeichen als geometrische Formen.

## Starten

`screensaverwulf` öffnet auf Unix ein Vollbild. Tastendruck, Mausklick oder Mausbewegung schließen es. Mit `screensaverwulf --windowed` öffnet sich ein verschiebbares Fenster. Unter X11 kann XScreenSaver den Leerlaufstart und die Fenster pro Bildschirm übernehmen. Dazu den absoluten Programmpfad in die XScreenSaver-Programmliste aufnehmen. Auf Wayland sind diese Funktionen im portablen Renderer offen. Für Omarchy steht zusätzlich der ursprüngliche Wayland-Renderer zur Verfügung.

```sh
cargo build --locked --release
target/release/omarchy-launch-screensaver force --neowulf --input assets/neowulf.txt
```

## Pakete und Zielsysteme

| Ziel | Paket | Stand |
| --- | --- | --- |
| Arch Linux x86_64 | `.pkg.tar.zst` für pacman | Lokal gebaut und geprüft |
| Debian amd64 | `.deb` für APT | Build und Installationsprüfung in GitHub Actions |
| Debian i386, armel, armhf, arm64, ppc64el, riscv64, s390x | `.deb` | Native Toolchain und ABI je Debian-Version prüfen |
| Windows 10 und 11 x86/x64/Arm64 | `.msi` mit `.scr` | Build-Matrix in GitHub Actions. Windows 11 nutzt x64 oder Arm64 als Betriebssystemarchitektur |
| Windows 7 x86/x64 | `.msi` vorgesehen | Separater Rust-Win7-Target, SDL2-Build und Laufzeittest offen |
| NetBSD | `.tgz` für `pkg_add` | Nativer Build und Installation in GitHub Actions |
| FreeBSD | Paket für `pkg add` | Nativer Build und Installation in GitHub Actions |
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

Unter Windows den MSI-Installer der passenden Architektur verwenden. Die `.scr`-Datei lässt sich anschließend in den Windows-Bildschirmschonereinstellungen auswählen. Die CI baut mit Rust, statisch eingebundenem SDL2 und WiX. Windows 7 benötigt einen gesonderten Build und eine eigene Laufzeitprüfung.

Der lizenzierte Upstream-Hinweis steht in [LICENSE](LICENSE).
