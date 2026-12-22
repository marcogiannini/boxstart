//! Aspetto ispirato a GNOME/libadwaita: palette chiara e scura, font di sistema,
//! rilevamento del tema di GNOME e impostazioni persistenti.

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Vec2};
use std::process::{Command, Stdio};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Auto,
    Light,
    Dark,
}

impl ThemeMode {
    fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Auto => "auto",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }
    fn parse(s: &str) -> Self {
        match s.trim() {
            "light" => ThemeMode::Light,
            "dark" => ThemeMode::Dark,
            _ => ThemeMode::Auto,
        }
    }
}

/// Colori dell'interfaccia (ispirati alle variabili di libadwaita).
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub header: Color32,
    pub sidebar: Color32,
    pub view: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub button: Color32,
    pub button_hover: Color32,
    pub accent_bg: Color32,
    pub accent_fg: Color32,
    pub accent_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub success_bg: Color32,
    pub warning_bg: Color32,
    pub error_bg: Color32,
    pub log_bg: Color32,
    pub log_text: Color32,
    pub track: Color32,
}

/// Arancio del logo di Marco's Box.
const BRAND: Color32 = Color32::from_rgb(0xE8, 0x59, 0x0C);

pub const DARK: Palette = Palette {
    dark: true,
    header: Color32::from_rgb(0x2E, 0x2E, 0x32),
    sidebar: Color32::from_rgb(0x28, 0x28, 0x2C),
    view: Color32::from_rgb(0x1D, 0x1D, 0x20),
    card: Color32::from_rgb(0x2E, 0x2E, 0x32),
    border: Color32::from_rgb(0x3A, 0x3A, 0x3F),
    text: Color32::from_rgb(0xF6, 0xF5, 0xF4),
    muted: Color32::from_rgb(0xA3, 0xA3, 0xAA),
    button: Color32::from_rgb(0x41, 0x41, 0x46),
    button_hover: Color32::from_rgb(0x4B, 0x4B, 0x51),
    accent_bg: BRAND,
    accent_fg: Color32::WHITE,
    accent_text: Color32::from_rgb(0xFF, 0x9A, 0x45),
    success: Color32::from_rgb(0x57, 0xE3, 0x89),
    warning: Color32::from_rgb(0xF8, 0xE4, 0x5C),
    error: Color32::from_rgb(0xFF, 0x7B, 0x63),
    success_bg: Color32::from_rgb(0x1F, 0x3B, 0x2A),
    warning_bg: Color32::from_rgb(0x45, 0x3B, 0x14),
    error_bg: Color32::from_rgb(0x4A, 0x22, 0x22),
    log_bg: Color32::from_rgb(0x16, 0x16, 0x18),
    log_text: Color32::from_rgb(0xC6, 0xC6, 0xCC),
    track: Color32::from_rgb(0x3D, 0x3D, 0x42),
};

pub const LIGHT: Palette = Palette {
    dark: false,
    header: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    sidebar: Color32::from_rgb(0xEB, 0xEB, 0xED),
    view: Color32::from_rgb(0xFA, 0xFA, 0xFB),
    card: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    border: Color32::from_rgb(0xDE, 0xDE, 0xE2),
    text: Color32::from_rgb(0x1E, 0x1E, 0x22),
    muted: Color32::from_rgb(0x6A, 0x6A, 0x72),
    button: Color32::from_rgb(0xEC, 0xEC, 0xEE),
    button_hover: Color32::from_rgb(0xE0, 0xE0, 0xE4),
    accent_bg: BRAND,
    accent_fg: Color32::WHITE,
    accent_text: Color32::from_rgb(0xC2, 0x41, 0x0C),
    success: Color32::from_rgb(0x1B, 0x85, 0x53),
    warning: Color32::from_rgb(0x9C, 0x6E, 0x03),
    error: Color32::from_rgb(0xC0, 0x1C, 0x28),
    success_bg: Color32::from_rgb(0xDF, 0xF3, 0xE7),
    warning_bg: Color32::from_rgb(0xFB, 0xF0, 0xC8),
    error_bg: Color32::from_rgb(0xFB, 0xE0, 0xE0),
    log_bg: Color32::from_rgb(0xF2, 0xF2, 0xF4),
    log_text: Color32::from_rgb(0x3A, 0x3A, 0x40),
    track: Color32::from_rgb(0xDD, 0xDD, 0xE2),
};

pub fn palette(dark: bool) -> Palette {
    if dark { DARK } else { LIGHT }
}

