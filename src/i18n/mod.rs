//! Localizzazione: italiano se la lingua di sistema è l'italiano, inglese altrimenti.
//! Localization: Italian when the system language is Italian, English otherwise.

use crate::catalog::Item;
use std::sync::OnceLock;

mod de;
mod es;
mod fr;

/// Lingue dell'interfaccia. Se la lingua di sistema non è tra queste si usa l'inglese.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    It,
    En,
    Fr,
    De,
    Es,
}

/// (nome, descrizione, suggerimento, conferma) di un elemento del catalogo.
pub type ItemText = (&'static str, &'static str, &'static str, &'static str);

static LANG: OnceLock<Lang> = OnceLock::new();

fn parse(code: &str) -> Option<Lang> {
    let c = code.trim().to_lowercase();
    if c.is_empty() || c == "c" || c == "posix" || c.starts_with("c.") {
        return None;
    }
    Some(match c.get(..2)? {
        "it" => Lang::It,
        "fr" => Lang::Fr,
        "de" => Lang::De,
        "es" => Lang::Es,
        _ => Lang::En,
    })
}

/// Lingua rilevata dalle variabili d'ambiente standard; `BOXSTART_LANG` (it/en/fr/de/es) la forza.
pub fn detect() -> Lang {
    if let Some(l) = std::env::var("BOXSTART_LANG").ok().and_then(|v| parse(&v)) {
        return l;
    }
    for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if let Some(l) = v.split(':').find_map(parse) {
                return l;
            }
        }
    }
    Lang::En
}

pub fn lang() -> Lang {
    *LANG.get_or_init(detect)
}

/// Testo dell'interfaccia: italiano e inglese sono scritti nel codice,
/// francese, tedesco e spagnolo si cercano partendo dal testo inglese.
pub fn tr(it: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::It => it,
        Lang::En => en,
        Lang::Fr => fr::ui(en).unwrap_or(en),
        Lang::De => de::ui(en).unwrap_or(en),
        Lang::Es => es::ui(en).unwrap_or(en),
    }
}

/// `tr!("italiano", "english")`
#[macro_export]
macro_rules! tr {
    ($it:expr, $en:expr $(,)?) => {
        $crate::i18n::tr($it, $en)
    };
}

/// Testo con parametri nelle cinque lingue: `trf!(it, en, fr, de, es)`, ognuno una stringa di `format!`.
#[macro_export]
macro_rules! trf {
    ($it:literal, $en:literal, $fr:literal, $de:literal, $es:literal $(, $a:expr)* $(,)?) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::It => format!($it $(, $a)*),
            $crate::i18n::Lang::En => format!($en $(, $a)*),
            $crate::i18n::Lang::Fr => format!($fr $(, $a)*),
            $crate::i18n::Lang::De => format!($de $(, $a)*),
            $crate::i18n::Lang::Es => format!($es $(, $a)*),
        }
    };
}

const AC_TIP: &str = "Flatpak from the latest release published on GitHub. A young project, still in development.";

