//! Icone dei programmi: cerca l'icona vera nel sistema (tema di icone, snap,
//! flatpak, pixmaps) e la carica come immagine. Se non c'è, l'interfaccia
//! disegna un segnaposto colorato.

use eframe::egui::ColorImage;
use std::path::{Path, PathBuf};

const PX: u32 = 96;

/// Nomi d'icona (e snap) associati a ciascun elemento del catalogo.
fn names(id: &str) -> (&'static [&'static str], Option<&'static str>) {
    match id {
        "telegram" => (&["org.telegram.desktop", "telegram", "telegram-desktop", "telegramdesktop"], Some("telegram-desktop")),
        "chrome" => (&["google-chrome"], None),
        "brave" => (&["brave-browser", "brave-desktop", "com.brave.Browser"], None),
        "vivaldi" => (&["vivaldi", "vivaldi-stable"], None),
        "edge" => (&["microsoft-edge", "com.microsoft.Edge"], None),
        "operagx" => (&["opera-gx", "opera", "com.opera.Opera"], None),
        "amule" => (&["amule"], None),
        "lobase" => (&["libreoffice-base", "libreoffice24.8-base", "libreoffice-main"], None),
        "gimp" => (&["gimp", "org.gimp.GIMP"], Some("gimp")),
        "inkscape" => (&["org.inkscape.Inkscape", "inkscape"], Some("inkscape")),
        "blender" => (&["blender", "org.blender.Blender"], Some("blender")),
        "calibre" => (&["calibre-gui", "calibre", "com.calibre_ebook.calibre"], None),
        "vlc" => (&["vlc", "org.videolan.VLC"], Some("vlc")),
        "brasero" => (&["brasero", "org.gnome.Brasero"], None),
        "kdenlive" => (&["kdenlive", "org.kde.kdenlive"], Some("kdenlive")),
        "audacity" => (&["audacity", "org.audacityteam.Audacity"], Some("audacity")),
        "obs" => (&["com.obsproject.Studio", "obs"], None),
        "vscode" => (&["vscode", "code", "com.visualstudio.code", "visual-studio-code"], Some("code")),
        "steam" => (&["steam", "com.valvesoftware.Steam"], None),
        "pkgmanager" => (&["synaptic", "dnfdragora", "org.mageia.dnfdragora"], None),
        "sketchcraft" => (&["com.jasonsutter.sketchcraft", "sketchcraft", "SketchCraft", "sketch-craft", "sketchcraft-app"], None),
        "boxsentry" => (&["boxsentry"], None),
        "java" => (&["java", "openjdk-25", "java-25-openjdk"], None),
        "flatpak" => (&["flathub", "org.flathub.Flathub", "flatpak"], None),
        _ => (&[], None),
    }
}

fn icon_dirs() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut roots = vec![
        format!("{home}/.local/share/icons"),
        format!("{home}/.local/share/flatpak/exports/share/icons"),
        "/var/lib/flatpak/exports/share/icons".into(),
        "/usr/share/icons".into(),
        "/usr/local/share/icons".into(),
    ];
    roots.dedup();
    let themes = ["hicolor", "Yaru", "Adwaita", "Papirus", "breeze"];
    let sizes = ["scalable", "512x512", "256x256", "128x128", "96x96", "64x64", "48x48"];
    let mut out = Vec::new();
    for r in &roots {
        for t in themes {
            for s in sizes {
                out.push(PathBuf::from(format!("{r}/{t}/{s}/apps")));
                out.push(PathBuf::from(format!("{r}/{t}/apps/{s}")));
            }
        }
    }
    out.push("/usr/share/pixmaps".into());
    out.into_iter().filter(|p| p.is_dir()).collect()
}

fn find_file(id: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    let (names, snap) = names(id);
    // app ArtCraft (flatpak ai.storyteller.<app>)
    let flatpak_name = match id {
        "ac-printcraft" => Some("ai.storyteller.pdfcraft".to_string()),
        _ => id.strip_prefix("ac-").map(|a| format!("ai.storyteller.{a}")),
    };
    let owned: Vec<String> = flatpak_name.into_iter().chain(names.iter().map(|s| s.to_string())).collect();
    let names = &owned;
    if let Some(snap) = snap {
        let gui = PathBuf::from(format!("/snap/{snap}/current/meta/gui"));
        if let Ok(rd) = std::fs::read_dir(&gui) {
            let mut files: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("png" | "svg")))
                .collect();
            files.sort();
            if let Some(f) = files.into_iter().next() {
                return Some(f);
            }
        }
    }
    for n in names {
        for d in dirs {
            for ext in ["svg", "png"] {
                let p = d.join(format!("{n}.{ext}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn load(path: &Path) -> Option<ColorImage> {
    let bytes = std::fs::read(path).ok()?;
    if path.extension().and_then(|e| e.to_str()) == Some("svg") {
        use resvg::{tiny_skia, usvg};
        let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default()).ok()?;
        let size = tree.size();
        let scale = PX as f32 / size.width().max(size.height());
        let mut pm = tiny_skia::Pixmap::new(PX, PX)?;
        let dx = (PX as f32 - size.width() * scale) / 2.0;
        let dy = (PX as f32 - size.height() * scale) / 2.0;
        resvg::render(&tree, tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, dx, dy), &mut pm.as_mut());
        Some(ColorImage::from_rgba_premultiplied([PX as usize, PX as usize], pm.data()))
    } else {
        let img = image::load_from_memory(&bytes).ok()?;
        let img = img.resize(PX, PX, image::imageops::FilterType::Triangle).to_rgba8();
        Some(ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()))
    }
}

/// Cerca e carica le icone di tutti gli elementi indicati.
pub fn load_all(ids: &[&'static str]) -> Vec<(&'static str, ColorImage)> {
    let dirs = icon_dirs();
    ids.iter()
        .filter_map(|id| find_file(id, &dirs).and_then(|p| load(&p)).map(|img| (*id, img)))
        .collect()
}

/// Icona della distribuzione (campo LOGO di os-release).
pub fn distro_logo(name: &str) -> Option<ColorImage> {
    if name.is_empty() {
        return None;
    }
    let dirs = icon_dirs();
    for d in &dirs {
        for ext in ["svg", "png"] {
            let p = d.join(format!("{name}.{ext}"));
            if p.is_file() {
                if let Some(i) = load(&p) {
                    return Some(i);
                }
            }
        }
    }
    // alcune distro mettono il logo in places/ o direttamente in pixmaps
    for p in [
        format!("/usr/share/icons/hicolor/scalable/places/{name}.svg"),
        format!("/usr/share/icons/hicolor/48x48/places/{name}.png"),
        format!("/usr/share/pixmaps/{name}.png"),
        format!("/usr/share/pixmaps/{name}.svg"),
    ] {
        let p = PathBuf::from(p);
        if p.is_file() {
            if let Some(i) = load(&p) {
                return Some(i);
            }
        }
    }
    None
}
