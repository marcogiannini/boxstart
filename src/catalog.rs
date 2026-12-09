//! Catalogo di programmi e suggerimenti tratto dalle guide post-installazione
//! di Marco's Box (https://www.marcosbox.com) per Ubuntu e Fedora.

pub const SITE_URL: &str = "https://www.marcosbox.com/";
pub const REPO_URL: &str = "https://github.com/marcogiannini/boxstart";
pub const DUALBOOT_URL: &str = "https://www.marcosbox.com/?s=dual+boot+orario";

/// Famiglia di distribuzione a cui si applica una guida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Ubuntu,
    Fedora,
}

/// Come verificare se un elemento è già installato/applicato.
#[derive(Clone, Copy, Debug)]
pub enum Check {
    /// Tutti i pacchetti (deb o rpm, a seconda della distro) devono essere installati.
    Pkg(&'static [&'static str]),
    /// Almeno uno dei pacchetti elencati deve essere installato.
    PkgAny(&'static [&'static str]),
    /// Tutti gli snap elencati devono essere installati.
    Snap(&'static [&'static str]),
    /// Comando shell: exit code 0 = installato/applicato.
    Shell(&'static str),
    /// Nessuna verifica (azione ripetibile o solo informativa).
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Apt,
    Dnf,
    Snap,
    Flatpak,
    Deb,
    Repo,
    Script,
    Web,
    Guide,
    System,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Apt => "APT",
            Kind::Dnf => "DNF",
            Kind::Snap => "SNAP",
            Kind::Flatpak => "FLATPAK",
            Kind::Deb => ".DEB",
            Kind::Repo => "REPOSITORY",
            Kind::Script => "SCRIPT",
            Kind::Web => tr!("SITO", "WEBSITE"),
            Kind::Guide => tr!("GUIDA", "GUIDE"),
            Kind::System => tr!("SISTEMA", "SYSTEM"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub kind: Kind,
    pub description: &'static str,
    pub check: Check,
    /// Script bash eseguito come root (via pkexec). Vuoto = nessuna installazione automatica.
    pub install: &'static str,
    /// Script bash di rimozione eseguito come root. Vuoto = non rimovibile da qui.
    pub remove: &'static str,
    /// Pagina ufficiale / approfondimento.
    pub url: &'static str,
    /// Se non vuoto, chiede conferma con questo testo prima di eseguire l'installazione.
    pub confirm: &'static str,
    /// Suggerimento mostrato sotto la descrizione.
    pub tip: &'static str,
}

/// Una guida post-installazione di Marco's Box.
pub struct Guide {
    pub family: Family,
    pub distro: &'static str,
    pub title: &'static str,
    pub url: &'static str,
    /// Versione della distro per cui è stata scritta la guida.
    pub version: &'static str,
    /// Versioni della distro attualmente supportate da BoxStart.
    pub supported: &'static [&'static str],
    /// Etichetta breve delle versioni supportate (per il selettore).
    pub range: &'static str,
    pub local_pkg_ext: &'static str,
    pub local_pkg_cmd: &'static str,
    pub categories: &'static [(&'static str, &'static str)],
    /// Gruppi di elementi del catalogo (la guida e le aggiunte comuni).
    pub groups: &'static [&'static [Item]],
    /// Elementi proposti nella schermata di benvenuto («Installa il consigliato»).
    pub recommended: &'static [&'static str],
}