/// Testi inglesi degli elementi del catalogo: (nome, descrizione, suggerimento, conferma).
fn item_en(id: &str) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    Some(match id {
        "update" => ("Full system update", "Refreshes the package list and installs every available update, including snap and Flatpak apps when present. It's the recommended first step after installing.", "Run it regularly: you can press «Run» as often as you like.", ""),
        "upgrade-reboot" => ("Update and reboot", "Downloads the updates and reboots the computer to apply them: the safest way to do the first update after installing (dnf offline-upgrade on Fedora).", "Close other programs before proceeding.", "The computer will reboot right after downloading the updates. Save your work before continuing."),
        "cleanup" => ("Clean up unneeded packages", "Removes orphaned dependencies and empties the package manager cache.", "", ""),
        "repos" => ("Extra repositories", "Enables the repositories with software the distribution doesn't ship by default (codecs, drivers, games…): universe, multiverse and restricted on Ubuntu, RPM Fusion free and nonfree on Fedora.", "On Fedora the right RPM Fusion version is picked automatically with $(rpm -E %fedora).", ""),
        "flatpak" => ("Flatpak and Flathub", "Installs Flatpak (if missing) and enables Flathub, the main Flatpak app store. Needed for the ArtCraft apps and many other programs.", "Flatpak apps show up in the menu after your next login.", ""),
        "codecs" => ("Multimedia codecs", "Audio and video codecs to play virtually any format: ubuntu-restricted-extras (with Microsoft fonts) on Ubuntu, the mint-meta-codecs metapackage on Linux Mint, full FFmpeg and the RPM Fusion multimedia group on Fedora.", "On Ubuntu the Microsoft fonts EULA is accepted automatically. On Fedora RPM Fusion is required.", ""),
        "archives" => ("Archive support (zip, 7z, RAR)", "Tools to open virtually any compressed archive: unzip, 7-Zip and RAR support.", "", ""),
        "fonts" => ("Caladea and Carlito fonts", "Fonts metrically compatible with Cambria and Calibri: Microsoft Office documents open in LibreOffice without breaking the layout.", "", ""),
        "aptos" => ("Microsoft Aptos fonts", "Aptos is the default font of Microsoft Office: installing it makes Word, Excel and PowerPoint documents look the way they were written. The package is downloaded from Microsoft's website.", "Works in LibreOffice and every other program. Microsoft's package is free.", ""),
        "curl" => ("curl", "Command-line tool to transfer data to and from URLs. Also needed by the Brave install script.", "", ""),
        "java" => ("Java (OpenJDK)", "Java runtime environment, required by many programs (including professional ones). The newest available version is chosen.", "", ""),
        "libfuse2" => ("AppImage support (FUSE 2)", "Library required to run programs distributed as AppImage: libfuse2 on Ubuntu, fuse-libs on Fedora.", "On Ubuntu 24.04 and later the package is called libfuse2t64: the right one is chosen automatically.", ""),
        "telegram" => ("Telegram Desktop", "Official Telegram client: snap on Ubuntu, Flatpak from Flathub on Fedora and on derivatives without snap (Linux Mint, Pop!_OS).", "", ""),
        "chrome" => ("Google Chrome", "Downloads Google's official package and installs it, also adding the repository for updates.", "", ""),
        "brave" => ("Brave", "Privacy-focused browser. Installed with the official script: curl -fsS https://dl.brave.com/install.sh | sh", "Requires curl (installed automatically if missing).", ""),
        "vivaldi" => ("Vivaldi", "Highly customizable browser. Download the package from the official website, then install it with the «Install the downloaded package» button.", "", ""),
        "edge" => ("Microsoft Edge", "Microsoft's browser. Download the package from the official website, then install it with the «Install the downloaded package» button.", "", ""),
        "operagx" => ("Opera GX", "Opera's gaming browser. Download the package from the official website, then install it with the «Install the downloaded package» button.", "", ""),
        "amule" => ("aMule (eMule)", "Client for the eD2k and Kad networks, the Linux equivalent of eMule.", "For torrents, both Ubuntu and Fedora already ship Transmission.", ""),
        "lobase" => ("LibreOffice Base", "The database of the LibreOffice suite, not included in the default installation.", "", ""),
        "gimp" => ("GIMP + G'MIC plugin", "Photo editing and raster graphics, with the G'MIC filter collection.", "", ""),
        "inkscape" => ("Inkscape", "Professional vector graphics (SVG).", "", ""),
        "blender" => ("Blender", "3D modeling, animation and rendering.", "", ""),
        "calibre" => ("Calibre", "E-book library management and conversion.", "", ""),
        "vlc" => ("VLC", "The media player that opens almost anything.", "", ""),
        "brasero" => ("Brasero", "CD and DVD burning.", "", ""),
        "kdenlive" => ("Kdenlive", "Non-linear video editor.", "", ""),
        "audacity" => ("Audacity", "Audio recording and editing.", "On Ubuntu the ALSA interface is also connected (snap connect audacity:alsa).", ""),
        "obs" => ("OBS Studio", "Screen recording and live streaming.", "", ""),
        "vscode" => ("Visual Studio Code", "Microsoft's code editor: classic snap on Ubuntu, Microsoft's official repository on Fedora and on derivatives without snap (Linux Mint, Pop!_OS).", "", ""),
        "steam" => ("Steam", "Valve's gaming platform: official package on Ubuntu, RPM Fusion nonfree on Fedora.", "After the first launch: Steam → Settings → Compatibility → enable «Steam Play for all other titles» and pick the latest Proton version.", ""),
        "pkgmanager" => ("Advanced graphical package manager", "A full graphical interface to search, install and remove packages: Synaptic on Ubuntu, dnfdragora on Fedora.", "", ""),
        "buildtools" => ("Build tools", "Compilers (gcc, g++), make and libraries to build software from source: build-essential on Ubuntu, the development-tools group on Fedora.", "", ""),
        "sketchcraft" => ("SketchCraft", "Simple, free 3D modeling: draw a floor plan, pull it up and design your home, furniture or things to 3D print. Opens SketchUp files, makes dimensioned drawings and cut lists.", "Official package from the latest release published on GitHub; it then updates itself.", ""),
        "boxsentry" => ("BoxSentry", "Security and privacy check by Marco's Box: verifies updates, firewall, encryption, browsers and your home network, looks for personal data leaks and explains step by step how to fix every issue.", "Another program by Marco's Box. All checks work without administrator rights.", ""),
        "boxmisura" => ("BoxMisura", "Take a photo of a façade, enter two measurements and get all the others: it straightens the photo, finds windows, doors and balconies and computes gross and net areas.", "Another program by Marco's Box, designed for surveyors and technicians.", ""),
        "dropall" => ("Dropall", "One program to download everything: videos and music from YouTube and Spotify, files and torrents. Paste the link, press a button and it does the rest.", "Installed as an AppImage in your home folder, so it updates itself.", ""),
        "amministrabile" => ("Amministrabile", "Condominium management: owners, thousandths, budgets, instalments, payments and final accounts. No server: the data stays on the administrator's computer.", "Installed as an AppImage in your home folder. The interface is in Italian.", ""),
        "dualboot" => ("Correct time when dual booting with Windows", "Sets the hardware clock to local time, as Windows does, so the clock no longer drifts when switching between systems.", "Only needed if Windows is installed on the same PC. «Disable» restores the Linux default (UTC).", ""),
        "gnome" => ("Let's customize GNOME a bit", "Extensions, themes and tweaks to make GNOME more comfortable, all explained in Marco's Box's dedicated article (in Italian).", "", ""),
        "f-extra" => ("Fedora Post-Install Guide (extras)", "For further tweaks (drivers, firmware, performance) the Fedora guide points to a very thorough external collection.", "", ""),
        "nvidia" => ("NVIDIA drivers", "Installs the proprietary NVIDIA drivers, needed for gaming and to get the most out of the graphics card: ubuntu-drivers on Ubuntu, RPM Fusion's akmod-nvidia on Fedora.", "On Fedora with Secure Boot on, you may be asked to enroll the module key at reboot. RPM Fusion is required.", "Install the drivers only if the computer has an NVIDIA graphics card. A reboot is needed afterwards."),
        "firmware" => ("Firmware update", "Looks for and installs firmware updates for BIOS/UEFI, SSDs, docks and devices published by manufacturers on LVFS, with fwupd.", "Some updates are applied at the next reboot.", ""),
        "zram" => ("zram (compressed swap in RAM)", "Uses part of the RAM as compressed swap: the system stays responsive even when memory runs low, without wearing the disk.", "Active from the next reboot. Already on by default on Fedora.", ""),
        "swappiness" => ("Use swap less (swappiness 10)", "Tells the system to keep programs in RAM as long as possible before moving them to swap: useful with slow disks or plenty of RAM.", "«Disable» restores the default value (60).", ""),
        "power" => ("Power profiles", "Adds the Power Saver, Balanced and Performance profiles to the system menu: on laptops it makes the battery last longer.", "Pick the profile from GNOME's top-right menu.", ""),
        "firewall" => ("Firewall", "Turns on the firewall to block unrequested incoming connections: ufw on Ubuntu (off by default), firewalld on Fedora.", "For a full security and privacy check, try BoxSentry in the Utilities category.", ""),
        "timeshift" => ("Timeshift (restore points)", "Saves system snapshots to roll back to if an update or installation goes wrong. BoxStart uses it to create a restore point before every operation.", "Open it once to choose where to save snapshots: from then on BoxStart creates a restore point before every installation.", ""),
        "extmanager" => ("Extension Manager", "Find, install and configure GNOME extensions from an app, without going through the browser.", "", ""),
        "tweaks" => ("GNOME Tweaks", "Advanced GNOME settings: fonts, themes, window buttons, startup apps and more.", "", ""),
        "appindicator" => ("Tray icons (AppIndicator)", "Brings back the top-bar icons of programs such as Telegram, Steam or Dropbox, which GNOME otherwise hides.", "After installing, enable it from Extensions or Extension Manager (you may need to log out and back in).", ""),
        "ac-photocraft" => ("PhotoCraft", "Photo editing and raster graphics with layers and PSD files: a free alternative to Adobe Photoshop.", AC_TIP, ""),
        "ac-vectorcraft" => ("VectorCraft", "Vector graphics and illustration: a free alternative to Adobe Illustrator.", AC_TIP, ""),
        "ac-filmcraft" => ("FilmCraft", "Video editing with a multitrack timeline, color and audio: a free alternative to Adobe Premiere Pro.", AC_TIP, ""),
        "ac-lightcraft" => ("LightCraft", "Photo library and RAW development: a free alternative to Adobe Lightroom.", AC_TIP, ""),
        "ac-effectcraft" => ("EffectCraft", "Motion graphics and visual effects: a free alternative to Adobe After Effects.", AC_TIP, ""),
        "ac-designcraft" => ("DesignCraft", "Page layout for print and digital: a free alternative to Adobe InDesign.", AC_TIP, ""),
        "ac-printcraft" => ("PrintCraft", "Reading and editing PDFs: a free alternative to Adobe Acrobat.", AC_TIP, ""),
        "ac-wordcraft" => ("WordCraft", "Word processing compatible with DOCX files: a free alternative to Microsoft Word.", AC_TIP, ""),
        "ac-gridcraft" => ("GridCraft", "Spreadsheets with formulas, charts and XLSX files: a free alternative to Microsoft Excel.", AC_TIP, ""),
        "ac-deckcraft" => ("DeckCraft", "Presentations compatible with PPTX files: a free alternative to Microsoft PowerPoint.", AC_TIP, ""),
        "ac-cadcraft" => ("CADCraft", "AutoCAD-style 2D technical drawing.", AC_TIP, ""),
        "ac-soundcraft" => ("SoundCraft", "Multitrack audio recording and editing: a free alternative to Avid Pro Tools.", AC_TIP, ""),
        _ => return None,
    })
}

