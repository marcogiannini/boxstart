<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.png">
    <img src="docs/logo.png" alt="Marco's Box" height="70">
  </picture>
</p>

<p align="center"><img src="docs/icon.svg" alt="Icona di BoxStart" width="112"></p>

<h1 align="center">BoxStart</h1>

<p align="center"><b>La post-installazione di Linux in un clic, secondo le guide di <a href="https://www.marcosbox.com">Marco's Box</a>.</b><br>
<i>Linux post-installation in one click, following Marco's Box guides.</i></p>

<p align="center">
  <a href="https://github.com/marcogiannini/boxstart/releases/latest"><img alt="Ultima versione" src="https://img.shields.io/github/v/release/marcogiannini/boxstart?label=versione&color=e8590c"></a>
  <a href="https://github.com/marcogiannini/boxstart/actions/workflows/test.yml"><img alt="Test" src="https://github.com/marcogiannini/boxstart/actions/workflows/test.yml/badge.svg"></a>
  <img alt="Licenza MIT" src="https://img.shields.io/badge/licenza-MIT-blue">
  <img alt="Ubuntu 22.04–26.10" src="https://img.shields.io/badge/Ubuntu-22.04%20–%2026.10-e95420">
  <img alt="Fedora 44–45" src="https://img.shields.io/badge/Fedora-44%20–%2045-51a2da">
  <a href="https://ko-fi.com/marcosbox"><img alt="Ko-fi" src="https://img.shields.io/badge/Ko--fi-sostieni%20Marco's%20Box-ff5e5b?logo=ko-fi&logoColor=white"></a>
</p>

<p align="center">
  <a href="#-italiano">🇮🇹 Italiano</a> ·
  <a href="#-english">🇬🇧 English</a> ·
  <a href="#-français">🇫🇷 Français</a> ·
  <a href="#-deutsch">🇩🇪 Deutsch</a> ·
  <a href="#-español">🇪🇸 Español</a>
</p>