impl Guide {
    /// Tutti gli elementi della guida, nell'ordine in cui vanno mostrati e installati.
    pub fn items(&'static self) -> impl Iterator<Item = &'static Item> + Clone {
        self.groups.iter().flat_map(|g| g.iter())
    }

    /// Elementi ordinati come le categorie (ordine di visualizzazione e di installazione).
    pub fn ordered(&'static self) -> Vec<&'static Item> {
        let mut v = Vec::new();
        for (c, _) in self.categories {
            v.extend(self.items().filter(|i| i.category == *c));
        }
        v
    }

    pub fn find(&'static self, id: &str) -> Option<&'static Item> {
        self.items().find(|i| i.id == id)
    }
}

pub static GUIDES: &[Guide] = &[
    Guide {
        family: Family::Ubuntu,
        distro: "Ubuntu",
        title: "Ubuntu 26.04 LTS: guida post installazione",
        url: "https://www.marcosbox.com/2026/04/28/ubuntu-26-04-lts-guida-post-installazione/",
        version: "26.04",
        supported: &["22.04", "24.04", "26.04", "26.10"],
        range: "22.04 – 26.10",
        local_pkg_ext: "deb",
        local_pkg_cmd: "export DEBIAN_FRONTEND=noninteractive; apt-get install -y",
        categories: &[
            ("Sistema", "🔄"),
            ("Essenziali", "⚙"),
            ("Messaggistica", "💬"),
            ("Browser", "🌐"),
            ("P2P", "🖧"),
            ("Ufficio e grafica", "🎨"),
            ("Svago e multimedia", "🎬"),
            ("Coding", "🖥"),
            ("Giochi", "🎮"),
            ("Utility", "🔧"),
            ("Suggerimenti", "ℹ"),
            ("ArtCraft", "🎨"),
        ],
        groups: &[UBUNTU_ITEMS, UBUNTU_EXTRA, ARTCRAFT_ITEMS],
        recommended: &["update", "restricted", "fonts", "curl", "libfuse2", "vlc"],
    },
    Guide {
        family: Family::Fedora,
        distro: "Fedora",
        title: "Fedora 42: guida post installazione",
        url: "https://www.marcosbox.com/2025/04/15/fedora-42-guida-post-installazione/",
        version: "42",
        supported: &["44", "45"],
        range: "44 – 45",
        local_pkg_ext: "rpm",
        local_pkg_cmd: "dnf install -y",
        categories: &[
            ("Repository e aggiornamenti", "🔄"),
            ("Codec multimediali", "🎬"),
            ("File compressi", "📦"),
            ("Extra", "★"),
            ("GNOME", "🖥"),
            ("ArtCraft", "🎨"),
        ],
        groups: &[FEDORA_ITEMS, FEDORA_EXTRA, ARTCRAFT_ITEMS],
        recommended: &["f-rpmfusion", "f-flathub", "f-update", "f-ffmpeg", "f-multimedia", "f-archivi"],
    },
];

macro_rules! apt {
    ($($t:tt)*) => { concat!("export DEBIAN_FRONTEND=noninteractive; ", $($t)*) };
}

/// Controllo preliminare: molte voci Fedora richiedono RPM Fusion.
macro_rules! need_rpmfusion {
    ($($t:tt)*) => { concat!(
        "rpm -q rpmfusion-free-release >/dev/null 2>&1 || { echo 'Serve prima RPM Fusion: installalo dalla sezione «Repository e aggiornamenti».'; exit 1; }; ",
        $($t)*
    ) };
}

pub const FEDORA_ITEMS: &[Item] = &[
    // ───────────────────────── Repository e aggiornamenti
    Item {
        id: "f-rpmfusion",
        name: "RPM Fusion (free e nonfree)",
        category: "Repository e aggiornamenti",
        kind: Kind::Repo,
        description: "Aggiunge i repository RPM Fusion, che contengono il software che Fedora non può distribuire (codec, driver, unrar…). È il primo passo della guida.",
        check: Check::Pkg(&["rpmfusion-free-release", "rpmfusion-nonfree-release"]),
        install: concat!(
            "dnf install -y https://download1.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm ",
            "https://download1.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-$(rpm -E %fedora).noarch.rpm"
        ),
        remove: "dnf remove -y rpmfusion-free-release rpmfusion-nonfree-release",
        url: "https://rpmfusion.org/",
        confirm: "",
        tip: "La versione corretta viene scelta in automatico con $(rpm -E %fedora).",
    },
    Item {
        id: "f-flathub",
        name: "Flathub",
        category: "Repository e aggiornamenti",
        kind: Kind::Repo,
        description: "Abilita Flathub, il principale archivio di applicazioni Flatpak, così da trovarle anche in GNOME Software.",
        check: Check::Shell("flatpak remotes --columns=name 2>/dev/null | grep -qx flathub"),
        install: "flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo",
        remove: "flatpak remote-delete flathub",
        url: "https://flathub.org/",
        confirm: "",
        tip: "",
    },
    Item {
        id: "f-offline-download",
        name: "Scarica gli aggiornamenti (offline-upgrade)",
        category: "Repository e aggiornamenti",
        kind: Kind::System,
        description: "Scarica tutti gli aggiornamenti disponibili per applicarli al riavvio, il metodo più sicuro per il primo aggiornamento dopo l'installazione.",
        check: Check::None,
        install: "dnf offline-upgrade download -y || dnf upgrade --offline -y",
        remove: "",
        url: "",
        confirm: "",
        tip: "Al termine usa «Riavvia e applica gli aggiornamenti».",
    },
    Item {
        id: "f-offline-reboot",
        name: "Riavvia e applica gli aggiornamenti",
        category: "Repository e aggiornamenti",
        kind: Kind::System,
        description: "Riavvia il computer e installa gli aggiornamenti scaricati con offline-upgrade.",
        check: Check::None,
        install: "dnf offline-upgrade reboot -y || dnf offline reboot -y",
        remove: "",
        url: "",
        confirm: "Il computer verrà riavviato subito per applicare gli aggiornamenti. Salva il tuo lavoro prima di continuare.",
        tip: "Chiudi gli altri programmi prima di procedere.",
    },
    Item {
        id: "f-update",
        name: "Aggiornamento del sistema",
        category: "Repository e aggiornamenti",
        kind: Kind::System,
        description: "Per gli aggiornamenti successivi al primo: aggiorna tutti i pacchetti installati (dnf update).",
        check: Check::None,
        install: "dnf update -y",
        remove: "",
        url: "",
        confirm: "",
        tip: "Ripetilo periodicamente: il pulsante «Esegui» può essere premuto ogni volta che vuoi.",
    },
    // ───────────────────────── Codec multimediali
    Item {
        id: "f-ffmpeg",
        name: "FFmpeg completo",
        category: "Codec multimediali",
        kind: Kind::Dnf,
        description: "Sostituisce ffmpeg-free (con codec limitati) con la versione completa di RPM Fusion: dnf swap ffmpeg-free ffmpeg --allowerasing.",
        check: Check::Pkg(&["ffmpeg"]),
        install: need_rpmfusion!("dnf swap -y ffmpeg-free ffmpeg --allowerasing"),
        remove: "dnf swap -y ffmpeg ffmpeg-free --allowerasing",
        url: "",
        confirm: "",
        tip: "Richiede RPM Fusion.",
    },
    Item {
        id: "f-multimedia",
        name: "Gruppo multimedia",
        category: "Codec multimediali",
        kind: Kind::Dnf,
        description: "Aggiorna il gruppo @multimedia con i codec di RPM Fusion, escludendo PackageKit-gstreamer-plugin e le dipendenze deboli.",
        check: Check::None,
        install: need_rpmfusion!("dnf update -y @multimedia --setopt=install_weak_deps=False --exclude=PackageKit-gstreamer-plugin"),
        remove: "",
        url: "",
        confirm: "",
        tip: "Richiede RPM Fusion. Conviene eseguirlo dopo «FFmpeg completo».",
    },
    // ───────────────────────── File compressi
    Item {
        id: "f-archivi",
        name: "Supporto archivi (unzip, 7z, RAR)",
        category: "File compressi",
        kind: Kind::Dnf,
        description: "Installa unzip, p7zip, p7zip-plugins e unrar per aprire praticamente ogni archivio compresso.",
        check: Check::Pkg(&["unzip", "p7zip", "p7zip-plugins", "unrar"]),
        install: need_rpmfusion!("dnf install -y unzip p7zip p7zip-plugins unrar"),
        remove: "dnf remove -y p7zip p7zip-plugins unrar",
        url: "",
        confirm: "",
        tip: "unrar si trova in RPM Fusion nonfree.",
    },
    // ───────────────────────── Extra
    Item {
        id: "f-extra",
        name: "Fedora Post-Install Guide (extra)",
        category: "Extra",
        kind: Kind::Guide,
        description: "Per ulteriori ottimizzazioni (driver, firmware, prestazioni) la guida rimanda a una raccolta esterna e molto completa.",
        check: Check::None,
        install: "",
        remove: "",
        url: "https://github.com/devangshekhawat/Fedora-43-Post-Install-Guide",
        confirm: "",
        tip: "",
    },
    // ───────────────────────── GNOME
    Item {
        id: "f-gnome",
        name: "Personalizziamo un po' GNOME",
        category: "GNOME",
        kind: Kind::Guide,
        description: "Estensioni, temi e ritocchi per rendere GNOME più comodo: tutto spiegato nell'articolo dedicato di Marco's Box.",
        check: Check::None,
        install: "",
        remove: "",
        url: "https://www.marcosbox.com/2025/04/08/personalizziamo-un-po-gnome-versione-2025/",
        confirm: "",
        tip: "",
    },
];

pub const UBUNTU_ITEMS: &[Item] = &[
    // ───────────────────────── Sistema
    Item {
        id: "update",
        name: "Aggiornamento completo del sistema",
        category: "Sistema",
        kind: Kind::System,
        description: "Aggiorna l'elenco dei pacchetti, installa tutti gli aggiornamenti disponibili (dist-upgrade) e aggiorna gli snap. È il primo passo consigliato dopo l'installazione.",
        check: Check::None,
        install: apt!("apt-get update && apt-get -y dist-upgrade && { command -v snap >/dev/null 2>&1 && snap refresh || true; }"),
        remove: "",
        url: "",
        confirm: "",
        tip: "Ripetilo periodicamente: il pulsante «Esegui» può essere premuto ogni volta che vuoi.",
    },
    // ───────────────────────── Essenziali
    Item {
        id: "restricted",
        name: "Codec e formati (ubuntu-restricted-extras, 7zip)",
        category: "Essenziali",
        kind: Kind::Apt,
        description: "Codec audio/video, font Microsoft, supporto a formati proprietari e archivi 7z/RAR.",
        check: Check::Shell(concat!(
            "ok() { dpkg-query -W -f='${db:Status-Status}' \"$1\" 2>/dev/null | grep -qx installed; }; ",
            "ok ubuntu-restricted-extras && { ok 7zip || ok p7zip-full; }"
        )),
        install: apt!(
            "echo 'ttf-mscorefonts-installer msttcorefonts/accepted-mscorefonts-eula select true' | debconf-set-selections; ",
            "apt-get update && apt-get install -y ubuntu-restricted-extras && ",
            "{ apt-get install -y 7zip 7zip-rar || apt-get install -y 7zip || apt-get install -y p7zip-full p7zip-rar; }"
        ),
        remove: apt!("apt-get remove -y ubuntu-restricted-extras 7zip-rar p7zip-rar"),
        url: "",
        confirm: "",
        tip: "L'EULA dei font Microsoft (ttf-mscorefonts-installer) viene accettata automaticamente.",
    },
    Item {
        id: "fonts",
        name: "Font Caladea e Carlito",
        category: "Essenziali",
        kind: Kind::Apt,
        description: "Font metricamente compatibili con Cambria e Calibri: i documenti di Microsoft Office si aprono in LibreOffice senza sballare l'impaginazione.",
        check: Check::Pkg(&["fonts-crosextra-caladea", "fonts-crosextra-carlito"]),
        install: apt!("apt-get install -y fonts-crosextra-caladea fonts-crosextra-carlito"),
        remove: apt!("apt-get remove -y fonts-crosextra-caladea fonts-crosextra-carlito"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "curl",
        name: "curl",
        category: "Essenziali",
        kind: Kind::Apt,
        description: "Strumento da riga di comando per trasferire dati da/verso URL. Serve anche per lo script di installazione di Brave.",
        check: Check::Pkg(&["curl"]),
        install: apt!("apt-get install -y curl"),
        remove: apt!("apt-get remove -y curl"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "java",
        name: "Java (OpenJDK)",
        category: "Essenziali",
        kind: Kind::Apt,
        description: "Ambiente di esecuzione Java, necessario per numerosi programmi (anche professionali).",
        check: Check::PkgAny(&["openjdk-25-jre", "openjdk-21-jre", "default-jre"]),
        install: apt!("apt-get install -y openjdk-25-jre || apt-get install -y openjdk-21-jre || apt-get install -y default-jre"),
        remove: apt!("apt-get remove -y openjdk-25-jre openjdk-21-jre default-jre"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "libfuse2",
        name: "libfuse2 (supporto AppImage)",
        category: "Essenziali",
        kind: Kind::Apt,
        description: "Libreria necessaria per avviare i programmi distribuiti in formato AppImage.",
        check: Check::PkgAny(&["libfuse2t64", "libfuse2"]),
        install: apt!("apt-get install -y libfuse2t64 || apt-get install -y libfuse2"),
        remove: apt!("apt-get remove -y libfuse2t64 || apt-get remove -y libfuse2"),
        url: "",
        confirm: "",
        tip: "Su Ubuntu 24.04 e successive il pacchetto si chiama libfuse2t64: il programma sceglie quello giusto.",
    },
    // ───────────────────────── Messaggistica
    Item {
        id: "telegram",
        name: "Telegram Desktop",
        category: "Messaggistica",
        kind: Kind::Snap,
        description: "Client ufficiale di Telegram, installato come snap.",
        check: Check::Snap(&["telegram-desktop"]),
        install: "snap install telegram-desktop",
        remove: "snap remove telegram-desktop",
        url: "https://desktop.telegram.org/",
        confirm: "",
        tip: "In alternativa puoi scaricare il pacchetto dal sito ufficiale.",
    },
    // ───────────────────────── Browser
    Item {
        id: "chrome",
        name: "Google Chrome",
        category: "Browser",
        kind: Kind::Deb,
        description: "Scarica il pacchetto .deb ufficiale da Google e lo installa (aggiunge anche il repository per gli aggiornamenti).",
        check: Check::Pkg(&["google-chrome-stable"]),
        install: apt!(
            "set -e; T=$(mktemp -d); cd \"$T\"; ",
            "wget -nv https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb; ",
            "apt-get install -y ./google-chrome-stable_current_amd64.deb; cd /; rm -rf \"$T\""
        ),
        remove: apt!("apt-get remove -y google-chrome-stable"),
        url: "https://www.google.com/chrome/",
        confirm: "",
        tip: "",
    },
    Item {
        id: "brave",
        name: "Brave",
        category: "Browser",
        kind: Kind::Script,
        description: "Browser orientato alla privacy. Si installa con lo script ufficiale: curl -fsS https://dl.brave.com/install.sh | sh",
        check: Check::Pkg(&["brave-browser"]),
        install: apt!(
            "command -v curl >/dev/null || apt-get install -y curl; ",
            "curl -fsS https://dl.brave.com/install.sh | sh"
        ),
        remove: apt!("apt-get remove -y brave-browser"),
        url: "https://brave.com/linux/",
        confirm: "",
        tip: "Richiede curl (viene installato automaticamente se manca).",
    },
    Item {
        id: "vivaldi",
        name: "Vivaldi",
        category: "Browser",
        kind: Kind::Web,
        description: "Browser altamente personalizzabile. Scarica il .deb dal sito ufficiale, poi installalo con «Installa .deb locale» in basso.",
        check: Check::PkgAny(&["vivaldi-stable", "vivaldi-snapshot"]),
        install: "",
        remove: apt!("apt-get remove -y vivaldi-stable"),
        url: "https://vivaldi.com/it/download/",
        confirm: "",
        tip: "",
    },
    Item {
        id: "edge",
        name: "Microsoft Edge",
        category: "Browser",
        kind: Kind::Web,
        description: "Il browser di Microsoft. Scarica il .deb dal sito ufficiale, poi installalo con «Installa .deb locale».",
        check: Check::PkgAny(&["microsoft-edge-stable", "microsoft-edge-beta", "microsoft-edge-dev"]),
        install: "",
        remove: apt!("apt-get remove -y microsoft-edge-stable"),
        url: "https://www.microsoft.com/it-it/edge/download",
        confirm: "",
        tip: "",
    },
    Item {
        id: "operagx",
        name: "Opera GX",
        category: "Browser",
        kind: Kind::Web,
        description: "Il browser per gamer di Opera. Scarica il .deb dal sito ufficiale, poi installalo con «Installa .deb locale».",
        check: Check::Shell("dpkg-query -W -f='${Package} ${db:Status-Status}\\n' 'opera-gx*' 2>/dev/null | grep -q ' installed$'"),
        install: "",
        remove: apt!("apt-get remove -y $(dpkg-query -W -f='${Package}\\n' 'opera-gx*' 2>/dev/null)"),
        url: "https://www.opera.com/it/gx",
        confirm: "",
        tip: "",
    },
    // ───────────────────────── P2P
    Item {
        id: "amule",
        name: "aMule (eMule)",
        category: "P2P",
        kind: Kind::Apt,
        description: "Client per le reti eD2k e Kad, l'equivalente Linux di eMule.",
        check: Check::Pkg(&["amule"]),
        install: apt!("apt-get install -y amule"),
        remove: apt!("apt-get remove -y amule"),
        url: "",
        confirm: "",
        tip: "Per i torrent Ubuntu include già Transmission.",
    },
    // ───────────────────────── Ufficio e grafica
    Item {
        id: "lobase",
        name: "LibreOffice Base",
        category: "Ufficio e grafica",
        kind: Kind::Apt,
        description: "Il database della suite LibreOffice, non incluso nell'installazione predefinita.",
        check: Check::Pkg(&["libreoffice-base"]),
        install: apt!("apt-get install -y libreoffice-base"),
        remove: apt!("apt-get remove -y libreoffice-base"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "gimp",
        name: "GIMP + plugin G'MIC",
        category: "Ufficio e grafica",
        kind: Kind::Snap,
        description: "Fotoritocco e grafica raster, con la raccolta di filtri G'MIC.",
        check: Check::Snap(&["gimp"]),
        install: "snap install gimp && snap install gimp-plugins-gmic",
        remove: "snap remove gimp-plugins-gmic; snap remove gimp",
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "inkscape",
        name: "Inkscape",
        category: "Ufficio e grafica",
        kind: Kind::Snap,
        description: "Grafica vettoriale professionale (SVG).",
        check: Check::Snap(&["inkscape"]),
        install: "snap install inkscape",
        remove: "snap remove inkscape",
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "blender",
        name: "Blender",
        category: "Ufficio e grafica",
        kind: Kind::Snap,
        description: "Modellazione, animazione e rendering 3D.",
        check: Check::Snap(&["blender"]),
        install: "snap install blender --classic",
        remove: "snap remove blender",
        url: "",
        confirm: "",
        tip: "",
    },
    // ───────────────────────── Svago e multimedia
    Item {
        id: "calibre",
        name: "Calibre",
        category: "Svago e multimedia",
        kind: Kind::Apt,
        description: "Gestione e conversione della libreria di ebook.",
        check: Check::Pkg(&["calibre"]),
        install: apt!("apt-get install -y calibre"),
        remove: apt!("apt-get remove -y calibre"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "vlc",
        name: "VLC",
        category: "Svago e multimedia",
        kind: Kind::Snap,
        description: "Il lettore multimediale che apre praticamente tutto.",
        check: Check::Snap(&["vlc"]),
        install: "snap install vlc",
        remove: "snap remove vlc",
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "brasero",
        name: "Brasero",
        category: "Svago e multimedia",
        kind: Kind::Apt,
        description: "Masterizzazione di CD e DVD.",
        check: Check::Pkg(&["brasero"]),
        install: apt!("apt-get install -y brasero"),
        remove: apt!("apt-get remove -y brasero"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "kdenlive",
        name: "Kdenlive",
        category: "Svago e multimedia",
        kind: Kind::Snap,
        description: "Editor video non lineare.",
        check: Check::Snap(&["kdenlive"]),
        install: "snap install kdenlive",
        remove: "snap remove kdenlive",
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "audacity",
        name: "Audacity",
        category: "Svago e multimedia",
        kind: Kind::Snap,
        description: "Registrazione ed editing audio. Dopo l'installazione viene collegata l'interfaccia ALSA (snap connect audacity:alsa).",
        check: Check::Snap(&["audacity"]),
        install: "snap install audacity && snap connect audacity:alsa",
        remove: "snap remove audacity",
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "obs",
        name: "OBS Studio",
        category: "Svago e multimedia",
        kind: Kind::Apt,
        description: "Registrazione dello schermo e streaming dal vivo.",
        check: Check::Pkg(&["obs-studio"]),
        install: apt!("apt-get install -y obs-studio"),
        remove: apt!("apt-get remove -y obs-studio"),
        url: "",
        confirm: "",
        tip: "",
    },
    // ───────────────────────── Coding
    Item {
        id: "vscode",
        name: "Visual Studio Code",
        category: "Coding",
        kind: Kind::Snap,
        description: "Editor di codice di Microsoft, installato come snap classic.",
        check: Check::Shell("snap list code >/dev/null 2>&1 || dpkg-query -W -f='${db:Status-Status}' code 2>/dev/null | grep -qx installed"),
        install: "snap install code --classic",
        remove: "snap remove code",
        url: "https://code.visualstudio.com/",
        confirm: "",
        tip: "In alternativa puoi scaricare il .deb da code.visualstudio.com e installarlo con «Installa .deb locale».",
    },
    // ───────────────────────── Giochi
    Item {
        id: "steam",
        name: "Steam",
        category: "Giochi",
        kind: Kind::Deb,
        description: "Scarica il pacchetto .deb ufficiale di Valve e lo installa.",
        check: Check::PkgAny(&["steam-launcher", "steam-installer", "steam"]),
        install: apt!(
            "set -e; T=$(mktemp -d); cd \"$T\"; ",
            "wget -nv -O steam.deb https://cdn.akamai.steamstatic.com/client/installer/steam.deb; ",
            "apt-get install -y ./steam.deb; cd /; rm -rf \"$T\""
        ),
        remove: apt!("apt-get remove -y steam-launcher"),
        url: "https://store.steampowered.com/about/",
        confirm: "",
        tip: "Dopo il primo avvio: Steam → Impostazioni → Compatibilità → attiva «Steam Play per tutti gli altri titoli» e scegli l'ultima versione di Proton.",
    },
    // ───────────────────────── Utility
    Item {
        id: "synaptic",
        name: "Synaptic",
        category: "Utility",
        kind: Kind::Apt,
        description: "Gestore grafico avanzato dei pacchetti apt.",
        check: Check::Pkg(&["synaptic"]),
        install: apt!("apt-get install -y synaptic"),
        remove: apt!("apt-get remove -y synaptic"),
        url: "",
        confirm: "",
        tip: "",
    },
    Item {
        id: "buildessential",
        name: "build-essential",
        category: "Utility",
        kind: Kind::Apt,
        description: "Compilatori (gcc, g++), make e librerie necessari per compilare software dai sorgenti.",
        check: Check::Pkg(&["build-essential"]),
        install: apt!("apt-get install -y build-essential"),
        remove: apt!("apt-get remove -y build-essential"),
        url: "",
        confirm: "",
        tip: "",
    },
    // ───────────────────────── Suggerimenti
    Item {
        id: "dualboot",
        name: "Orario corretto in dual boot con Windows",
        category: "Suggerimenti",
        kind: Kind::System,
        description: "Imposta l'orologio hardware sull'ora locale, come fa Windows, così l'orario non si sfasa passando da un sistema all'altro.",
        check: Check::Shell("[ \"$(timedatectl show -p LocalRTC --value 2>/dev/null)\" = yes ]"),
        install: "timedatectl set-local-rtc 1 --adjust-system-clock && timedatectl",
        remove: "timedatectl set-local-rtc 0 --adjust-system-clock && timedatectl",
        url: DUALBOOT_URL,
        confirm: "",
        tip: "Serve solo se sullo stesso PC hai anche Windows. «Disattiva» ripristina l'impostazione predefinita di Linux (UTC).",
    },
    Item {
        id: "autoremove",
        name: "Pulizia pacchetti non più necessari",
        category: "Suggerimenti",
        kind: Kind::System,
        description: "Rimuove le dipendenze rimaste orfane e svuota la cache di apt (apt autoremove + apt clean).",
        check: Check::None,
        install: apt!("apt-get -y autoremove && apt-get clean"),
        remove: "",
        url: "",
        confirm: "",
        tip: "",
    },
];

// ───────────────────────── Aggiunte comuni: Flatpak, font Aptos, ArtCraft

macro_rules! aptos {
    ($category:literal) => {
        Item {
            id: "aptos",
            name: "Font Aptos di Microsoft",
            category: $category,
            kind: Kind::Script,
            description: "Aptos è il carattere predefinito di Microsoft Office: installarlo fa apparire i documenti di Word, Excel e PowerPoint come sono stati scritti. Il pacchetto viene scaricato dal sito di Microsoft.",
            check: Check::Shell("ls /usr/local/share/fonts/microsoft-aptos/*.[tToO][tT][fF] >/dev/null 2>&1"),
            install: concat!(
                "URL='https://download.microsoft.com/download/8/6/0/860a94fa-7feb-44ef-ac79-c072d9113d69/Microsoft%20Aptos%20Fonts.zip'; ",
                "D=/usr/local/share/fonts/microsoft-aptos; ",
                "command -v unzip >/dev/null 2>&1 || { if command -v apt-get >/dev/null 2>&1; then DEBIAN_FRONTEND=noninteractive apt-get install -y unzip; else dnf install -y unzip; fi; } || exit 1; ",
                "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; ",
                "echo \"Download: $URL\"; ",
                "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/aptos.zip\" \"$URL\"; else wget -nv -O \"$T/aptos.zip\" \"$URL\"; fi || exit 1; ",
                "mkdir -p \"$D\" && unzip -o -j -q \"$T/aptos.zip\" -d \"$D\" || exit 1; ",
                "find \"$D\" -type f ! -iname '*.ttf' ! -iname '*.otf' -delete; chmod 644 \"$D\"/*; ",
                "fc-cache -f \"$D\"; echo \"Font installati in $D: $(ls \"$D\" | wc -l)\""
            ),
            remove: "rm -rf /usr/local/share/fonts/microsoft-aptos && fc-cache -f",
            url: "https://www.microsoft.com/en-us/download/details.aspx?id=106087",
            confirm: "",
            tip: "Si usa in LibreOffice e in tutti i programmi. Il pacchetto di Microsoft è gratuito.",
        }
    };
}

pub const UBUNTU_EXTRA: &[Item] = &[
    Item {
        id: "flatpak",
        name: "Flatpak e Flathub",
        category: "Essenziali",
        kind: Kind::Repo,
        description: "Installa Flatpak e abilita Flathub, l'archivio di applicazioni Flatpak. Serve per le app di ArtCraft e per tanti altri programmi.",
        check: Check::Shell("command -v flatpak >/dev/null 2>&1 && flatpak remotes --columns=name 2>/dev/null | grep -qx flathub"),
        install: apt!(
            "apt-get update && apt-get install -y flatpak && ",
            "flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo"
        ),
        remove: "",
        url: "https://flathub.org/",
        confirm: "",
        tip: "Le applicazioni Flatpak compaiono nel menu dopo il prossimo accesso.",
    },
    aptos!("Essenziali"),
];

pub const FEDORA_EXTRA: &[Item] = &[aptos!("Extra")];

/// Script di installazione di un'app ArtCraft: scarica il pacchetto .flatpak
/// dall'ultima release su GitHub (storytold/<repo>) e lo installa.
macro_rules! artcraft {
    ($id:literal, $repo:literal, $app:literal, $name:literal, $desc:literal) => {
        Item {
            id: $id,
            name: $name,
            category: "ArtCraft",
            kind: Kind::Flatpak,
            description: $desc,
            check: Check::Shell(concat!("flatpak info ai.storyteller.", $app, " >/dev/null 2>&1")),
            install: concat!(
                "ARCH=$(uname -m); REPO=", $repo, "; ",
                "command -v flatpak >/dev/null 2>&1 || { if command -v apt-get >/dev/null 2>&1; then export DEBIAN_FRONTEND=noninteractive; apt-get update && apt-get install -y flatpak; else dnf install -y flatpak; fi; } || exit 1; ",
                "flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo; ",
                "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' \"$1\"; else wget -qO- \"$1\"; fi; }; ",
                "API=https://api.github.com/repos/storytold/$REPO/releases; ",
                "URL=$( { get \"$API/latest\"; get \"$API?per_page=20\"; } 2>/dev/null | grep -oE '\"browser_download_url\": *\"[^\"]+-linux-'\"$ARCH\"'\\.flatpak\"' | grep -v nightly | head -n1 | sed -E 's/.*\"(https[^\"]+)\"$/\\1/' ); ",
                "[ -n \"$URL\" ] || { echo \"✖ Nessun pacchetto Flatpak per $ARCH su github.com/storytold/$REPO\"; exit 1; }; ",
                "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; echo \"Download: $URL\"; ",
                "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/app.flatpak\" \"$URL\"; else wget -nv -O \"$T/app.flatpak\" \"$URL\"; fi || exit 1; ",
                "flatpak install -y --noninteractive --system \"$T/app.flatpak\""
            ),
            remove: concat!("flatpak uninstall -y --noninteractive ai.storyteller.", $app),
            url: concat!("https://github.com/storytold/", $repo),
            confirm: "",
            tip: "Flatpak dall'ultima versione pubblicata su GitHub. Progetto giovane, ancora in sviluppo.",
        }
    };
}

pub const ARTCRAFT_ITEMS: &[Item] = &[
    artcraft!("ac-photocraft", "photocraft", "photocraft", "PhotoCraft", "Fotoritocco e grafica raster con livelli e file PSD: alternativa libera ad Adobe Photoshop."),
    artcraft!("ac-vectorcraft", "vectorcraft", "vectorcraft", "VectorCraft", "Grafica vettoriale e illustrazione: alternativa libera ad Adobe Illustrator."),
    artcraft!("ac-filmcraft", "filmcraft", "filmcraft", "FilmCraft", "Montaggio video con timeline multitraccia, colore e audio: alternativa libera ad Adobe Premiere Pro."),
    artcraft!("ac-lightcraft", "lightcraft", "lightcraft", "LightCraft", "Archivio fotografico e sviluppo dei file RAW: alternativa libera ad Adobe Lightroom."),
    artcraft!("ac-effectcraft", "effectcraft", "effectcraft", "EffectCraft", "Grafica animata ed effetti visivi: alternativa libera ad Adobe After Effects."),
    artcraft!("ac-designcraft", "designcraft", "designcraft", "DesignCraft", "Impaginazione per la stampa e il digitale: alternativa libera ad Adobe InDesign."),
    artcraft!("ac-printcraft", "printcraft", "pdfcraft", "PrintCraft", "Lettura e modifica dei PDF: alternativa libera ad Adobe Acrobat."),
    artcraft!("ac-wordcraft", "wordcraft", "wordcraft", "WordCraft", "Elaborazione testi compatibile con i file DOCX: alternativa libera a Microsoft Word."),
    artcraft!("ac-gridcraft", "gridcraft", "gridcraft", "GridCraft", "Fogli di calcolo con formule, grafici e file XLSX: alternativa libera a Microsoft Excel."),
    artcraft!("ac-deckcraft", "deckcraft", "deckcraft", "DeckCraft", "Presentazioni compatibili con i file PPTX: alternativa libera a Microsoft PowerPoint."),
    artcraft!("ac-cadcraft", "cadcraft", "cadcraft", "CADCraft", "Disegno tecnico 2D in stile AutoCAD."),
    artcraft!("ac-soundcraft", "soundcraft", "soundcraft", "SoundCraft", "Registrazione e montaggio audio multitraccia: alternativa libera ad Avid Pro Tools."),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Ogni script deve essere sintatticamente valido per bash e ogni id unico nella sua guida.
    #[test]
    fn script_validi_e_id_unici() {
        for g in GUIDES {
            let mut ids = HashSet::new();
            for it in g.items() {
                assert!(ids.insert(it.id), "id duplicato {} in {}", it.id, g.distro);
                assert!(g.categories.iter().any(|c| c.0 == it.category), "categoria sconosciuta {}", it.category);
                let checks: &[&str] = match it.check {
                    Check::Shell(s) => &[s],
                    _ => &[],
                };
                for script in [it.install, it.remove].iter().chain(checks.iter()) {
                    if script.is_empty() {
                        continue;
                    }
                    let st = std::process::Command::new("bash").args(["-n", "-c", script]).status().unwrap();
                    assert!(st.success(), "script non valido in {}: {}", it.id, script);
                }
            }
            assert_eq!(g.ordered().len(), g.items().count(), "elementi fuori categoria in {}", g.distro);
            for r in g.recommended {
                assert!(g.find(r).is_some(), "consigliato inesistente {r}");
            }
        }
    }
}
