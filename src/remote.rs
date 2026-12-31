//! Catalogo aggiornabile online.
//!
//! Il file `catalog/catalog.json` del repository viene scaricato in background e
//! salvato in `~/.cache/boxstart/catalog.json`. Si sovrappone al catalogo interno:
//! può correggere i comandi di una voce, aggiungere programmi nuovi o nascondere
//! voci, senza dover pubblicare una nuova versione di BoxStart. Se il file non è
//! raggiungibile o non è valido si usa il catalogo interno.

use crate::catalog::{CATEGORIES, Check, Cmds, Entry, Kind};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::RwLock;

pub const CATALOG_URL: &str = "https://raw.githubusercontent.com/marcogiannini/boxstart/main/catalog/catalog.json";
/// Versione del formato del file capita da questa versione di BoxStart.
pub const SCHEMA: u32 = 1;

#[derive(Deserialize, Debug, Default, Clone)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub name: Option<String>,
    pub description: Option<String>,
    pub tip: Option<String>,
    pub confirm: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum RCheck {
    Pkg(Vec<String>),
    PkgAny(Vec<String>),
    Snap(Vec<String>),
    Shell(String),
    None,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct RCmds {
    pub kind: String,
    #[serde(default)]
    pub check: Option<RCheck>,
    #[serde(default)]
    pub install: String,
    #[serde(default)]
    pub remove: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct REntry {
    pub id: String,
    pub name: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub confirm: Option<String>,
    pub tip: Option<String>,
    /// Traduzioni: "en", "fr", "de", "es".
    #[serde(default)]
    pub i18n: HashMap<String, Text>,
    pub ubuntu: Option<RCmds>,
    /// Comandi per le derivate di Ubuntu senza snap (Linux Mint, Pop!_OS), se `ubuntu` è una snap.
    pub ubuntu_nosnap: Option<RCmds>,
    pub fedora: Option<RCmds>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Overlay {
    pub schema: u32,
    /// Versione minima di BoxStart richiesta (facoltativa).
    #[serde(default)]
    pub min_version: Option<String>,
    /// Data dell'ultima modifica (solo informativa).
    #[serde(default)]
    #[allow(dead_code)]
    pub updated: Option<String>,
    #[serde(default)]
    pub entries: Vec<REntry>,
    /// Voci del catalogo interno da nascondere.
    #[serde(default)]
    pub hide: Vec<String>,
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

fn leak_list(v: &[String]) -> &'static [&'static str] {
    Box::leak(v.iter().map(|s| leak(s)).collect::<Vec<_>>().into_boxed_slice())
}

fn kind(s: &str) -> Option<Kind> {
    Some(match s.to_ascii_lowercase().as_str() {
        "apt" => Kind::Apt,
        "dnf" => Kind::Dnf,
        "snap" => Kind::Snap,
        "flatpak" => Kind::Flatpak,
        "deb" | "rpm" => Kind::Deb,
        "repo" => Kind::Repo,
        "script" => Kind::Script,
        "web" => Kind::Web,
        "guide" => Kind::Guide,
        "system" => Kind::System,
        _ => return None,
    })
}

fn bash_ok(script: &str) -> bool {
    script.is_empty()
        || Command::new("bash")
            .args(["-n", "-c", script])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
}

impl RCmds {
    fn to_cmds(&self) -> Result<Cmds, String> {
        let k = kind(&self.kind).ok_or_else(|| format!("kind sconosciuto «{}»", self.kind))?;
        let check = match &self.check {
            None | Some(RCheck::None) => Check::None,
            Some(RCheck::Pkg(v)) => Check::Pkg(leak_list(v)),
            Some(RCheck::PkgAny(v)) => Check::PkgAny(leak_list(v)),
            Some(RCheck::Snap(v)) => Check::Snap(leak_list(v)),
            Some(RCheck::Shell(s)) => Check::Shell(leak(s)),
        };
        let shell = if let Some(RCheck::Shell(s)) = &self.check { s.as_str() } else { "" };
        for s in [self.install.as_str(), self.remove.as_str(), shell] {
            if !bash_ok(s) {
                return Err(format!("script non valido: {s}"));
            }
            if s.contains("set -e") {
                return Err("«set -e» non funziona dentro gli script di BoxStart, usa &&".into());
            }
        }
        Ok(Cmds { kind: k, check, install: leak(&self.install), remove: leak(&self.remove) })
    }
}

impl Overlay {
    pub fn parse(text: &str) -> Result<Overlay, String> {
        let o: Overlay = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if o.schema > SCHEMA {
            return Err(format!("formato {} non supportato (max {SCHEMA})", o.schema));
        }
        if let Some(v) = &o.min_version {
            if crate::update::is_newer(v, env!("CARGO_PKG_VERSION")) {
                return Err(format!("richiede BoxStart {v}"));
            }
        }
        Ok(o)
    }

    /// Applica le modifiche al catalogo interno. Le voci non valide vengono saltate
    /// e restituite come avvisi.
    pub fn apply(&self, base: &[Entry]) -> (Vec<Entry>, Vec<String>) {
        let mut out: Vec<Entry> = base.iter().filter(|e| !self.hide.iter().any(|h| h == e.id)).copied().collect();
        let mut warn = Vec::new();
        for r in &self.entries {
            let cmds = |c: &Option<RCmds>| -> Result<Option<Cmds>, String> { c.as_ref().map(|c| c.to_cmds()).transpose() };
            if let Err(e) = cmds(&r.ubuntu_nosnap) {
                warn.push(format!("{} (ubuntu_nosnap): {e}", r.id));
            }
            let (u, f) = match (cmds(&r.ubuntu), cmds(&r.fedora)) {
                (Ok(u), Ok(f)) => (u, f),
                (Err(e), _) | (_, Err(e)) => {
                    warn.push(format!("{}: {e}", r.id));
                    continue;
                }
            };
            let category = r.category.as_deref().map(|c| {
                CATEGORIES.iter().find(|k| k.0 == c).map(|k| k.0).unwrap_or("Utility")
            });
            if let Some(e) = out.iter_mut().find(|e| e.id == r.id) {
                if let Some(v) = &r.name {
                    e.name = leak(v);
                }
                if let Some(v) = category {
                    e.category = v;
                }
                if let Some(v) = &r.description {
                    e.description = leak(v);
                }
                if let Some(v) = &r.url {
                    e.url = leak(v);
                }
                if let Some(v) = &r.confirm {
                    e.confirm = leak(v);
                }
                if let Some(v) = &r.tip {
                    e.tip = leak(v);
                }
                if u.is_some() {
                    e.ubuntu = u;
                }
                if f.is_some() {
                    e.fedora = f;
                }
            } else {
                let (Some(name), Some(category)) = (&r.name, category) else {
                    warn.push(format!("{}: una voce nuova richiede name e category", r.id));
                    continue;
                };
                if u.is_none() && f.is_none() {
                    warn.push(format!("{}: mancano i comandi per ubuntu e fedora", r.id));
                    continue;
                }
                out.push(Entry {
                    id: leak(&r.id),
                    name: leak(name),
                    category,
                    description: leak(r.description.as_deref().unwrap_or("")),
                    url: leak(r.url.as_deref().unwrap_or("")),
                    confirm: leak(r.confirm.as_deref().unwrap_or("")),
                    tip: leak(r.tip.as_deref().unwrap_or("")),
                    ubuntu: u,
                    fedora: f,
                });
            }
        }
        (out, warn)
    }
}

/// Alternative alle snap arrivate dal catalogo online: id → comandi.
static NOSNAP: RwLock<Option<HashMap<String, Cmds>>> = RwLock::new(None);

pub fn set_nosnap(o: Option<&Overlay>) {
    *NOSNAP.write().unwrap() = o.map(|o| {
        o.entries
            .iter()
            .filter_map(|e| Some((e.id.clone(), e.ubuntu_nosnap.as_ref()?.to_cmds().ok()?)))
            .collect()
    });
}

/// Comandi senza snap per una voce, se il catalogo online li fornisce.
pub fn nosnap(id: &str) -> Option<Cmds> {
    NOSNAP.read().unwrap().as_ref()?.get(id).copied()
}

/// Campi traducibili di una voce.
#[derive(Clone, Copy)]
pub enum Field {
    Name,
    Description,
    Tip,
    Confirm,
}

type Texts = HashMap<String, HashMap<String, [Option<&'static str>; 4]>>;

/// Traduzioni delle voci arrivate dal catalogo online: id → lingua → testi (già allocati una volta sola).
static TEXTS: RwLock<Option<Texts>> = RwLock::new(None);

pub fn set_texts(o: Option<&Overlay>) {
    let map = o.map(|o| {
        o.entries
            .iter()
            .map(|e| {
                let langs = e
                    .i18n
                    .iter()
                    .map(|(l, t)| {
                        let f = |v: &Option<String>| v.as_deref().map(leak);
                        (l.clone(), [f(&t.name), f(&t.description), f(&t.tip), f(&t.confirm)])
                    })
                    .collect();
                (e.id.clone(), langs)
            })
            .collect()
    });
    *TEXTS.write().unwrap() = map;
}

/// Testo tradotto di una voce del catalogo online, se presente (prima la lingua, poi l'inglese).
pub fn text(id: &str, lang: &str, field: Field) -> Option<&'static str> {
    let g = TEXTS.read().unwrap();
    let m = g.as_ref()?.get(id)?;
    let i = field as usize;
    m.get(lang).and_then(|t| t[i]).or_else(|| m.get("en").and_then(|t| t[i]))
}

fn cache_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(base.join("boxstart").join("catalog.json"))
}

/// File imposto con BOXSTART_CATALOG_FILE (test e CI): esclude il download.
fn forced_file() -> Option<String> {
    std::env::var("BOXSTART_CATALOG_FILE").ok().filter(|s| !s.is_empty())
}

/// Testo del catalogo salvato (o di quello imposto da BOXSTART_CATALOG_FILE).
pub fn load_cached() -> Option<String> {
    match forced_file() {
        Some(f) => std::fs::read_to_string(f).ok(),
        None => std::fs::read_to_string(cache_path()?).ok(),
    }
}

/// Scarica il catalogo. Restituisce il testo solo se è valido e diverso da quello salvato,
/// dopo averlo salvato nella cache.
pub fn refresh() -> Option<String> {
    if forced_file().is_some() {
        return None;
    }
    let out = Command::new("curl")
        .args(["-fsSL", "-m", "15", CATALOG_URL])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .or_else(|| {
            Command::new("wget")
                .args(["-qO-", "-T", "15", CATALOG_URL])
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|o| o.status.success())
        })?;
    let text = String::from_utf8(out.stdout).ok()?;
    Overlay::parse(&text).ok()?;
    let path = cache_path()?;
    if std::fs::read_to_string(&path).ok().as_deref() == Some(text.as_str()) {
        return None;
    }
    let _ = std::fs::create_dir_all(path.parent()?);
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &text).ok()?;
    std::fs::rename(&tmp, &path).ok()?;
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CATALOG;

    #[test]
    fn catalogo_del_repository_valido() {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/catalog/catalog.json")).unwrap();
        let o = Overlay::parse(&text).expect("catalog/catalog.json non valido");
        let (_, warn) = o.apply(CATALOG);
        assert!(warn.is_empty(), "{warn:?}");
        for e in &o.entries {
            for (k, _) in &e.i18n {
                assert!(["en", "fr", "de", "es"].contains(&k.as_str()), "{}: lingua sconosciuta {k}", e.id);
            }
        }
    }

    #[test]
    fn sovrapposizione() {
        let j = r#"{
          "schema": 1,
          "hide": ["brasero"],
          "entries": [
            {"id": "vlc", "tip": "nuovo suggerimento",
             "fedora": {"kind": "flatpak", "check": {"shell": "flatpak info org.videolan.VLC"}, "install": "flatpak install -y flathub org.videolan.VLC"}},
            {"id": "nuovo", "name": "Nuovo", "category": "Inesistente",
             "i18n": {"en": {"name": "New"}},
             "ubuntu": {"kind": "apt", "check": {"pkg": ["nuovo"]}, "install": "apt-get install -y nuovo"}},
            {"id": "rotto", "name": "Rotto", "category": "Utility",
             "ubuntu": {"kind": "apt", "install": "if then"}},
            {"id": "senza", "name": "Senza comandi", "category": "Utility"}
          ]
        }"#;
        let o = Overlay::parse(j).unwrap();
        let (v, warn) = o.apply(CATALOG);
        assert!(v.iter().all(|e| e.id != "brasero"));
        let vlc = v.iter().find(|e| e.id == "vlc").unwrap();
        assert_eq!(vlc.tip, "nuovo suggerimento");
        assert_eq!(vlc.fedora.unwrap().kind, Kind::Flatpak);
        assert!(vlc.ubuntu.is_some(), "i comandi Ubuntu restano quelli interni");
        let n = v.iter().find(|e| e.id == "nuovo").unwrap();
        assert_eq!(n.category, "Utility");
        assert!(n.fedora.is_none());
        assert_eq!(warn.len(), 2, "{warn:?}");
        set_texts(Some(&o));
        assert_eq!(text("nuovo", "fr", Field::Name), Some("New"));
        set_texts(None);
    }

    #[test]
    fn rifiuta_formati_futuri() {
        assert!(Overlay::parse(r#"{"schema": 99}"#).is_err());
        assert!(Overlay::parse(r#"{"schema": 1, "min_version": "99.0.0"}"#).is_err());
        assert!(Overlay::parse(r#"{"schema": 1, "campo": 1}"#).is_err());
    }
}
