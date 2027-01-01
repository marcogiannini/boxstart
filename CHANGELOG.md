# Changelog

Tutte le modifiche rilevanti di BoxStart. Il formato segue [Keep a Changelog](https://keepachangelog.com/it-IT/1.1.0/)
e le versioni seguono il [versionamento semantico](https://semver.org/lang/it/).

## [2.3.1] — 2027-01-01

### Corretto
- Le app installate come AppImage (Dropall, Amministrabile) potevano comparire nel menu con l'icona generica: ora
  BoxStart fa rileggere le icone al sistema e avvisa se l'icona non è stata scaricata.

## [2.3.1] — 2027-01-01

### Modificato
- **Nuova icona**: la scatola di Marco's Box con il prompt `>_`, il coperchio che si apre e la luce che esce,
  su fondo scuro. C'è anche la versione vettoriale (`hicolor/scalable/apps/boxstart.svg`), nitida a ogni dimensione.

## [2.3.0] — 2026-12-31

### Aggiunto
- **Derivate senza snap** (Linux Mint, Pop!_OS e qualsiasi sistema senza il comando `snap`): Telegram, GIMP,
  Inkscape, Blender, VLC, Kdenlive e Audacity vengono proposti in Flatpak da Flathub; Visual Studio Code dal
  repository ufficiale di Microsoft. Il catalogo online può indicare l'alternativa con `ubuntu_nosnap`.
- **Linux Mint**: i codec si installano con il metapacchetto `mint-meta-codecs`.
- **Personalizzazioni di GNOME solo su GNOME**: nascoste su Linux Mint, Pop!_OS e sui desktop diversi da GNOME
  (KDE, Xfce, Cinnamon…).
- **Categoria «App di Marco's Box»** con BoxSentry, **BoxMisura** (.deb/.rpm) e **Amministrabile** (AppImage);
  **Dropall** (AppImage) nella nuova categoria «Download e P2P». Le AppImage vanno in `~/.local/bin` con icona e voce
  nel menu, così possono aggiornarsi da sole.
- Test automatici anche su **Linux Mint 22** e per le nuove app.

### Modificato
- **Schermata di benvenuto rifatta**: su due colonne, con il sistema rilevato e gli adattamenti in alto, i primi
  passi compatti (la descrizione compare passandoci sopra), i profili come riquadri, le app di Marco's Box, le
  ultime notizie del blog e Ko-fi.
- **Tema scuro come predefinito** per chi apre BoxStart la prima volta.
- Sulle derivate di Ubuntu non compare più l'avviso sulle snap: BoxStart si adatta da solo.

### Corretto
- I programmi scaricati dalle release GitHub (BoxSentry, BoxMisura, SketchCraft) non si installavano sui sistemi
  senza `curl` quando l'API di GitHub rifiutava la richiesta per il limite di accessi: ora `curl` viene installato
  se manca e, senza API, l'elenco dei file viene letto dalla pagina della release. Trovato dai test su Linux Mint.

## [2.2.2] — 2026-12-25

### Aggiunto
- Nella finestra «Informazioni su BoxStart»: «Creato da Marco Giannini» e l'indirizzo info@marcosbox.com,
  che apre il programma di posta (clic destro per copiarlo).

### Modificato
- Pacchetti .deb e .rpm e metadati AppStream: come manutentore e contatto c'è ora info@marcosbox.com.

## [2.2.1] — 2026-12-24

### Sicurezza
- L'aggiornamento automatico scarica il pacchetto e `SHA256SUMS.txt` dalla **stessa release mostrata
  all'utente** (`releases/download/<tag>/`) invece che da `releases/latest`, che può cambiare tra il controllo e
  l'installazione. Se l'impronta manca o non coincide, l'aggiornamento si ferma con un errore chiaro
  ([#1](https://github.com/marcogiannini/boxstart/issues/1), grazie a @111blackeagle111).
- Il tag letto dall'API di GitHub viene accettato solo se contiene lettere, cifre, «.», «-» e «_», prima di
  finire in un URL o nello script eseguito come root.

## [2.2.0] — 2026-12-23

### Aggiunto
- Sostegno a Marco's Box su [Ko-fi](https://ko-fi.com/marcosbox): riquadro nella schermata di benvenuto,
  link in fondo alla barra laterale, voce nel menu ☰ e nella finestra Informazioni, in tutte e cinque le lingue.
- Pulsante «Sponsor» nella pagina GitHub (`.github/FUNDING.yml`), badge e sezione nel README.
- Link per le donazioni nei metadati AppStream, mostrato da GNOME Software e Discover.

## [2.1.0] — 2026-12-22

### Aggiunto
- **Catalogo aggiornato online**: all'avvio BoxStart scarica `catalog/catalog.json` dal repository e lo
  applica sopra il catalogo interno, per correggere comandi, aggiungere programmi o nascondere voci senza
  pubblicare una nuova versione. Copia salvata in `~/.cache/boxstart/`, disattivabile dal menu ☰.
- **Test reali degli script** nel workflow «Test»: i pacchetti vengono installati in container Ubuntu 22.04,
  24.04, 26.04 e Fedora 44, 45, dove una ventina di voci viene installata, verificata e rimossa. Gira a ogni
  modifica e ogni settimana.
- Riga di comando: `--check ID[,ID…]` (exit 0 se tutte installate) e `--offline`.

### Modificato
- **L'aggiornamento automatico verifica l'impronta SHA256** del pacchetto scaricato con `SHA256SUMS.txt`
  della release e lo installa solo se coincide.
- I download dalle release GitHub (SketchCraft, BoxSentry, ArtCraft) usano `GITHUB_TOKEN` se presente.

### Corretto
Trovati dai nuovi test reali:
- Fedora 44 e successive: i font Caladea e Carlito risultavano sempre «non installati» perché Carlito ha
  cambiato nome in `google-carlito-fonts`.
- Fedora: i codec multimediali andavano in errore quando il gruppo «multimedia» non era già installato
  (installazioni minimali e alcune derivate); ora viene installato.

## [2.0.0] — 2026-12-17

### Aggiunto
- **Profili pronti**: «Gaming», «Ufficio», «Grafica e video» e «Sviluppatore» selezionano con un clic
  un gruppo di voci, dalla schermata di benvenuto o dal pulsante «★ Profili».
- **Punto di ripristino** con Timeshift prima di ogni operazione, se Timeshift è installato e configurato
  (disattivabile dal menu ☰).
- **Esporta e importa le scelte** in un file `.boxstart`, per preparare un altro PC allo stesso modo.
- Nuova categoria **Driver e hardware**: driver NVIDIA, aggiornamento del firmware (fwupd), zram,
  swappiness, profili energetici.
- Nuova categoria **Sicurezza e backup**: firewall (ufw / firewalld) e Timeshift.
- Nuova categoria **Desktop GNOME**: Extension Manager, GNOME Tweaks, icone AppIndicator e la guida per
  personalizzare GNOME.
- **Ultime da Marco's Box** nella schermata di benvenuto: gli ultimi articoli e puntate del podcast.
- **Rapporto di sistema** da copiare e incollare quando si chiede aiuto (menu ☰ e barra di stato dopo
  un errore).
- **Riga di comando**: `--list`, `--install`, `--remove`, `--profile`, `--profiles`, `--import`,
  `--report`, `--yes`, `--no-snapshot`.
- **Metadati AppStream**: BoxStart compare con descrizione e screenshot nei negozi di applicazioni.

### Modificato
- La barra della vista principale è su due righe: titolo e ricerca sopra, azioni sotto.
- Ogni passo di un'operazione riporta il proprio esito anche dopo un errore in un passo precedente.

### Corretto
- Chrome e Steam su Ubuntu: un download non riuscito ora viene segnalato come errore.

## [1.6.0] — 2026-12-11
### Aggiunto
- Interfaccia in italiano, inglese, francese, tedesco e spagnolo (inglese per le altre lingue).
- README in cinque lingue.

## [1.5.0] — 2026-12-09
### Aggiunto
- Aggiornamento automatico di BoxStart (controllo all'avvio e «Aggiorna ora»).
- Pacchetti con nome fisso scaricabili da `…/releases/latest/download/`.

## [1.4.0] — 2026-12-09
### Aggiunto
- SketchCraft e BoxSentry, installati dal pacchetto ufficiale dell'ultima release su GitHub.

## [1.3.0] — 2026-12-09
### Modificato
- Catalogo unificato: stesse voci su Ubuntu e Fedora, ognuna con i comandi della distribuzione.

## [1.2.0] — 2026-12-09
### Aggiunto
- Supporto a Ubuntu 22.04, 24.04, 26.04, 26.10 e Fedora 44, 45.
- Le 12 app di ArtCraft in Flatpak e i font Aptos di Microsoft.

## [1.1.0] — 2026-12-08
### Modificato
- Nuova interfaccia in stile GNOME/libadwaita con tema chiaro/scuro automatico, schermata di benvenuto,
  icone dei programmi e registro a scomparsa.

## [1.0.0] — 2026-12-08
### Aggiunto
- Prima versione: guide post-installazione di Ubuntu e Fedora, riconoscimento della distribuzione,
  pacchetti `.deb` e `.rpm`.

[2.3.1]: https://github.com/marcogiannini/boxstart/releases/tag/v2.3.1
[2.3.1]: https://github.com/marcogiannini/boxstart/releases/tag/v2.3.1
[2.3.0]: https://github.com/marcogiannini/boxstart/releases/tag/v2.3.0
[2.2.2]: https://github.com/marcogiannini/boxstart/releases/tag/v2.2.2
[2.2.1]: https://github.com/marcogiannini/boxstart/releases/tag/v2.2.1
[2.2.0]: https://github.com/marcogiannini/boxstart/releases/tag/v2.2.0
[2.1.0]: https://github.com/marcogiannini/boxstart/releases/tag/v2.1.0
[2.0.0]: https://github.com/marcogiannini/boxstart/releases/tag/v2.0.0
[1.6.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.6.0
[1.5.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.5.0
[1.4.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.4.0
[1.3.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.3.0
[1.2.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.2.0
[1.1.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.1.0
[1.0.0]: https://github.com/marcogiannini/boxstart/releases/tag/v1.0.0
