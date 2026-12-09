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
        // ── Ubuntu
        "update" => ("Full system update", "Refreshes the package list, installs every available update (dist-upgrade) and refreshes snaps. It's the recommended first step after installing.", "Run it regularly: you can press «Run» as often as you like.", ""),
        "restricted" => ("Codecs and formats (ubuntu-restricted-extras, 7zip)", "Audio/video codecs, Microsoft fonts, support for proprietary formats and 7z/RAR archives.", "The Microsoft fonts EULA (ttf-mscorefonts-installer) is accepted automatically.", ""),
        "fonts" => ("Caladea and Carlito fonts", "Fonts metrically compatible with Cambria and Calibri: Microsoft Office documents open in LibreOffice without breaking the layout.", "", ""),
        "curl" => ("curl", "Command-line tool to transfer data to and from URLs. Also needed by the Brave install script.", "", ""),
        "java" => ("Java (OpenJDK)", "Java runtime environment, required by many programs (including professional ones).", "", ""),
        "libfuse2" => ("libfuse2 (AppImage support)", "Library required to run programs distributed as AppImage.", "On Ubuntu 24.04 and later the package is called libfuse2t64: the right one is chosen automatically.", ""),
        "telegram" => ("Telegram Desktop", "Official Telegram client, installed as a snap.", "Alternatively you can download the package from the official website.", ""),
        "chrome" => ("Google Chrome", "Downloads the official .deb package from Google and installs it (it also adds the repository for updates).", "", ""),
        "brave" => ("Brave", "Privacy-focused browser. Installed with the official script: curl -fsS https://dl.brave.com/install.sh | sh", "Requires curl (installed automatically if missing).", ""),
        "vivaldi" => ("Vivaldi", "Highly customizable browser. Download the .deb from the official website, then install it with «Install local .deb» below.", "", ""),
        "edge" => ("Microsoft Edge", "Microsoft's browser. Download the .deb from the official website, then install it with «Install local .deb».", "", ""),
        "operagx" => ("Opera GX", "Opera's gaming browser. Download the .deb from the official website, then install it with «Install local .deb».", "", ""),
        "amule" => ("aMule (eMule)", "Client for the eD2k and Kad networks, the Linux equivalent of eMule.", "For torrents, Ubuntu already ships Transmission.", ""),
        "lobase" => ("LibreOffice Base", "The database of the LibreOffice suite, not included in the default installation.", "", ""),
        "gimp" => ("GIMP + G'MIC plugin", "Photo editing and raster graphics, with the G'MIC filter collection.", "", ""),
        "inkscape" => ("Inkscape", "Professional vector graphics (SVG).", "", ""),
        "blender" => ("Blender", "3D modeling, animation and rendering.", "", ""),
        "calibre" => ("Calibre", "E-book library management and conversion.", "", ""),
        "vlc" => ("VLC", "The media player that opens almost anything.", "", ""),
        "brasero" => ("Brasero", "CD and DVD burning.", "", ""),
        "kdenlive" => ("Kdenlive", "Non-linear video editor.", "", ""),
        "audacity" => ("Audacity", "Audio recording and editing. After installing, the ALSA interface is connected (snap connect audacity:alsa).", "", ""),
        "obs" => ("OBS Studio", "Screen recording and live streaming.", "", ""),
        "vscode" => ("Visual Studio Code", "Microsoft's code editor, installed as a classic snap.", "Alternatively you can download the .deb from code.visualstudio.com and install it with «Install local .deb».", ""),
        "steam" => ("Steam", "Downloads Valve's official .deb package and installs it.", "After the first launch: Steam → Settings → Compatibility → enable «Steam Play for all other titles» and pick the latest Proton version.", ""),
        "synaptic" => ("Synaptic", "Advanced graphical apt package manager.", "", ""),
        "buildessential" => ("build-essential", "Compilers (gcc, g++), make and the libraries needed to build software from source.", "", ""),
        "dualboot" => ("Correct time when dual booting with Windows", "Sets the hardware clock to local time, as Windows does, so the clock no longer drifts when switching between systems.", "Only needed if Windows is installed on the same PC. «Disable» restores the Linux default (UTC).", ""),
        "autoremove" => ("Clean up unneeded packages", "Removes orphaned dependencies and empties the apt cache (apt autoremove + apt clean).", "", ""),
        // ── Fedora
        "f-rpmfusion" => ("RPM Fusion (free and nonfree)", "Adds the RPM Fusion repositories, which provide software Fedora cannot ship (codecs, drivers, unrar…). It's the first step of the guide.", "The right version is picked automatically with $(rpm -E %fedora).", ""),
        "f-flathub" => ("Flathub", "Enables Flathub, the main Flatpak app store, so its apps also show up in GNOME Software.", "", ""),
        "f-offline-download" => ("Download updates (offline-upgrade)", "Downloads all available updates to apply them at reboot, the safest way to do the first update after installing.", "When it's done, use «Reboot and apply updates».", ""),
        "f-offline-reboot" => ("Reboot and apply updates", "Reboots the computer and installs the updates downloaded with offline-upgrade.", "Close other programs before proceeding.", "The computer will reboot right away to apply the updates. Save your work before continuing."),
        "f-update" => ("System update", "For later updates: upgrades all installed packages (dnf update).", "Run it regularly: you can press «Run» as often as you like.", ""),
        "f-ffmpeg" => ("Full FFmpeg", "Replaces ffmpeg-free (with limited codecs) with the full RPM Fusion build: dnf swap ffmpeg-free ffmpeg --allowerasing.", "Requires RPM Fusion.", ""),
        "f-multimedia" => ("Multimedia group", "Updates the @multimedia group with RPM Fusion codecs, excluding PackageKit-gstreamer-plugin and weak dependencies.", "Requires RPM Fusion. Best run after «Full FFmpeg».", ""),
        "f-archivi" => ("Archive support (unzip, 7z, RAR)", "Installs unzip, p7zip, p7zip-plugins and unrar to open virtually any compressed archive.", "unrar comes from RPM Fusion nonfree.", ""),
        "f-extra" => ("Fedora Post-Install Guide (extras)", "For further tweaks (drivers, firmware, performance) the guide points to a very thorough external collection.", "", ""),
        "f-gnome" => ("Let's customize GNOME a bit", "Extensions, themes and tweaks to make GNOME more comfortable, all explained in Marco's Box's dedicated article (in Italian).", "", ""),
        // ── comuni
        "flatpak" => ("Flatpak and Flathub", "Installs Flatpak and enables Flathub, the Flatpak app store. Needed for the ArtCraft apps and many other programs.", "Flatpak apps show up in the menu after your next login.", ""),
        "aptos" => ("Microsoft Aptos fonts", "Aptos is the default font of Microsoft Office: installing it makes Word, Excel and PowerPoint documents look the way they were written. The package is downloaded from Microsoft's website.", "Works in LibreOffice and every other program. Microsoft's package is free.", ""),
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
        "Repository e aggiornamenti" => "Repositories and updates",
        "Codec multimediali" => "Multimedia codecs",
        "File compressi" => "Archives",
        "Extra" => "Extras",
        "GNOME" => "GNOME",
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
            "Sistema" | "Essenziali" | "Messaggistica" | "Browser" | "P2P" | "Ufficio e grafica" | "Svago e multimedia"
                | "Coding" | "Giochi" | "Utility" | "Suggerimenti" | "Repository e aggiornamenti" | "Codec multimediali"
                | "File compressi" | "Extra" | "GNOME" | "ArtCraft"
        )
    }
}
