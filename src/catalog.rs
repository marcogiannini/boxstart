//! Catalogo di programmi e suggerimenti tratto dalle guide post-installazione
//! di Marco's Box (https://www.marcosbox.com) per Ubuntu e Fedora.

pub const SITE_URL: &str = "https://www.marcosbox.com/";
/// Donazioni per Marco's Box.
/// Autore e contatto.
pub const AUTHOR: &str = "Marco Giannini";
pub const EMAIL: &str = "info@marcosbox.com";
pub const KOFI_URL: &str = "https://ko-fi.com/marcosbox";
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
        let mut c = match f {
            Family::Ubuntu => self.ubuntu,
            Family::Fedora => self.fedora,
        }?;
        // le personalizzazioni di GNOME solo dove c'è GNOME
        if self.category == "Desktop GNOME" && !gnome_desktop() {
            return None;
        }
        // derivate senza snap (Linux Mint, Pop!_OS…): al posto della snap, la versione Flatpak
        if f == Family::Ubuntu && c.kind == Kind::Snap && !snap_available() {
            c = nosnap(self.id)?;
        }
        // Linux Mint ha i suoi metapacchetti (codec)
        if f == Family::Ubuntu && is_mint() {
            if let Some(m) = mint(self.id) {
                c = m;
            }
        }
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

/// Il desktop è GNOME? No su Linux Mint (Cinnamon, MATE, Xfce), su Pop!_OS (COSMIC) e quando
/// `XDG_CURRENT_DESKTOP` indica un altro desktop (KDE, Xfce…). Se la variabile manca (riga di
/// comando via ssh, container) le voci restano visibili. `BOXSTART_DESKTOP` la sostituisce (test).
pub fn gnome_desktop() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        let id = crate::runner::os_info().id.to_ascii_lowercase();
        if is_mint() || id == "pop" {
            return false;
        }
        let de = std::env::var("BOXSTART_DESKTOP").or_else(|_| std::env::var("XDG_CURRENT_DESKTOP")).unwrap_or_default();
        de.trim().is_empty() || de.to_ascii_uppercase().split(':').any(|d| d == "GNOME" || d == "UBUNTU" || d == "UNITY")
    })
}

/// Linux Mint (anche LMDE)? `BOXSTART_MINT=0|1` forza la scelta (test).
pub fn is_mint() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| match std::env::var("BOXSTART_MINT").as_deref() {
        Ok("0") => false,
        Ok("1") => true,
        _ => {
            ["linuxmint", "lmde"].contains(&crate::runner::os_info().id.to_ascii_lowercase().as_str())
                || std::path::Path::new("/etc/linuxmint/info").exists()
                || std::fs::read_to_string("/etc/lsb-release").is_ok_and(|t| t.lines().any(|l| l.trim() == "DISTRIB_ID=LinuxMint"))
        }
    })
}

/// Snap è utilizzabile su questo sistema? No su Linux Mint (che lo blocca con
/// `nosnap.pref`), su Pop!_OS e su qualsiasi sistema senza il comando `snap`.
/// `BOXSTART_SNAP=0|1` forza la scelta (test).
pub fn snap_available() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| match std::env::var("BOXSTART_SNAP").as_deref() {
        Ok("0") => false,
        Ok("1") => true,
        _ => {
            let blocked = std::path::Path::new("/etc/apt/preferences.d/nosnap.pref").exists();
            let has_snap = ["/usr/bin/snap", "/snap/bin/snap"].iter().any(|p| std::path::Path::new(p).exists());
            has_snap && !blocked
        }
    })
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

use std::sync::RwLock;

/// Catalogo in uso: quello interno, eventualmente modificato dal catalogo online.
static ENTRIES: RwLock<Option<&'static [Entry]>> = RwLock::new(None);
static RESOLVED: [RwLock<Option<&'static [Item]>>; 2] = [RwLock::new(None), RwLock::new(None)];

fn entries() -> &'static [Entry] {
    ENTRIES.read().unwrap().unwrap_or(CATALOG)
}

/// Applica (o toglie, con `None`) il catalogo online. Restituisce gli avvisi sulle voci scartate.
pub fn set_overlay(o: Option<&crate::remote::Overlay>) -> Vec<String> {
    let (list, warn) = match o {
        Some(o) => o.apply(CATALOG),
        None => (CATALOG.to_vec(), Vec::new()),
    };
    *ENTRIES.write().unwrap() = Some(Box::leak(list.into_boxed_slice()));
    for r in &RESOLVED {
        *r.write().unwrap() = None;
    }
    crate::remote::set_texts(o);
    crate::remote::set_nosnap(o);
    warn
}

