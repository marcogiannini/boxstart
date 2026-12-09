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


/// Comandi di un elemento per una specifica famiglia di distribuzioni.
#[derive(Clone, Copy, Debug)]
pub struct Cmds {
    pub kind: Kind,
    pub check: Check,
    pub install: &'static str,
    pub remove: &'static str,
}

/// Voce del catalogo unificato: stesse cose da installare su Ubuntu e Fedora,
/// ognuna con i comandi specifici della distribuzione.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub url: &'static str,
    pub confirm: &'static str,
    pub tip: &'static str,
    pub ubuntu: Option<Cmds>,
    pub fedora: Option<Cmds>,
}

impl Entry {
    fn resolve(&self, f: Family) -> Option<Item> {
        let c = match f {
            Family::Ubuntu => self.ubuntu,
            Family::Fedora => self.fedora,
        }?;
        Some(Item {
            id: self.id,
            name: self.name,
            category: self.category,
            kind: c.kind,
            description: self.description,
            check: c.check,
            install: c.install,
            remove: c.remove,
            url: self.url,
            confirm: self.confirm,
            tip: self.tip,
        })
    }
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
    /// Elementi proposti nella schermata di benvenuto («Installa il consigliato»).
    pub recommended: &'static [&'static str],
}

static RESOLVED: [std::sync::OnceLock<Vec<Item>>; 2] = [std::sync::OnceLock::new(), std::sync::OnceLock::new()];

