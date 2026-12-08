//! BoxStart — la post-installazione di Linux secondo le guide di Marco's Box.
//!
//! Riconosce la distribuzione in uso (Ubuntu o Fedora e derivate) e propone
//! la guida post-installazione corretta pubblicata su https://www.marcosbox.com,
//! permettendo di installare e gestire programmi e suggerimenti con un clic.

#[macro_use]
mod i18n;
mod catalog;
mod runner;

use catalog::{Check, Family, GUIDES, Guide, Item, Kind, REPO_URL, SITE_URL};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use runner::{OsInfo, Shared, Status};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

const ACCENT: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x1F); // arancio del logo Marco's Box
const BTN: Color32 = Color32::from_rgb(0xC2, 0x41, 0x0C); // arancio scuro del logo
const OK: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
const WARN: Color32 = Color32::from_rgb(0xF2, 0xC1, 0x4E);
const ERR: Color32 = Color32::from_rgb(0xF0, 0x5D, 0x5D);
const MUTED: Color32 = Color32::from_rgb(0x9A, 0xA0, 0xA6);
const APP_ID: &str = "boxstart";
const VERSION: &str = env!("CARGO_PKG_VERSION");

static LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
static ICON_PNG: &[u8] = include_bytes!("../assets/boxstart.png");

fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?.to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("BoxStart {VERSION}");
        return Ok(());
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("BoxStart — Marco's Box")
        .with_app_id(APP_ID)
        .with_inner_size([1140.0, 780.0])
        .with_min_inner_size([840.0, 580.0]);
    if let Some((w, h, rgba)) = decode_png(ICON_PNG) {
        viewport = viewport.with_icon(egui::IconData { rgba, width: w, height: h });
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(APP_ID, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

type StatusMap = Arc<Mutex<Option<HashMap<&'static str, Status>>>>;

struct Pending {
    item: &'static Item,
    remove: bool,
}

struct App {
    guide: usize,
    category: Option<&'static str>,
    selected: HashSet<&'static str>,
    status: StatusMap,
    job: Shared,
    search: String,
    show_commands: bool,
    show_log: bool,
    show_about: bool,
    os: OsInfo,
    pending: Option<Pending>,
    logo: Option<(egui::TextureHandle, Vec2)>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.selection.bg_fill = BTN;
        style.visuals.hyperlink_color = Color32::from_rgb(0xFF, 0x8A, 0x5C);
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        style.spacing.item_spacing = Vec2::new(8.0_f32, 6.0_f32);
        style.spacing.button_padding = Vec2::new(10.0_f32, 4.0_f32);
        cc.egui_ctx.set_style(style);

        let logo = decode_png(LOGO_PNG).map(|(w, h, rgba)| {
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            let tex = cc.egui_ctx.load_texture("marcosbox-logo", img, egui::TextureOptions::LINEAR);
            (tex, Vec2::new(w as f32, h as f32))
        });

        let os = runner::os_info();
        let guide = os
            .family
            .and_then(|f| GUIDES.iter().position(|g| g.family == f))
            .unwrap_or(0);

        let app = Self {
            guide,
            category: None,
            selected: HashSet::new(),
            status: Arc::new(Mutex::new(None)),
            job: Arc::new(Mutex::new(runner::JobState::default())),
            search: String::new(),
            show_commands: false,
            show_log: true,
            show_about: false,
            os,
            pending: None,
            logo,
        };
        app.refresh(&cc.egui_ctx);
        {
            let g = app.g();
            let mut j = app.job.lock().unwrap();
            j.log.push(if i18n::is_it() { format!("Benvenuto in BoxStart {VERSION}! Sistema rilevato: {}.", app.os.pretty) } else { format!("Welcome to BoxStart {VERSION}! Detected system: {}.", app.os.pretty) });
            match app.os.family {
                Some(_) => j.log.push(format!("{} «{}» — {}", tr!("Guida proposta:", "Suggested guide:"), g.title, g.url)),
                None => j.log.push(tr!("Distribuzione non supportata: puoi consultare le guide, ma l'installazione è disattivata.", "Unsupported distribution: you can browse the guides, but installing is disabled.").into()),
            }
        }
        app
    }

    fn g(&self) -> &'static Guide {
        &GUIDES[self.guide]
    }

    /// L'installazione è permessa solo se la guida corrisponde alla distro in uso.
    fn can_install(&self) -> bool {
        self.os.family == Some(self.g().family)
    }

    fn refresh(&self, ctx: &egui::Context) {
        let st = self.status.clone();
        let ctx = ctx.clone();
        let items = self.g().items;
        *st.lock().unwrap() = None;
        std::thread::spawn(move || {
            let r = runner::detect_all(items);
            *st.lock().unwrap() = Some(r);
            ctx.request_repaint();
        });
    }

    fn status_of(&self, id: &str) -> Option<Status> {
        self.status.lock().unwrap().as_ref().and_then(|m| m.get(id).copied())
    }

    fn set_guide(&mut self, idx: usize, ctx: &egui::Context) {
        if idx != self.guide {
            self.guide = idx;
            self.category = None;
            self.selected.clear();
            self.refresh(ctx);
        }
    }

    fn run(&mut self, ctx: &egui::Context, steps: Vec<(String, String)>) {
        if steps.is_empty() || !self.can_install() {
            return;
        }
        self.show_log = true;
        let st = self.status.clone();
        let c = ctx.clone();
        let items = self.g().items;
        runner::run_steps(self.job.clone(), ctx.clone(), steps, move || {
            *st.lock().unwrap() = None;
            let r = runner::detect_all(items);
            *st.lock().unwrap() = Some(r);
            c.request_repaint();
        });
    }

    fn visible_items(&self) -> Vec<&'static Item> {
        let q = self.search.to_lowercase();
        self.g()
            .items
            .iter()
            .filter(|i| self.category.is_none_or(|c| i.category == c))
            .filter(|i| {
                q.is_empty()
                    || i.name.to_lowercase().contains(&q)
                    || i.description.to_lowercase().contains(&q)
                    || i.category.to_lowercase().contains(&q)
            })
            .collect()
    }

    // ───────────────────────────────────────── intestazione
    fn header(&mut self, ui: &mut egui::Ui, busy: bool) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            // Logo di Marco's Box (cliccabile)
            let resp = if let Some((tex, size)) = &self.logo {
                let h = 46.0;
                let w = (size.x / size.y * h).min(260.0);
                ui.add(egui::Image::new((tex.id(), Vec2::new(w, h))).sense(egui::Sense::click()))
            } else {
                ui.label(RichText::new("Marco's Box").size(20.0).strong())
            };
            if resp.on_hover_text(tr!("Visita www.marcosbox.com", "Visit www.marcosbox.com")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                runner::open_url(SITE_URL);
            }
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("BoxStart").size(24.0).strong().color(Color32::WHITE));
                    ui.label(RichText::new(format!("v{VERSION}")).small().color(MUTED));
                });
                ui.label(RichText::new(tr!("La post-installazione di Linux in un clic, secondo le guide di Marco's Box.", "Linux post-installation in one click, following Marco's Box guides.")).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("ℹ Info").clicked() {
                    self.show_about = true;
                }
                if ui.button("🌐 marcosbox.com").clicked() {
                    runner::open_url(SITE_URL);
                }
                if ui.button(tr!("📖 Leggi la guida", "📖 Read the guide")).on_hover_text(self.g().url).clicked() {
                    runner::open_url(self.g().url);
                }
                ui.add_space(6.0);
                let mut idx = self.guide;
                ui.add_enabled_ui(!busy, |ui| {
                    egui::ComboBox::from_id_salt("guide")
                        .selected_text(format!("{} {}", self.g().distro, self.g().version))
                        .show_ui(ui, |ui| {
                            for (i, g) in GUIDES.iter().enumerate() {
                                let mut t = format!("{} {}", g.distro, g.version);
                                if self.os.family == Some(g.family) {
                                    t.push_str(tr!("  (il tuo sistema)", "  (your system)"));
                                }
                                ui.selectable_value(&mut idx, i, t);
                            }
                        });
                });
                ui.label(RichText::new(tr!("Guida:", "Guide:")).color(MUTED));
                self.set_guide(idx, &ctx);
            });
        });

        // ── banner di rilevamento
        ui.add_space(4.0);
        let g = self.g();
        let it = i18n::is_it();
        let p = &self.os.pretty;
        let (color, text) = match self.os.family {
            None => (
                ERR,
                if it {
                    format!("✖ Sistema rilevato: {p}. BoxStart supporta Ubuntu e Fedora (e derivate): puoi leggere le guide, ma l'installazione è disattivata.")
                } else {
                    format!("✖ Detected system: {p}. BoxStart supports Ubuntu and Fedora (and derivatives): you can read the guides, but installing is disabled.")
                },
            ),
            Some(f) if f != g.family => (
                WARN,
                if it {
                    format!("⚠ Stai consultando la guida per {}, ma il tuo sistema è {p}. L'installazione è disattivata per evitare comandi incompatibili.", g.distro)
                } else {
                    format!("⚠ You are viewing the {} guide, but your system is {p}. Installing is disabled to avoid incompatible commands.", g.distro)
                },
            ),
            Some(Family::Ubuntu) if self.os.id != "ubuntu" => (
                WARN,
                if it {
                    format!("⚠ Rilevato {p}, derivata di Ubuntu/Debian: ti propongo la guida per Ubuntu, ma alcune voci (es. gli snap) potrebbero non essere disponibili.")
                } else {
                    format!("⚠ Detected {p}, an Ubuntu/Debian derivative: showing the Ubuntu guide, but some items (e.g. snaps) may not be available.")
                },
            ),
            Some(Family::Fedora) if self.os.id != "fedora" => (
                WARN,
                if it {
                    format!("⚠ Rilevato {p}, derivata di Fedora: ti propongo la guida per Fedora, ma alcune voci potrebbero non essere necessarie.")
                } else {
                    format!("⚠ Detected {p}, a Fedora derivative: showing the Fedora guide, but some items may not be needed.")
                },
            ),
            Some(_) if self.os.version_id != g.version => (
                WARN,
                if it {
                    format!("✔ Rilevato {p}: ti propongo la guida «{}». È scritta per la versione {}, verifica che i passaggi valgano anche per la tua.", g.title, g.version)
                } else {
                    format!("✔ Detected {p}: showing the guide «{}» (in Italian). It was written for version {}, check that the steps also apply to yours.", g.title, g.version)
                },
            ),
            Some(_) => (
                OK,
                if it {
                    format!("✔ Rilevato {p}: ti propongo la guida «{}».", g.title)
                } else {
                    format!("✔ Detected {p}: showing the guide «{}» (in Italian).", g.title)
                },
            ),
        };
        ui.colored_label(color, text);
    }

    // ───────────────────────────────────────── barra laterale
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.label(RichText::new(format!("{} · {}", tr!("CATEGORIE", "CATEGORIES"), self.g().distro.to_uppercase())).small().color(MUTED));
        ui.add_space(4.0);
        let status = self.status.lock().unwrap().clone();
        let items = self.g().items;
        let categories = self.g().categories;
        let count = |cat: Option<&str>| {
            let items: Vec<_> = items
                .iter()
                .filter(|i| cat.is_none_or(|c| i.category == c))
                .filter(|i| !matches!(i.check, Check::None))
                .collect();
            let done = status
                .as_ref()
                .map(|m| items.iter().filter(|i| m.get(i.id) == Some(&Status::Installed)).count());
            (done, items.len())
        };
        let mut entry = |ui: &mut egui::Ui, cat: Option<&'static str>, label: String| {
            let (d, t) = count(cat);
            let suffix = match (d, t) {
                (_, 0) => String::new(),
                (Some(d), t) => format!("  {d}/{t}"),
                (None, t) => format!("  …/{t}"),
            };
            let sel = self.category == cat;
            let w = ui.available_width();
            let r = ui
                .with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                    ui.set_width(w);
                    ui.add(egui::SelectableLabel::new(sel, RichText::new(format!("{label}{suffix}")).size(14.0)))
                })
                .inner;
            if r.clicked() {
                self.category = cat;
            }
        };
        entry(ui, None, tr!("📚 Tutto", "📚 All").into());
        for (c, icon) in categories {
            entry(ui, Some(c), format!("{icon} {}", i18n::category(c)));
        }

        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new(tr!("Basato sulle guide di", "Based on the guides by")).small().color(MUTED));
        ui.hyperlink_to(RichText::new("www.marcosbox.com").color(ACCENT).strong(), SITE_URL);
    }

    // ───────────────────────────────────────── scheda elemento
    fn item_card(&mut self, ui: &mut egui::Ui, it: &'static Item, busy: bool, actions: &mut Vec<Action>) {
        let st = self.status_of(it.id);
        let can = self.can_install() && !busy;
        egui::Frame::new()
            .fill(Color32::from_rgb(0x24, 0x26, 0x2B))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x34, 0x37, 0x3D)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let selectable = !it.install.is_empty() && it.confirm.is_empty();
                    let mut sel = self.selected.contains(it.id);
                    if ui
                        .add_enabled(selectable && can, egui::Checkbox::without_text(&mut sel))
                        .on_hover_text(tr!("Seleziona per l'installazione multipla", "Select for batch installation"))
                        .changed()
                    {
                        if sel {
                            self.selected.insert(it.id);
                        } else {
                            self.selected.remove(it.id);
                        }
                    }
                    ui.label(RichText::new(i18n::name(it)).size(15.5).strong().color(Color32::WHITE));
                    badge(ui, it.kind.label(), kind_color(it.kind));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match st {
                        Some(Status::Installed) => {
                            let t = if matches!(it.kind, Kind::System | Kind::Repo | Kind::Flatpak) { tr!("✔ Attivo", "✔ Enabled") } else { tr!("✔ Installato", "✔ Installed") };
                            ui.label(RichText::new(t).color(OK));
                        }
                        Some(Status::NotInstalled) => {
                            let t = if matches!(it.kind, Kind::System | Kind::Repo | Kind::Flatpak) { tr!("○ Non attivo", "○ Not enabled") } else { tr!("○ Non installato", "○ Not installed") };
                            ui.label(RichText::new(t).color(MUTED));
                        }
                        Some(Status::NotApplicable) => {}
                        None => {
                            ui.spinner();
                        }
                    });
                });
                ui.add_space(2.0);
                ui.label(RichText::new(i18n::description(it)).color(Color32::from_rgb(0xC9, 0xCD, 0xD2)));
                if !i18n::tip(it).is_empty() {
                    ui.label(RichText::new(format!("ℹ {}", i18n::tip(it))).italics().color(Color32::from_rgb(0xE8, 0xB3, 0x6A)));
                }
                if self.show_commands && !it.install.is_empty() {
                    ui.add_space(2.0);
                    let cmd = it.install.trim_start_matches("export DEBIAN_FRONTEND=noninteractive; ");
                    ui.label(RichText::new(format!("$ {cmd}")).monospace().small().color(MUTED));
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let installed = st == Some(Status::Installed);
                    if !it.install.is_empty() {
                        let toggle = matches!(it.kind, Kind::System | Kind::Repo | Kind::Flatpak);
                        let label = match (it.check, installed) {
                            (Check::None, _) => tr!("▶ Esegui", "▶ Run"),
                            (_, true) => tr!("↻ Reinstalla", "↻ Reinstall"),
                            (_, false) if toggle => tr!("✔ Attiva", "✔ Enable"),
                            _ => tr!("⬇ Installa", "⬇ Install"),
                        };
                        let btn = egui::Button::new(RichText::new(label).color(Color32::WHITE)).fill(if installed {
                            Color32::from_rgb(0x3A, 0x3D, 0x44)
                        } else {
                            BTN
                        });
                        let r = ui.add_enabled(can, btn);
                        let r = if !self.can_install() {
                            r.on_disabled_hover_text(tr!("Questa guida non corrisponde al sistema in uso", "This guide does not match your system"))
                        } else {
                            r
                        };
                        if r.clicked() {
                            if it.confirm.is_empty() {
                                actions.push(Action::Install(vec![it]));
                            } else {
                                self.pending = Some(Pending { item: it, remove: false });
                            }
                        }
                    }
                    if !it.remove.is_empty() && installed {
                        let label = if matches!(it.kind, Kind::System | Kind::Repo | Kind::Flatpak) { tr!("↻ Disattiva", "↻ Disable") } else { tr!("🗑 Rimuovi", "🗑 Remove") };
                        if ui.add_enabled(can, egui::Button::new(label)).clicked() {
                            self.pending = Some(Pending { item: it, remove: true });
                        }
                    }
                    if !it.url.is_empty() {
                        let label = match it.kind {
                            Kind::Web => tr!("🌐 Vai al download", "🌐 Go to download"),
                            Kind::Guide => tr!("📖 Apri la guida", "📖 Open the guide"),
                            _ => tr!("🌐 Sito / info", "🌐 Website / info"),
                        };
                        let b = egui::Button::new(if it.kind == Kind::Guide {
                            RichText::new(label).color(Color32::WHITE)
                        } else {
                            RichText::new(label)
                        });
                        let b = if it.kind == Kind::Guide { b.fill(BTN) } else { b };
                        if ui.add(b).clicked() {
                            runner::open_url(it.url);
                        }
                    }
                    if it.kind == Kind::Web {
                        let t = format!("{} .{} {}", tr!("📦 Installa il", "📦 Install the downloaded"), self.g().local_pkg_ext, tr!("scaricato…", "…"));
                        if ui.add_enabled(can, egui::Button::new(t)).clicked() {
                            actions.push(Action::LocalPkg);
                        }
                    }
                });
            });
    }

    fn about(&mut self, ctx: &egui::Context) {
        let mut open = self.show_about;
        egui::Window::new(tr!("Informazioni su BoxStart", "About BoxStart"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    if let Some((tex, size)) = &self.logo {
                        let h = 70.0;
                        let w = (size.x / size.y * h).min(320.0);
                        ui.image((tex.id(), Vec2::new(w, h)));
                    }
                    ui.label(RichText::new(format!("BoxStart {VERSION}")).size(20.0).strong());
                    ui.label(tr!("La post-installazione di Linux in un clic, secondo le guide di Marco's Box.", "Linux post-installation in one click, following Marco's Box guides."));
                    ui.add_space(6.0);
                    ui.label(RichText::new(tr!("Guide supportate (in italiano):", "Supported guides (in Italian):")).color(MUTED));
                    for g in GUIDES {
                        ui.hyperlink_to(g.title, g.url);
                    }
                    ui.add_space(6.0);
                    ui.hyperlink_to("🌐 www.marcosbox.com", SITE_URL);
                    ui.hyperlink_to(tr!("💻 Codice sorgente su GitHub", "💻 Source code on GitHub"), REPO_URL);
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr!("Software libero con licenza MIT", "Free software under the MIT license")).small().color(MUTED));
                });
            });
        self.show_about = open;
    }
}