/// Legge e applica il testo di un catalogo online. Errore = resta il catalogo attuale.
pub fn load_overlay(text: &str) -> Result<Vec<String>, String> {
    let o = crate::remote::Overlay::parse(text)?;
    Ok(set_overlay(Some(&o)))
}

impl Guide {
    /// Tutti gli elementi disponibili per questa distribuzione.
    pub fn items(&'static self) -> impl Iterator<Item = &'static Item> + Clone {
        let idx = match self.family {
            Family::Ubuntu => 0,
            Family::Fedora => 1,
        };
        let cached = *RESOLVED[idx].read().unwrap();
        let list = match cached {
            Some(l) => l,
            None => {
                let fam = self.family;
                let l: &'static [Item] = Box::leak(entries().iter().filter_map(|e| e.resolve(fam)).collect::<Vec<_>>().into_boxed_slice());
                *RESOLVED[idx].write().unwrap() = Some(l);
                l
            }
        };
        list.iter()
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
    ("Driver e hardware", "🛠"),
    ("Sicurezza e backup", "☑"),
    ("Essenziali", "⚙"),
    ("Messaggistica", "💬"),
    ("Browser", "🌐"),
    ("Download e P2P", "⬇"),
    ("Ufficio e grafica", "🎨"),
    ("Svago e multimedia", "🎵"),
    ("Coding", "🖥"),
    ("Giochi", "🎮"),
    ("Desktop GNOME", "📋"),
    ("Utility", "🔧"),
    ("Suggerimenti", "ℹ"),
    ("ArtCraft", "★"),
    ("App di Marco's Box", "♥"),
];

/// Profili pronti: chiave, icona, voci da selezionare.
pub const PROFILES: &[(&str, &str, &[&str])] = &[
    ("gaming", "🎮", &["repos", "flatpak", "codecs", "archives", "steam", "obs", "telegram", "power"]),
    ("office", "📄", &["repos", "codecs", "archives", "fonts", "aptos", "lobase", "java", "calibre", "chrome"]),
    ("creative", "🎨", &["repos", "flatpak", "codecs", "gimp", "inkscape", "blender", "sketchcraft", "kdenlive", "audacity", "obs"]),
    ("developer", "🖥", &["curl", "archives", "buildtools", "java", "vscode", "flatpak", "libfuse2", "pkgmanager"]),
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
            "command -v curl >/dev/null 2>&1 || apt-get install -y curl >/dev/null 2>&1 || { apt-get update >/dev/null 2>&1 && apt-get install -y curl >/dev/null 2>&1; }; ",
            "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' ${GITHUB_TOKEN:+-H \"Authorization: Bearer $GITHUB_TOKEN\"} \"$1\"; else wget -qO- \"$1\"; fi; }; ",
            "URL=$( { get \"https://api.github.com/repos/$REPO/releases/latest\"; get \"https://api.github.com/repos/$REPO/releases?per_page=10\"; } 2>/dev/null ",
            "| grep -oE '\"browser_download_url\": *\"[^\"]+_'\"$A\"'\\.deb\"' | grep -v dbgsym | head -n1 | sed -E 's/.*\"(https[^\"]+)\"$/\\1/' ); ",
            // senza API (limite di richieste): elenco dei file dalla pagina della release
            "[ -n \"$URL\" ] || { TAG=$(curl -fsSLI -o /dev/null -w '%{url_effective}' \"https://github.com/$REPO/releases/latest\" | sed 's#.*/tag/##'); ",
            "URL=$(curl -fsSL \"https://github.com/$REPO/releases/expanded_assets/$TAG\" | grep -oE 'href=\"/[^\"]+_'\"$A\"'\\.deb\"' | grep -v dbgsym | head -n1 | sed -E 's#href=\"([^\"]+)\"#https://github.com\\1#'); }; ",
            "[ -n \"$URL\" ] || { echo \"✖ Nessun pacchetto .deb per $A su github.com/$REPO\"; exit 1; }; ",
            "T=$(mktemp -d); chmod 755 \"$T\"; trap 'rm -rf \"$T\"' EXIT; echo \"Download: $URL\"; ",
            "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/pkg.deb\" \"$URL\"; else wget -nv -O \"$T/pkg.deb\" \"$URL\"; fi || exit 1; ",
            "chmod 644 \"$T/pkg.deb\"; apt-get install -y \"$T/pkg.deb\""
        )
    };
    (rpm, $repo:literal) => {
        concat!(
            "A=$(uname -m); REPO=", $repo, "; ",
            "command -v curl >/dev/null 2>&1 || dnf install -y curl >/dev/null 2>&1; ",
            "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' ${GITHUB_TOKEN:+-H \"Authorization: Bearer $GITHUB_TOKEN\"} \"$1\"; else wget -qO- \"$1\"; fi; }; ",
            "URL=$( { get \"https://api.github.com/repos/$REPO/releases/latest\"; get \"https://api.github.com/repos/$REPO/releases?per_page=10\"; } 2>/dev/null ",
            "| grep -oE '\"browser_download_url\": *\"[^\"]+\\.'\"$A\"'\\.rpm\"' | grep -v debug | head -n1 | sed -E 's/.*\"(https[^\"]+)\"$/\\1/' ); ",
            "[ -n \"$URL\" ] || { TAG=$(curl -fsSLI -o /dev/null -w '%{url_effective}' \"https://github.com/$REPO/releases/latest\" | sed 's#.*/tag/##'); ",
            "URL=$(curl -fsSL \"https://github.com/$REPO/releases/expanded_assets/$TAG\" | grep -oE 'href=\"/[^\"]+\\.'\"$A\"'\\.rpm\"' | grep -v debug | head -n1 | sed -E 's#href=\"([^\"]+)\"#https://github.com\\1#'); }; ",
            "[ -n \"$URL\" ] || { echo \"✖ Nessun pacchetto .rpm per $A su github.com/$REPO\"; exit 1; }; ",
            "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; echo \"Download: $URL\"; ",
            "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$T/pkg.rpm\" \"$URL\"; else wget -nv -O \"$T/pkg.rpm\" \"$URL\"; fi || exit 1; ",
            "dnf install -y \"$T/pkg.rpm\""
        )
    };
}

