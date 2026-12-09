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
  <a href="https://github.com/marcogiannini/boxstart/releases/latest"><img alt="Ultima versione" src="https://img.shields.io/github/v/release/marcogiannini/boxstart?label=versione&color=e8590c"></a>
  <img alt="Licenza MIT" src="https://img.shields.io/badge/licenza-MIT-blue">
  <img alt="Ubuntu 22.04–26.10" src="https://img.shields.io/badge/Ubuntu-22.04%20–%2026.10-e95420">
  <img alt="Fedora 44–45" src="https://img.shields.io/badge/Fedora-44%20–%2045-51a2da">
</p>

<p align="center">
  <img src="docs/screenshot-benvenuto.png" alt="Schermata di benvenuto" width="49%">
  <img src="docs/screenshot-ubuntu.png" alt="BoxStart su Ubuntu, tema scuro" width="49%">
</p>

---

## 🇮🇹 Italiano

BoxStart è un programma libero, scritto in Rust, che porta in un'interfaccia grafica le guide
post-installazione di Marco's Box. Riconosce da solo la distribuzione in uso, Ubuntu o Fedora e le
loro derivate, e propone i passaggi giusti: repository, codec, programmi e suggerimenti. Puoi
installarli, reinstallarli o rimuoverli con un clic, senza aprire il terminale. Ogni voce mostra se
è già installata e il comando che verrà eseguito, e ti rimanda all'articolo originale su
[www.marcosbox.com](https://www.marcosbox.com).

### Distribuzioni supportate
| Distribuzione | Versioni | Guida di riferimento |
|---|---|---|
| Ubuntu e derivate (Linux Mint, Zorin OS, Pop!_OS…) | 22.04 LTS, 24.04 LTS, 26.04 LTS, 26.10 | [Ubuntu 26.04 LTS: guida post installazione](https://www.marcosbox.com/2026/04/28/ubuntu-26-04-lts-guida-post-installazione/) |
| Fedora e derivate | 44, 45 | [Fedora 42: guida post installazione](https://www.marcosbox.com/2025/04/15/fedora-42-guida-post-installazione/) |

Su versioni non più supportate BoxStart funziona lo stesso, ma mostra un avviso. I comandi si adattano
alla versione: per esempio su Ubuntu 22.04 Java, 7-Zip e libfuse2 hanno nomi diversi.

### Un solo catalogo, i comandi di ogni distribuzione
Ubuntu e Fedora hanno le stesse 14 categorie e le stesse voci; cambia solo il modo di installarle.

| Voce | Ubuntu | Fedora |
|---|---|---|
| Repository aggiuntivi | universe, multiverse, restricted | RPM Fusion free e nonfree |
| Codec multimediali | ubuntu-restricted-extras | FFmpeg completo e gruppo multimedia |
| VLC, Inkscape, Blender, Kdenlive | snap | `dnf` |
| Telegram | snap | Flatpak da Flathub |
| Visual Studio Code | snap | repository di Microsoft |
| Steam | pacchetto ufficiale di Valve | RPM Fusion nonfree |
| Gestore pacchetti avanzato | Synaptic | dnfdragora |
| Strumenti di compilazione | build-essential | development-tools |

<p align="center">
  <img src="docs/screenshot-comandi-ubuntu.png" alt="Codec e formati su Ubuntu con «Mostra i comandi»" width="49%">
  <img src="docs/screenshot-comandi-fedora.png" alt="Codec e formati su Fedora con «Mostra i comandi»" width="49%">
</p>

### Cosa si può installare
- **Sistema**: aggiornamento completo (anche snap e Flatpak), aggiorna e riavvia, pulizia dei pacchetti orfani.
- **Repository**: repository aggiuntivi, Flatpak e Flathub.
- **Codec e formati**: codec multimediali, archivi zip/7z/RAR.
- **Essenziali**: font Caladea e Carlito, [font Aptos di Microsoft](https://www.microsoft.com/en-us/download/details.aspx?id=106087), curl, Java, supporto AppImage.
- **Programmi**: Telegram, Chrome, Brave, Vivaldi, Edge, Opera GX, aMule, LibreOffice Base, GIMP + G'MIC,
  Inkscape, Blender, [SketchCraft](https://github.com/jasonsutter87/sketchcraft), Calibre, VLC, Brasero,
  Kdenlive, Audacity, OBS Studio, Visual Studio Code, Steam, gestore pacchetti avanzato, strumenti di compilazione,
  [BoxSentry](https://github.com/marcogiannini/boxsentry).
- **Suggerimenti**: orario corretto in dual boot con Windows, personalizzazione di GNOME.
- **ArtCraft**: le 12 app di [ArtCraft](https://github.com/storytold) in Flatpak (PhotoCraft, VectorCraft, FilmCraft,
  LightCraft, EffectCraft, DesignCraft, PrintCraft, WordCraft, GridCraft, DeckCraft, CADCraft, SoundCraft).

SketchCraft, BoxSentry e le app di ArtCraft vengono scaricati dall'ultima release pubblicata su GitHub,
scegliendo il pacchetto giusto per la distribuzione e l'architettura.

<p align="center">
  <img src="docs/screenshot-artcraft.png" alt="Le app di ArtCraft" width="49%">
  <img src="docs/screenshot-fedora.png" alt="BoxStart su Fedora, tema chiaro" width="49%">
</p>

### Funzioni
- Riconoscimento automatico della distribuzione (`/etc/os-release`) e proposta della guida giusta.
- Schermata di benvenuto con i passaggi consigliati da installare in un clic.
- Aspetto in stile GNOME/libadwaita, tema chiaro/scuro che segue GNOME (o scelto a mano), carattere di sistema.
- Icone vere dei programmi installati, schede a griglia e avanzamento per categoria.
- Installazione singola o multipla: la password di amministratore viene chiesta una sola volta (pkexec).
- Rimozione e disattivazione con richiesta di conferma; vengono rimossi solo i pacchetti davvero installati.
- Barra di stato con passo e percentuale, registro a scomparsa con «Copia», notifica di sistema a fine lavoro.
- «Mostra i comandi» per vedere esattamente cosa viene eseguito.
- Installazione di pacchetti `.deb` / `.rpm` scaricati a mano (Vivaldi, Edge, Opera GX…).
- Interfaccia in italiano se la lingua di sistema è l'italiano, in inglese per tutte le altre.
- Aggiornamento automatico: avvisa quando esce una nuova versione e la installa con un clic.
- Se consulti la guida di un'altra distribuzione, l'installazione viene disattivata per sicurezza.

<p align="center">
  <img src="docs/screenshot-installazione.png" alt="Installazione in corso con il registro aperto" width="49%">
  <img src="docs/screenshot-english.png" alt="BoxStart in inglese" width="49%">
</p>

### Installazione
I comandi qui sotto scaricano sempre l'ultima versione, qualunque sia il suo numero.

**Ubuntu e derivate**
```bash
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart_amd64.deb
sudo apt install ./boxstart_amd64.deb
```
**Fedora e derivate**
```bash
sudo dnf install https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart.x86_64.rpm
```
**Binario portabile (qualsiasi distro x86_64)**
```bash
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart-x86_64-linux.tar.gz
tar xzf boxstart-x86_64-linux.tar.gz
./boxstart/boxstart
```
Ogni release contiene anche i file con il numero di versione nel nome, per chi vuole una versione precisa:
[pagina delle release](https://github.com/marcogiannini/boxstart/releases).

### Aggiornamenti
All'avvio BoxStart controlla se è uscita una nuova versione (si può disattivare dal menu ☰ → «Controlla
all'avvio», e controllare a mano con «Controlla aggiornamenti»). Se l'hai installato da `.deb` o `.rpm`,
«Aggiorna ora» scarica e installa il nuovo pacchetto con il gestore pacchetti del sistema; poi basta
riavviare BoxStart. La versione portabile apre invece la pagina di download.

### Compilare da sorgente
Serve Rust 1.85 o successivo ([rustup.rs](https://rustup.rs)).
```bash
git clone https://github.com/marcogiannini/boxstart
cd boxstart
cargo build --release          # binario in target/release/boxstart
cargo test                     # controlla catalogo, traduzioni e sintassi di tutti gli script

cargo install cargo-deb cargo-generate-rpm
cargo deb                      # pacchetto .deb in target/debian/
cargo generate-rpm             # pacchetto .rpm in target/generate-rpm/
```

### Struttura del progetto
| File | Contenuto |
|---|---|
| `src/catalog.rs` | il catalogo unificato: un elenco di `Entry`, ognuna con i comandi per Ubuntu (`ubuntu`) e Fedora (`fedora`) |
| `src/i18n.rs` | rilevamento della lingua e testi inglesi |
| `src/runner.rs` | rilevamento della distro, verifica di cosa è installato, esecuzione dei comandi con pkexec |
| `src/theme.rs` | palette chiara/scura, font di sistema, tema di GNOME, impostazioni |
| `src/icons.rs` | ricerca delle icone dei programmi nel sistema |
| `src/update.rs` | controllo e installazione degli aggiornamenti di BoxStart |
| `src/main.rs` | interfaccia grafica |

Per provare l'interfaccia simulando un'altra distro o lingua:
`BOXSTART_OS_RELEASE=/percorso/os-release BOXSTART_LANG=en cargo run`.

### Pubblicare una nuova versione
Aggiorna `version` in `Cargo.toml`, scrivi le note in `.github/release-notes/vX.Y.Z.md`, poi crea il tag
(`git tag vX.Y.Z && git push origin vX.Y.Z`) oppure avvia *Actions → Release → Run workflow* indicando il tag:
GitHub Actions compila su Ubuntu 22.04 e pubblica la release con `.deb`, `.rpm`, binario e somme SHA256.

---

## 🇬🇧 English

BoxStart is a free program, written in Rust, that brings the Marco's Box post-installation guides
into a graphical interface. It detects the distribution you are running (Ubuntu 22.04–26.10 or
Fedora 44–45, and their derivatives) and offers the same catalog on both, each item installed with the
distribution's own commands: apt and snap on Ubuntu, dnf, RPM Fusion and Flathub on Fedora. It also
installs the twelve ArtCraft apps as Flatpaks, SketchCraft, BoxSentry and Microsoft's Aptos fonts.

The interface is in Italian when the system language is Italian, and in English otherwise; it follows
the GNOME light/dark theme. Install with `sudo apt install ./boxstart_*.deb` (Ubuntu) or
`sudo dnf install ./boxstart-*.rpm` (Fedora), or build from source with `cargo build --release`.

## Licenza / License
[MIT](LICENSE) © 2026 Marco Giannini — [Marco's Box](https://www.marcosbox.com)
