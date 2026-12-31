//! BoxStart — la post-installazione di Linux in un clic, secondo le guide di Marco's Box.
//!
//! Riconosce la distribuzione in uso (Ubuntu o Fedora e derivate) e propone
//! la guida post-installazione corretta pubblicata su https://www.marcosbox.com,
//! permettendo di installare e gestire programmi e suggerimenti con un clic.

#[macro_use]
mod i18n;
mod catalog;
mod cli;
mod extras;
mod icons;
mod remote;
mod runner;
mod theme;
mod update;

use catalog::{Check, Family, GUIDES, Guide, Item, Kind, PROFILES, REPO_URL, SITE_URL};
use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, TextureHandle, Vec2};
use runner::{OsInfo, Shared, Status};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use theme::{Palette, Settings, ThemeMode};

const APP_ID: &str = "boxstart";
const VERSION: &str = env!("CARGO_PKG_VERSION");

static LOGO_ON_DARK: &[u8] = include_bytes!("../assets/logo-on-dark.png");
static LOGO_ON_LIGHT: &[u8] = include_bytes!("../assets/logo-on-light.png");
static ICON_PNG: &[u8] = include_bytes!("../assets/boxstart.png");

fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?.to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

fn texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<(TextureHandle, Vec2)> {
    decode_png(bytes).map(|(w, h, rgba)| {
        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
        (ctx.load_texture(name, img, egui::TextureOptions::LINEAR), Vec2::new(w as f32, h as f32))
    })
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // catalogo online salvato all'ultimo avvio: subito disponibile, poi si aggiorna in background
    if Settings::load().online_catalog {
        if let Some(t) = remote::load_cached() {
            let _ = catalog::load_overlay(&t);
        }
    }
    if let Some(code) = cli::run(&args, VERSION) {
        std::process::exit(code);
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("BoxStart")
        .with_app_id(APP_ID)
        .with_inner_size([1180.0, 800.0])
        .with_min_inner_size([760.0, 560.0]);
    if let Some((w, h, rgba)) = decode_png(ICON_PNG) {
        viewport = viewport.with_icon(egui::IconData { rgba, width: w, height: h });
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(APP_ID, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

type StatusMap = Arc<Mutex<Option<HashMap<&'static str, Status>>>>;
type IconQueue = Arc<Mutex<Option<Vec<(&'static str, egui::ColorImage)>>>>;

struct Pending {
    item: &'static Item,
    remove: bool,
}

enum Action {
    Install(Vec<&'static Item>),
    Remove(&'static Item),
    LocalPkg,
}

struct App {
    guide: usize,
    category: Option<&'static str>,
    selected: HashSet<&'static str>,
    status: StatusMap,
    job: Shared,
    search: String,
    show_commands: bool,
    log_open: bool,
    show_about: bool,
    os: OsInfo,
    pending: Option<Pending>,
    pending_local: bool,
    settings: Settings,
    pal: Palette,
    system_dark: Arc<Mutex<Option<bool>>>,
    logo_dark: Option<(TextureHandle, Vec2)>,
    logo_light: Option<(TextureHandle, Vec2)>,
    distro_logo: Option<TextureHandle>,
    icons: HashMap<&'static str, TextureHandle>,
    icon_queue: IconQueue,
    welcome: bool,
    welcome_sel: Option<HashSet<&'static str>>,
    last_ok_seen: Option<bool>,
    /// Aggiornamenti di BoxStart: nuova versione trovata, controllo in corso, stato dell'installazione.
    update_found: Arc<Mutex<Option<update::Available>>>,
    update_checking: Arc<Mutex<bool>>,
    update_manual: bool,
    update_dismissed: bool,
    updating: bool,
    update_done: Option<String>,
    install_kind: update::InstallKind,
    /// Ultimi articoli del blog (None = non ancora scaricati).
    posts: Arc<Mutex<Option<Vec<extras::Post>>>>,
    /// Messaggio temporaneo mostrato nella barra di stato.
    notice: Option<(String, f64)>,
    /// Nuovo catalogo scaricato in background, da applicare.
    catalog_new: Arc<Mutex<Option<String>>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        theme::install_fonts(ctx);
        let settings = Settings::load();

        // Tema di GNOME: lettura iniziale e controllo periodico in background.
        let system_dark = Arc::new(Mutex::new(theme::system_prefers_dark()));
        {
            let sd = system_dark.clone();
            let c = ctx.clone();
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let v = theme::system_prefers_dark();
                    let mut g = sd.lock().unwrap();
                    if *g != v {
                        *g = v;
                        c.request_repaint();
                    }
                }
            });
        }

        let os = runner::os_info();
        let guide = os.family.and_then(|f| GUIDES.iter().position(|g| g.family == f)).unwrap_or(0);
        let distro_logo = icons::distro_logo(&os.logo).map(|img| ctx.load_texture("distro-logo", img, egui::TextureOptions::LINEAR));

        let mut app = Self {
            guide,
            category: None,
            selected: HashSet::new(),
            status: Arc::new(Mutex::new(None)),
            job: Arc::new(Mutex::new(runner::JobState::default())),
            search: String::new(),
            show_commands: false,
            log_open: false,
            show_about: false,
            welcome: settings.show_welcome,
            settings,
            pal: theme::DARK,
            system_dark,
            logo_dark: texture(ctx, "logo-on-dark", LOGO_ON_DARK),
            logo_light: texture(ctx, "logo-on-light", LOGO_ON_LIGHT),
            distro_logo,
            icons: HashMap::new(),
            icon_queue: Arc::new(Mutex::new(None)),
            os,
            pending: None,
            pending_local: false,
            welcome_sel: None,
            last_ok_seen: None,
            update_found: Arc::new(Mutex::new(None)),
            update_checking: Arc::new(Mutex::new(false)),
            update_manual: false,
            update_dismissed: false,
            updating: false,
            update_done: None,
            install_kind: update::install_kind(),
            posts: Arc::new(Mutex::new(None)),
            notice: None,
            catalog_new: Arc::new(Mutex::new(None)),
        };
        if app.settings.online_catalog {
            app.fetch_catalog(ctx);
        }
        {
            let posts = app.posts.clone();
            let c = ctx.clone();
            std::thread::spawn(move || {
                *posts.lock().unwrap() = Some(extras::fetch_posts(4));
                c.request_repaint();
            });
        }
        if app.settings.check_updates {
            app.check_updates(ctx);
        }
        app.pal = theme::palette(app.want_dark());
        theme::apply(ctx, &app.pal);
        app.refresh(ctx);
        {
            let g = app.g();
            let mut j = app.job.lock().unwrap();
            j.log.push(trf!(
                "Benvenuto in BoxStart {VERSION}! Sistema rilevato: {}.",
                "Welcome to BoxStart {VERSION}! Detected system: {}.",
                "Bienvenue dans BoxStart {VERSION} ! Système détecté : {}.",
                "Willkommen bei BoxStart {VERSION}! Erkanntes System: {}.",
                "¡Bienvenido a BoxStart {VERSION}! Sistema detectado: {}.",
                app.os.pretty
            ));
            match app.os.family {
                Some(_) => j.log.push(format!("{} «{}» — {}", tr!("Guida proposta:", "Suggested guide:"), g.title, g.url)),
                None => j.log.push(
                    tr!(
                        "Distribuzione non supportata: puoi consultare le guide, ma l'installazione è disattivata.",
                        "Unsupported distribution: you can browse the guides, but installing is disabled."
                    )
                    .into(),
                ),
            }
        }
        app
    }

    /// Scarica in background il catalogo aggiornato.
    fn fetch_catalog(&self, ctx: &egui::Context) {
        let slot = self.catalog_new.clone();
        let c = ctx.clone();
        std::thread::spawn(move || {
            if let Some(t) = remote::refresh() {
                *slot.lock().unwrap() = Some(t);
                c.request_repaint();
            }
        });
    }

    /// Applica il catalogo scaricato (mai durante un'installazione).
    fn apply_catalog(&mut self, ctx: &egui::Context, busy: bool) {
        if busy || !self.settings.online_catalog {
            return;
        }
        let Some(text) = self.catalog_new.lock().unwrap().take() else { return };
        match catalog::load_overlay(&text) {
            Ok(warn) => {
                for w in warn {
                    self.job.lock().unwrap().log.push(format!("⚠ {}: {w}", tr!("Catalogo online", "Online catalog")));
                }
                self.welcome_sel = None;
                self.refresh(ctx);
                self.flash(tr!("Catalogo aggiornato con le ultime novità di Marco's Box.", "Catalog updated with the latest from Marco's Box.").to_string());
            }
            Err(e) => self.job.lock().unwrap().log.push(format!("⚠ {}: {e}", tr!("Catalogo online", "Online catalog"))),
        }
    }

    /// Controlla in background se è uscita una nuova versione di BoxStart.
    fn check_updates(&self, ctx: &egui::Context) {
        let found = self.update_found.clone();
        let checking = self.update_checking.clone();
        if std::mem::replace(&mut *checking.lock().unwrap(), true) {
            return;
        }
        let c = ctx.clone();
        std::thread::spawn(move || {
            let r = update::check(VERSION);
            *found.lock().unwrap() = r;
            *checking.lock().unwrap() = false;
            c.request_repaint();
        });
    }

    /// Avvia l'installazione dell'ultima versione di BoxStart.
    fn start_update(&mut self, ctx: &egui::Context) {
        let Some(found) = self.update_found.lock().unwrap().clone() else { return };
        let Some(script) = update::install_script(self.install_kind, &found.tag) else {
            runner::open_url(update::RELEASES_URL);
            return;
        };
        let v = found.version;
        self.updating = true;
        self.log_open = true;
        self.welcome = false;
        let title = trf!("Aggiornamento di BoxStart alla {v}", "Updating BoxStart to {v}", "Mise à jour de BoxStart vers la {v}", "BoxStart wird auf {v} aktualisiert", "Actualizando BoxStart a la {v}");
        runner::run_steps(self.job.clone(), ctx.clone(), vec![(title, script)], || {});
    }

    /// Barra in cima alla finestra per gli aggiornamenti di BoxStart.
    fn update_bar(&mut self, ctx: &egui::Context, busy: bool) {
        let pal = self.pal;
        let found = self.update_found.lock().unwrap().clone();
        let checking = *self.update_checking.lock().unwrap();

        // fine del controllo manuale: comunica il risultato
        if self.update_manual && !checking {
            self.update_manual = false;
            if found.is_none() {
                self.job.lock().unwrap().log.push(trf!(
                    "✔ Stai già usando l'ultima versione di BoxStart ({VERSION}).",
                    "✔ You are already using the latest BoxStart ({VERSION}).",
                    "✔ Vous utilisez déjà la dernière version de BoxStart ({VERSION}).",
                    "✔ Sie verwenden bereits die neueste Version von BoxStart ({VERSION}).",
                    "✔ Ya estás usando la última versión de BoxStart ({VERSION})."
                ));
                self.log_open = true;
            } else {
                self.update_dismissed = false;
            }
        }

        let show_done = self.update_done.is_some();
        let show_found = found.is_some() && !self.update_dismissed && !show_done;
        if !show_done && !show_found {
            return;
        }
        egui::TopBottomPanel::top("update")
            .frame(egui::Frame::new().fill(pal.accent_bg.gamma_multiply(if pal.dark { 0.25 } else { 0.12 })).inner_margin(egui::Margin::symmetric(16, 7)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(v) = &self.update_done {
                        let t = trf!(
                            "✔ BoxStart è stato aggiornato alla versione {v}. Riavvialo per usarla.",
                            "✔ BoxStart was updated to version {v}. Restart it to use it.",
                            "✔ BoxStart a été mis à jour vers la version {v}. Redémarrez-le pour l'utiliser.",
                            "✔ BoxStart wurde auf Version {v} aktualisiert. Starten Sie es neu, um sie zu verwenden.",
                            "✔ BoxStart se ha actualizado a la versión {v}. Reinícialo para usarla."
                        );
                        ui.label(RichText::new(t).color(pal.text).family(theme::bold()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(self.primary_button(tr!("↻ Riavvia BoxStart", "↻ Restart BoxStart"))).clicked() {
                                update::restart();
                            }
                        });
                    } else if let Some(a) = &found {
                        let t = trf!(
                            "È disponibile BoxStart {} (stai usando la {VERSION}).",
                            "BoxStart {} is available (you are using {VERSION}).",
                            "BoxStart {} est disponible (vous utilisez la {VERSION}).",
                            "BoxStart {} ist verfügbar (Sie verwenden {VERSION}).",
                            "BoxStart {} está disponible (estás usando la {VERSION}).",
                            a.version
                        );
                        ui.label(RichText::new(t).color(pal.text).family(theme::bold()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(tr!("Più tardi", "Later")).clicked() {
                                self.update_dismissed = true;
                            }
                            if ui.button(tr!("Novità", "What's new")).clicked() {
                                runner::open_url(update::RELEASES_URL);
                            }
                            let label = if self.install_kind == update::InstallKind::Portable {
                                tr!("⬇ Scarica", "⬇ Download")
                            } else {
                                tr!("⬇ Aggiorna ora", "⬇ Update now")
                            };
                            if ui.add_enabled(!busy, self.primary_button(label)).clicked() {
                                self.start_update(ctx);
                            }
                        });
                    }
                });
            });
    }

    /// Nome di un profilo pronto nella lingua dell'interfaccia.
    fn profile_name(key: &str) -> &'static str {
        match key {
            "gaming" => tr!("Gaming", "Gaming"),
            "office" => tr!("Ufficio", "Office"),
            "creative" => tr!("Grafica e video", "Graphics and video"),
            "developer" => tr!("Sviluppatore", "Developer"),
            _ => "",
        }
    }

    /// Seleziona le voci di un elenco che si possono installare e non sono ancora installate.
    fn select_ids<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) -> usize {
        let mut n = 0;
        for id in ids {
            if let Some(it) = self.g().find(id) {
                if !it.install.is_empty() && it.confirm.is_empty() && self.status_of(it.id) != Some(Status::Installed) && self.selected.insert(it.id) {
                    n += 1;
                }
            }
        }
        n
    }

    fn apply_profile(&mut self, key: &str) {
        if let Some(p) = PROFILES.iter().find(|p| p.0 == key) {
            let n = self.select_ids(p.2.iter().copied());
            self.category = None;
            self.welcome = false;
            let name = Self::profile_name(key);
            self.flash(trf!(
                "Profilo «{name}»: {n} voci selezionate. Controlla e premi «Installa selezionati».",
                "Profile «{name}»: {n} items selected. Review them and press «Install selected».",
                "Profil « {name} » : {n} éléments sélectionnés. Vérifiez puis appuyez sur « Installer la sélection ».",
                "Profil „{name}“: {n} Einträge ausgewählt. Prüfen Sie sie und klicken Sie auf „Auswahl installieren“.",
                "Perfil «{name}»: {n} elementos seleccionados. Revísalos y pulsa «Instalar selección»."
            ));
        }
    }

    fn flash(&mut self, msg: String) {
        self.job.lock().unwrap().log.push(format!("ℹ {msg}"));
        self.notice = Some((msg, 0.0));
    }

    fn export_choices(&mut self) {
        let Some(path) = runner::pick_selection_file(true) else { return };
        let ids: Vec<&str> = self
            .g()
            .ordered()
            .into_iter()
            .filter(|i| self.selected.contains(i.id) || (self.status_of(i.id) == Some(Status::Installed) && !matches!(i.check, Check::None)))
            .map(|i| i.id)
            .collect();
        let n = ids.len();
        match extras::write_selection(&path, &self.os.pretty, &ids) {
            Ok(()) => self.flash(trf!(
                "Esportate {n} voci in {path}",
                "Exported {n} items to {path}",
                "{n} éléments exportés dans {path}",
                "{n} Einträge nach {path} exportiert",
                "{n} elementos exportados a {path}"
            )),
            Err(e) => self.flash(format!("✖ {path}: {e}")),
        }
    }

    fn import_choices(&mut self) {
        let Some(path) = runner::pick_selection_file(false) else { return };
        match std::fs::read_to_string(&path) {
            Ok(t) => {
                let ids = extras::read_selection(&t);
                let n = self.select_ids(ids.iter().map(String::as_str));
                self.category = None;
                self.welcome = false;
                self.flash(trf!(
                    "Importate da {path}: {n} voci da installare selezionate.",
                    "Imported from {path}: {n} items to install selected.",
                    "Importé depuis {path} : {n} éléments à installer sélectionnés.",
                    "Aus {path} importiert: {n} zu installierende Einträge ausgewählt.",
                    "Importado de {path}: {n} elementos para instalar seleccionados."
                ));
            }
            Err(e) => self.flash(format!("✖ {path}: {e}")),
        }
    }

    fn copy_report(&mut self, ctx: &egui::Context) {
        let kind = match self.install_kind {
            update::InstallKind::Deb => "deb",
            update::InstallKind::Rpm => "rpm",
            update::InstallKind::Portable => "portable",
        };
        let log = self.job.lock().unwrap().log.clone();
        let r = extras::system_report(VERSION, &self.os.pretty, kind, &format!("{:?}", i18n::lang()), &log);
        ctx.copy_text(r);
        self.flash(
            tr!(
                "Rapporto di sistema copiato negli appunti: incollalo nella community Telegram di Marco's Box o in una segnalazione su GitHub.",
                "System report copied to the clipboard: paste it in the Marco's Box Telegram community or in a GitHub issue."
            )
            .to_string(),
        );
    }

    fn g(&self) -> &'static Guide {
        &GUIDES[self.guide]
    }

    fn want_dark(&self) -> bool {
        match self.settings.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::Auto => self.system_dark.lock().unwrap().unwrap_or(true),
        }
    }

    fn logo(&self) -> Option<&(TextureHandle, Vec2)> {
        if self.pal.dark { self.logo_dark.as_ref() } else { self.logo_light.as_ref() }
    }

    /// L'installazione è permessa solo se la guida corrisponde alla distro in uso.
    fn can_install(&self) -> bool {
        self.os.family == Some(self.g().family)
    }

    fn refresh(&self, ctx: &egui::Context) {
        let st = self.status.clone();
        let iq = self.icon_queue.clone();
        let c = ctx.clone();
        let g = self.g();
        *st.lock().unwrap() = None;
        std::thread::spawn(move || {
            let r = runner::detect_all(g.ordered());
            *st.lock().unwrap() = Some(r);
            c.request_repaint();
            let ids: Vec<&'static str> = g.items().map(|i| i.id).collect();
            *iq.lock().unwrap() = Some(icons::load_all(&ids));
            c.request_repaint();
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
            self.welcome_sel = None;
            self.refresh(ctx);
        }
    }

    fn run(&mut self, ctx: &egui::Context, mut steps: Vec<(String, String)>) {
        if steps.is_empty() || !self.can_install() {
            return;
        }
        if self.settings.snapshot {
            steps.insert(0, (tr!("Punto di ripristino (Timeshift)", "Restore point (Timeshift)").to_string(), catalog::SNAPSHOT.to_string()));
        }
        let st = self.status.clone();
        let iq = self.icon_queue.clone();
        let c = ctx.clone();
        let g = self.g();
        runner::run_steps(self.job.clone(), ctx.clone(), steps, move || {
            *st.lock().unwrap() = None;
            let r = runner::detect_all(g.ordered());
            *st.lock().unwrap() = Some(r);
            let ids: Vec<&'static str> = g.items().map(|i| i.id).collect();
            *iq.lock().unwrap() = Some(icons::load_all(&ids));
            c.request_repaint();
        });
    }

    fn visible_items(&self) -> Vec<&'static Item> {
        let q = self.search.to_lowercase();
        self.g()
            .ordered()
            .into_iter()
            .filter(|i| self.category.is_none_or(|c| i.category == c))
            .filter(|i| {
                q.is_empty()
                    || i18n::name(i).to_lowercase().contains(&q)
                    || i18n::description(i).to_lowercase().contains(&q)
                    || i18n::category(i.category).to_lowercase().contains(&q)
            })
            .collect()
    }

    /// (installati, totale) tra gli elementi verificabili di una categoria.
    fn counts(&self, cat: Option<&str>) -> (Option<usize>, usize) {
        let status = self.status.lock().unwrap();
        let items: Vec<_> = self
            .g()
            .items()
            .filter(|i| cat.is_none_or(|c| i.category == c))
            .filter(|i| !matches!(i.check, Check::None))
            .collect();
        let done = status.as_ref().map(|m| items.iter().filter(|i| m.get(i.id) == Some(&Status::Installed)).count());
        (done, items.len())
    }

    fn cat_icon(&self, cat: &str) -> &'static str {
        self.g().categories.iter().find(|c| c.0 == cat).map(|c| c.1).unwrap_or("•")
    }

    // ───────────────────────────────────────── elementi grafici riutilizzabili

    /// Casella di spunta in stile libadwaita (quadrato arrotondato, pieno d'accento se attiva).
    fn check(&self, ui: &mut egui::Ui, on: &mut bool, enabled: bool) -> egui::Response {
        let size = 20.0;
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(size), sense);
        if enabled && resp.clicked() {
            *on = !*on;
            resp.mark_changed();
        }
        let pal = &self.pal;
        let p = ui.painter();
        let alpha = if enabled { 1.0 } else { 0.45 };
        let r = CornerRadius::same(5);
        if *on {
            p.rect_filled(rect, r, pal.accent_bg.gamma_multiply(alpha));
            let c = rect.center();
            let pts = vec![egui::pos2(c.x - 4.5, c.y + 0.5), egui::pos2(c.x - 1.2, c.y + 3.8), egui::pos2(c.x + 5.0, c.y - 3.5)];
            p.add(egui::Shape::line(pts, Stroke::new(2.2_f32, pal.accent_fg.gamma_multiply(alpha))));
        } else {
            let hover = enabled && resp.hovered();
            p.rect_filled(rect, r, if hover { pal.button_hover } else { pal.card });
            p.rect_stroke(rect, r, Stroke::new(1.5_f32, if hover { pal.accent_bg } else { pal.muted.gamma_multiply(0.7 * alpha) }), egui::StrokeKind::Inside);
        }
        if enabled {
            resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            resp
        }
    }

    /// Pulsante del tema disegnato a mano (automatico / chiaro / scuro).
    fn theme_button(&mut self, ui: &mut egui::Ui) {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(36.0, 30.0), Sense::click());
        let pal = self.pal;
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(8), if resp.hovered() { pal.button_hover } else { pal.button });
        let c = rect.center();
        let rad = 7.0;
        match self.settings.theme {
            ThemeMode::Auto => {
                p.circle_stroke(c, rad, Stroke::new(1.6_f32, pal.text));
                let mut pts = Vec::new();
                for i in 0..=16 {
                    let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 16.0;
                    pts.push(egui::pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
                }
                p.add(egui::Shape::convex_polygon(pts, pal.text, Stroke::NONE));
            }
            ThemeMode::Light => {
                p.circle_filled(c, 4.0, pal.text);
                for i in 0..8 {
                    let a = std::f32::consts::TAU * i as f32 / 8.0;
                    let d = Vec2::new(a.cos(), a.sin());
                    p.line_segment([c + d * 6.5, c + d * 9.0], Stroke::new(1.6_f32, pal.text));
                }
            }
            ThemeMode::Dark => {
                p.circle_filled(c, rad, pal.text);
                p.circle_filled(c + Vec2::new(3.8, -3.0), rad - 0.5, if resp.hovered() { pal.button_hover } else { pal.button });
            }
        }
        let tip = match self.settings.theme {
            ThemeMode::Auto => tr!("Tema: automatico (segue GNOME). Clic per cambiare.", "Theme: automatic (follows GNOME). Click to change."),
            ThemeMode::Light => tr!("Tema: chiaro. Clic per cambiare.", "Theme: light. Click to change."),
            ThemeMode::Dark => tr!("Tema: scuro. Clic per cambiare.", "Theme: dark. Click to change."),
        };
        if resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.settings.theme = match self.settings.theme {
                ThemeMode::Auto => ThemeMode::Light,
                ThemeMode::Light => ThemeMode::Dark,
                ThemeMode::Dark => ThemeMode::Auto,
            };
            self.settings.save();
        }
    }

    fn primary_button(&self, text: impl Into<String>) -> egui::Button<'static> {
        egui::Button::new(RichText::new(text.into()).color(self.pal.accent_fg).family(theme::bold())).fill(self.pal.accent_bg)
    }

    fn progress_line(&self, ui: &mut egui::Ui, frac: f32, width: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 4.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(2), self.pal.track);
        if frac > 0.0 {
            let mut r = rect;
            r.set_width((rect.width() * frac.clamp(0.0, 1.0)).max(4.0));
            p.rect_filled(r, CornerRadius::same(2), if frac >= 1.0 { self.pal.success } else { self.pal.accent_bg });
        }
    }

    /// Icona del programma (vera, se trovata nel sistema) o segnaposto colorato.
    fn item_icon(&self, ui: &mut egui::Ui, it: &Item, size: f32) {
        if let Some(tex) = self.icons.get(it.id) {
            ui.add(egui::Image::new((tex.id(), Vec2::splat(size))));
            return;
        }
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        let c = kind_color(it.kind, &self.pal);
        let p = ui.painter();
        let r = CornerRadius::same((size * 0.24) as u8);
        p.rect_filled(rect, r, c.gamma_multiply(if self.pal.dark { 0.30 } else { 0.16 }));
        p.rect_stroke(rect, r, Stroke::new(1.0_f32, c.gamma_multiply(0.45)), egui::StrokeKind::Inside);
        let glyph = match it.kind {
            Kind::Guide => "📖",
            Kind::Web => "🌐",
            Kind::Repo | Kind::Flatpak => "📦",
            _ => self.cat_icon(it.category),
        };
        p.text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::proportional(size * 0.46), c);
    }

    fn badge(&self, ui: &mut egui::Ui, text: &str, color: Color32) {
        egui::Frame::new()
            .fill(color.gamma_multiply(if self.pal.dark { 0.22 } else { 0.12 }))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(7, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(text).size(10.5).family(theme::bold()).color(color));
            });
    }

    fn pill(&self, ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) {
        egui::Frame::new()
            .fill(bg)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(10, 3))
            .show(ui, |ui| {
                ui.label(RichText::new(text).size(12.5).color(fg));
            });
    }

    // ───────────────────────────────────────── barra superiore (headerbar)

    fn header(&mut self, ui: &mut egui::Ui, busy: bool) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.set_min_height(38.0);
            let logo = self.logo().map(|(t, s)| (t.id(), *s));
            let resp = if let Some((id, size)) = logo {
                let h = 30.0;
                ui.add(egui::Image::new((id, Vec2::new(size.x / size.y * h, h))).sense(Sense::click()))
            } else {
                ui.label(RichText::new("Marco's Box").size(18.0).family(theme::bold()))
            };
            if resp.on_hover_text(tr!("Visita www.marcosbox.com", "Visit www.marcosbox.com")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                runner::open_url(SITE_URL);
            }
            ui.add_space(6.0);
            let (r, _) = ui.allocate_exact_size(Vec2::new(1.0, 26.0), Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::ZERO, self.pal.border);
            ui.add_space(6.0);
            ui.label(RichText::new("BoxStart").size(18.0).family(theme::bold()));
            ui.label(RichText::new(format!("v{VERSION}")).size(11.5).color(self.pal.muted));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // menu principale
                ui.menu_button(RichText::new("☰").size(17.0), |ui| {
                    ui.set_min_width(250.0);
                    if ui.button(tr!("🏠 Schermata di benvenuto", "🏠 Welcome screen")).clicked() {
                        self.welcome = true;
                        self.welcome_sel = None;
                        ui.close_menu();
                    }
                    let t = trf!(
                        "📦 Installa un .{} scaricato…",
                        "📦 Install a downloaded .{}…",
                        "📦 Installer un .{} téléchargé…",
                        "📦 Heruntergeladenes .{} installieren…",
                        "📦 Instalar un .{} descargado…",
                        self.g().local_pkg_ext
                    );
                    if ui.add_enabled(self.can_install() && !busy, egui::Button::new(t)).clicked() {
                        self.pending_local = true;
                        ui.close_menu();
                    }
                    if ui.add_enabled(!busy, egui::Button::new(tr!("⟳ Ricontrolla lo stato", "⟳ Recheck status"))).clicked() {
                        self.refresh(&ctx);
                        if self.settings.online_catalog {
                            self.fetch_catalog(&ctx);
                        }
                        ui.close_menu();
                    }
                    ui.checkbox(&mut self.show_commands, tr!("Mostra i comandi", "Show commands"));
                    if ui.checkbox(&mut self.settings.snapshot, tr!("Punto di ripristino prima di installare", "Restore point before installing")).on_hover_text(tr!(
                        "Con Timeshift installato e configurato, BoxStart crea un'istantanea del sistema prima di ogni operazione.",
                        "With Timeshift installed and set up, BoxStart takes a system snapshot before every operation."
                    )).changed() {
                        self.settings.save();
                    }
                    ui.separator();
                    if ui.add_enabled(!busy, egui::Button::new(tr!("📦 Esporta le mie scelte…", "📦 Export my choices…"))).clicked() {
                        ui.close_menu();
                        self.export_choices();
                    }
                    if ui.add_enabled(!busy, egui::Button::new(tr!("📦 Importa le scelte…", "📦 Import choices…"))).clicked() {
                        ui.close_menu();
                        self.import_choices();
                    }
                    if ui.button(tr!("📋 Copia rapporto di sistema", "📋 Copy system report")).clicked() {
                        ui.close_menu();
                        self.copy_report(&ctx);
                    }
                    ui.separator();
                    let checking = *self.update_checking.lock().unwrap();
                    if ui.add_enabled(!checking && !busy, egui::Button::new(tr!("⬆ Controlla aggiornamenti", "⬆ Check for updates"))).clicked() {
                        self.update_manual = true;
                        self.check_updates(&ctx);
                        ui.close_menu();
                    }
                    if ui.checkbox(&mut self.settings.check_updates, tr!("Controlla all'avvio", "Check at startup")).changed() {
                        self.settings.save();
                    }
                    if ui
                        .add_enabled(!busy, egui::Checkbox::new(&mut self.settings.online_catalog, tr!("Catalogo aggiornato online", "Online-updated catalog")))
                        .on_hover_text(tr!(
                            "Scarica dal repository di BoxStart le correzioni e i programmi aggiunti dopo questa versione.",
                            "Downloads from the BoxStart repository the fixes and programs added after this version."
                        ))
                        .changed()
                    {
                        self.settings.save();
                        if self.settings.online_catalog {
                            if let Some(t) = remote::load_cached() {
                                let _ = catalog::load_overlay(&t);
                            }
                            self.fetch_catalog(&ctx);
                        } else {
                            catalog::set_overlay(None);
                        }
                        self.welcome_sel = None;
                        self.refresh(&ctx);
                    }
                    ui.separator();
                    ui.label(RichText::new(tr!("Aspetto", "Appearance")).size(12.0).color(self.pal.muted));
                    let before = self.settings.theme;
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.settings.theme, ThemeMode::Auto, tr!("Automatico", "Automatic"));
                        ui.selectable_value(&mut self.settings.theme, ThemeMode::Light, tr!("Chiaro", "Light"));
                        ui.selectable_value(&mut self.settings.theme, ThemeMode::Dark, tr!("Scuro", "Dark"));
                    });
                    if before != self.settings.theme {
                        self.settings.save();
                    }
                    ui.separator();
                    if ui.button(tr!("📖 Leggi la guida", "📖 Read the guide")).clicked() {
                        runner::open_url(self.g().url);
                        ui.close_menu();
                    }
                    if ui.button("🌐 www.marcosbox.com").clicked() {
                        runner::open_url(SITE_URL);
                        ui.close_menu();
                    }
                    if ui.button(tr!("♥ Sostieni Marco's Box su Ko-fi", "♥ Support Marco's Box on Ko-fi")).clicked() {
                        runner::open_url(catalog::KOFI_URL);
                        ui.close_menu();
                    }
                    if ui.button(tr!("ℹ Informazioni su BoxStart", "ℹ About BoxStart")).clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });

                // tema rapido
                self.theme_button(ui);

                // selettore guida
                let mut idx = self.guide;
                ui.add_enabled_ui(!busy, |ui| {
                    egui::ComboBox::from_id_salt("guide")
                        .width(170.0)
                        .selected_text(format!("{} {}", self.g().distro, self.g().range))
                        .show_ui(ui, |ui| {
                            for (i, g) in GUIDES.iter().enumerate() {
                                let mut t = format!("{} {}", g.distro, g.range);
                                if self.os.family == Some(g.family) {
                                    t.push_str(tr!("  · il tuo sistema", "  · your system"));
                                }
                                ui.selectable_value(&mut idx, i, t);
                            }
                        });
                });
                ui.label(RichText::new(tr!("Guida", "Guide")).color(self.pal.muted));
                self.set_guide(idx, &ctx);
            });
        });
    }

    /// Banner informativo sotto la barra superiore (solo per avvisi).
    fn banner(&self) -> Option<(Color32, Color32, String)> {
        let g = self.g();
        let p = &self.os.pretty;
        let pal = &self.pal;
        let d = g.distro;
        let sup = g.supported.join(", ");
        Some(match self.os.family {
            None => (
                pal.error,
                pal.error_bg,
                trf!(
                    "{p} non è supportato: BoxStart funziona su Ubuntu e Fedora (e derivate). Puoi leggere le guide, ma l'installazione è disattivata.",
                    "{p} is not supported: BoxStart works on Ubuntu and Fedora (and derivatives). You can read the guides, but installing is disabled.",
                    "{p} n'est pas pris en charge : BoxStart fonctionne sur Ubuntu et Fedora (et leurs dérivées). Vous pouvez lire les guides, mais l'installation est désactivée.",
                    "{p} wird nicht unterstützt: BoxStart läuft unter Ubuntu und Fedora (und Ablegern). Sie können die Anleitungen lesen, aber die Installation ist deaktiviert.",
                    "{p} no es compatible: BoxStart funciona en Ubuntu y Fedora (y sus derivadas). Puedes leer las guías, pero la instalación está desactivada."
                ),
            ),
            Some(f) if f != g.family => (
                pal.warning,
                pal.warning_bg,
                trf!(
                    "Stai consultando la guida per {d}, ma il tuo sistema è {p}: l'installazione è disattivata.",
                    "You are viewing the {d} guide, but your system is {p}: installing is disabled.",
                    "Vous consultez le guide pour {d}, mais votre système est {p} : l'installation est désactivée.",
                    "Sie sehen die Anleitung für {d}, Ihr System ist aber {p}: Die Installation ist deaktiviert.",
                    "Estás viendo la guía de {d}, pero tu sistema es {p}: la instalación está desactivada."
                ),
            ),
            // le derivate di Ubuntu vengono gestite da sole (Flatpak, codec di Mint, desktop)
            Some(Family::Ubuntu) if self.os.id != "ubuntu" => return None,
            Some(Family::Fedora) if self.os.id != "fedora" => (
                pal.warning,
                pal.warning_bg,
                trf!(
                    "{p} è una derivata di Fedora: alcune voci potrebbero non essere necessarie.",
                    "{p} is a Fedora derivative: some items may not be needed.",
                    "{p} est une dérivée de Fedora : certains éléments peuvent être inutiles.",
                    "{p} ist ein Fedora-Ableger: Einige Einträge sind eventuell nicht nötig.",
                    "{p} es una derivada de Fedora: algunos elementos pueden no ser necesarios."
                ),
            ),
            Some(_) if !g.supported.contains(&self.os.version_id.as_str()) => (
                pal.warning,
                pal.warning_bg,
                trf!(
                    "{p} non è tra le versioni supportate ({d} {sup}): alcune voci potrebbero non funzionare. Valuta l'aggiornamento a una versione ancora supportata.",
                    "{p} is not among the supported versions ({d} {sup}): some items may not work. Consider upgrading to a supported release.",
                    "{p} ne fait pas partie des versions prises en charge ({d} {sup}) : certains éléments peuvent ne pas fonctionner. Pensez à passer à une version prise en charge.",
                    "{p} gehört nicht zu den unterstützten Versionen ({d} {sup}): Einige Einträge funktionieren eventuell nicht. Erwägen Sie ein Upgrade auf eine unterstützte Version.",
                    "{p} no está entre las versiones compatibles ({d} {sup}): algunos elementos pueden no funcionar. Considera actualizar a una versión compatible."
                ),
            ),
            Some(_) => return None,
        })
    }

    // ───────────────────────────────────────── barra laterale

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        ui.add_space(10.0);
        // scheda del sistema rilevato
        egui::Frame::new()
            .fill(pal.card)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(t) = &self.distro_logo {
                        ui.add(egui::Image::new((t.id(), Vec2::splat(30.0))));
                    } else {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::same(8), pal.accent_bg.gamma_multiply(0.2));
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, "🐧", FontId::proportional(16.0), pal.accent_text);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new(tr!("Il tuo sistema", "Your system")).size(11.0).color(pal.muted));
                        ui.label(RichText::new(&self.os.pretty).size(13.0).family(theme::bold()));
                    });
                });
            });
        ui.add_space(12.0);
        ui.label(RichText::new(tr!("CATEGORIE", "CATEGORIES")).size(11.0).family(theme::bold()).color(pal.muted));
        ui.add_space(2.0);

        let mut entries: Vec<(Option<&'static str>, String)> = vec![(None, format!("📚  {}", tr!("Tutto", "All")))];
        for (c, icon) in self.g().categories {
            entries.push((Some(c), format!("{icon}  {}", i18n::category(c))));
        }
        let max_h = (ui.available_height() - 60.0).max(80.0);
        egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(max_h).show(ui, |ui| {
            for (cat, label) in entries {
                let (done, total) = self.counts(cat);
                let sel = self.category == cat;
                let w = ui.available_width();
                let h = if total > 0 { 42.0 } else { 34.0 };
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
                let p = ui.painter();
                if sel {
                    p.rect_filled(rect, CornerRadius::same(8), pal.accent_bg.gamma_multiply(if pal.dark { 0.28 } else { 0.14 }));
                } else if resp.hovered() {
                    p.rect_filled(rect, CornerRadius::same(8), pal.button);
                }
                let fg = if sel { pal.accent_text } else { pal.text };
                let cy = if total > 0 { rect.top() + 16.0 } else { rect.center().y };
                // accorcia l'etichetta se non entra accanto al contatore
                let max_w = w - if total > 0 { 62.0 } else { 20.0 };
                let font = FontId::proportional(14.0);
                let mut text = label.clone();
                while ui.fonts(|f| f.layout_no_wrap(text.clone(), font.clone(), fg).size().x) > max_w && text.chars().count() > 4 {
                    text.pop();
                    while text.ends_with(' ') {
                        text.pop();
                    }
                    if !text.ends_with('…') {
                        text.push('…');
                    }
                    let n = text.chars().count();
                    text = text.chars().take(n.saturating_sub(2)).collect::<String>() + "…";
                }
                let p = ui.painter();
                p.text(egui::pos2(rect.left() + 10.0, cy), Align2::LEFT_CENTER, &text, font, fg);
                if total > 0 {
                    let count = match done {
                        Some(d) => format!("{d}/{total}"),
                        None => format!("…/{total}"),
                    };
                    p.text(egui::pos2(rect.right() - 10.0, cy), Align2::RIGHT_CENTER, count, FontId::proportional(12.0), pal.muted);
                    let track = egui::Rect::from_min_size(egui::pos2(rect.left() + 10.0, rect.bottom() - 11.0), Vec2::new(w - 20.0, 3.0));
                    p.rect_filled(track, CornerRadius::same(2), pal.track);
                    if let Some(d) = done.filter(|d| *d > 0) {
                        let mut f = track;
                        f.set_width(track.width() * d as f32 / total as f32);
                        p.rect_filled(f, CornerRadius::same(2), if d == total { pal.success } else { pal.accent_bg });
                    }
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.category = cat;
                }
            }
        });

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(10.0);
            ui.hyperlink_to(RichText::new(tr!("♥ Sostieni su Ko-fi", "♥ Support on Ko-fi")).size(12.5).color(pal.muted), catalog::KOFI_URL)
                .on_hover_text(tr!("Offri un caffè a Marco's Box", "Buy Marco's Box a coffee"));
            ui.add_space(2.0);
            ui.hyperlink_to(RichText::new("www.marcosbox.com").color(pal.accent_text).family(theme::bold()), SITE_URL);
            ui.label(RichText::new(tr!("Basato sulle guide di", "Based on the guides by")).size(11.5).color(pal.muted));
        });
    }

    // ───────────────────────────────────────── scheda elemento

    fn item_card(&mut self, ui: &mut egui::Ui, it: &'static Item, busy: bool, actions: &mut Vec<Action>) {
        let pal = self.pal;
        let st = self.status_of(it.id);
        let can = self.can_install() && !busy;
        let toggle = matches!(it.kind, Kind::System | Kind::Repo);
        egui::Frame::new()
            .fill(pal.card)
            .stroke(Stroke::new(1.0_f32, pal.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    self.item_icon(ui, it, 48.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(i18n::name(it)).size(15.5).family(theme::bold()));
                            self.badge(ui, it.kind.label(), kind_color(it.kind, &pal));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let selectable = !it.install.is_empty() && it.confirm.is_empty();
                                if selectable {
                                    let mut sel = self.selected.contains(it.id);
                                    if self
                                        .check(ui, &mut sel, can)
                                        .on_hover_text(tr!("Seleziona per l'installazione multipla", "Select for batch installation"))
                                        .changed()
                                    {
                                        if sel {
                                            self.selected.insert(it.id);
                                        } else {
                                            self.selected.remove(it.id);
                                        }
                                    }
                                }
                            });
                        });
                        ui.label(RichText::new(i18n::description(it)).size(13.5).color(pal.muted));
                        if !i18n::tip(it).is_empty() {
                            ui.label(RichText::new(format!("ℹ {}", i18n::tip(it))).size(12.5).color(pal.accent_text));
                        }
                        if self.show_commands && !it.install.is_empty() {
                            let cmd = display_cmd(it.install);
                            egui::Frame::new()
                                .fill(pal.log_bg)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(8, 4))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("$ {cmd}")).monospace().size(11.5).color(pal.log_text));
                                });
                        }
                    });
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    match st {
                        Some(Status::Installed) => {
                            let t = if toggle { tr!("✔ Attivo", "✔ Enabled") } else { tr!("✔ Installato", "✔ Installed") };
                            self.pill(ui, t, pal.success, pal.success_bg);
                        }
                        Some(Status::NotInstalled) => {
                            let t = if toggle { tr!("Non attivo", "Not enabled") } else { tr!("Non installato", "Not installed") };
                            self.pill(ui, t, pal.muted, pal.button);
                        }
                        Some(Status::NotApplicable) => {}
                        None => {
                            ui.spinner();
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let installed = st == Some(Status::Installed);
                        // da destra: azione principale, rimuovi, link
                        if !it.install.is_empty() {
                            let label = match (it.check, installed) {
                                (Check::None, _) => tr!("▶ Esegui", "▶ Run"),
                                (_, true) => tr!("↻ Reinstalla", "↻ Reinstall"),
                                (_, false) if toggle => tr!("✔ Attiva", "✔ Enable"),
                                _ => tr!("⬇ Installa", "⬇ Install"),
                            };
                            let btn = if installed { egui::Button::new(label) } else { self.primary_button(label) };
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
                            let label = if toggle { tr!("Disattiva", "Disable") } else { tr!("🗑 Rimuovi", "🗑 Remove") };
                            if ui.add_enabled(can, egui::Button::new(label)).clicked() {
                                self.pending = Some(Pending { item: it, remove: true });
                            }
                        }
                        if it.kind == Kind::Web {
                            let t = trf!(
                                "📦 Installa il pacchetto scaricato (.{})",
                                "📦 Install the downloaded package (.{})",
                                "📦 Installer le paquet téléchargé (.{})",
                                "📦 Heruntergeladenes Paket installieren (.{})",
                                "📦 Instalar el paquete descargado (.{})",
                                self.g().local_pkg_ext
                            );
                            if ui.add_enabled(can, egui::Button::new(t)).clicked() {
                                actions.push(Action::LocalPkg);
                            }
                        }
                        if !it.url.is_empty() {
                            let label = match it.kind {
                                Kind::Web => tr!("🌐 Vai al download", "🌐 Go to download"),
                                Kind::Guide => tr!("📖 Apri la guida", "📖 Open the guide"),
                                _ => tr!("🌐 Sito", "🌐 Website"),
                            };
                            let b = if it.kind == Kind::Guide { self.primary_button(label) } else { egui::Button::new(label) };
                            if ui.add(b).on_hover_text(it.url).clicked() {
                                runner::open_url(it.url);
                            }
                        }
                    });
                });
            });
    }

    // ───────────────────────────────────────── vista principale

    fn main_view(&mut self, ui: &mut egui::Ui, busy: bool, actions: &mut Vec<Action>) {
        let pal = self.pal;
        let can = self.can_install();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let title = self.category.map(i18n::category).unwrap_or(tr!("Tutti i programmi e i suggerimenti", "All programs and tips"));
                ui.label(RichText::new(title).size(21.0).family(theme::bold()));
                let (done, total) = self.counts(self.category);
                if total > 0 {
                    ui.horizontal(|ui| {
                        if let Some(d) = done {
                            ui.label(
                                RichText::new(trf!("{d} di {total} completati", "{d} of {total} done", "{d} sur {total} terminés", "{d} von {total} erledigt", "{d} de {total} completados"))
                                    .size(12.5)
                                    .color(pal.muted),
                            );
                            self.progress_line(ui, d as f32 / total as f32, 140.0);
                        }
                    });
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(tr!("🔍 Cerca…", "🔍 Search…")).desired_width(220.0));
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(can && !busy, |ui| {
                ui.menu_button(tr!("★ Profili", "★ Profiles"), |ui| {
                    ui.set_min_width(220.0);
                    ui.label(RichText::new(tr!("Seleziona un gruppo di voci pronto", "Select a ready-made set of items")).size(12.0).color(pal.muted));
                    for (key, icon, _) in PROFILES {
                        if ui.button(format!("{icon}  {}", Self::profile_name(key))).clicked() {
                            ui.close_menu();
                            self.apply_profile(key);
                        }
                    }
                });
            });
            if ui
                .add_enabled(can && !busy, egui::Button::new(tr!("☑ Seleziona mancanti", "☑ Select missing")))
                .on_hover_text(tr!(
                    "Seleziona tutto ciò che non è ancora installato nella vista corrente",
                    "Select everything not yet installed in the current view"
                ))
                .clicked()
            {
                for it in self.visible_items() {
                    if !it.install.is_empty() && it.confirm.is_empty() && self.status_of(it.id) == Some(Status::NotInstalled) {
                        self.selected.insert(it.id);
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let n = self.selected.len();
                let label = if n > 0 {
                    format!("{} ({n})", tr!("⬇ Installa selezionati", "⬇ Install selected"))
                } else {
                    tr!("⬇ Installa selezionati", "⬇ Install selected").to_string()
                };
                if ui.add_enabled(can && !busy && n > 0, self.primary_button(label)).clicked() {
                    let items: Vec<_> = self.g().ordered().into_iter().filter(|i| self.selected.contains(i.id)).collect();
                    actions.push(Action::Install(items));
                }
                if n > 0 && ui.add_enabled(!busy, egui::Button::new("✖")).on_hover_text(tr!("Deseleziona tutto", "Clear selection")).clicked() {
                    self.selected.clear();
                }
            });
        });
        ui.add_space(10.0);

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let items = self.visible_items();
            if items.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🔍").size(40.0).color(pal.muted));
                    ui.label(RichText::new(tr!("Nessun risultato", "No results")).size(17.0).family(theme::bold()));
                    ui.label(RichText::new(tr!("Prova con un'altra parola.", "Try another word.")).color(pal.muted));
                });
                return;
            }
            let ncols = if ui.available_width() > 960.0 { 2 } else { 1 };
            // raggruppa per categoria (nella vista «Tutto»)
            let mut groups: Vec<(&'static str, Vec<&'static Item>)> = Vec::new();
            for it in items {
                match groups.last_mut() {
                    Some((c, v)) if *c == it.category => v.push(it),
                    _ => groups.push((it.category, vec![it])),
                }
            }
            for (cat, items) in groups {
                if self.category.is_none() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!("{}  {}", self.cat_icon(cat), i18n::category(cat).to_uppercase()))
                            .size(11.5)
                            .family(theme::bold())
                            .color(pal.accent_text),
                    );
                    ui.add_space(2.0);
                }
                for row in items.chunks(ncols) {
                    ui.columns(ncols, |cols| {
                        for (i, it) in row.iter().enumerate() {
                            self.item_card(&mut cols[i], it, busy, actions);
                        }
                    });
                    ui.add_space(4.0);
                }
            }
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(tr!("Programmi e suggerimenti tratti dalla guida", "Programs and tips taken from the guide")).size(12.5).color(pal.muted));
                ui.hyperlink_to(RichText::new(format!("«{}»", self.g().title)).size(12.5), self.g().url);
                ui.label(RichText::new(tr!("di", "by")).size(12.5).color(pal.muted));
                ui.hyperlink_to(RichText::new("Marco's Box").size(12.5), SITE_URL);
            });
            ui.add_space(8.0);
        });
    }

    // ───────────────────────────────────────── schermata di benvenuto

    fn card(&self) -> egui::Frame {
        egui::Frame::new()
            .fill(self.pal.card)
            .stroke(Stroke::new(1.0_f32, self.pal.border))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(egui::Margin::same(16))
    }

    fn section_title(&self, ui: &mut egui::Ui, title: &str, sub: &str) {
        ui.label(RichText::new(title).size(16.0).family(theme::bold()));
        if !sub.is_empty() {
            ui.label(RichText::new(sub).size(12.5).color(self.pal.muted));
        }
        ui.add_space(8.0);
    }

    /// Adattamenti automatici per il sistema in uso, da mostrare in alto.
    fn adaptations(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if self.os.family == Some(Family::Ubuntu) {
            if !catalog::snap_available() {
                v.push(tr!("📦 App in Flatpak al posto delle snap", "📦 Flatpak apps instead of snaps"));
            }
            if catalog::is_mint() {
                v.push(tr!("🎬 Codec di Linux Mint", "🎬 Linux Mint codecs"));
            }
        }
        if self.os.family.is_some() && !catalog::gnome_desktop() {
            v.push(tr!("🖥 Voci di GNOME nascoste", "🖥 GNOME items hidden"));
        }
        v
    }

    fn welcome_view(&mut self, ui: &mut egui::Ui, busy: bool, actions: &mut Vec<Action>) {
        let status_ready = self.status.lock().unwrap().is_some();
        if self.welcome_sel.is_none() && status_ready {
            let sel = self.g().recommended.iter().copied().filter(|id| self.status_of(id) != Some(Status::Installed)).collect();
            self.welcome_sel = Some(sel);
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let full = ui.available_width();
            let w = (full - 48.0).clamp(320.0, 1060.0);
            let pad = ((full - w) / 2.0).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.add_space(22.0);
                    self.welcome_hero(ui);
                    ui.add_space(16.0);
                    let wide = w >= 860.0;
                    let gap = 16.0;
                    if wide {
                        let left_w = ((w - gap) * 0.58).floor();
                        let right_w = w - gap - left_w;
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            ui.vertical(|ui| {
                                ui.set_width(left_w);
                                self.welcome_steps(ui, busy, status_ready, actions);
                                ui.add_space(gap);
                                self.welcome_profiles(ui, busy, status_ready);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(right_w);
                                self.welcome_apps(ui, busy, status_ready, actions);
                                ui.add_space(gap);
                                self.welcome_news(ui);
                                ui.add_space(gap);
                                self.welcome_kofi(ui);
                            });
                        });
                    } else {
                        self.welcome_steps(ui, busy, status_ready, actions);
                        ui.add_space(gap);
                        self.welcome_apps(ui, busy, status_ready, actions);
                        ui.add_space(gap);
                        if self.can_install() {
                            self.welcome_profiles(ui, busy, status_ready);
                            ui.add_space(gap);
                        }
                        self.welcome_news(ui);
                        ui.add_space(gap);
                        self.welcome_kofi(ui);
                    }
                    ui.add_space(14.0);
                    let mut show = self.settings.show_welcome;
                    if ui.checkbox(&mut show, tr!("Mostra questa schermata all'avvio", "Show this screen at startup")).changed() {
                        self.settings.show_welcome = show;
                        self.settings.save();
                    }
                    ui.add_space(22.0);
                });
            });
        });
    }

    fn welcome_hero(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let adapt = self.adaptations();
        let (done, total) = if self.can_install() { self.counts(None) } else { (None, 0) };
        egui::Frame::new()
            .fill(pal.accent_bg.gamma_multiply(0.10))
            .stroke(Stroke::new(1.0_f32, pal.accent_bg.gamma_multiply(0.35)))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(egui::Margin::symmetric(20, 18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(t) = &self.distro_logo {
                        ui.add(egui::Image::new((t.id(), Vec2::splat(64.0))));
                    } else {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::same(14), pal.accent_bg.gamma_multiply(0.25));
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, "🐧", FontId::proportional(32.0), pal.accent_text);
                    }
                    ui.add_space(6.0);
                    let right_w = if total > 0 && done.is_some() { 190.0 } else { 0.0 };
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - right_w).max(200.0));
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.label(RichText::new(tr!("Benvenuto in BoxStart", "Welcome to BoxStart")).size(26.0).family(theme::bold()));
                        if self.os.family.is_some() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(&self.os.pretty).family(theme::bold()));
                                ui.label(RichText::new("·").color(pal.muted));
                                ui.label(RichText::new(tr!("guida", "guide")).color(pal.muted));
                                ui.hyperlink_to(self.g().title, self.g().url);
                            });
                        } else {
                            ui.label(RichText::new(&self.os.pretty).family(theme::bold()));
                            ui.label(
                                RichText::new(tr!(
                                    "BoxStart supporta Ubuntu e Fedora (e derivate): puoi consultare le guide, ma non installare.",
                                    "BoxStart supports Ubuntu and Fedora (and derivatives): you can browse the guides, but not install."
                                ))
                                .color(pal.warning),
                            );
                        }
                        if !adapt.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for a in &adapt {
                                    self.pill(ui, a, pal.accent_text, pal.accent_bg.gamma_multiply(0.18));
                                }
                            })
                            .response
                            .on_hover_text(tr!(
                                "BoxStart si adatta da solo al tuo sistema: propone i pacchetti giusti e nasconde ciò che non serve.",
                                "BoxStart adapts to your system by itself: it offers the right packages and hides what you don't need."
                            ));
                        }
                    });
                    if let (Some(d), true) = (done, total > 0) {
                        ui.vertical(|ui| {
                            ui.set_width(right_w - 12.0);
                            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                                ui.label(RichText::new(format!("{d}/{total}")).size(26.0).family(theme::bold()).color(pal.accent_text));
                                ui.label(RichText::new(tr!("voci già a posto", "items already done")).size(12.5).color(pal.muted));
                                ui.add(egui::ProgressBar::new(d as f32 / total as f32).desired_height(6.0).desired_width(160.0));
                            });
                        });
                    }
                });
            });
    }

    fn welcome_steps(&mut self, ui: &mut egui::Ui, busy: bool, status_ready: bool, actions: &mut Vec<Action>) {
        let pal = self.pal;
        self.card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !self.can_install() {
                self.section_title(ui, tr!("Le guide di Marco's Box", "Marco's Box guides"), "");
                for g in GUIDES {
                    ui.hyperlink_to(g.title, g.url);
                }
                ui.add_space(10.0);
                if ui.add(egui::Button::new(tr!("Sfoglia il catalogo →", "Browse the catalog →")).min_size(Vec2::new(0.0, 34.0))).clicked() {
                    self.welcome = false;
                }
                return;
            }
            self.section_title(
                ui,
                tr!("Primi passi consigliati", "Recommended first steps"),
                tr!("I passaggi essenziali della guida. Togli la spunta a quelli che non ti servono.", "The essential steps of the guide. Untick anything you don't need."),
            );
            if !status_ready {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("Controllo cosa è già installato…", "Checking what's already installed…"));
                });
                return;
            }
            let recs: Vec<&'static Item> = self.g().recommended.iter().filter_map(|id| self.g().find(id)).collect();
            for it in recs {
                let installed = self.status_of(it.id) == Some(Status::Installed);
                let row = ui
                    .horizontal(|ui| {
                        ui.set_min_height(36.0);
                        let mut on = self.welcome_sel.as_ref().is_some_and(|s| s.contains(it.id));
                        if installed {
                            let mut t = true;
                            self.check(ui, &mut t, false);
                        } else if self.check(ui, &mut on, !busy).changed() {
                            if let Some(s) = self.welcome_sel.as_mut() {
                                if on {
                                    s.insert(it.id);
                                } else {
                                    s.remove(it.id);
                                }
                            }
                        }
                        self.item_icon(ui, it, 28.0);
                        let name = RichText::new(i18n::name(it)).family(theme::bold());
                        ui.label(if installed { name.color(pal.muted) } else { name });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if installed {
                                let t = if matches!(it.kind, Kind::System | Kind::Repo) { tr!("✔ Attivo", "✔ Enabled") } else { tr!("✔ Installato", "✔ Installed") };
                                self.pill(ui, t, pal.success, pal.success_bg);
                            }
                        });
                    })
                    .response;
                row.on_hover_text(i18n::description(it));
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let n = self.welcome_sel.as_ref().map(|s| s.len()).unwrap_or(0);
                let label = trf!("⬇ Installa ({n})", "⬇ Install ({n})", "⬇ Installer ({n})", "⬇ Installieren ({n})", "⬇ Instalar ({n})");
                if ui.add_enabled(!busy && n > 0, self.primary_button(label).min_size(Vec2::new(150.0, 38.0))).clicked() {
                    let sel = self.welcome_sel.clone().unwrap_or_default();
                    let items: Vec<_> = self.g().ordered().into_iter().filter(|i| sel.contains(i.id)).collect();
                    actions.push(Action::Install(items));
                    self.welcome = false;
                }
                if ui.add(egui::Button::new(tr!("Tutto il catalogo →", "Full catalog →")).min_size(Vec2::new(0.0, 38.0))).clicked() {
                    self.welcome = false;
                }
            });
        });
    }

    fn welcome_profiles(&mut self, ui: &mut egui::Ui, busy: bool, status_ready: bool) {
        if !self.can_install() {
            return;
        }
        let pal = self.pal;
        self.card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.section_title(
                ui,
                tr!("Profili pronti", "Ready-made profiles"),
                tr!("Seleziona in un clic i programmi per quello che fai.", "Select the programs for what you do in one click."),
            );
            let gap = 10.0;
            let tile_w = ((ui.available_width() - gap) / 2.0).floor();
            for row in PROFILES.chunks(2) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (key, icon, ids) in row {
                        let n = ids.iter().filter(|id| self.g().find(id).is_some()).count();
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(tile_w, 58.0), if busy || !status_ready { Sense::hover() } else { Sense::click() });
                        let hover = resp.hovered() && !busy;
                        let p = ui.painter();
                        p.rect_filled(rect, CornerRadius::same(12), if hover { pal.button_hover } else { pal.button });
                        if hover {
                            p.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0_f32, pal.accent_bg), egui::StrokeKind::Inside);
                        }
                        p.text(rect.left_center() + Vec2::new(16.0, 0.0), Align2::LEFT_CENTER, *icon, FontId::proportional(22.0), pal.accent_text);
                        p.text(rect.left_center() + Vec2::new(50.0, -9.0), Align2::LEFT_CENTER, Self::profile_name(key), FontId::new(14.5, theme::bold()), pal.text);
                        let sub = trf!("{n} programmi", "{n} programs", "{n} programmes", "{n} Programme", "{n} programas");
                        p.text(rect.left_center() + Vec2::new(50.0, 10.0), Align2::LEFT_CENTER, sub, FontId::proportional(12.0), pal.muted);
                        if resp.clicked() {
                            self.apply_profile(key);
                        }
                        resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    }
                });
                ui.add_space(gap);
            }
        });
    }

    fn welcome_apps(&mut self, ui: &mut egui::Ui, busy: bool, status_ready: bool, actions: &mut Vec<Action>) {
        let pal = self.pal;
        let apps: Vec<&'static Item> = ["boxsentry", "boxmisura", "dropall", "amministrabile"].iter().filter_map(|id| self.g().find(id)).collect();
        if apps.is_empty() {
            return;
        }
        let can = self.can_install();
        self.card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.section_title(
                ui,
                tr!("Le altre app di Marco's Box", "More apps by Marco's Box"),
                tr!("Programmi liberi per Linux, dallo stesso autore di BoxStart.", "Free programs for Linux, by the author of BoxStart."),
            );
            for it in apps {
                let installed = self.status_of(it.id) == Some(Status::Installed);
                let row = ui
                    .horizontal(|ui| {
                        ui.set_min_height(40.0);
                        self.item_icon(ui, it, 32.0);
                        ui.label(RichText::new(i18n::name(it)).family(theme::bold()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if installed {
                                self.pill(ui, tr!("✔ Installata", "✔ Installed"), pal.success, pal.success_bg);
                            } else if can {
                                if ui.add_enabled(!busy && status_ready, egui::Button::new(tr!("Installa", "Install"))).clicked() {
                                    actions.push(Action::Install(vec![it]));
                                }
                            }
                        });
                    })
                    .response;
                row.on_hover_text(i18n::description(it));
            }
        });
    }

    fn welcome_news(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let posts = self.posts.lock().unwrap().clone();
        self.card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.section_title(ui, tr!("Ultime da Marco's Box", "Latest from Marco's Box"), "");
            match posts.filter(|p| !p.is_empty()) {
                Some(posts) => {
                    for p in posts.iter().take(4) {
                        ui.hyperlink_to(RichText::new(format!("›  {}", p.title)).color(pal.text), &p.link);
                    }
                }
                None => {
                    ui.label(RichText::new(tr!("Guide, recensioni e il podcast su Linux e open source.", "Guides, reviews and the podcast about Linux and open source.")).color(pal.muted));
                }
            }
            ui.add_space(6.0);
            ui.hyperlink_to(tr!("Tutti gli articoli e il podcast →", "All articles and the podcast →"), extras::BLOG_URL);
        });
    }

    fn welcome_kofi(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        self.card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(tr!("BoxStart è gratuito e lo resterà", "BoxStart is free and will stay that way")).family(theme::bold()));
            ui.label(
                RichText::new(tr!(
                    "Se ti ha fatto risparmiare tempo, puoi sostenere Marco's Box con un caffè su Ko-fi.",
                    "If it saved you time, you can support Marco's Box with a coffee on Ko-fi."
                ))
                .size(12.5)
                .color(pal.muted),
            );
            ui.add_space(8.0);
            if ui.add(egui::Button::new(tr!("♥ Sostieni su Ko-fi", "♥ Support on Ko-fi")).min_size(Vec2::new(0.0, 32.0))).clicked() {
                runner::open_url(catalog::KOFI_URL);
            }
        });
    }

    // ───────────────────────────────────────── barra di stato e registro

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let pal = self.pal;
        let (busy, current, last_ok, progress, step, total, last_line) = {
            let j = self.job.lock().unwrap();
            let last = j.log.iter().rev().find(|l| !l.trim().is_empty() && !l.starts_with('━')).cloned().unwrap_or_default();
            (j.running, j.current.clone(), j.last_ok, j.progress(), j.step, j.total, last)
        };
        // apre il registro da solo se l'ultima operazione è fallita
        if last_ok != self.last_ok_seen {
            if last_ok == Some(false) {
                self.log_open = true;
            }
            if self.updating && last_ok.is_some() {
                self.updating = false;
                if last_ok == Some(true) {
                    self.update_done = self.update_found.lock().unwrap().as_ref().map(|a| a.version.clone());
                }
            }
            self.last_ok_seen = last_ok;
        }
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            if busy {
                ui.spinner();
                let t = trf!("Passo {} di {total}: {current}", "Step {} of {total}: {current}", "Étape {} sur {total} : {current}", "Schritt {} von {total}: {current}", "Paso {} de {total}: {current}", step.max(1));
                ui.label(RichText::new(t).family(theme::bold()));
                ui.add(egui::ProgressBar::new(progress).desired_width(180.0).desired_height(8.0).fill(pal.accent_bg));
                ui.label(RichText::new(format!("{:.0}%", progress * 100.0)).size(12.5).color(pal.muted));
                let mut short: String = last_line.chars().take(90).collect();
                if last_line.chars().count() > 90 {
                    short.push('…');
                }
                ui.label(RichText::new(short).monospace().size(11.5).color(pal.muted));
            } else {
                let now = ui.input(|i| i.time);
                if let Some((msg, t0)) = &mut self.notice {
                    if *t0 == 0.0 {
                        *t0 = now;
                    }
                    if now - *t0 < 8.0 {
                        ui.label(RichText::new(format!("ℹ {msg}")).color(pal.accent_text));
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                    }
                }
                let showing = self.notice.as_ref().is_some_and(|(_, t0)| *t0 > 0.0 && now - *t0 < 8.0);
                if !showing { match last_ok {
                    Some(true) => {
                        ui.label(RichText::new(tr!("✔ Ultima operazione completata con successo", "✔ Last operation completed successfully")).color(pal.success));
                    }
                    Some(false) => {
                        ui.label(RichText::new(tr!("✖ Ultima operazione terminata con errori o annullata", "✖ Last operation failed or was cancelled")).color(pal.error));
                    }
                    None => {
                        ui.label(
                            RichText::new(tr!(
                                "Pronto. La password di amministratore verrà chiesta una sola volta per ogni operazione.",
                                "Ready. The administrator password is asked only once per operation."
                            ))
                            .color(pal.muted),
                        );
                    }
                } }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if self.log_open { tr!("📄 Registro ⬇", "📄 Log ⬇") } else { tr!("📄 Registro ⬆", "📄 Log ⬆") };
                if ui.selectable_label(self.log_open, label).clicked() {
                    self.log_open = !self.log_open;
                }
                if last_ok == Some(false) && ui.button(tr!("📋 Copia rapporto", "📋 Copy report")).on_hover_text(tr!(
                    "Copia le informazioni sul sistema e il registro, da incollare quando chiedi aiuto.",
                    "Copies system information and the log, to paste when asking for help."
                )).clicked() {
                    let c = ui.ctx().clone();
                    self.copy_report(&c);
                }
                if self.log_open {
                    if ui.button(tr!("Pulisci", "Clear")).clicked() {
                        self.job.lock().unwrap().log.clear();
                    }
                    if ui.button(tr!("Copia", "Copy")).clicked() {
                        let text = self.job.lock().unwrap().log.join("\n");
                        ui.ctx().copy_text(text);
                    }
                }
            });
        });
        if self.log_open {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(pal.log_bg)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                        let j = self.job.lock().unwrap();
                        for l in &j.log {
                            let c = if l.starts_with('✔') || (l.starts_with('━') && l.contains('✔')) {
                                pal.success
                            } else if l.starts_with('✖') || (l.starts_with('━') && l.contains('✖')) || l.starts_with("E:") || l.starts_with("Error") {
                                pal.error
                            } else if l.starts_with('▶') || l.starts_with('━') {
                                pal.accent_text
                            } else {
                                pal.log_text
                            };
                            ui.label(RichText::new(l).monospace().size(12.0).color(c));
                        }
                    });
                });
        }
    }

    fn about(&mut self, ctx: &egui::Context) {
        let mut open = self.show_about;
        let pal = self.pal;
        egui::Window::new(tr!("Informazioni su BoxStart", "About BoxStart"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_width(380.0);
                ui.vertical_centered(|ui| {
                    if let Some((t, s)) = self.logo() {
                        let h = 46.0;
                        ui.add(egui::Image::new((t.id(), Vec2::new(s.x / s.y * h, h))));
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("BoxStart {VERSION}")).size(20.0).family(theme::bold()));
                    ui.label(
                        RichText::new(tr!(
                            "La post-installazione di Linux in un clic, secondo le guide di Marco's Box.",
                            "Linux post-installation in one click, following Marco's Box guides."
                        ))
                        .color(pal.muted),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr!("Guide supportate (in italiano):", "Supported guides (in Italian):")).size(12.0).color(pal.muted));
                    for g in GUIDES {
                        ui.hyperlink_to(g.title, g.url);
                        let t = trf!(
                            "Scritta per {} {} · BoxStart supporta {} {}",
                            "Written for {} {} · BoxStart supports {} {}",
                            "Écrit pour {} {} · BoxStart prend en charge {} {}",
                            "Geschrieben für {} {} · BoxStart unterstützt {} {}",
                            "Escrita para {} {} · BoxStart es compatible con {} {}",
                            g.distro,
                            g.version,
                            g.distro,
                            g.range
                        );
                        ui.label(RichText::new(t).size(11.5).color(pal.muted));
                    }
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(trf!(
                            "Creato da {}",
                            "Created by {}",
                            "Créé par {}",
                            "Erstellt von {}",
                            "Creado por {}",
                            catalog::AUTHOR
                        ))
                        .family(theme::bold()),
                    );
                    let mail = ui
                        .link(format!("✉ {}", catalog::EMAIL))
                        .on_hover_text(tr!("Scrivi a Marco's Box", "Write to Marco's Box"));
                    if mail.clicked() {
                        runner::open_url(&format!("mailto:{}?subject=BoxStart%20{VERSION}", catalog::EMAIL));
                    }
                    mail.context_menu(|ui| {
                        if ui.button(tr!("Copia indirizzo", "Copy address")).clicked() {
                            ui.ctx().copy_text(catalog::EMAIL.to_string());
                            ui.close_menu();
                        }
                    });
                    ui.hyperlink_to("🌐 www.marcosbox.com", SITE_URL);
                    ui.hyperlink_to(tr!("💻 Codice sorgente su GitHub", "💻 Source code on GitHub"), REPO_URL);
                    ui.hyperlink_to(tr!("♥ Sostieni Marco's Box su Ko-fi", "♥ Support Marco's Box on Ko-fi"), catalog::KOFI_URL);
                    ui.add_space(4.0);
                    ui.label(RichText::new(tr!("Software libero con licenza MIT", "Free software under the MIT license")).size(12.0).color(pal.muted));
                });
            });
        self.show_about = open;
    }
}