fn item_text(it: &Item) -> Option<ItemText> {
    match lang() {
        Lang::It => None,
        Lang::En => item_en(it.id),
        Lang::Fr => fr::item(it.id).or_else(|| item_en(it.id)),
        Lang::De => de::item(it.id).or_else(|| item_en(it.id)),
        Lang::Es => es::item(it.id).or_else(|| item_en(it.id)),
    }
}

fn lang_code() -> &'static str {
    match lang() {
        Lang::It => "it",
        Lang::En => "en",
        Lang::Fr => "fr",
        Lang::De => "de",
        Lang::Es => "es",
    }
}

/// Testo dal catalogo online (le voci in italiano sono già nei campi dell'elemento).
fn remote(it: &Item, f: crate::remote::Field) -> Option<&'static str> {
    match lang() {
        Lang::It => None,
        _ => crate::remote::text(it.id, lang_code(), f),
    }
}

pub fn name(it: &Item) -> &'static str {
    remote(it, crate::remote::Field::Name).or_else(|| item_text(it).map(|t| t.0)).unwrap_or(it.name)
}
pub fn description(it: &Item) -> &'static str {
    remote(it, crate::remote::Field::Description).or_else(|| item_text(it).map(|t| t.1)).unwrap_or(it.description)
}
pub fn tip(it: &Item) -> &'static str {
    remote(it, crate::remote::Field::Tip).or_else(|| item_text(it).map(|t| t.2)).unwrap_or(it.tip)
}
pub fn confirm(it: &Item) -> &'static str {
    remote(it, crate::remote::Field::Confirm)
        .or_else(|| item_text(it).map(|t| t.3).filter(|s| !s.is_empty()))
        .unwrap_or(it.confirm)
}

