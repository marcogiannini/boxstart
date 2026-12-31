# Catalogo online di BoxStart

BoxStart scarica `catalog.json` da questa cartella (ramo `main`) all'avvio e lo sovrappone al catalogo
interno. Basta modificare questo file e fare commit: chi usa BoxStart riceve le modifiche al prossimo
avvio, **senza bisogno di una nuova versione**.

Con il file si può:

- **correggere** una voce esistente (comandi, descrizione, link…): si indica l'`id` e solo i campi da cambiare;
- **aggiungere** un programma nuovo: servono almeno `id`, `name`, `category` e i comandi per `ubuntu` e/o `fedora`;
- **nascondere** una voce del catalogo interno, mettendo il suo `id` in `hide`.

Il file viene ignorato se non è JSON valido, se `schema` è più recente di quello supportato o se
`min_version` richiede una versione di BoxStart più nuova. Una voce con uno script che non supera
`bash -n` o che contiene `set -e` viene scartata.

## Esempio

```json
{
  "schema": 1,
  "updated": "2027-01-10",
  "hide": ["brasero"],
  "entries": [
    {
      "id": "vlc",
      "tip": "Nuovo suggerimento mostrato sotto la descrizione.",
      "fedora": {
        "kind": "flatpak",
        "check": { "shell": "flatpak info org.videolan.VLC >/dev/null 2>&1" },
        "install": "flatpak install -y --noninteractive flathub org.videolan.VLC",
        "remove": "flatpak uninstall -y --noninteractive org.videolan.VLC"
      }
    },
    {
      "id": "htop",
      "name": "htop",
      "category": "Utility",
      "description": "Monitor dei processi a riga di comando.",
      "url": "https://htop.dev/",
      "i18n": {
        "en": { "name": "htop", "description": "Command-line process monitor." },
        "fr": { "description": "Moniteur de processus en ligne de commande." }
      },
      "ubuntu": {
        "kind": "apt",
        "check": { "pkg": ["htop"] },
        "install": "export DEBIAN_FRONTEND=noninteractive; apt-get install -y htop",
        "remove": "apt-get remove -y htop"
      },
      "fedora": {
        "kind": "dnf",
        "check": { "pkg": ["htop"] },
        "install": "dnf install -y htop",
        "remove": "dnf remove -y htop"
      }
    }
  ]
}
```

## Campi

- `id`: identificativo (lo stesso usato da `boxstart --install`).
- `name`, `description`, `tip`, `confirm`, `url`: testi in italiano. `confirm` non vuoto chiede conferma prima di installare.
- `category`: una delle categorie di BoxStart (`Sistema`, `Repository`, `Codec e formati`, `Driver e hardware`,
  `Sicurezza e backup`, `Essenziali`, `Messaggistica`, `Browser`, `P2P`, `Ufficio e grafica`, `Svago e multimedia`,
  `Coding`, `Giochi`, `Desktop GNOME`, `Utility`, `Suggerimenti`, `ArtCraft`). Una categoria sconosciuta diventa `Utility`.
- `i18n`: traduzioni in `en`, `fr`, `de`, `es`. Se manca una lingua si usa l'inglese. Quando cambi il testo
  italiano di una voce esistente, aggiungi anche le traduzioni, altrimenti nelle altre lingue resta il testo precedente.
- `ubuntu_nosnap`: per una voce che su Ubuntu è una snap, i comandi da usare sulle derivate senza snap
  (Linux Mint, Pop!_OS), di solito un Flatpak.
- `ubuntu` / `fedora`: i comandi per ogni famiglia. Su una voce esistente sostituiscono quelli interni.
  - `kind`: `apt`, `dnf`, `snap`, `flatpak`, `deb`, `rpm`, `repo`, `script`, `web`, `guide`, `system`.
  - `check`: come capire se è installato: `{"pkg": [...]}` (tutti i pacchetti), `{"pkg_any": [...]}` (almeno uno),
    `{"snap": [...]}`, `{"shell": "comando"}` (exit 0 = installato) oppure `"none"`.
  - `install`, `remove`: script bash eseguiti come root. Per concatenare usa `&&`, non `set -e`.

`cargo test` controlla questo file: ogni push che lo rompe fa fallire il workflow «Test», che prova anche
davvero le voci in container Ubuntu e Fedora.