enum Action {
    Install(Vec<&'static Item>),
    Remove(&'static Item),
    LocalPkg,
}

fn kind_color(k: Kind) -> Color32 {
    match k {
        Kind::Apt => Color32::from_rgb(0x4C, 0x8B, 0xF5),
        Kind::Dnf => Color32::from_rgb(0x51, 0xA2, 0xDA),
        Kind::Snap => Color32::from_rgb(0x82, 0xBE, 0x00),
        Kind::Flatpak => Color32::from_rgb(0x4A, 0x90, 0xD9),
        Kind::Deb => Color32::from_rgb(0xA8, 0x6B, 0xF0),
        Kind::Repo => Color32::from_rgb(0xD9, 0x6C, 0xC9),
        Kind::Script => Color32::from_rgb(0xE0, 0x9F, 0x3E),
        Kind::Web => Color32::from_rgb(0x2B, 0xB3, 0xC0),
        Kind::Guide => Color32::from_rgb(0xF2, 0xC1, 0x4E),
        Kind::System => ACCENT,
    }
}

fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.7)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().strong().color(color));
        });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (busy, current, last_ok) = {
            let j = self.job.lock().unwrap();
            (j.running, j.current.clone(), j.last_ok)
        };
        let can = self.can_install();
        let mut actions: Vec<Action> = Vec::new();

        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(Color32::from_rgb(0x1A, 0x1B, 0x1F)).inner_margin(egui::Margin::symmetric(14, 10)))
            .show(ctx, |ui| self.header(ui, busy));

        // ── barra azioni + registro
        egui::TopBottomPanel::bottom("bottom")
            .resizable(true)
            .default_height(200.0)
            .frame(egui::Frame::new().fill(Color32::from_rgb(0x1A, 0x1B, 0x1F)).inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let n = self.selected.len();
                    let b = egui::Button::new(RichText::new(format!("{} ({n})", tr!("⬇ Installa selezionati", "⬇ Install selected"))).color(Color32::WHITE)).fill(BTN);
                    if ui.add_enabled(can && !busy && n > 0, b).clicked() {
                        let items: Vec<_> = self.g().items.iter().filter(|i| self.selected.contains(i.id)).collect();
                        actions.push(Action::Install(items));
                    }
                    if ui
                        .add_enabled(can && !busy, egui::Button::new(tr!("☑ Seleziona mancanti", "☑ Select missing")))
                        .on_hover_text(tr!("Seleziona tutto ciò che non è ancora installato nella vista corrente", "Select everything not yet installed in the current view"))
                        .clicked()
                    {
                        for it in self.visible_items() {
                            if !it.install.is_empty() && it.confirm.is_empty() && self.status_of(it.id) == Some(Status::NotInstalled) {
                                self.selected.insert(it.id);
                            }
                        }
                    }
                    if ui.add_enabled(!busy && n > 0, egui::Button::new(tr!("✖ Deseleziona", "✖ Clear selection"))).clicked() {
                        self.selected.clear();
                    }
                    ui.separator();
                    let t = if i18n::is_it() { format!("📦 Installa .{} locale…", self.g().local_pkg_ext) } else { format!("📦 Install local .{}…", self.g().local_pkg_ext) };
                    if ui.add_enabled(can && !busy, egui::Button::new(t)).clicked() {
                        actions.push(Action::LocalPkg);
                    }
                    if ui.add_enabled(!busy, egui::Button::new(tr!("⟳ Ricontrolla", "⟳ Recheck"))).clicked() {
                        self.refresh(ctx);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.toggle_value(&mut self.show_log, tr!("📄 Registro", "📄 Log"));
                        ui.toggle_value(&mut self.show_commands, tr!("⌨ Mostra comandi", "⌨ Show commands"));
                    });
                });
                ui.horizontal(|ui| {
                    if busy {
                        ui.spinner();
                        ui.label(RichText::new(format!("{} {current}", tr!("In corso:", "Running:"))).color(ACCENT));
                    } else {
                        match last_ok {
                            Some(true) => ui.colored_label(OK, tr!("✔ Ultima operazione completata con successo", "✔ Last operation completed successfully")),
                            Some(false) => ui.colored_label(ERR, tr!("✖ Ultima operazione terminata con errori o annullata", "✖ Last operation failed or was cancelled")),
                            None => ui.label(
                                RichText::new(tr!("Pronto. La password di amministratore verrà chiesta una sola volta per ogni operazione.", "Ready. The administrator password is asked only once per operation.")).color(MUTED),
                            ),
                        };
                    }
                });
                if self.show_log {
                    ui.add_space(4.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(0x10, 0x11, 0x13))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                                let j = self.job.lock().unwrap();
                                for l in &j.log {
                                    let c = if l.starts_with('✔') || (l.starts_with('━') && l.contains('✔')) {
                                        OK
                                    } else if l.starts_with('✖') || (l.starts_with('━') && l.contains('✖')) || l.starts_with("E:") || l.starts_with("Error") {
                                        ERR
                                    } else if l.starts_with('▶') || l.starts_with('━') {
                                        ACCENT
                                    } else {
                                        Color32::from_rgb(0xB8, 0xBC, 0xC2)
                                    };
                                    ui.label(RichText::new(l).monospace().size(12.0).color(c));
                                }
                            });
                        });
                }
            });

        egui::SidePanel::left("side")
            .resizable(false)
            .exact_width(230.0)
            .frame(egui::Frame::new().fill(Color32::from_rgb(0x1E, 0x1F, 0x24)).inner_margin(egui::Margin::symmetric(10, 6)))
            .show(ctx, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_rgb(0x1C, 0x1D, 0x21)).inner_margin(egui::Margin::symmetric(14, 10)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let title = self.category.map(i18n::category).unwrap_or(tr!("Tutti i programmi e i suggerimenti", "All programs and tips"));
                    ui.label(RichText::new(title).size(18.0).strong().color(Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(tr!("🔍 Cerca…", "🔍 Search…")).desired_width(220.0));
                    });
                });
                ui.add_space(6.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let items = self.visible_items();
                    if items.is_empty() {
                        ui.label(RichText::new(tr!("Nessun risultato.", "No results.")).color(MUTED));
                    }
                    let mut last_cat = "";
                    for it in items {
                        if self.category.is_none() && it.category != last_cat {
                            last_cat = it.category;
                            ui.add_space(6.0);
                            let icon = self.g().categories.iter().find(|c| c.0 == it.category).map(|c| c.1).unwrap_or("");
                            ui.label(RichText::new(format!("{icon} {}", i18n::category(it.category).to_uppercase())).small().strong().color(ACCENT));
                        }
                        self.item_card(ui, it, busy, &mut actions);
                        ui.add_space(4.0);
                    }
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(tr!("Programmi e suggerimenti tratti dalla guida", "Programs and tips taken from the guide")).color(MUTED));
                        ui.hyperlink_to(format!("«{}»", self.g().title), self.g().url);
                        ui.label(RichText::new(tr!("di", "by")).color(MUTED));
                        ui.hyperlink_to("Marco's Box", SITE_URL);
                    });
                });
            });

        // ── conferme
        if let Some(Pending { item: it, remove }) = self.pending {
            let mut open = true;
            let mut decided: Option<bool> = None;
            egui::Window::new(tr!("Conferma", "Confirm"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    let toggle = matches!(it.kind, Kind::System | Kind::Repo | Kind::Flatpak);
                    let msg = if remove {
                        if i18n::is_it() {
                            let verb = if toggle { "disattivare" } else { "rimuovere" };
                            format!("Vuoi davvero {verb} «{}»?", i18n::name(it))
                        } else {
                            let verb = if toggle { "disable" } else { "remove" };
                            format!("Do you really want to {verb} «{}»?", i18n::name(it))
                        }
                    } else if i18n::is_it() {
                        format!("{}\n\nVuoi procedere con «{}»?", i18n::confirm(it), i18n::name(it))
                    } else {
                        format!("{}\n\nDo you want to proceed with «{}»?", i18n::confirm(it), i18n::name(it))
                    };
                    ui.set_max_width(420.0);
                    ui.label(msg);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new(tr!("Sì, procedi", "Yes, proceed")).color(Color32::WHITE)).fill(BTN)).clicked() {
                            decided = Some(true);
                        }
                        if ui.button(tr!("Annulla", "Cancel")).clicked() {
                            decided = Some(false);
                        }
                    });
                });
            if !open || decided.is_some() {
                self.pending = None;
            }
            if decided == Some(true) {
                actions.push(if remove { Action::Remove(it) } else { Action::Install(vec![it]) });
            }
        }

        if self.show_about {
            self.about(ctx);
        }

        for a in actions {
            match a {
                Action::Install(items) => {
                    let steps = items
                        .iter()
                        .filter(|i| !i.install.is_empty())
                        .map(|i| (i18n::name(i).to_string(), i.install.to_string()))
                        .collect();
                    self.selected.clear();
                    self.run(ctx, steps);
                }
                Action::Remove(it) => {
                    self.run(ctx, vec![(format!("{} {}", tr!("Rimozione di", "Removing"), i18n::name(it)), it.remove.to_string())]);
                }
                Action::LocalPkg => {
                    let ext = self.g().local_pkg_ext;
                    match runner::pick_package(ext) {
                        Some(p) => {
                            let name = std::path::Path::new(&p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                            let cmd = format!("{} {}", self.g().local_pkg_cmd, runner::shell_quote(&p));
                            self.run(ctx, vec![(format!("{} {name}", tr!("Installazione di", "Installing")), cmd)]);
                        }
                        None => {
                            self.job.lock().unwrap().log.push(if i18n::is_it() { format!("Nessun pacchetto .{ext} selezionato (serve zenity per il selettore di file).") } else { format!("No .{ext} package selected (zenity is needed for the file chooser).") });
                        }
                    }
                }
            }
        }
    }
}