/// Versione leggibile di un comando: toglie i preamboli tecnici (variabili d'ambiente,
/// controllo di RPM Fusion, preparazione di Flathub) per mostrare solo l'essenziale.
fn display_cmd(cmd: &str) -> &str {
    let mut c = cmd.trim_start_matches("export DEBIAN_FRONTEND=noninteractive; ");
    if c.starts_with("rpm -q rpmfusion-free-release") {
        if let Some(i) = c.find("}; ") {
            c = &c[i + 3..];
        }
    }
    const FLATHUB: &str = "flatpak remote-modify --enable flathub >/dev/null 2>&1; ";
    if c.starts_with("command -v flatpak") {
        if let Some(i) = c.find(FLATHUB) {
            c = &c[i + FLATHUB.len()..];
        }
    }
    c
}

fn kind_color(k: Kind, p: &Palette) -> Color32 {
    let (dark, light) = match k {
        Kind::Apt => ((0x78, 0xAE, 0xED), (0x1C, 0x71, 0xD8)),
        Kind::Dnf => ((0x62, 0xA0, 0xEA), (0x1A, 0x5F, 0xB4)),
        Kind::Snap => ((0x8F, 0xD8, 0x5B), (0x3A, 0x7D, 0x12)),
        Kind::Flatpak => ((0x99, 0xC1, 0xF1), (0x35, 0x84, 0xE4)),
        Kind::Deb => ((0xC0, 0x97, 0xF0), (0x81, 0x3D, 0x9C)),
        Kind::Repo => ((0xF6, 0x8B, 0xD7), (0xA5, 0x1D, 0x8D)),
        Kind::Script => ((0xF9, 0xC0, 0x6B), (0xB5, 0x83, 0x0E)),
        Kind::Web => ((0x5B, 0xD2, 0xD8), (0x10, 0x80, 0x88)),
        Kind::Guide => ((0xF8, 0xE4, 0x5C), (0x9C, 0x6E, 0x03)),
        Kind::System => ((0xFF, 0x9A, 0x45), (0xC2, 0x41, 0x0C)),
    };
    let (r, g, b) = if p.dark { dark } else { light };
    Color32::from_rgb(r, g, b)
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // tema: segue GNOME (o la scelta manuale)
        let dark = self.want_dark();
        if dark != self.pal.dark {
            self.pal = theme::palette(dark);
            theme::apply(ctx, &self.pal);
        }
        // icone caricate in background
        if let Some(list) = self.icon_queue.lock().unwrap().take() {
            for (id, img) in list {
                let tex = ctx.load_texture(format!("icon-{id}"), img, egui::TextureOptions::LINEAR);
                self.icons.insert(id, tex);
            }
        }

        let pal = self.pal;
        let busy = self.job.lock().unwrap().running;
        self.apply_catalog(ctx, busy);
        let mut actions: Vec<Action> = Vec::new();

        egui::TopBottomPanel::top("header")
            .frame(egui::Frame::new().fill(pal.header).inner_margin(egui::Margin::symmetric(14, 8)).stroke(Stroke::new(1.0_f32, pal.border)))
            .show(ctx, |ui| self.header(ui, busy));

        self.update_bar(ctx, busy);

        if let Some((fg, bg, text)) = self.banner() {
            egui::TopBottomPanel::top("banner").frame(egui::Frame::new().fill(bg).inner_margin(egui::Margin::symmetric(16, 7))).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(text).size(13.0).color(fg));
                });
            });
        }

        if !self.welcome {
            let frame = egui::Frame::new().fill(pal.header).inner_margin(egui::Margin::symmetric(14, 6)).stroke(Stroke::new(1.0_f32, pal.border));
            // due pannelli distinti: chiuso (solo barra di stato) e aperto (con registro ridimensionabile)
            let panel = if self.log_open {
                egui::TopBottomPanel::bottom("status_open").frame(frame).resizable(true).default_height(300.0).min_height(160.0)
            } else {
                egui::TopBottomPanel::bottom("status_closed").frame(frame).resizable(false)
            };
            panel.show(ctx, |ui| self.status_bar(ui));

            egui::SidePanel::left("side")
                .resizable(false)
                .exact_width(248.0)
                .frame(egui::Frame::new().fill(pal.sidebar).inner_margin(egui::Margin::symmetric(10, 6)).stroke(Stroke::new(1.0_f32, pal.border)))
                .show(ctx, |ui| self.sidebar(ui));
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.view).inner_margin(egui::Margin::symmetric(18, 14)))
            .show(ctx, |ui| {
                if self.welcome {
                    self.welcome_view(ui, busy, &mut actions);
                } else {
                    self.main_view(ui, busy, &mut actions);
                }
            });

        // ── conferme
        if let Some(Pending { item: it, remove }) = self.pending {
            let mut open = true;
            let mut decided: Option<bool> = None;
            egui::Window::new(tr!("Conferma", "Confirm"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    let toggle = matches!(it.kind, Kind::System | Kind::Repo);
                    let msg = if remove {
                        let n = i18n::name(it);
                        if toggle {
                            trf!(
                                "Vuoi davvero disattivare «{n}»?",
                                "Do you really want to disable «{n}»?",
                                "Voulez-vous vraiment désactiver « {n} » ?",
                                "Möchten Sie „{n}“ wirklich deaktivieren?",
                                "¿Seguro que quieres desactivar «{n}»?"
                            )
                        } else {
                            trf!(
                                "Vuoi davvero rimuovere «{n}»?",
                                "Do you really want to remove «{n}»?",
                                "Voulez-vous vraiment supprimer « {n} » ?",
                                "Möchten Sie „{n}“ wirklich entfernen?",
                                "¿Seguro que quieres eliminar «{n}»?"
                            )
                        }
                    } else {
                        let (c, n) = (i18n::confirm(it), i18n::name(it));
                        trf!(
                            "{c}\n\nVuoi procedere con «{n}»?",
                            "{c}\n\nDo you want to proceed with «{n}»?",
                            "{c}\n\nVoulez-vous continuer avec « {n} » ?",
                            "{c}\n\nMöchten Sie mit „{n}“ fortfahren?",
                            "{c}\n\n¿Quieres continuar con «{n}»?"
                        )
                    };
                    ui.set_max_width(420.0);
                    ui.label(msg);
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(self.primary_button(tr!("Sì, procedi", "Yes, proceed"))).clicked() {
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
        if std::mem::take(&mut self.pending_local) {
            actions.push(Action::LocalPkg);
        }

        for a in actions {
            match a {
                Action::Install(items) => {
                    let steps = items.iter().filter(|i| !i.install.is_empty()).map(|i| (i18n::name(i).to_string(), i.install.to_string())).collect();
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
                            self.job.lock().unwrap().log.push(trf!(
                                "Nessun pacchetto .{ext} selezionato (serve zenity per il selettore di file).",
                                "No .{ext} package selected (zenity is needed for the file chooser).",
                                "Aucun paquet .{ext} sélectionné (zenity est nécessaire pour le sélecteur de fichiers).",
                                "Kein .{ext}-Paket ausgewählt (für die Dateiauswahl wird zenity benötigt).",
                                "Ningún paquete .{ext} seleccionado (se necesita zenity para el selector de archivos)."
                            ));
                        }
                    }
                }
            }
        }
    }
}