/// Applica la palette agli stili di egui.
pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.view;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = if p.dark { Color32::from_rgb(0x38, 0x38, 0x3D) } else { Color32::from_rgb(0xEC, 0xEC, 0xEE) };
    v.faint_bg_color = p.card;
    v.code_bg_color = p.log_bg;
    v.hyperlink_color = p.accent_text;
    v.selection.bg_fill = p.accent_bg;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent_fg);
    v.override_text_color = Some(p.text);
    v.window_shadow.color = Color32::from_black_alpha(if p.dark { 110 } else { 40 });
    v.popup_shadow.color = Color32::from_black_alpha(if p.dark { 110 } else { 40 });

    let r = CornerRadius::same(8);
    for (w, bg) in [
        (&mut v.widgets.inactive, p.button),
        (&mut v.widgets.hovered, p.button_hover),
        (&mut v.widgets.active, p.button_hover),
        (&mut v.widgets.open, p.button_hover),
    ] {
        w.bg_fill = bg;
        w.weak_bg_fill = bg;
        w.corner_radius = r;
        w.bg_stroke = Stroke::NONE;
        w.fg_stroke = Stroke::new(1.0_f32, p.text);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_fill = p.card;
    v.widgets.noninteractive.weak_bg_fill = p.card;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_bg.gamma_multiply(0.6));
    ctx.set_visuals(v);

    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0_f32, 6.0_f32);
        s.spacing.button_padding = Vec2::new(12.0_f32, 6.0_f32);
        s.spacing.interact_size.y = 30.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        use egui::{FontId, TextStyle};
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(TextStyle::Heading, FontId::new(22.0, FontFamily::Name("bold".into())));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5));
    });
}

// ───────────────────────────────────────── font di sistema

fn fc_match(pattern: &str) -> Option<(String, String)> {
    let out = Command::new("fc-match")
        .args(["-f", "%{family}|%{file}", pattern])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    let (fam, file) = s.split_once('|')?;
    Some((fam.to_string(), file.to_string()))
}

fn load_valid(file: &str) -> Option<Vec<u8>> {
    let bytes = std::fs::read(file).ok()?;
    ab_glyph::FontArc::try_from_vec(bytes.clone()).ok()?;
    Some(bytes)
}

/// Usa il carattere dell'interfaccia di sistema (Adwaita Sans, Cantarell, Ubuntu…),
/// mantenendo i font di egui come riserva per simboli ed emoji.
pub fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let mut regular = None;
    for fam in ["Adwaita Sans", "Cantarell", "Ubuntu Sans", "Ubuntu", "Noto Sans", "Inter", "DejaVu Sans"] {
        if let Some((got, file)) = fc_match(fam) {
            if got.to_lowercase().contains(&fam.to_lowercase()) {
                if let Some(b) = load_valid(&file) {
                    regular = Some((fam, file, b));
                    break;
                }
            }
        }
    }
    let mut bold_name = None;
    if let Some((fam, file, bytes)) = regular {
        defs.font_data.insert("system".into(), Arc::new(FontData::from_owned(bytes)));
        defs.families.entry(FontFamily::Proportional).or_default().insert(0, "system".into());
        if let Some((got, bfile)) = fc_match(&format!("{fam}:weight=bold")) {
            if got.to_lowercase().contains(&fam.to_lowercase()) && bfile != file {
                if let Some(b) = load_valid(&bfile) {
                    defs.font_data.insert("system-bold".into(), Arc::new(FontData::from_owned(b)));
                    bold_name = Some("system-bold");
                }
            }
        }
        if bold_name.is_none() {
            bold_name = Some("system");
        }
    }
    let mut bold: Vec<String> = bold_name.map(|b| vec![b.to_string()]).unwrap_or_default();
    bold.extend(defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    defs.families.insert(FontFamily::Name("bold".into()), bold);
    ctx.set_fonts(defs);
}

pub fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

// ───────────────────────────────────────── tema di GNOME

/// Restituisce `Some(true)` se il desktop preferisce il tema scuro.
pub fn system_prefers_dark() -> Option<bool> {
    let out = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).to_lowercase();
    if s.contains("prefer-dark") {
        return Some(true);
    }
    if s.contains("default") || s.contains("prefer-light") {
        // GNOME < 42 e alcuni temi: guarda anche il nome del tema GTK
        let gtk = Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "gtk-theme"])
            .stderr(Stdio::null())
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase())
            .unwrap_or_default();
        return Some(gtk.contains("dark"));
    }
    None
}

// ───────────────────────────────────────── impostazioni

#[derive(Clone, Debug)]
pub struct Settings {
    pub theme: ThemeMode,
    pub show_welcome: bool,
    pub check_updates: bool,
    /// Crea un punto di ripristino Timeshift prima di ogni operazione.
    pub snapshot: bool,
    /// Usa il catalogo aggiornato online (catalog/catalog.json del repository).
    pub online_catalog: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { theme: ThemeMode::Auto, show_welcome: true, check_updates: true, snapshot: true, online_catalog: true }
    }
}

fn settings_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))?;
    Some(base.join("boxstart").join("settings.ini"))
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings::default();
        if let Some(text) = settings_path().and_then(|p| std::fs::read_to_string(p).ok()) {
            for line in text.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    match k.trim() {
                        "theme" => s.theme = ThemeMode::parse(v),
                        "show_welcome" => s.show_welcome = v.trim() != "false",
                        "check_updates" => s.check_updates = v.trim() != "false",
                        "snapshot" => s.snapshot = v.trim() != "false",
                        "online_catalog" => s.online_catalog = v.trim() != "false",
                        _ => {}
                    }
                }
            }
        }
        s
    }

    pub fn save(&self) {
        if let Some(p) = settings_path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(
                p,
                format!(
                    "theme={}\nshow_welcome={}\ncheck_updates={}\nsnapshot={}\nonline_catalog={}\n",
                    self.theme.as_str(),
                    self.show_welcome,
                    self.check_updates,
                    self.snapshot,
                    self.online_catalog
                ),
            );
        }
    }
}