<p align="center">
  <img src="docs/screenshot-benvenuto.png" alt="Schermata di benvenuto" width="49%">
  <img src="docs/screenshot-mint.png" alt="BoxStart su Linux Mint: app in Flatpak e codec di Mint" width="49%">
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
Ubuntu e Fedora hanno le stesse 17 categorie e le stesse voci; cambia solo il modo di installarle.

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
- **Driver e hardware**: driver NVIDIA, aggiornamento del firmware (fwupd), zram, swappiness, profili energetici.
- **Sicurezza e backup**: firewall (ufw su Ubuntu, firewalld su Fedora), Timeshift.
- **Essenziali**: font Caladea e Carlito, [font Aptos di Microsoft](https://www.microsoft.com/en-us/download/details.aspx?id=106087), curl, Java, supporto AppImage.
- **Programmi**: Telegram, Chrome, Brave, Vivaldi, Edge, Opera GX, aMule, LibreOffice Base, GIMP + G'MIC,
  Inkscape, Blender, [SketchCraft](https://github.com/jasonsutter87/sketchcraft), Calibre, VLC, Brasero,
  Kdenlive, Audacity, OBS Studio, Visual Studio Code, Steam, gestore pacchetti avanzato, strumenti di compilazione,
  [BoxSentry](https://github.com/marcogiannini/boxsentry).
- **Desktop GNOME**: Extension Manager, GNOME Tweaks, icone AppIndicator, guida alla personalizzazione di GNOME.
- **Suggerimenti**: orario corretto in dual boot con Windows.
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
- Schermata di benvenuto con i passaggi consigliati da installare in un clic e le ultime novità di Marco's Box.
- **Profili pronti** «Gaming», «Ufficio», «Grafica e video» e «Sviluppatore»: un gruppo di voci in un clic.
- **Punto di ripristino** con Timeshift prima di ogni operazione (se Timeshift è installato e configurato).
- **Esporta e importa le scelte** in un file `.boxstart`, per preparare un altro PC allo stesso modo.
- **Rapporto di sistema** da copiare e incollare quando chiedi aiuto nella community.
- Aspetto in stile GNOME/libadwaita, tema chiaro/scuro che segue GNOME (o scelto a mano), carattere di sistema.
- Icone vere dei programmi installati, schede a griglia e avanzamento per categoria.
- Installazione singola o multipla: la password di amministratore viene chiesta una sola volta (pkexec).
- Rimozione e disattivazione con richiesta di conferma; vengono rimossi solo i pacchetti davvero installati.
- Barra di stato con passo e percentuale, registro a scomparsa con «Copia», notifica di sistema a fine lavoro.
- «Mostra i comandi» per vedere esattamente cosa viene eseguito.
- Installazione di pacchetti `.deb` / `.rpm` scaricati a mano (Vivaldi, Edge, Opera GX…).
- Interfaccia in italiano, inglese, francese, tedesco e spagnolo, scelta in base alla lingua di sistema
  (inglese per tutte le altre lingue).
- Aggiornamento automatico: avvisa quando esce una nuova versione e la installa con un clic, dopo averne
  controllato l'impronta SHA256.
- **Si adatta alla distro**: su Linux Mint, Pop!_OS e sulle altre derivate senza snap propone le app in
  Flatpak (VS Code dal repository di Microsoft), su Mint usa il metapacchetto dei codec `mint-meta-codecs`, e le
  personalizzazioni di GNOME compaiono solo se il desktop è GNOME.
- **Le altre app di Marco's Box**: BoxSentry, BoxMisura, Dropall e Amministrabile si installano dalla schermata
  di benvenuto.
- **Catalogo aggiornato online**: correzioni e programmi nuovi arrivano senza aspettare una nuova versione.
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
riavviare BoxStart. Prima di installarlo, BoxStart confronta l'impronta SHA256 del pacchetto scaricato con
quella pubblicata nella release (`SHA256SUMS.txt`): se non coincidono l'aggiornamento viene annullato.
La versione portabile apre invece la pagina di download.

### Catalogo aggiornato online
L'elenco dei programmi può cambiare anche tra una versione e l'altra. All'avvio BoxStart scarica in
background [`catalog/catalog.json`](catalog/catalog.json) da questo repository, lo salva in
`~/.cache/boxstart/` e lo applica sopra il catalogo interno: un comando da correggere, un programma nuovo o
una voce da togliere arrivano a tutti al primo avvio, senza pubblicare una release. Se il file non è
raggiungibile si usa l'ultima copia salvata o il catalogo interno; le voci con script non validi vengono
scartate. Si può disattivare dal menu ☰ → «Catalogo aggiornato online». Il formato è spiegato in
[`catalog/README.md`](catalog/README.md).

### Riga di comando
BoxStart si usa anche dal terminale, per esempio negli script o per preparare più computer:
```bash
boxstart --list                       # tutte le voci per questo sistema e il loro stato
boxstart --install codecs,vlc,steam   # installa una o più voci
boxstart --profile gaming --yes       # installa un profilo senza chiedere conferma
boxstart --import scelte.boxstart     # installa le voci salvate da un altro PC
boxstart --remove steam               # rimuove una voce
boxstart --check vlc,steam            # exit 0 se sono tutte installate (utile negli script)
boxstart --report                     # rapporto di sistema da condividere
boxstart --help                       # tutte le opzioni
```
Le voci già installate vengono saltate e la password viene chiesta una sola volta. Con `--offline` non
viene scaricato il catalogo aggiornato.

### Compilare da sorgente
Serve Rust 1.85 o successivo ([rustup.rs](https://rustup.rs)).
```bash
git clone https://github.com/marcogiannini/boxstart
cd boxstart
cargo build --release          # binario in target/release/boxstart
cargo test                     # controlla catalogo, catalogo online, traduzioni, sintassi degli script e SHA256

cargo install cargo-deb cargo-generate-rpm
cargo deb                      # pacchetto .deb in target/debian/
cargo generate-rpm             # pacchetto .rpm in target/generate-rpm/
```

### Struttura del progetto
| File | Contenuto |
|---|---|
| `src/catalog.rs` | il catalogo unificato: un elenco di `Entry`, ognuna con i comandi per Ubuntu (`ubuntu`) e Fedora (`fedora`) |
| `src/i18n/` | rilevamento della lingua e traduzioni (inglese in `mod.rs`, `fr.rs`, `de.rs`, `es.rs`) |
| `src/runner.rs` | rilevamento della distro, verifica di cosa è installato, esecuzione dei comandi con pkexec |
| `src/theme.rs` | palette chiara/scura, font di sistema, tema di GNOME, impostazioni |
| `src/icons.rs` | ricerca delle icone dei programmi nel sistema |
| `src/update.rs` | controllo e installazione degli aggiornamenti di BoxStart |
| `src/extras.rs` | novità dal blog (RSS), rapporto di sistema, file di esportazione delle scelte |
| `src/remote.rs` | catalogo aggiornato online: download, cache e sovrapposizione al catalogo interno |
| `src/cli.rs` | riga di comando |
| `src/main.rs` | interfaccia grafica |
| `catalog/catalog.json` | il catalogo online, modificabile senza pubblicare una nuova versione |
| `ci/test-scripts.sh` | prova reale degli script, usata dal workflow «Test» |

### Test automatici
A ogni modifica e ogni lunedì il workflow [«Test»](https://github.com/marcogiannini/boxstart/actions/workflows/test.yml)
compila i pacchetti, li installa in container **Ubuntu 22.04, 24.04 e 26.04** e **Fedora 44 e 45** e lì
installa davvero una ventina di voci (repository, codec, font, Chrome, Brave, SketchCraft, BoxSentry…),
controlla che risultino installate, ne rimuove alcune e controlla che siano sparite. Così un link che cambia
o un pacchetto che sparisce dai repository si scopre prima che succeda sul PC di qualcuno. Le voci che
richiedono snap, systemd o hardware vero (driver NVIDIA, firmware, firewall) restano coperte dai soli test di sintassi.

Per provare l'interfaccia simulando un'altra distro o lingua:
`BOXSTART_OS_RELEASE=/percorso/os-release BOXSTART_LANG=de cargo run` (lingue: `it`, `en`, `fr`, `de`, `es`).

Per aggiungere una lingua: crea `src/i18n/<codice>.rs` sul modello di `fr.rs`, aggiungila a `Lang` e ai
test in `src/i18n/mod.rs`; `cargo test` segnala ogni testo non tradotto.

### Pubblicare una nuova versione
Aggiorna `version` in `Cargo.toml`, scrivi le note in `.github/release-notes/vX.Y.Z.md`, poi crea il tag
(`git tag vX.Y.Z && git push origin vX.Y.Z`) oppure avvia *Actions → Release → Run workflow* indicando il tag:
GitHub Actions compila su Ubuntu 22.04 e pubblica la release con `.deb`, `.rpm`, binario e somme SHA256.
Le novità di ogni versione sono nel [CHANGELOG](CHANGELOG.md).

---

## 🇬🇧 English

BoxStart is a free program, written in Rust, that brings the Marco's Box post-installation guides into a
graphical interface. It detects the distribution you are running, Ubuntu or Fedora and their derivatives,
and suggests the right steps: repositories, codecs, programs and tips. You can install, reinstall or remove
them with one click, without opening a terminal. Each item shows whether it is already installed and the
exact command that will run, and links back to the original article on [www.marcosbox.com](https://www.marcosbox.com)
(in Italian).

**Supported distributions:** Ubuntu 22.04 LTS, 24.04 LTS, 26.04 LTS and 26.10 (and derivatives such as Linux
Mint, Zorin OS and Pop!_OS); Fedora 44 and 45 (and derivatives). Older releases still work, with a warning.

**Features**
- One catalog for both distributions, each item installed with the distribution's own tools: apt and snap on
  Ubuntu, dnf, RPM Fusion and Flathub on Fedora.
- Repositories, multimedia codecs, archive support, Caladea/Carlito and Microsoft Aptos fonts, Java,
  AppImage support and over 20 programs (Chrome, Brave, VLC, GIMP, Inkscape, Blender, Kdenlive, OBS Studio,
  Visual Studio Code, Steam…), plus SketchCraft, BoxSentry and the 12 ArtCraft apps as Flatpaks.
- Welcome screen with the recommended steps, installed in one click, and the latest Marco's Box news.
- Ready-made profiles (Gaming, Office, Graphics and video, Developer), a Timeshift restore point before every
  operation, export/import of your choices, and a system report to paste when asking for help.
- NVIDIA drivers, firmware updates, zram, power profiles, firewall and GNOME tools (Extension Manager, Tweaks,
  AppIndicator).
- Command line: `boxstart --install codecs,vlc`, `--profile gaming`, `--import file.boxstart`, `--list`, `--help`.
- GNOME/libadwaita look with a light/dark theme that follows GNOME, real program icons, per-category progress.
- Batch installation with a single password prompt (pkexec), progress bar, collapsible log and desktop
  notifications; «Show commands» displays exactly what will run.
- Self-updating: it checks for a new release at startup and installs it with one click, after verifying
  its SHA256 checksum.
- Adapts to your distro: Flatpak apps instead of snaps on Linux Mint, Pop!_OS and other snap-free derivatives, `mint-meta-codecs` on Mint, GNOME tweaks only on GNOME.
- Marco's Box apps (BoxSentry, BoxMisura, Dropall, Amministrabile) one click away from the welcome screen.
- Online-updated catalog: fixes and new programs arrive without waiting for a new release
  ([format](catalog/README.md)).
- Every change, and every week, the scripts are really run in Ubuntu and Fedora containers on GitHub Actions.
- Interface in English, Italian, French, German and Spanish, chosen from the system language
  (English for every other language).

**Install** (always the latest version)
```bash
# Ubuntu and derivatives
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart_amd64.deb
sudo apt install ./boxstart_amd64.deb

# Fedora and derivatives
sudo dnf install https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart.x86_64.rpm

# Portable binary (any x86_64 distribution)
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart-x86_64-linux.tar.gz
tar xzf boxstart-x86_64-linux.tar.gz && ./boxstart/boxstart
```
To build from source: `cargo build --release` (Rust 1.85 or later), see «Compilare da sorgente» above.

---

## 🇫🇷 Français

BoxStart est un logiciel libre, écrit en Rust, qui transforme les guides de post-installation de Marco's Box
en une interface graphique. Il détecte tout seul la distribution utilisée, Ubuntu ou Fedora et leurs
dérivées, et propose les bonnes étapes : dépôts, codecs, programmes et conseils. Vous pouvez les installer,
les réinstaller ou les supprimer en un clic, sans ouvrir de terminal. Chaque élément indique s'il est déjà
installé et la commande exacte qui sera exécutée.

**Distributions prises en charge :** Ubuntu 22.04 LTS, 24.04 LTS, 26.04 LTS et 26.10 (et dérivées comme
Linux Mint, Zorin OS, Pop!_OS) ; Fedora 44 et 45 (et dérivées).

**Fonctionnalités**
- Un seul catalogue pour les deux distributions, chaque élément installé avec les outils de la distribution :
  apt et snap sur Ubuntu, dnf, RPM Fusion et Flathub sur Fedora.
- Dépôts, codecs multimédia, archives, polices Caladea/Carlito et Aptos de Microsoft, Java, AppImage et plus
  de 20 programmes, plus SketchCraft, BoxSentry et les 12 applications ArtCraft en Flatpak.
- Écran d'accueil avec les étapes conseillées, thème clair/sombre qui suit GNOME, installation groupée avec
  un seul mot de passe, journal et notifications.
- Profils prêts à l'emploi, point de restauration Timeshift avant chaque opération, export/import des choix,
  pilotes NVIDIA, micrologiciel, pare-feu, outils GNOME et ligne de commande (`boxstart --help`).
- Mise à jour automatique de BoxStart en un clic, avec vérification SHA256 du paquet.
- S'adapte à la distribution : applis Flatpak au lieu des snaps sur Linux Mint, Pop!_OS et les dérivées sans snap, `mint-meta-codecs` sur Mint, réglages GNOME seulement sur GNOME.
- Les applis de Marco's Box (BoxSentry, BoxMisura, Dropall, Amministrabile) à un clic depuis l'écran d'accueil.
- Catalogue mis à jour en ligne : corrections et nouveaux programmes sans attendre une nouvelle version.
- Interface en français, anglais, italien, allemand et espagnol selon la langue du système (anglais par défaut).

**Installation**
```bash
# Ubuntu et dérivées
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart_amd64.deb
sudo apt install ./boxstart_amd64.deb

# Fedora et dérivées
sudo dnf install https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart.x86_64.rpm
```

---

## 🇩🇪 Deutsch

BoxStart ist ein freies, in Rust geschriebenes Programm, das die Anleitungen von Marco's Box für die
Einrichtung nach der Installation in eine grafische Oberfläche bringt. Es erkennt die verwendete Distribution,
Ubuntu oder Fedora und deren Ableger, und schlägt die passenden Schritte vor: Paketquellen, Codecs, Programme
und Tipps. Alles lässt sich mit einem Klick installieren, neu installieren oder entfernen, ohne Terminal.
Jeder Eintrag zeigt, ob er bereits installiert ist, und den genauen Befehl, der ausgeführt wird.

**Unterstützte Distributionen:** Ubuntu 22.04 LTS, 24.04 LTS, 26.04 LTS und 26.10 (und Ableger wie Linux Mint,
Zorin OS, Pop!_OS); Fedora 44 und 45 (und Ableger).

**Funktionen**
- Ein gemeinsamer Katalog für beide Distributionen, jeder Eintrag mit den eigenen Werkzeugen der Distribution
  installiert: apt und Snap unter Ubuntu, dnf, RPM Fusion und Flathub unter Fedora.
- Paketquellen, Multimedia-Codecs, Archive, Schriften Caladea/Carlito und Microsoft Aptos, Java, AppImage und
  über 20 Programme, dazu SketchCraft, BoxSentry und die 12 ArtCraft-Apps als Flatpak.
- Willkommensbildschirm mit den empfohlenen Schritten, helles/dunkles Design passend zu GNOME, gemeinsame
  Installation mit nur einer Passwortabfrage, Protokoll und Benachrichtigungen.
- Fertige Profile, Timeshift-Wiederherstellungspunkt vor jedem Vorgang, Export/Import der Auswahl,
  NVIDIA-Treiber, Firmware, Firewall, GNOME-Werkzeuge und Kommandozeile (`boxstart --help`).
- Automatische Aktualisierung von BoxStart mit einem Klick, mit SHA256-Prüfung des Pakets.
- Passt sich der Distribution an: Flatpak-Apps statt Snaps unter Linux Mint, Pop!_OS und Derivaten ohne Snap, `mint-meta-codecs` unter Mint, GNOME-Anpassungen nur unter GNOME.
- Die Apps von Marco's Box (BoxSentry, BoxMisura, Dropall, Amministrabile) mit einem Klick vom Startbildschirm.
- Online aktualisierter Katalog: Korrekturen und neue Programme ohne neue Version.
- Oberfläche auf Deutsch, Englisch, Italienisch, Französisch und Spanisch je nach Systemsprache
  (sonst Englisch).

**Installation**
```bash
# Ubuntu und Ableger
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart_amd64.deb
sudo apt install ./boxstart_amd64.deb

# Fedora und Ableger
sudo dnf install https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart.x86_64.rpm
```

---

## 🇪🇸 Español

BoxStart es un programa libre, escrito en Rust, que lleva a una interfaz gráfica las guías de postinstalación
de Marco's Box. Detecta por sí solo la distribución que usas, Ubuntu o Fedora y sus derivadas, y propone los
pasos adecuados: repositorios, códecs, programas y consejos. Puedes instalarlos, reinstalarlos o eliminarlos
con un clic, sin abrir la terminal. Cada elemento indica si ya está instalado y el comando exacto que se
ejecutará.

**Distribuciones compatibles:** Ubuntu 22.04 LTS, 24.04 LTS, 26.04 LTS y 26.10 (y derivadas como Linux Mint,
Zorin OS, Pop!_OS); Fedora 44 y 45 (y derivadas).

**Funciones**
- Un único catálogo para ambas distribuciones, cada elemento instalado con las herramientas propias de la
  distribución: apt y snap en Ubuntu, dnf, RPM Fusion y Flathub en Fedora.
- Repositorios, códecs multimedia, archivos comprimidos, fuentes Caladea/Carlito y Aptos de Microsoft, Java,
  AppImage y más de 20 programas, además de SketchCraft, BoxSentry y las 12 apps de ArtCraft en Flatpak.
- Pantalla de bienvenida con los pasos recomendados, tema claro/oscuro que sigue a GNOME, instalación en grupo
  con una sola contraseña, registro y notificaciones.
- Perfiles ya preparados, punto de restauración de Timeshift antes de cada operación, exportar/importar
  elecciones, controladores NVIDIA, firmware, cortafuegos, herramientas de GNOME y línea de comandos
  (`boxstart --help`).
- Actualización automática de BoxStart con un clic, con comprobación SHA256 del paquete.
- Se adapta a la distribución: apps Flatpak en lugar de snaps en Linux Mint, Pop!_OS y derivadas sin snap, `mint-meta-codecs` en Mint, ajustes de GNOME solo en GNOME.
- Las apps de Marco's Box (BoxSentry, BoxMisura, Dropall, Amministrabile) a un clic desde la pantalla de bienvenida.
- Catálogo actualizado en línea: correcciones y programas nuevos sin esperar una nueva versión.
- Interfaz en español, inglés, italiano, francés y alemán según el idioma del sistema (inglés por defecto).

**Instalación**
```bash
# Ubuntu y derivadas
wget https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart_amd64.deb
sudo apt install ./boxstart_amd64.deb

# Fedora y derivadas
sudo dnf install https://github.com/marcogiannini/boxstart/releases/latest/download/boxstart.x86_64.rpm
```

## Sostieni il progetto · Support the project

<p align="center"><a href="https://ko-fi.com/marcosbox"><img src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Offrimi un caffè su Ko-fi" height="40"></a></p>

- 🇮🇹 BoxStart è gratuito e lo resterà. Se ti ha fatto risparmiare tempo, puoi sostenere Marco's Box con un caffè su [Ko-fi](https://ko-fi.com/marcosbox): aiuta a tenere aggiornati il programma, le guide e il podcast.
- 🇬🇧 BoxStart is free and will stay that way. If it saved you time, you can support Marco's Box with a coffee on [Ko-fi](https://ko-fi.com/marcosbox).
- 🇫🇷 BoxStart est gratuit et le restera. S'il vous a fait gagner du temps, vous pouvez soutenir Marco's Box avec un café sur [Ko-fi](https://ko-fi.com/marcosbox).
- 🇩🇪 BoxStart ist kostenlos und bleibt es auch. Wenn es dir Zeit gespart hat, kannst du Marco's Box mit einem Kaffee auf [Ko-fi](https://ko-fi.com/marcosbox) unterstützen.
- 🇪🇸 BoxStart es gratuito y lo seguirá siendo. Si te ha ahorrado tiempo, puedes apoyar a Marco's Box con un café en [Ko-fi](https://ko-fi.com/marcosbox).

## Licenza · License · Licence · Lizenz · Licencia
[MIT](LICENSE) © 2026 Marco Giannini — [Marco's Box](https://www.marcosbox.com) · ✉ [info@marcosbox.com](mailto:info@marcosbox.com)
