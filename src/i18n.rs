//! Localizzazione: italiano se la lingua di sistema è l'italiano, inglese altrimenti.
//! Localization: Italian when the system language is Italian, English otherwise.

use crate::catalog::Item;
use std::sync::OnceLock;

static ITALIAN: OnceLock<bool> = OnceLock::new();

/// Restituisce la lingua rilevata dalle variabili d'ambiente standard.
/// `BOXSTART_LANG` (it/en) permette di forzarla.
pub fn detect() -> bool {
    if let Ok(v) = std::env::var("BOXSTART_LANG") {
        return v.to_lowercase().starts_with("it");
    }
    for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            let first = v.split(':').next().unwrap_or("").trim().to_lowercase();
            if first.is_empty() || first == "c" || first == "posix" || first.starts_with("c.") {
                continue;
            }
            return first.starts_with("it");
        }
    }
    false
}

pub fn is_it() -> bool {
    *ITALIAN.get_or_init(detect)
}

/// `tr!("italiano", "english")`
#[macro_export]
macro_rules! tr {
    ($it:expr, $en:expr) => {
        if $crate::i18n::is_it() { $it } else { $en }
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
        "codecs" => ("Multimedia codecs", "Audio and video codecs to play virtually any format: ubuntu-restricted-extras (with Microsoft fonts) on Ubuntu, full FFmpeg and the RPM Fusion multimedia group on Fedora.", "On Ubuntu the Microsoft fonts EULA is accepted automatically. On Fedora RPM Fusion is required.", ""),
        "archives" => ("Archive support (zip, 7z, RAR)", "Tools to open virtually any compressed archive: unzip, 7-Zip and RAR support.", "", ""),
        "fonts" => ("Caladea and Carlito fonts", "Fonts metrically compatible with Cambria and Calibri: Microsoft Office documents open in LibreOffice without breaking the layout.", "", ""),
        "aptos" => ("Microsoft Aptos fonts", "Aptos is the default font of Microsoft Office: installing it makes Word, Excel and PowerPoint documents look the way they were written. The package is downloaded from Microsoft's website.", "Works in LibreOffice and every other program. Microsoft's package is free.", ""),
        "curl" => ("curl", "Command-line tool to transfer data to and from URLs. Also needed by the Brave install script.", "", ""),
        "java" => ("Java (OpenJDK)", "Java runtime environment, required by many programs (including professional ones). The newest available version is chosen.", "", ""),
        "libfuse2" => ("AppImage support (FUSE 2)", "Library required to run programs distributed as AppImage: libfuse2 on Ubuntu, fuse-libs on Fedora.", "On Ubuntu 24.04 and later the package is called libfuse2t64: the right one is chosen automatically.", ""),
        "telegram" => ("Telegram Desktop", "Official Telegram client: snap on Ubuntu, Flatpak from Flathub on Fedora.", "", ""),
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
        "vscode" => ("Visual Studio Code", "Microsoft's code editor: classic snap on Ubuntu, Microsoft's official repository on Fedora.", "", ""),
        "steam" => ("Steam", "Valve's gaming platform: official package on Ubuntu, RPM Fusion nonfree on Fedora.", "After the first launch: Steam → Settings → Compatibility → enable «Steam Play for all other titles» and pick the latest Proton version.", ""),
        "pkgmanager" => ("Advanced graphical package manager", "A full graphical interface to search, install and remove packages: Synaptic on Ubuntu, dnfdragora on Fedora.", "", ""),
        "buildtools" => ("Build tools", "Compilers (gcc, g++), make and libraries to build software from source: build-essential on Ubuntu, the development-tools group on Fedora.", "", ""),
        "sketchcraft" => ("SketchCraft", "Simple, free 3D modeling: draw a floor plan, pull it up and design your home, furniture or things to 3D print. Opens SketchUp files, makes dimensioned drawings and cut lists.", "Official package from the latest release published on GitHub; it then updates itself.", ""),
        "boxsentry" => ("BoxSentry", "Security and privacy check by Marco's Box: verifies updates, firewall, encryption, browsers and your home network, looks for personal data leaks and explains step by step how to fix every issue.", "Another program by Marco's Box. All checks work without administrator rights.", ""),
        "dualboot" => ("Correct time when dual booting with Windows", "Sets the hardware clock to local time, as Windows does, so the clock no longer drifts when switching between systems.", "Only needed if Windows is installed on the same PC. «Disable» restores the Linux default (UTC).", ""),
        "gnome" => ("Let's customize GNOME a bit", "Extensions, themes and tweaks to make GNOME more comfortable, all explained in Marco's Box's dedicated article (in Italian).", "", ""),
        "f-extra" => ("Fedora Post-Install Guide (extras)", "For further tweaks (drivers, firmware, performance) the Fedora guide points to a very thorough external collection.", "", ""),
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

pub fn name(it: &Item) -> &'static str {
    if is_it() { it.name } else { item_en(it.id).map(|t| t.0).unwrap_or(it.name) }
}
pub fn description(it: &Item) -> &'static str {
    if is_it() { it.description } else { item_en(it.id).map(|t| t.1).unwrap_or(it.description) }
}
pub fn tip(it: &Item) -> &'static str {
    if is_it() { it.tip } else { item_en(it.id).map(|t| t.2).unwrap_or(it.tip) }
}
pub fn confirm(it: &Item) -> &'static str {
    if is_it() { it.confirm } else { item_en(it.id).map(|t| t.3).filter(|s| !s.is_empty()).unwrap_or(it.confirm) }
}

/// Nome della categoria (le chiavi interne sono in italiano).
pub fn category(key: &str) -> &str {
    if is_it() {
        return key;
    }
    match key {
        "Sistema" => "System",
        "Repository" => "Repositories",
        "Codec e formati" => "Codecs and formats",
        "Essenziali" => "Essentials",
        "Messaggistica" => "Messaging",
        "Browser" => "Browsers",
        "P2P" => "P2P",
        "Ufficio e grafica" => "Office and graphics",
        "Svago e multimedia" => "Multimedia",
        "Coding" => "Coding",
        "Giochi" => "Gaming",
        "Utility" => "Utilities",
        "Suggerimenti" => "Tips",
        "ArtCraft" => "ArtCraft",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::GUIDES;

    #[test]
    fn ogni_elemento_ha_la_traduzione_inglese() {
        for g in GUIDES {
            for it in g.items() {
                let en = item_en(it.id).unwrap_or_else(|| panic!("manca la traduzione di {}", it.id));
                assert_eq!(en.2.is_empty(), it.tip.is_empty(), "tip {}", it.id);
                assert_eq!(en.3.is_empty(), it.confirm.is_empty(), "confirm {}", it.id);
            }
            for (c, _) in g.categories {
                assert!(category_en_known(c), "categoria {c}");
            }
        }
    }

    fn category_en_known(c: &str) -> bool {
        // senza forzare la lingua: verifica che la mappa conosca la chiave
        matches!(
            c,
            "Sistema" | "Repository" | "Codec e formati" | "Essenziali" | "Messaggistica" | "Browser" | "P2P"
                | "Ufficio e grafica" | "Svago e multimedia" | "Coding" | "Giochi" | "Utility" | "Suggerimenti" | "ArtCraft"
        )
    }
}