impl Guide {
    /// Tutti gli elementi disponibili per questa distribuzione.
    pub fn items(&'static self) -> impl Iterator<Item = &'static Item> + Clone {
        let idx = match self.family {
            Family::Ubuntu => 0,
            Family::Fedora => 1,
        };
        let fam = self.family;
        RESOLVED[idx].get_or_init(|| CATALOG.iter().filter_map(|e| e.resolve(fam)).collect()).iter()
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

/// Categorie comuni alle due distribuzioni.
pub const CATEGORIES: &[(&str, &str)] = &[
    ("Sistema", "🔄"),
    ("Repository", "📦"),
    ("Codec e formati", "🎬"),
    ("Essenziali", "⚙"),
    ("Messaggistica", "💬"),
    ("Browser", "🌐"),
    ("P2P", "🖧"),
    ("Ufficio e grafica", "🎨"),
    ("Svago e multimedia", "🎵"),
    ("Coding", "🖥"),
    ("Giochi", "🎮"),
    ("Utility", "🔧"),
    ("Suggerimenti", "ℹ"),
    ("ArtCraft", "★"),
];

const RECOMMENDED: &[&str] = &["repos", "flatpak", "update", "codecs", "archives", "fonts", "vlc"];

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
        categories: CATEGORIES,
        recommended: RECOMMENDED,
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
        categories: CATEGORIES,
        recommended: RECOMMENDED,
    },
];

// ───────────────────────── frammenti di script riutilizzati

macro_rules! apt {
    ($($t:tt)*) => { concat!("export DEBIAN_FRONTEND=noninteractive; ", $($t)*) };
}

/// Su Fedora molte voci richiedono RPM Fusion.
macro_rules! need_rpmfusion {
    ($($t:tt)*) => { concat!(
        "rpm -q rpmfusion-free-release >/dev/null 2>&1 || { echo '✖ Serve prima RPM Fusion: attivalo dalla sezione «Repository» / Enable RPM Fusion first.'; exit 1; }; ",
        $($t)*
    ) };
}

/// Prepara Flatpak e Flathub (su qualsiasi distro) prima di installare un'app Flatpak.
macro_rules! with_flathub {
    ($($t:tt)*) => { concat!(
        "command -v flatpak >/dev/null 2>&1 || { if command -v apt-get >/dev/null 2>&1; then export DEBIAN_FRONTEND=noninteractive; apt-get update && apt-get install -y flatpak; else dnf install -y flatpak; fi; } || exit 1; ",
        "flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo; ",
        "flatpak remote-modify --enable flathub >/dev/null 2>&1; ",
        $($t)*
    ) };
}

/// Rimuove solo i pacchetti effettivamente installati (i nomi cambiano tra le versioni).
macro_rules! apt_rm {
    ($($p:literal),+) => { concat!(
        "export DEBIAN_FRONTEND=noninteractive; for p in", $(" ", $p),+, "; do dpkg-query -W -f='${db:Status-Status}' \"$p\" 2>/dev/null | grep -qx installed && apt-get remove -y \"$p\"; done; true"
    ) };
}
macro_rules! dnf_rm {
    ($($p:literal),+) => { concat!(
        "for p in", $(" ", $p),+, "; do rpm -q \"$p\" >/dev/null 2>&1 && dnf remove -y \"$p\"; done; true"
    ) };
}

macro_rules! cmds {
    ($kind:expr, $check:expr, $install:expr, $remove:expr) => {
        Some(Cmds { kind: $kind, check: $check, install: $install, remove: $remove })
    };
}

macro_rules! snap {
    ($snap:literal) => {
        cmds!(Kind::Snap, Check::Snap(&[$snap]), concat!("snap install ", $snap), concat!("snap remove ", $snap))
    };
    ($snap:literal, classic) => {
        cmds!(Kind::Snap, Check::Snap(&[$snap]), concat!("snap install ", $snap, " --classic"), concat!("snap remove ", $snap))
    };
}

macro_rules! apt_pkg {
    ($($p:literal),+) => {
        cmds!(Kind::Apt, Check::Pkg(&[$($p),+]), apt!("apt-get install -y", $(" ", $p),+), apt_rm!($($p),+))
    };
}

macro_rules! dnf_pkg {
    ($($p:literal),+) => {
        cmds!(Kind::Dnf, Check::Pkg(&[$($p),+]), concat!("dnf install -y", $(" ", $p),+), dnf_rm!($($p),+))
    };
}

/// Voce che non si installa: rimanda solo a una pagina (download manuale o guida).
macro_rules! web {
    ($kind:expr, $check:expr, $remove:expr) => {
        cmds!($kind, $check, "", $remove)
    };
}


/// Scarica e installa il pacchetto .deb/.rpm dall'ultima release GitHub di `owner/repo`.
/// Il pacchetto giusto viene scelto in base all'architettura del sistema.
macro_rules! gh_release {
    (deb, $repo:literal) => {
        apt!(
            "A=$(dpkg --print-architecture); REPO=", $repo, "; ",
            "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' \"$1\"; else wget -qO- \"$1\"; fi; }; ",
            "URL=$( { get \"https://api.github.com/repos/$REPO/releases/latest\"; get \"https://api.github.com/repos/$REPO/releases?per_page=10\"; } 2>/dev/null ",
            "| grep -oE '\"browser_download_url\": *\"[^\"]+_'\"$A\"'\\.deb\"' | grep -v dbgsym | head -n1 | sed -E 's/.*\"(https[^\"]+)\"$/\\1/' ); ",
            "[ -n \"$URL\" ] || { echo \"✖ Nessun pacchetto .deb per $A su github.com/$REPO\"; exit 1; }; ",
            "T=$(mktemp -d); chmod 755 \"$T\"; trap 'rm -rf \"$T\"' EXIT; echo \"Download: $URL\"; ",
            "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/pkg.deb\" \"$URL\"; else wget -nv -O \"$T/pkg.deb\" \"$URL\"; fi || exit 1; ",
            "chmod 644 \"$T/pkg.deb\"; apt-get install -y \"$T/pkg.deb\""
        )
    };
    (rpm, $repo:literal) => {
        concat!(
            "A=$(uname -m); REPO=", $repo, "; ",
            "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' \"$1\"; else wget -qO- \"$1\"; fi; }; ",
            "URL=$( { get \"https://api.github.com/repos/$REPO/releases/latest\"; get \"https://api.github.com/repos/$REPO/releases?per_page=10\"; } 2>/dev/null ",
            "| grep -oE '\"browser_download_url\": *\"[^\"]+\\.'\"$A\"'\\.rpm\"' | grep -v debug | head -n1 | sed -E 's/.*\"(https[^\"]+)\"$/\\1/' ); ",
            "[ -n \"$URL\" ] || { echo \"✖ Nessun pacchetto .rpm per $A su github.com/$REPO\"; exit 1; }; ",
            "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; echo \"Download: $URL\"; ",
            "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/pkg.rpm\" \"$URL\"; else wget -nv -O \"$T/pkg.rpm\" \"$URL\"; fi || exit 1; ",
            "dnf install -y \"$T/pkg.rpm\""
        )
    };
}

// ───────────────────────── script condivisi

const APTOS_INSTALL: &str = concat!(
    "URL='https://download.microsoft.com/download/8/6/0/860a94fa-7feb-44ef-ac79-c072d9113d69/Microsoft%20Aptos%20Fonts.zip'; ",
    "D=/usr/local/share/fonts/microsoft-aptos; ",
    "command -v unzip >/dev/null 2>&1 || { if command -v apt-get >/dev/null 2>&1; then DEBIAN_FRONTEND=noninteractive apt-get install -y unzip; else dnf install -y unzip; fi; } || exit 1; ",
    "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; ",
    "echo \"Download: $URL\"; ",
    "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/aptos.zip\" \"$URL\"; else wget -nv -O \"$T/aptos.zip\" \"$URL\"; fi || exit 1; ",
    "mkdir -p \"$D\" && unzip -o -j -q \"$T/aptos.zip\" -d \"$D\" || exit 1; ",
    "find \"$D\" -type f ! -iname '*.ttf' ! -iname '*.otf' -delete; chmod 644 \"$D\"/*; ",
    "fc-cache -f \"$D\"; echo \"Font: $(ls \"$D\" | wc -l) → $D\""
);
const APTOS_CHECK: Check = Check::Shell("ls /usr/local/share/fonts/microsoft-aptos/*.[tToO][tT][fF] >/dev/null 2>&1");
const APTOS_REMOVE: &str = "rm -rf /usr/local/share/fonts/microsoft-aptos && fc-cache -f";

const FLATHUB_CHECK: Check = Check::Shell(
    "command -v flatpak >/dev/null 2>&1 && flatpak remotes --columns=name,options 2>/dev/null | awk '$1==\"flathub\" && $0 !~ /disabled/ {f=1} END {exit !f}'",
);

const DUALBOOT: Option<Cmds> = cmds!(
    Kind::System,
    Check::Shell("[ \"$(timedatectl show -p LocalRTC --value 2>/dev/null)\" = yes ]"),
    "timedatectl set-local-rtc 1 --adjust-system-clock && timedatectl",
    "timedatectl set-local-rtc 0 --adjust-system-clock && timedatectl"
);

const CHECK_7Z: Check = Check::Shell("command -v 7z >/dev/null 2>&1 || command -v 7zz >/dev/null 2>&1");

const VSCODE_FEDORA: &str = concat!(
    "rpm --import https://packages.microsoft.com/keys/microsoft.asc && ",
    "printf '%s\\n' '[code]' 'name=Visual Studio Code' 'baseurl=https://packages.microsoft.com/yumrepos/vscode' 'enabled=1' 'autorefresh=1' 'type=rpm-md' 'gpgcheck=1' 'gpgkey=https://packages.microsoft.com/keys/microsoft.asc' > /etc/yum.repos.d/vscode.repo && ",
    "dnf check-update --refresh >/dev/null; dnf install -y code"
);

const BRAVE_INSTALL: &str = concat!(
    "command -v curl >/dev/null 2>&1 || { if command -v apt-get >/dev/null 2>&1; then DEBIAN_FRONTEND=noninteractive apt-get install -y curl; else dnf install -y curl; fi; }; ",
    "curl -fsS https://dl.brave.com/install.sh | sh"
);

/// App ArtCraft: scarica il pacchetto .flatpak dall'ultima release su GitHub
/// (storytold/<repo>) e lo installa. Lo stesso script vale per Ubuntu e Fedora.
macro_rules! artcraft {
    ($id:literal, $repo:literal, $app:literal, $name:literal, $desc:literal) => {{
        const C: Option<Cmds> = cmds!(
            Kind::Flatpak,
            Check::Shell(concat!("flatpak info ai.storyteller.", $app, " >/dev/null 2>&1")),
            with_flathub!(
                "ARCH=$(uname -m); REPO=", $repo, "; ",
                "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' \"$1\"; else wget -qO- \"$1\"; fi; }; ",
                "API=https://api.github.com/repos/storytold/$REPO/releases; ",
                "URL=$( { get \"$API/latest\"; get \"$API?per_page=20\"; } 2>/dev/null | grep -oE '\"browser_download_url\": *\"[^\"]+-linux-'\"$ARCH\"'\\.flatpak\"' | grep -v nightly | head -n1 | sed -E 's/.*\"(https[^\"]+)\"$/\\1/' ); ",
                "[ -n \"$URL\" ] || { echo \"✖ Nessun pacchetto Flatpak per $ARCH su github.com/storytold/$REPO\"; exit 1; }; ",
                "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; echo \"Download: $URL\"; ",
                "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/app.flatpak\" \"$URL\"; else wget -nv -O \"$T/app.flatpak\" \"$URL\"; fi || exit 1; ",
                "flatpak install -y --noninteractive --system \"$T/app.flatpak\""
            ),
            concat!("flatpak uninstall -y --noninteractive ai.storyteller.", $app)
        );
        Entry {
            id: $id,
            name: $name,
            category: "ArtCraft",
            description: $desc,
            url: concat!("https://github.com/storytold/", $repo),
            confirm: "",
            tip: "Flatpak dall'ultima versione pubblicata su GitHub. Progetto giovane, ancora in sviluppo.",
            ubuntu: C,
            fedora: C,
        }
    }};
}

// ───────────────────────── catalogo unificato

pub const CATALOG: &[Entry] = &[
    // ── Sistema
    Entry {
        id: "update",
        name: "Aggiornamento completo del sistema",
        category: "Sistema",
        description: "Aggiorna l'elenco dei pacchetti e installa tutti gli aggiornamenti disponibili, comprese le app snap e Flatpak se presenti. È il primo passo consigliato dopo l'installazione.",
        url: "",
        confirm: "",
        tip: "Ripetilo periodicamente: il pulsante «Esegui» può essere premuto ogni volta che vuoi.",
        ubuntu: cmds!(
            Kind::System,
            Check::None,
            apt!(
                "apt-get update && apt-get -y dist-upgrade && ",
                "{ command -v snap >/dev/null 2>&1 && snap refresh || true; } && ",
                "{ command -v flatpak >/dev/null 2>&1 && flatpak update -y --noninteractive || true; }"
            ),
            ""
        ),
        fedora: cmds!(
            Kind::System,
            Check::None,
            "dnf upgrade --refresh -y && { command -v flatpak >/dev/null 2>&1 && flatpak update -y --noninteractive || true; }",
            ""
        ),
    },
    Entry {
        id: "upgrade-reboot",
        name: "Aggiorna e riavvia",
        category: "Sistema",
        description: "Scarica gli aggiornamenti e riavvia il computer per applicarli: il metodo più sicuro per il primo aggiornamento dopo l'installazione (su Fedora con dnf offline-upgrade).",
        url: "",
        confirm: "Il computer verrà riavviato subito dopo aver scaricato gli aggiornamenti. Salva il tuo lavoro prima di continuare.",
        tip: "Chiudi gli altri programmi prima di procedere.",
        ubuntu: cmds!(Kind::System, Check::None, apt!("apt-get update && apt-get -y dist-upgrade && systemctl reboot"), ""),
        fedora: cmds!(
            Kind::System,
            Check::None,
            "{ dnf offline-upgrade download -y && dnf offline-upgrade reboot -y; } || { dnf upgrade --offline -y && dnf offline reboot -y; }",
            ""
        ),
    },
    Entry {
        id: "cleanup",
        name: "Pulizia pacchetti non più necessari",
        category: "Sistema",
        description: "Rimuove le dipendenze rimaste orfane e svuota la cache del gestore dei pacchetti.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: cmds!(Kind::System, Check::None, apt!("apt-get -y autoremove && apt-get clean"), ""),
        fedora: cmds!(Kind::System, Check::None, "dnf autoremove -y && dnf clean all", ""),
    },
    // ── Repository
    Entry {
        id: "repos",
        name: "Repository aggiuntivi",
        category: "Repository",
        description: "Attiva i repository con il software che la distribuzione non include di serie (codec, driver, giochi…): universe, multiverse e restricted su Ubuntu, RPM Fusion free e nonfree su Fedora.",
        url: "",
        confirm: "",
        tip: "Su Fedora la versione di RPM Fusion viene scelta in automatico con $(rpm -E %fedora).",
        ubuntu: cmds!(
            Kind::Repo,
            Check::Shell("grep -rqsE '^[^#]*multiverse' /etc/apt/sources.list /etc/apt/sources.list.d/"),
            apt!(
                "command -v add-apt-repository >/dev/null 2>&1 || apt-get install -y software-properties-common; ",
                "add-apt-repository -y universe && add-apt-repository -y multiverse && add-apt-repository -y restricted && apt-get update"
            ),
            ""
        ),
        fedora: cmds!(
            Kind::Repo,
            Check::Pkg(&["rpmfusion-free-release", "rpmfusion-nonfree-release"]),
            concat!(
                "dnf install -y https://download1.rpmfusion.org/free/fedora/rpmfusion-free-release-$(rpm -E %fedora).noarch.rpm ",
                "https://download1.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-$(rpm -E %fedora).noarch.rpm"
            ),
            "dnf remove -y rpmfusion-free-release rpmfusion-nonfree-release"
        ),
    },
    Entry {
        id: "flatpak",
        name: "Flatpak e Flathub",
        category: "Repository",
        description: "Installa Flatpak (se manca) e abilita Flathub, il principale archivio di applicazioni Flatpak. Serve per le app di ArtCraft e per tanti altri programmi.",
        url: "https://flathub.org/",
        confirm: "",
        tip: "Le applicazioni Flatpak compaiono nel menu dopo il prossimo accesso.",
        ubuntu: cmds!(Kind::Repo, FLATHUB_CHECK, with_flathub!("true"), "flatpak remote-delete --force flathub"),
        fedora: cmds!(Kind::Repo, FLATHUB_CHECK, with_flathub!("flatpak remote-modify --no-filter flathub >/dev/null 2>&1; true"), "flatpak remote-delete --force flathub"),
    },
    // ── Codec e formati
    Entry {
        id: "codecs",
        name: "Codec multimediali",
        category: "Codec e formati",
        description: "Codec audio e video per riprodurre praticamente ogni formato: ubuntu-restricted-extras (con i font Microsoft) su Ubuntu, FFmpeg completo e gruppo multimedia di RPM Fusion su Fedora.",
        url: "",
        confirm: "",
        tip: "Su Ubuntu l'EULA dei font Microsoft viene accettata automaticamente. Su Fedora serve RPM Fusion.",
        ubuntu: cmds!(
            Kind::Apt,
            Check::Pkg(&["ubuntu-restricted-extras"]),
            apt!(
                "echo 'ttf-mscorefonts-installer msttcorefonts/accepted-mscorefonts-eula select true' | debconf-set-selections; ",
                "apt-get update && apt-get install -y ubuntu-restricted-extras"
            ),
            apt_rm!("ubuntu-restricted-extras")
        ),
        fedora: cmds!(
            Kind::Dnf,
            Check::Pkg(&["ffmpeg"]),
            need_rpmfusion!(
                "dnf swap -y ffmpeg-free ffmpeg --allowerasing && ",
                "dnf update -y @multimedia --setopt=install_weak_deps=False --exclude=PackageKit-gstreamer-plugin"
            ),
            "dnf swap -y ffmpeg ffmpeg-free --allowerasing"
        ),
    },
    Entry {
        id: "archives",
        name: "Supporto archivi (zip, 7z, RAR)",
        category: "Codec e formati",
        description: "Strumenti per aprire praticamente ogni archivio compresso: unzip, 7-Zip e il supporto RAR.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: cmds!(
            Kind::Apt,
            CHECK_7Z,
            apt!(
                "apt-get install -y unzip && ",
                "{ apt-get install -y 7zip 7zip-rar || apt-get install -y 7zip || apt-get install -y p7zip-full p7zip-rar; }"
            ),
            apt_rm!("7zip-rar", "p7zip-rar")
        ),
        fedora: cmds!(
            Kind::Dnf,
            CHECK_7Z,
            need_rpmfusion!("dnf install -y unzip p7zip p7zip-plugins unrar"),
            dnf_rm!("p7zip-plugins", "unrar")
        ),
    },
    // ── Essenziali
    Entry {
        id: "fonts",
        name: "Font Caladea e Carlito",
        category: "Essenziali",
        description: "Font metricamente compatibili con Cambria e Calibri: i documenti di Microsoft Office si aprono in LibreOffice senza sballare l'impaginazione.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("fonts-crosextra-caladea", "fonts-crosextra-carlito"),
        fedora: dnf_pkg!("google-crosextra-caladea-fonts", "google-crosextra-carlito-fonts"),
    },
    Entry {
        id: "aptos",
        name: "Font Aptos di Microsoft",
        category: "Essenziali",
        description: "Aptos è il carattere predefinito di Microsoft Office: installarlo fa apparire i documenti di Word, Excel e PowerPoint come sono stati scritti. Il pacchetto viene scaricato dal sito di Microsoft.",
        url: "https://www.microsoft.com/en-us/download/details.aspx?id=106087",
        confirm: "",
        tip: "Si usa in LibreOffice e in tutti i programmi. Il pacchetto di Microsoft è gratuito.",
        ubuntu: cmds!(Kind::Script, APTOS_CHECK, APTOS_INSTALL, APTOS_REMOVE),
        fedora: cmds!(Kind::Script, APTOS_CHECK, APTOS_INSTALL, APTOS_REMOVE),
    },
    Entry {
        id: "curl",
        name: "curl",
        category: "Essenziali",
        description: "Strumento da riga di comando per trasferire dati da/verso URL. Serve anche per lo script di installazione di Brave.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("curl"),
        fedora: dnf_pkg!("curl"),
    },
    Entry {
        id: "java",
        name: "Java (OpenJDK)",
        category: "Essenziali",
        description: "Ambiente di esecuzione Java, necessario per numerosi programmi (anche professionali). Viene scelta la versione più recente disponibile.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: cmds!(
            Kind::Apt,
            Check::Shell("command -v java >/dev/null 2>&1"),
            apt!("apt-get install -y openjdk-25-jre || apt-get install -y openjdk-21-jre || apt-get install -y default-jre"),
            apt_rm!("openjdk-25-jre", "openjdk-21-jre", "default-jre")
        ),
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("command -v java >/dev/null 2>&1"),
            "dnf install -y java-25-openjdk || dnf install -y java-21-openjdk || dnf install -y java-latest-openjdk",
            dnf_rm!("java-25-openjdk", "java-21-openjdk", "java-latest-openjdk")
        ),
    },
    Entry {
        id: "libfuse2",
        name: "Supporto AppImage (FUSE 2)",
        category: "Essenziali",
        description: "Libreria necessaria per avviare i programmi distribuiti in formato AppImage: libfuse2 su Ubuntu, fuse-libs su Fedora.",
        url: "",
        confirm: "",
        tip: "Su Ubuntu 24.04 e successive il pacchetto si chiama libfuse2t64: il programma sceglie quello giusto.",
        ubuntu: cmds!(
            Kind::Apt,
            Check::PkgAny(&["libfuse2t64", "libfuse2"]),
            apt!("apt-get install -y libfuse2t64 || apt-get install -y libfuse2"),
            apt_rm!("libfuse2t64", "libfuse2")
        ),
        fedora: dnf_pkg!("fuse-libs"),
    },
    // ── Messaggistica
    Entry {
        id: "telegram",
        name: "Telegram Desktop",
        category: "Messaggistica",
        description: "Client ufficiale di Telegram: snap su Ubuntu, Flatpak da Flathub su Fedora.",
        url: "https://desktop.telegram.org/",
        confirm: "",
        tip: "",
        ubuntu: snap!("telegram-desktop"),
        fedora: cmds!(
            Kind::Flatpak,
            Check::Shell("flatpak info org.telegram.desktop >/dev/null 2>&1"),
            with_flathub!("flatpak install -y --noninteractive flathub org.telegram.desktop"),
            "flatpak uninstall -y --noninteractive org.telegram.desktop"
        ),
    },
    // ── Browser
    Entry {
        id: "chrome",
        name: "Google Chrome",
        category: "Browser",
        description: "Scarica il pacchetto ufficiale di Google e lo installa, aggiungendo anche il repository per gli aggiornamenti.",
        url: "https://www.google.com/chrome/",
        confirm: "",
        tip: "",
        ubuntu: cmds!(
            Kind::Deb,
            Check::Pkg(&["google-chrome-stable"]),
            apt!(
                "set -e; T=$(mktemp -d); cd \"$T\"; ",
                "wget -nv https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb; ",
                "apt-get install -y ./google-chrome-stable_current_amd64.deb; cd /; rm -rf \"$T\""
            ),
            apt_rm!("google-chrome-stable")
        ),
        fedora: cmds!(
            Kind::Dnf,
            Check::Pkg(&["google-chrome-stable"]),
            "dnf install -y https://dl.google.com/linux/direct/google-chrome-stable_current_x86_64.rpm",
            dnf_rm!("google-chrome-stable")
        ),
    },
    Entry {
        id: "brave",
        name: "Brave",
        category: "Browser",
        description: "Browser orientato alla privacy. Si installa con lo script ufficiale: curl -fsS https://dl.brave.com/install.sh | sh",
        url: "https://brave.com/linux/",
        confirm: "",
        tip: "Richiede curl (viene installato automaticamente se manca).",
        ubuntu: cmds!(Kind::Script, Check::Pkg(&["brave-browser"]), BRAVE_INSTALL, apt_rm!("brave-browser")),
        fedora: cmds!(Kind::Script, Check::Pkg(&["brave-browser"]), BRAVE_INSTALL, dnf_rm!("brave-browser")),
    },
    Entry {
        id: "vivaldi",
        name: "Vivaldi",
        category: "Browser",
        description: "Browser altamente personalizzabile. Scarica il pacchetto dal sito ufficiale, poi installalo con il pulsante «Installa il pacchetto scaricato».",
        url: "https://vivaldi.com/it/download/",
        confirm: "",
        tip: "",
        ubuntu: web!(Kind::Web, Check::PkgAny(&["vivaldi-stable", "vivaldi-snapshot"]), apt_rm!("vivaldi-stable", "vivaldi-snapshot")),
        fedora: web!(Kind::Web, Check::PkgAny(&["vivaldi-stable", "vivaldi-snapshot"]), dnf_rm!("vivaldi-stable", "vivaldi-snapshot")),
    },
    Entry {
        id: "edge",
        name: "Microsoft Edge",
        category: "Browser",
        description: "Il browser di Microsoft. Scarica il pacchetto dal sito ufficiale, poi installalo con il pulsante «Installa il pacchetto scaricato».",
        url: "https://www.microsoft.com/it-it/edge/download",
        confirm: "",
        tip: "",
        ubuntu: web!(
            Kind::Web,
            Check::PkgAny(&["microsoft-edge-stable", "microsoft-edge-beta", "microsoft-edge-dev"]),
            apt_rm!("microsoft-edge-stable", "microsoft-edge-beta", "microsoft-edge-dev")
        ),
        fedora: web!(
            Kind::Web,
            Check::PkgAny(&["microsoft-edge-stable", "microsoft-edge-beta", "microsoft-edge-dev"]),
            dnf_rm!("microsoft-edge-stable", "microsoft-edge-beta", "microsoft-edge-dev")
        ),
    },
    Entry {
        id: "operagx",
        name: "Opera GX",
        category: "Browser",
        description: "Il browser per gamer di Opera. Scarica il pacchetto dal sito ufficiale, poi installalo con il pulsante «Installa il pacchetto scaricato».",
        url: "https://www.opera.com/it/gx",
        confirm: "",
        tip: "",
        ubuntu: web!(
            Kind::Web,
            Check::Shell("dpkg-query -W -f='${Package} ${db:Status-Status}\\n' 'opera-gx*' 2>/dev/null | grep -q ' installed$'"),
            apt!("apt-get remove -y $(dpkg-query -W -f='${Package}\\n' 'opera-gx*' 2>/dev/null)")
        ),
        fedora: web!(
            Kind::Web,
            Check::Shell("rpm -qa 'opera-gx*' 2>/dev/null | grep -q ."),
            "dnf remove -y $(rpm -qa --qf '%{NAME}\\n' 'opera-gx*')"
        ),
    },
    // ── P2P
    Entry {
        id: "amule",
        name: "aMule (eMule)",
        category: "P2P",
        description: "Client per le reti eD2k e Kad, l'equivalente Linux di eMule.",
        url: "",
        confirm: "",
        tip: "Per i torrent sia Ubuntu sia Fedora includono già Transmission.",
        ubuntu: apt_pkg!("amule"),
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("rpm -q amule >/dev/null 2>&1 || flatpak info org.amule.aMule >/dev/null 2>&1"),
            concat!("dnf install -y amule || { ", with_flathub!("flatpak install -y --noninteractive flathub org.amule.aMule"), "; }"),
            "rpm -q amule >/dev/null 2>&1 && dnf remove -y amule; flatpak info org.amule.aMule >/dev/null 2>&1 && flatpak uninstall -y --noninteractive org.amule.aMule; true"
        ),
    },
    // ── Ufficio e grafica
    Entry {
        id: "lobase",
        name: "LibreOffice Base",
        category: "Ufficio e grafica",
        description: "Il database della suite LibreOffice, non incluso nell'installazione predefinita.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("libreoffice-base"),
        fedora: dnf_pkg!("libreoffice-base"),
    },
    Entry {
        id: "gimp",
        name: "GIMP + plugin G'MIC",
        category: "Ufficio e grafica",
        description: "Fotoritocco e grafica raster, con la raccolta di filtri G'MIC.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: cmds!(
            Kind::Snap,
            Check::Snap(&["gimp"]),
            "snap install gimp && snap install gimp-plugins-gmic",
            "snap remove gimp-plugins-gmic; snap remove gimp"
        ),
        fedora: cmds!(Kind::Dnf, Check::Pkg(&["gimp"]), "dnf install -y gimp && { dnf install -y gmic-gimp || true; }", dnf_rm!("gmic-gimp", "gimp")),
    },
    Entry {
        id: "inkscape",
        name: "Inkscape",
        category: "Ufficio e grafica",
        description: "Grafica vettoriale professionale (SVG).",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: snap!("inkscape"),
        fedora: dnf_pkg!("inkscape"),
    },
    Entry {
        id: "blender",
        name: "Blender",
        category: "Ufficio e grafica",
        description: "Modellazione, animazione e rendering 3D.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: snap!("blender", classic),
        fedora: dnf_pkg!("blender"),
    },
    Entry {
        id: "sketchcraft",
        name: "SketchCraft",
        category: "Ufficio e grafica",
        description: "Modellazione 3D semplice e gratuita: disegni una pianta, la estrudi e progetti casa, mobili o oggetti da stampare in 3D. Apre i file di SketchUp, crea tavole quotate e distinte di taglio.",
        url: "https://github.com/jasonsutter87/sketchcraft",
        confirm: "",
        tip: "Pacchetto ufficiale dall'ultima versione pubblicata su GitHub; poi si aggiorna da solo.",
        ubuntu: cmds!(
            Kind::Deb,
            Check::Shell("dpkg-query -W -f='${Package} ${db:Status-Status}\\n' 2>/dev/null | grep -iE '^sketch-?craft[^ ]* installed$' >/dev/null"),
            gh_release!(deb, "jasonsutter87/sketchcraft"),
            apt!("P=$(dpkg-query -W -f='${Package} ${db:Status-Status}\\n' 2>/dev/null | grep -iE '^sketch-?craft[^ ]* installed$' | cut -d' ' -f1); [ -n \"$P\" ] && apt-get remove -y $P; true")
        ),
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("rpm -qa --qf '%{NAME}\\n' 2>/dev/null | grep -qiE '^sketch-?craft'"),
            gh_release!(rpm, "jasonsutter87/sketchcraft"),
            "P=$(rpm -qa --qf '%{NAME}\\n' | grep -iE '^sketch-?craft'); [ -n \"$P\" ] && dnf remove -y $P; true"
        ),
    },
    // ── Svago e multimedia
    Entry {
        id: "calibre",
        name: "Calibre",
        category: "Svago e multimedia",
        description: "Gestione e conversione della libreria di ebook.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("calibre"),
        fedora: dnf_pkg!("calibre"),
    },
    Entry {
        id: "vlc",
        name: "VLC",
        category: "Svago e multimedia",
        description: "Il lettore multimediale che apre praticamente tutto.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: snap!("vlc"),
        fedora: dnf_pkg!("vlc"),
    },
    Entry {
        id: "brasero",
        name: "Brasero",
        category: "Svago e multimedia",
        description: "Masterizzazione di CD e DVD.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("brasero"),
        fedora: dnf_pkg!("brasero"),
    },
    Entry {
        id: "kdenlive",
        name: "Kdenlive",
        category: "Svago e multimedia",
        description: "Editor video non lineare.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: snap!("kdenlive"),
        fedora: dnf_pkg!("kdenlive"),
    },
    Entry {
        id: "audacity",
        name: "Audacity",
        category: "Svago e multimedia",
        description: "Registrazione ed editing audio.",
        url: "",
        confirm: "",
        tip: "Su Ubuntu viene collegata anche l'interfaccia ALSA (snap connect audacity:alsa).",
        ubuntu: cmds!(Kind::Snap, Check::Snap(&["audacity"]), "snap install audacity && snap connect audacity:alsa", "snap remove audacity"),
        fedora: dnf_pkg!("audacity"),
    },
    Entry {
        id: "obs",
        name: "OBS Studio",
        category: "Svago e multimedia",
        description: "Registrazione dello schermo e streaming dal vivo.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("obs-studio"),
        fedora: dnf_pkg!("obs-studio"),
    },
    // ── Coding
    Entry {
        id: "vscode",
        name: "Visual Studio Code",
        category: "Coding",
        description: "Editor di codice di Microsoft: snap classic su Ubuntu, repository ufficiale di Microsoft su Fedora.",
        url: "https://code.visualstudio.com/",
        confirm: "",
        tip: "",
        ubuntu: cmds!(
            Kind::Snap,
            Check::Shell("snap list code >/dev/null 2>&1 || dpkg-query -W -f='${db:Status-Status}' code 2>/dev/null | grep -qx installed"),
            "snap install code --classic",
            "snap remove code"
        ),
        fedora: cmds!(Kind::Dnf, Check::Pkg(&["code"]), VSCODE_FEDORA, dnf_rm!("code")),
    },
    // ── Giochi
    Entry {
        id: "steam",
        name: "Steam",
        category: "Giochi",
        description: "La piattaforma di giochi di Valve: pacchetto ufficiale su Ubuntu, RPM Fusion nonfree su Fedora.",
        url: "https://store.steampowered.com/about/",
        confirm: "",
        tip: "Dopo il primo avvio: Steam → Impostazioni → Compatibilità → attiva «Steam Play per tutti gli altri titoli» e scegli l'ultima versione di Proton.",
        ubuntu: cmds!(
            Kind::Deb,
            Check::PkgAny(&["steam-launcher", "steam-installer", "steam"]),
            apt!(
                "set -e; T=$(mktemp -d); cd \"$T\"; ",
                "wget -nv -O steam.deb https://cdn.akamai.steamstatic.com/client/installer/steam.deb; ",
                "apt-get install -y ./steam.deb; cd /; rm -rf \"$T\""
            ),
            apt_rm!("steam-launcher", "steam-installer")
        ),
        fedora: cmds!(Kind::Dnf, Check::Pkg(&["steam"]), need_rpmfusion!("dnf install -y steam"), dnf_rm!("steam")),
    },
    // ── Utility
    Entry {
        id: "pkgmanager",
        name: "Gestore pacchetti grafico avanzato",
        category: "Utility",
        description: "Interfaccia grafica completa per cercare, installare e rimuovere pacchetti: Synaptic su Ubuntu, dnfdragora su Fedora.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("synaptic"),
        fedora: dnf_pkg!("dnfdragora"),
    },
    Entry {
        id: "buildtools",
        name: "Strumenti di compilazione",
        category: "Utility",
        description: "Compilatori (gcc, g++), make e librerie per compilare software dai sorgenti: build-essential su Ubuntu, gruppo development-tools su Fedora.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("build-essential"),
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("command -v gcc >/dev/null 2>&1 && command -v make >/dev/null 2>&1"),
            "dnf group install -y development-tools || dnf groupinstall -y 'Development Tools'",
            "dnf group remove -y development-tools || dnf groupremove -y 'Development Tools'"
        ),
    },
    Entry {
        id: "boxsentry",
        name: "BoxSentry",
        category: "Utility",
        description: "Controllo di sicurezza e privacy di Marco's Box: verifica aggiornamenti, firewall, cifratura, browser e rete di casa, cerca i leak di dati personali e spiega passo per passo come risolvere ogni problema.",
        url: "https://github.com/marcogiannini/boxsentry",
        confirm: "",
        tip: "Un altro programma di Marco's Box. Tutti i controlli funzionano senza permessi di amministratore.",
        ubuntu: cmds!(Kind::Deb, Check::Pkg(&["boxsentry"]), gh_release!(deb, "marcogiannini/boxsentry"), apt_rm!("boxsentry")),
        fedora: cmds!(Kind::Dnf, Check::Pkg(&["boxsentry"]), gh_release!(rpm, "marcogiannini/boxsentry"), dnf_rm!("boxsentry")),
    },
    // ── Suggerimenti
    Entry {
        id: "dualboot",
        name: "Orario corretto in dual boot con Windows",
        category: "Suggerimenti",
        description: "Imposta l'orologio hardware sull'ora locale, come fa Windows, così l'orario non si sfasa passando da un sistema all'altro.",
        url: DUALBOOT_URL,
        confirm: "",
        tip: "Serve solo se sullo stesso PC hai anche Windows. «Disattiva» ripristina l'impostazione predefinita di Linux (UTC).",
        ubuntu: DUALBOOT,
        fedora: DUALBOOT,
    },
    Entry {
        id: "gnome",
        name: "Personalizziamo un po' GNOME",
        category: "Suggerimenti",
        description: "Estensioni, temi e ritocchi per rendere GNOME più comodo: tutto spiegato nell'articolo dedicato di Marco's Box.",
        url: "https://www.marcosbox.com/2025/04/08/personalizziamo-un-po-gnome-versione-2025/",
        confirm: "",
        tip: "",
        ubuntu: web!(Kind::Guide, Check::None, ""),
        fedora: web!(Kind::Guide, Check::None, ""),
    },
    Entry {
        id: "f-extra",
        name: "Fedora Post-Install Guide (extra)",
        category: "Suggerimenti",
        description: "Per ulteriori ottimizzazioni (driver, firmware, prestazioni) la guida di Fedora rimanda a una raccolta esterna e molto completa.",
        url: "https://github.com/devangshekhawat/Fedora-43-Post-Install-Guide",
        confirm: "",
        tip: "",
        ubuntu: None,
        fedora: web!(Kind::Guide, Check::None, ""),
    },
    // ── ArtCraft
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

    /// Ogni script deve essere valido per bash, ogni id unico e ogni voce presente su entrambe le distro
    /// (salvo i collegamenti specifici di una sola guida).
    #[test]
    fn catalogo_coerente() {
        let mut ids = HashSet::new();
        for e in CATALOG {
            assert!(ids.insert(e.id), "id duplicato {}", e.id);
            assert!(CATEGORIES.iter().any(|c| c.0 == e.category), "categoria sconosciuta {}", e.category);
            if e.id != "f-extra" {
                assert!(e.ubuntu.is_some() && e.fedora.is_some(), "{} non è disponibile su entrambe le distro", e.id);
            }
            for c in [e.ubuntu, e.fedora].into_iter().flatten() {
                let checks: &[&str] = match c.check {
                    Check::Shell(s) => &[s],
                    _ => &[],
                };
                for script in [c.install, c.remove].iter().chain(checks.iter()) {
                    if script.is_empty() {
                        continue;
                    }
                    let st = std::process::Command::new("bash").args(["-n", "-c", script]).status().unwrap();
                    assert!(st.success(), "script non valido in {}: {}", e.id, script);
                }
            }
        }
        for g in GUIDES {
            assert_eq!(g.ordered().len(), g.items().count(), "elementi fuori categoria in {}", g.distro);
            for r in g.recommended {
                assert!(g.find(r).is_some(), "consigliato inesistente {r}");
            }
        }
    }
}