fn category_en(key: &str) -> Option<&'static str> {
    Some(match key {
        "Sistema" => "System",
        "Repository" => "Repositories",
        "Codec e formati" => "Codecs and formats",
        "Essenziali" => "Essentials",
        "Messaggistica" => "Messaging",
        "Browser" => "Browsers",
        "Download e P2P" => "Downloads & P2P",
        "Ufficio e grafica" => "Office and graphics",
        "Svago e multimedia" => "Multimedia",
        "Coding" => "Coding",
        "Giochi" => "Gaming",
        "Utility" => "Utilities",
        "Suggerimenti" => "Tips",
        "Driver e hardware" => "Drivers and hardware",
        "Sicurezza e backup" => "Security and backup",
        "Desktop GNOME" => "GNOME desktop",
        "ArtCraft" => "ArtCraft",
        "App di Marco's Box" => "Marco's Box apps",
        _ => return None,
    })
}

/// Nome della categoria (le chiavi interne sono in italiano).
pub fn category(key: &str) -> &str {
    let t = match lang() {
        Lang::It => return key,
        Lang::En => category_en(key),
        Lang::Fr => fr::category(key),
        Lang::De => de::category(key),
        Lang::Es => es::category(key),
    };
    t.unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CATEGORIES, GUIDES};

    type Ui = fn(&str) -> Option<&'static str>;
    type Items = fn(&str) -> Option<ItemText>;
    type Cats = fn(&str) -> Option<&'static str>;
    const LANGS: [(&str, Ui, Items, Cats); 3] = [("fr", fr::ui, fr::item, fr::category), ("de", de::ui, de::item, de::category), ("es", es::ui, es::item, es::category)];

    #[test]
    fn riconosce_la_lingua() {
        assert_eq!(parse("it_IT.UTF-8"), Some(Lang::It));
        assert_eq!(parse("fr_CA.UTF-8"), Some(Lang::Fr));
        assert_eq!(parse("de_AT"), Some(Lang::De));
        assert_eq!(parse("es_MX.UTF-8"), Some(Lang::Es));
        assert_eq!(parse("pt_BR.UTF-8"), Some(Lang::En));
        assert_eq!(parse("ja_JP.UTF-8"), Some(Lang::En));
        assert_eq!(parse("C.UTF-8"), None);
    }

    /// Ogni elemento, categoria e testo dell'interfaccia è tradotto in tutte le lingue.
    #[test]
    fn traduzioni_complete() {
        for g in GUIDES {
            for it in g.items() {
                let en = item_en(it.id).unwrap_or_else(|| panic!("manca l'inglese di {}", it.id));
                assert_eq!(en.2.is_empty(), it.tip.is_empty(), "tip {}", it.id);
                assert_eq!(en.3.is_empty(), it.confirm.is_empty(), "confirm {}", it.id);
                for (l, _, item, _) in LANGS {
                    let t = item(it.id).unwrap_or_else(|| panic!("manca {l} di {}", it.id));
                    assert_eq!(t.2.is_empty(), it.tip.is_empty(), "tip {l} {}", it.id);
                    assert_eq!(t.3.is_empty(), it.confirm.is_empty(), "confirm {l} {}", it.id);
                }
            }
        }
        for (c, _) in CATEGORIES {
            assert!(category_en(c).is_some(), "categoria en {c}");
            for (l, _, _, cat) in LANGS {
                assert!(cat(c).is_some(), "categoria {l} {c}");
            }
        }
        // tutti i tr!("it", "en") presenti nei sorgenti
        let srcs = [include_str!("../main.rs"), include_str!("../runner.rs"), include_str!("../catalog.rs"), include_str!("../update.rs"), include_str!("../cli.rs")];
        let mut n = 0;
        for src in srcs {
            let mut rest = src;
            while let Some(i) = rest.find("tr!(") {
                rest = &rest[i + 4..];
                let lits = literals(rest, 2);
                if lits.len() == 2 {
                    n += 1;
                    for (l, ui, _, _) in LANGS {
                        assert!(ui(&lits[1]).is_some(), "manca la traduzione {l} di {:?}", lits[1]);
                    }
                }
            }
        }
        assert!(n > 80, "trovati solo {n} testi");
    }

    /// Estrae le prime `n` stringhe letterali (con gli escape \" e \n) dall'inizio di `s`.
    fn literals(s: &str, n: usize) -> Vec<String> {
        let mut out = Vec::new();
        let mut chars = s.chars().peekable();
        while out.len() < n {
            // salta spazi e virgole
            while matches!(chars.peek(), Some(c) if c.is_whitespace() || *c == ',') {
                chars.next();
            }
            if chars.next() != Some('"') {
                break;
            }
            let mut lit = String::new();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => match chars.next() {
                        Some('n') => lit.push('\n'),
                        Some(o) => lit.push(o),
                        None => break,
                    },
                    '"' => break,
                    o => lit.push(o),
                }
            }
            out.push(lit);
        }
        out
    }
}