/// Installa un'AppImage per l'utente che usa BoxStart (in `~/.local/bin`, così può aggiornarsi
/// da sola), con icona e voce nel menu. Da root senza utente (riga di comando, CI) va in /opt.
macro_rules! appimage {
    ($n:literal, $url:literal, $icon:literal, $name:literal, $comment:literal, $cats:literal) => {
        cmds!(
            Kind::Deb,
            Check::Shell(concat!("[ -x \"$HOME/.local/bin/", $n, ".AppImage\" ] || [ -x /opt/appimages/", $n, ".AppImage ]")),
            concat!(
                "N=", $n, "; ",
                "dl() { if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$2\" \"$1\"; else wget -nv -O \"$2\" \"$1\"; fi; }; ",
                "U=${PKEXEC_UID:-${SUDO_UID:-0}}; H=$(getent passwd \"$U\" | cut -d: -f6); ",
                "if [ \"$U\" != 0 ] && [ -d \"$H\" ]; then UN=$(id -un \"$U\"); B=\"$H/.local/bin\"; D=\"$H/.local/share/applications\"; I=\"$H/.local/share/icons/hicolor/256x256/apps\"; ",
                "else U=0; B=/opt/appimages; D=/usr/share/applications; I=/usr/share/icons/hicolor/256x256/apps; fi; ",
                "asu() { if [ \"$U\" = 0 ]; then \"$@\"; else runuser -u \"$UN\" -- \"$@\"; fi; }; ",
                // le AppImage hanno bisogno di libfuse2
                "if command -v apt-get >/dev/null 2>&1; then export DEBIAN_FRONTEND=noninteractive; dpkg-query -W -f='${db:Status-Status}' libfuse2t64 2>/dev/null | grep -qx installed || dpkg-query -W -f='${db:Status-Status}' libfuse2 2>/dev/null | grep -qx installed || ",
                "apt-get install -y libfuse2t64 2>/dev/null || apt-get install -y libfuse2; ",
                "elif command -v dnf >/dev/null 2>&1; then rpm -q fuse-libs >/dev/null 2>&1 || dnf install -y fuse-libs; fi; ",
                "asu mkdir -p \"$B\" \"$D\" \"$I\" || exit 1; ",
                "T=$(mktemp -d); chmod 755 \"$T\"; trap 'rm -rf \"$T\"' EXIT; echo \"Download: ", $url, "\"; ",
                "dl '", $url, "' \"$T/app\" || exit 1; ",
                "dl '", $icon, "' \"$T/icon.png\" || echo '⚠ Icona non scaricata: nel menu comparirà quella generica. Reinstalla per riprovare.'; ",
                "install -m 755 \"$T/app\" \"$B/$N.AppImage\" && { [ -s \"$T/icon.png\" ] && install -m 644 \"$T/icon.png\" \"$I/$N.png\"; true; } && ",
                "printf '%s\\n' '[Desktop Entry]' 'Type=Application' 'Name=", $name, "' 'Comment=", $comment, "' \"Exec=$B/$N.AppImage %U\" \"Icon=$N\" 'Terminal=false' 'Categories=", $cats, "' > \"$D/$N.desktop\" || exit 1; ",
                "[ \"$U\" = 0 ] || chown \"$U:$(id -g \"$U\")\" \"$B/$N.AppImage\" \"$D/$N.desktop\" \"$I/$N.png\" 2>/dev/null; ",
                // i menu rileggono le icone solo se cambia la data della cartella del tema
                "asu touch \"${I%/256x256/apps}\"; ",
                "command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database \"$D\" >/dev/null 2>&1; ",
                "echo \"✔ $B/$N.AppImage\""
            ),
            concat!(
                "N=", $n, "; U=${PKEXEC_UID:-${SUDO_UID:-0}}; H=$(getent passwd \"$U\" | cut -d: -f6); ",
                "rm -f \"$H/.local/bin/$N.AppImage\" \"$H/.local/share/applications/$N.desktop\" \"$H/.local/share/icons/hicolor/256x256/apps/$N.png\" ",
                "/opt/appimages/$N.AppImage /usr/share/applications/$N.desktop /usr/share/icons/hicolor/256x256/apps/$N.png; true"
            )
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

const FIRMWARE: &str = concat!(
    "command -v fwupdmgr >/dev/null 2>&1 || { if command -v apt-get >/dev/null 2>&1; then DEBIAN_FRONTEND=noninteractive apt-get install -y fwupd; else dnf install -y fwupd; fi; } || exit 1; ",
    "fwupdmgr refresh --force; fwupdmgr update -y --no-reboot-check; rc=$?; ",
    "[ $rc -eq 0 ] || [ $rc -eq 2 ] || exit $rc; echo 'Firmware: OK'"
);

const SWAPPINESS: Option<Cmds> = cmds!(
    Kind::System,
    Check::Shell("[ \"$(cat /proc/sys/vm/swappiness)\" -le 10 ]"),
    "echo 'vm.swappiness=10' > /etc/sysctl.d/99-boxstart-swappiness.conf && sysctl -w vm.swappiness=10",
    "rm -f /etc/sysctl.d/99-boxstart-swappiness.conf && sysctl -w vm.swappiness=60"
);

/// Punto di ripristino con Timeshift prima di ogni operazione (se Timeshift è installato e configurato).
pub const SNAPSHOT: &str = concat!(
    "if command -v timeshift >/dev/null 2>&1 && [ -s /etc/timeshift/timeshift.json ]; then ",
    "timeshift --create --scripted --comments \"BoxStart $(date '+%F %R')\" || echo '⚠ Timeshift: punto di ripristino non creato / restore point not created'; ",
    "else echo 'Timeshift non configurato: nessun punto di ripristino / Timeshift not set up: no restore point'; fi"
);

const CHECK_7Z: Check = Check::Shell("command -v 7z >/dev/null 2>&1 || command -v 7zz >/dev/null 2>&1");

macro_rules! flathub_app {
    ($app:literal) => {
        cmds!(
            Kind::Flatpak,
            Check::Shell(concat!("flatpak info ", $app, " >/dev/null 2>&1")),
            with_flathub!("flatpak install -y --noninteractive flathub ", $app),
            concat!("flatpak uninstall -y --noninteractive ", $app)
        )
    };
}

/// Visual Studio Code dal repository ufficiale di Microsoft (deb822), per le derivate senza snap:
/// la versione Flatpak è isolata e non vede compilatori e strumenti installati nel sistema.
const VSCODE_APT: &str = concat!(
    "export DEBIAN_FRONTEND=noninteractive; apt-get install -y wget gpg && ",
    "wget -qO- https://packages.microsoft.com/keys/microsoft.asc | gpg --dearmor --yes -o /usr/share/keyrings/microsoft.gpg && ",
    "printf '%s\\n' 'Types: deb' 'URIs: https://packages.microsoft.com/repos/code' 'Suites: stable' 'Components: main' ",
    "'Architectures: amd64,arm64,armhf' 'Signed-By: /usr/share/keyrings/microsoft.gpg' > /etc/apt/sources.list.d/vscode.sources && ",
    "rm -f /etc/apt/sources.list.d/vscode.list && apt-get update && apt-get install -y code"
);

/// Comandi specifici di Linux Mint.
fn mint(id: &str) -> Option<Cmds> {
    match id {
        // il metapacchetto dei codec di Mint (lo stesso del pulsante «Installa i codec multimediali»)
        "codecs" => cmds!(
            Kind::Apt,
            Check::Pkg(&["mint-meta-codecs"]),
            apt!(
                "echo 'ttf-mscorefonts-installer msttcorefonts/accepted-mscorefonts-eula select true' | debconf-set-selections; ",
                "apt-get update && apt-get install -y mint-meta-codecs"
            ),
            apt_rm!("mint-meta-codecs")
        ),
        _ => None,
    }
}

/// Comandi da usare al posto della snap sulle derivate di Ubuntu senza snap.
fn nosnap(id: &str) -> Option<Cmds> {
    if let Some(c) = crate::remote::nosnap(id) {
        return Some(c);
    }
    match id {
        "telegram" => flathub_app!("org.telegram.desktop"),
        "gimp" => cmds!(
            Kind::Flatpak,
            Check::Shell("flatpak info org.gimp.GIMP >/dev/null 2>&1"),
            with_flathub!(
                "flatpak install -y --noninteractive flathub org.gimp.GIMP && ",
                "{ flatpak install -y --noninteractive flathub org.gimp.GIMP.Plugin.GMic >/dev/null 2>&1 || true; }"
            ),
            "flatpak uninstall -y --noninteractive org.gimp.GIMP.Plugin.GMic >/dev/null 2>&1; flatpak uninstall -y --noninteractive org.gimp.GIMP"
        ),
        "inkscape" => flathub_app!("org.inkscape.Inkscape"),
        "blender" => flathub_app!("org.blender.Blender"),
        "vlc" => flathub_app!("org.videolan.VLC"),
        "kdenlive" => flathub_app!("org.kde.kdenlive"),
        "audacity" => flathub_app!("org.audacityteam.Audacity"),
        "vscode" => cmds!(
            Kind::Apt,
            Check::Shell("dpkg-query -W -f='${db:Status-Status}' code 2>/dev/null | grep -qx installed"),
            VSCODE_APT,
            apt_rm!("code")
        ),
        _ => None,
    }
}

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
                "get() { if command -v curl >/dev/null 2>&1; then curl -fsSL -H 'Accept: application/vnd.github+json' ${GITHUB_TOKEN:+-H \"Authorization: Bearer $GITHUB_TOKEN\"} \"$1\"; else wget -qO- \"$1\"; fi; }; ",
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
        description: "Codec audio e video per riprodurre praticamente ogni formato: ubuntu-restricted-extras (con i font Microsoft) su Ubuntu, il metapacchetto mint-meta-codecs su Linux Mint, FFmpeg completo e gruppo multimedia di RPM Fusion su Fedora.",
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
                "{ dnf update -y @multimedia --setopt=install_weak_deps=False --exclude=PackageKit-gstreamer-plugin || ",
                "dnf install -y @multimedia --setopt=install_weak_deps=False --exclude=PackageKit-gstreamer-plugin; }"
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
    // ── Driver e hardware
    Entry {
        id: "nvidia",
        name: "Driver NVIDIA",
        category: "Driver e hardware",
        description: "Installa i driver proprietari NVIDIA, indispensabili per giocare e per sfruttare la scheda video: ubuntu-drivers su Ubuntu, akmod-nvidia di RPM Fusion su Fedora.",
        url: "",
        confirm: "Installa i driver solo se il computer ha una scheda video NVIDIA. Al termine serve un riavvio.",
        tip: "Su Fedora, con il Secure Boot attivo, al riavvio può essere chiesto di registrare la chiave del modulo. Serve RPM Fusion.",
        ubuntu: cmds!(
            Kind::Apt,
            Check::Shell("dpkg-query -W -f='${Package} ${db:Status-Status}\\n' 'nvidia-driver-*' 2>/dev/null | grep -q ' installed$'"),
            apt!("apt-get install -y ubuntu-drivers-common && { ubuntu-drivers install || ubuntu-drivers autoinstall; }"),
            apt!("apt-get remove -y --purge '^nvidia-driver-.*' && apt-get -y autoremove")
        ),
        fedora: cmds!(
            Kind::Dnf,
            Check::Pkg(&["akmod-nvidia"]),
            need_rpmfusion!(
                "dnf install -y akmod-nvidia xorg-x11-drv-nvidia-cuda && ",
                "echo 'Attendi qualche minuto che il modulo venga compilato (akmods) prima di riavviare. / Wait a few minutes for akmods to build the module before rebooting.'"
            ),
            dnf_rm!("xorg-x11-drv-nvidia-cuda", "akmod-nvidia")
        ),
    },
    Entry {
        id: "firmware",
        name: "Aggiornamento del firmware",
        category: "Driver e hardware",
        description: "Cerca e installa gli aggiornamenti del firmware di BIOS/UEFI, SSD, dock e periferiche pubblicati dai produttori su LVFS, con fwupd.",
        url: "https://fwupd.org/",
        confirm: "",
        tip: "Alcuni aggiornamenti vengono applicati al riavvio successivo.",
        ubuntu: cmds!(Kind::System, Check::None, FIRMWARE, ""),
        fedora: cmds!(Kind::System, Check::None, FIRMWARE, ""),
    },
    Entry {
        id: "zram",
        name: "zram (swap compresso in RAM)",
        category: "Driver e hardware",
        description: "Usa una parte della RAM come swap compresso: il sistema resta reattivo anche quando la memoria scarseggia, senza consumare il disco.",
        url: "",
        confirm: "",
        tip: "Diventa attivo dal prossimo riavvio. Su Fedora è già attivo di serie.",
        ubuntu: cmds!(
            Kind::Apt,
            Check::Shell("[ -e /dev/zram0 ] || dpkg-query -W -f='${db:Status-Status}' systemd-zram-generator 2>/dev/null | grep -qx installed"),
            apt!("apt-get install -y systemd-zram-generator || apt-get install -y zram-config"),
            apt_rm!("systemd-zram-generator", "zram-config")
        ),
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("[ -e /dev/zram0 ] || rpm -q zram-generator-defaults >/dev/null 2>&1"),
            "dnf install -y zram-generator-defaults",
            dnf_rm!("zram-generator-defaults")
        ),
    },
    Entry {
        id: "swappiness",
        name: "Usa meno lo swap (swappiness 10)",
        category: "Driver e hardware",
        description: "Dice al sistema di tenere i programmi in RAM il più a lungo possibile prima di spostarli nello swap: utile soprattutto con dischi lenti o tanta RAM.",
        url: "",
        confirm: "",
        tip: "«Disattiva» ripristina il valore predefinito (60).",
        ubuntu: SWAPPINESS,
        fedora: SWAPPINESS,
    },
    Entry {
        id: "power",
        name: "Profili energetici",
        category: "Driver e hardware",
        description: "Aggiunge i profili Risparmio energetico, Bilanciato e Prestazioni al menu di sistema: sui portatili allunga la durata della batteria.",
        url: "",
        confirm: "",
        tip: "Il profilo si sceglie poi dal menu in alto a destra di GNOME.",
        ubuntu: cmds!(Kind::Apt, Check::Shell("command -v powerprofilesctl >/dev/null 2>&1"), apt!("apt-get install -y power-profiles-daemon"), ""),
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("command -v powerprofilesctl >/dev/null 2>&1"),
            "dnf install -y tuned-ppd || dnf install -y power-profiles-daemon",
            ""
        ),
    },
    // ── Sicurezza e backup
    Entry {
        id: "firewall",
        name: "Firewall",
        category: "Sicurezza e backup",
        description: "Attiva il firewall per bloccare le connessioni in entrata non richieste: ufw su Ubuntu (spento di serie), firewalld su Fedora.",
        url: "https://github.com/marcogiannini/boxsentry",
        confirm: "",
        tip: "Per un controllo completo di sicurezza e privacy prova BoxSentry, nella categoria Utility.",
        ubuntu: cmds!(
            Kind::System,
            Check::Shell("grep -q '^ENABLED=yes' /etc/ufw/ufw.conf 2>/dev/null"),
            apt!("apt-get install -y ufw && ufw default deny incoming && ufw default allow outgoing && ufw --force enable"),
            "ufw disable"
        ),
        fedora: cmds!(
            Kind::System,
            Check::Shell("systemctl is-active --quiet firewalld"),
            "dnf install -y firewalld && systemctl enable --now firewalld",
            "systemctl disable --now firewalld"
        ),
    },
    Entry {
        id: "timeshift",
        name: "Timeshift (punti di ripristino)",
        category: "Sicurezza e backup",
        description: "Salva istantanee del sistema da cui tornare indietro se un aggiornamento o un'installazione va storta. BoxStart lo usa per creare un punto di ripristino prima di ogni operazione.",
        url: "https://github.com/linuxmint/timeshift",
        confirm: "",
        tip: "Aprilo una volta per scegliere dove salvare le istantanee: da quel momento BoxStart crea un punto di ripristino prima di ogni installazione.",
        ubuntu: apt_pkg!("timeshift"),
        fedora: dnf_pkg!("timeshift"),
    },
    // ── Desktop GNOME
    Entry {
        id: "extmanager",
        name: "Extension Manager",
        category: "Desktop GNOME",
        description: "Cerca, installa e configura le estensioni di GNOME da un'applicazione, senza passare dal browser.",
        url: "https://github.com/mjakeman/extension-manager",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("gnome-shell-extension-manager"),
        fedora: cmds!(
            Kind::Flatpak,
            Check::Shell("flatpak info com.mattjakeman.ExtensionManager >/dev/null 2>&1"),
            with_flathub!("flatpak install -y --noninteractive flathub com.mattjakeman.ExtensionManager"),
            "flatpak uninstall -y --noninteractive com.mattjakeman.ExtensionManager"
        ),
    },
    Entry {
        id: "tweaks",
        name: "GNOME Tweaks (Ritocchi)",
        category: "Desktop GNOME",
        description: "Impostazioni avanzate di GNOME: caratteri, temi, pulsanti delle finestre, programmi all'avvio e altro ancora.",
        url: "",
        confirm: "",
        tip: "",
        ubuntu: apt_pkg!("gnome-tweaks"),
        fedora: dnf_pkg!("gnome-tweaks"),
    },
    Entry {
        id: "appindicator",
        name: "Icone nell'area di notifica (AppIndicator)",
        category: "Desktop GNOME",
        description: "Riporta in alto le icone di programmi come Telegram, Steam o Dropbox, che su GNOME altrimenti non si vedono.",
        url: "",
        confirm: "",
        tip: "Dopo l'installazione attivala da Estensioni o da Extension Manager (può servire uscire e rientrare).",
        ubuntu: apt_pkg!("gnome-shell-extension-appindicator"),
        fedora: dnf_pkg!("gnome-shell-extension-appindicator"),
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
        // da Fedora 44 Carlito si chiama google-carlito-fonts (fornisce ancora il vecchio nome)
        fedora: cmds!(
            Kind::Dnf,
            Check::Shell("rpm -q --whatprovides google-crosextra-caladea-fonts google-crosextra-carlito-fonts >/dev/null 2>&1"),
            "dnf install -y google-crosextra-caladea-fonts google-crosextra-carlito-fonts",
            dnf_rm!("google-crosextra-caladea-fonts", "google-crosextra-carlito-fonts", "google-carlito-fonts")
        ),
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
        description: "Client ufficiale di Telegram: snap su Ubuntu, Flatpak da Flathub su Fedora e sulle derivate senza snap (Linux Mint, Pop!_OS).",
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
                "T=$(mktemp -d); chmod 755 \"$T\"; trap 'rm -rf \"$T\"' EXIT; ",
                "wget -nv -O \"$T/chrome.deb\" https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb && ",
                "chmod 644 \"$T/chrome.deb\" && apt-get install -y \"$T/chrome.deb\""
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
        category: "Download e P2P",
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
        description: "Editor di codice di Microsoft: snap classic su Ubuntu, repository ufficiale di Microsoft su Fedora e sulle derivate senza snap (Linux Mint, Pop!_OS).",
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
                "T=$(mktemp -d); chmod 755 \"$T\"; trap 'rm -rf \"$T\"' EXIT; ",
                "wget -nv -O \"$T/steam.deb\" https://cdn.akamai.steamstatic.com/client/installer/steam.deb && ",
                "chmod 644 \"$T/steam.deb\" && apt-get install -y \"$T/steam.deb\""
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
        category: "App di Marco's Box",
        description: "Controllo di sicurezza e privacy di Marco's Box: verifica aggiornamenti, firewall, cifratura, browser e rete di casa, cerca i leak di dati personali e spiega passo per passo come risolvere ogni problema.",
        url: "https://github.com/marcogiannini/boxsentry",
        confirm: "",
        tip: "Un altro programma di Marco's Box. Tutti i controlli funzionano senza permessi di amministratore.",
        ubuntu: cmds!(Kind::Deb, Check::Pkg(&["boxsentry"]), gh_release!(deb, "marcogiannini/boxsentry"), apt_rm!("boxsentry")),
        fedora: cmds!(Kind::Dnf, Check::Pkg(&["boxsentry"]), gh_release!(rpm, "marcogiannini/boxsentry"), dnf_rm!("boxsentry")),
    },
    Entry {
        id: "boxmisura",
        name: "BoxMisura",
        category: "App di Marco's Box",
        description: "Fotografa una facciata, scrivi due misure e ottieni tutte le altre: raddrizza la foto, trova finestre, porte e balconi e calcola superfici lorde e nette.",
        url: "https://github.com/marcogiannini/boxmisura",
        confirm: "",
        tip: "Un altro programma di Marco's Box, pensato per tecnici e geometri.",
        ubuntu: cmds!(Kind::Deb, Check::Pkg(&["boxmisura"]), gh_release!(deb, "marcogiannini/boxmisura"), apt_rm!("boxmisura")),
        fedora: cmds!(Kind::Dnf, Check::Pkg(&["boxmisura"]), gh_release!(rpm, "marcogiannini/boxmisura"), dnf_rm!("boxmisura")),
    },
    Entry {
        id: "dropall",
        name: "Dropall",
        category: "Download e P2P",
        description: "Un solo programma per scaricare tutto: video e musica da YouTube e Spotify, file e torrent. Incolli il link, premi un pulsante e fa il resto.",
        url: "https://github.com/marcogiannini/dropall",
        confirm: "",
        tip: "Installato come AppImage nella tua cartella personale, così si aggiorna da solo.",
        ubuntu: appimage!(
            "dropall",
            "https://github.com/marcogiannini/dropall/releases/latest/download/dropall-linux-x86_64.AppImage",
            "https://raw.githubusercontent.com/marcogiannini/dropall/main/assets/icon.png",
            "Dropall",
            "Scarica video, musica, file e torrent",
            "AudioVideo;Network;"
        ),
        fedora: appimage!(
            "dropall",
            "https://github.com/marcogiannini/dropall/releases/latest/download/dropall-linux-x86_64.AppImage",
            "https://raw.githubusercontent.com/marcogiannini/dropall/main/assets/icon.png",
            "Dropall",
            "Scarica video, musica, file e torrent",
            "AudioVideo;Network;"
        ),
    },
    Entry {
        id: "amministrabile",
        name: "Amministrabile",
        category: "App di Marco's Box",
        description: "Gestionale condominiale: anagrafica, millesimi, preventivi, rate, incassi e consuntivi. Nessun server: i dati restano sul computer dell'amministratore.",
        url: "https://github.com/marcogiannini/condominio",
        confirm: "",
        tip: "Installato come AppImage nella tua cartella personale.",
        ubuntu: appimage!(
            "amministrabile",
            "https://github.com/marcogiannini/condominio/releases/latest/download/Amministrabile-x86_64.AppImage",
            "https://raw.githubusercontent.com/marcogiannini/condominio/main/packaging/condominio.png",
            "Amministrabile",
            "Gestionale condominiale",
            "Office;Finance;"
        ),
        fedora: appimage!(
            "amministrabile",
            "https://github.com/marcogiannini/condominio/releases/latest/download/Amministrabile-x86_64.AppImage",
            "https://raw.githubusercontent.com/marcogiannini/condominio/main/packaging/condominio.png",
            "Amministrabile",
            "Gestionale condominiale",
            "Office;Finance;"
        ),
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
        category: "Desktop GNOME",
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
    /// Ogni snap ha un'alternativa per le derivate senza snap, e gli script sono validi.
    #[test]
    fn alternative_senza_snap_e_mint() {
        let bash_ok = |sc: &str| std::process::Command::new("bash").args(["-n", "-c", sc]).status().unwrap().success();
        for e in CATALOG {
            if let Some(c) = e.ubuntu {
                if c.kind == Kind::Snap {
                    let alt = nosnap(e.id).unwrap_or_else(|| panic!("{}: manca l'alternativa senza snap", e.id));
                    assert_ne!(alt.kind, Kind::Snap, "{}", e.id);
                    assert!(bash_ok(alt.install) && bash_ok(alt.remove), "{}", e.id);
                    if let Check::Shell(sh) = alt.check {
                        assert!(bash_ok(sh), "{}", e.id);
                    }
                }
            }
        }
        let m = mint("codecs").unwrap();
        assert!(m.install.contains("mint-meta-codecs") && bash_ok(m.install));
    }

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
                    assert!(!script.contains("set -e"), "{}: set -e non funziona dentro build_script, usa &&", e.id);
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
