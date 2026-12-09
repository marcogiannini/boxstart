<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.png">
    <img src="docs/logo.png" alt="Marco's Box" height="70">
  </picture>
</p>

<h1 align="center">BoxStart</h1>

<p align="center"><b>La post-installazione di Linux in un clic, secondo le guide di <a href="https://www.marcosbox.com">Marco's Box</a>.</b><br>
<i>Linux post-installation in one click, following Marco's Box guides.</i></p>

<p align="center">
  <img src="docs/screenshot-benvenuto.png" alt="Schermata di benvenuto" width="49%">
  <img src="docs/screenshot-ubuntu.png" alt="BoxStart su Ubuntu (tema scuro)" width="49%">
  <img src="docs/screenshot-fedora.png" alt="BoxStart su Fedora (tema chiaro)" width="49%">
  <img src="docs/screenshot-english.png" alt="BoxStart in inglese" width="49%">
  <img src="docs/screenshot-artcraft.png" alt="Le app di ArtCraft" width="49%">
</p>

---

## 🇮🇹 Italiano

BoxStart è un programma libero, scritto in Rust, che porta in un'interfaccia grafica le guide
post-installazione di Marco's Box. Riconosce da solo la distribuzione in uso, Ubuntu o Fedora e le
loro derivate, e propone i passaggi giusti: repository, codec, programmi e suggerimenti. Puoi
installarli, reinstallarli o rimuoverli con un clic, senza aprire il terminale. Ogni voce mostra se
è già installata e il comando che verrà eseguito, e ti rimanda all'articolo originale su
[www.marcosbox.com](https://www.marcosbox.com).

### Un solo catalogo per Ubuntu e Fedora
Le voci sono le stesse su entrambe le distribuzioni, divise nelle stesse categorie; cambia solo il modo di
installarle. Per esempio «Repository aggiuntivi» attiva universe/multiverse su Ubuntu e RPM Fusion su Fedora,
«Codec multimediali» installa ubuntu-restricted-extras su Ubuntu e FFmpeg completo su Fedora, VLC arriva come
snap su Ubuntu e da `dnf` su Fedora. Con «Mostra i comandi» vedi sempre il comando esatto per il tuo sistema.

### Guide supportate
| Distribuzione | Guida |
|---|---|
| Ubuntu 22.04 LTS, 24.04 LTS, 26.04 LTS e 26.10 (e derivate: Linux Mint, Zorin OS, Pop!_OS…) | [Ubuntu 26.04 LTS: guida post installazione](https://www.marcosbox.com/2026/04/28/ubuntu-26-04-lts-guida-post-installazione/) |
| Fedora 44 e 45 (e derivate) | [Fedora 42: guida post installazione](https://www.marcosbox.com/2025/04/15/fedora-42-guida-post-installazione/) |

Su versioni non più supportate BoxStart funziona lo stesso, ma mostra un avviso.

### Funzioni
- Riconoscimento automatico della distribuzione (`/etc/os-release`) e proposta della guida giusta.
- Schermata di benvenuto con i passaggi consigliati da installare in un clic.
- Aspetto in stile GNOME/libadwaita, con tema chiaro/scuro che segue quello di GNOME (o scelto a mano)
  e il carattere di sistema.
- Icone vere dei programmi installati, schede a griglia e avanzamento per categoria.
- Barra di stato con percentuale di avanzamento, registro a scomparsa e notifica di sistema a fine lavoro.
- Stato di ogni voce (installata / non installata, attiva / non attiva).
- Installazione singola o multipla: la password di amministratore viene chiesta una sola volta (pkexec).
- Rimozione e disattivazione, con richiesta di conferma.
- Registro in tempo reale e opzione «Mostra comandi» per vedere esattamente cosa viene eseguito.
- Installazione di pacchetti `.deb` / `.rpm` scaricati a mano (per Vivaldi, Edge, Opera GX…).
- Le 12 app di [ArtCraft](https://github.com/storytold) in formato Flatpak (PhotoCraft, VectorCraft, FilmCraft,
  LightCraft, EffectCraft, DesignCraft, PrintCraft, WordCraft, GridCraft, DeckCraft, CADCraft, SoundCraft),
  scaricate dall'ultima release su GitHub.
- [SketchCraft](https://github.com/jasonsutter87/sketchcraft), modellazione 3D gratuita in stile SketchUp, e
  [BoxSentry](https://github.com/marcogiannini/boxsentry), il controllo di sicurezza e privacy di Marco's Box,
  installati dal pacchetto ufficiale (.deb o .rpm) dell'ultima release su GitHub.
- I font [Aptos di Microsoft](https://www.microsoft.com/en-us/download/details.aspx?id=106087), il carattere
  predefinito di Office.
- Interfaccia in italiano se la lingua di sistema è l'italiano, in inglese per tutte le altre.
- Per sicurezza, se consulti la guida di un'altra distribuzione l'installazione viene disattivata.

### Installazione
Scarica il pacchetto dalla pagina [Releases](https://github.com/marcogiannini/boxstart/releases/latest).

**Ubuntu e derivate**
```bash
sudo apt install ./boxstart_1.4.0-1_amd64.deb
```
**Fedora e derivate**
```bash
sudo dnf install ./boxstart-1.4.0-1.x86_64.rpm
```
**Binario (qualsiasi distro)**
```bash
tar xzf boxstart-1.4.0-x86_64-linux.tar.gz
./boxstart-1.4.0-x86_64-linux/boxstart
```

### Compilare da sorgente
Serve Rust 1.85 o successivo ([rustup.rs](https://rustup.rs)).
```bash
git clone https://github.com/marcogiannini/boxstart
cd boxstart
cargo build --release          # binario in target/release/boxstart

cargo install cargo-deb cargo-generate-rpm
cargo deb                      # pacchetto .deb in target/debian/
cargo generate-rpm             # pacchetto .rpm in target/generate-rpm/
```
Il catalogo dei programmi è in `src/catalog.rs`: un unico elenco di `Entry`, ognuna con i comandi per Ubuntu
(`ubuntu`) e per Fedora (`fedora`); i testi
inglesi sono in `src/i18n.rs`. Per provare l'interfaccia simulando un'altra distro o lingua:
`BOXSTART_OS_RELEASE=/percorso/os-release BOXSTART_LANG=en cargo run`.

---

## 🇬🇧 English

BoxStart is a free program, written in Rust, that brings the Marco's Box post-installation guides
into a graphical interface. It detects the distribution you are running, Ubuntu or Fedora and their
derivatives, and suggests the right steps: repositories, codecs, programs and tips. You can install,
reinstall or remove them with one click, without opening a terminal. Each item shows whether it is
already installed and the exact command that will run, and links back to the original article on
[www.marcosbox.com](https://www.marcosbox.com) (in Italian).

The interface is in Italian when the system language is Italian, and in English otherwise.
Install with `sudo apt install ./boxstart_*.deb` (Ubuntu) or `sudo dnf install ./boxstart-*.rpm`
(Fedora), or build from source with `cargo build --release`.

### Pubblicare una nuova versione
Aggiorna `version` in `Cargo.toml`, scrivi le note in `.github/release-notes/vX.Y.Z.md`, poi
`git tag vX.Y.Z && git push origin vX.Y.Z`: GitHub Actions compila e pubblica la release
con `.deb`, `.rpm`, binario e somme SHA256.

## Licenza / License
[MIT](LICENSE) © 2026 Marco Giannini — [Marco's Box](https://www.marcosbox.com)
