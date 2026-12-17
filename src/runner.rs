//! Verifica dello stato dei programmi ed esecuzione dei comandi con privilegi (pkexec).

use crate::catalog::{Check, Family, Item};
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Installed,
    NotInstalled,
    NotApplicable,
}

fn output(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

fn installed_pkgs() -> HashSet<String> {
    let mut set: HashSet<String> = output("rpm", &["-qa", "--qf", "%{NAME}\n"])
        .lines()
        .map(str::to_string)
        .collect();
    set.extend(installed_dpkg());
    set
}

fn installed_dpkg() -> HashSet<String> {
    output("dpkg-query", &["-W", "-f=${Package} ${db:Status-Status}\n"])
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let (p, s) = (it.next()?, it.next()?);
            (s == "installed").then(|| p.split(':').next().unwrap_or(p).to_string())
        })
        .collect()
}

fn installed_snap() -> HashSet<String> {
    output("snap", &["list"])
        .lines()
        .skip(1)
        .filter_map(|l| l.split_whitespace().next().map(str::to_string))
        .collect()
}

/// Calcola lo stato di tutti gli elementi del catalogo.
pub fn detect_all(items: Vec<&'static Item>) -> HashMap<&'static str, Status> {
    let apt = installed_pkgs();
    let snap = installed_snap();
    items
        .into_iter()
        .map(|it| {
            let st = match it.check {
                Check::Pkg(p) => p.iter().all(|x| apt.contains(*x)),
                Check::PkgAny(p) => p.iter().any(|x| apt.contains(*x)),
                Check::Snap(p) => p.iter().all(|x| snap.contains(*x)),
                Check::Shell(s) => Command::new("/bin/bash")
                    .args(["-c", s])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false),
                Check::None => {
                    return (it.id, Status::NotApplicable);
                }
            };
            (it.id, if st { Status::Installed } else { Status::NotInstalled })
        })
        .collect()
}

/// Racchiude una stringa tra apici singoli per la shell.
pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

#[derive(Default)]
pub struct JobState {
    pub running: bool,
    pub log: Vec<String>,
    pub last_ok: Option<bool>,
    pub current: String,
    pub total: usize,
    pub step: usize,
}

impl JobState {
    /// Avanzamento 0..1 dell'operazione in corso.
    pub fn progress(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        ((self.step.saturating_sub(1)) as f32 / self.total as f32).clamp(0.0, 1.0)
    }
}

pub type Shared = Arc<Mutex<JobState>>;

/// Esegue una sequenza di passi (titolo, script) come root in un unico pkexec,
/// così la password viene chiesta una sola volta.
/// Script bash unico che esegue tutti i passi, segnando inizio, esito e fallimenti di ciascuno.
pub fn build_script(steps: &[(String, String)]) -> String {
    let mut script = String::from("exec 2>&1\nexport LC_ALL=C.UTF-8\nFAIL=0\n");
    for (title, body) in steps {
        script.push_str(&format!(
            "echo {}\nif ( {} ); then echo {}; else echo {}; FAIL=1; fi\n",
            shell_quote(&format!("@@STEP {title}")),
            body,
            shell_quote(&format!("✔ {} {title}", tr!("Completato:", "Completed:"))),
            shell_quote(&format!("✖ {} {title}", tr!("Errore durante:", "Error during:"))),
        ));
    }
    script.push_str("exit $FAIL\n");
    script
}

pub fn run_steps(state: Shared, ctx: egui::Context, steps: Vec<(String, String)>, on_done: impl FnOnce() + Send + 'static) {
    {
        let mut s = state.lock().unwrap();
        if s.running {
            return;
        }
        s.running = true;
        s.last_ok = None;
        s.total = steps.len();
        s.step = 0;
        s.current = steps.first().map(|x| x.0.clone()).unwrap_or_default();
        s.log.push(String::new());
        s.log.push(trf!(
            "━━━ Avvio di {} operazioni ━━━",
            "━━━ Starting {} operations ━━━",
            "━━━ Lancement de {} opérations ━━━",
            "━━━ {} Vorgänge werden gestartet ━━━",
            "━━━ Iniciando {} operaciones ━━━",
            steps.len()
        ));
    }

    let script = build_script(&steps);

    std::thread::spawn(move || {
        let push = |line: String| {
            let mut s = state.lock().unwrap();
            if let Some(t) = line.strip_prefix("@@STEP ") {
                s.current = t.to_string();
                s.step += 1;
                s.log.push(format!("▶ {t}"));
            } else {
                s.log.push(line);
            }
            if s.log.len() > 5000 {
                s.log.drain(..1000);
            }
        };

        let child = Command::new("pkexec")
            .args(["/bin/bash", "-c", &script])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        let ok = match child {
            Err(e) => {
                push(format!("{} {e}", tr!("Impossibile avviare pkexec:", "Unable to start pkexec:")));
                false
            }
            Ok(mut child) => {
                if let Some(err) = child.stderr.take() {
                    let st = state.clone();
                    let c = ctx.clone();
                    std::thread::spawn(move || {
                        for l in BufReader::new(err).lines().map_while(Result::ok) {
                            st.lock().unwrap().log.push(l);
                            c.request_repaint();
                        }
                    });
                }
                if let Some(out) = child.stdout.take() {
                    for raw in BufReader::new(out).split(b'\n').map_while(Result::ok) {
                        let l = String::from_utf8_lossy(&raw);
                        // apt/wget usano \r per le barre di avanzamento: teniamo l'ultima parte.
                        let l = l.rsplit('\r').find(|p| !p.trim().is_empty()).unwrap_or("").to_string();
                        push(l);
                        ctx.request_repaint();
                    }
                }
                match child.wait() {
                    Ok(st) if st.success() => true,
                    Ok(st) => {
                        match st.code() {
                            Some(126) | Some(127) => push(tr!("Autenticazione annullata o non riuscita.", "Authentication cancelled or failed.").into()),
                            _ => push(tr!("Alcune operazioni non sono andate a buon fine: controlla il registro.", "Some operations failed: check the log.").into()),
                        }
                        false
                    }
                    Err(e) => {
                        push(format!("{} {e}", tr!("Errore:", "Error:")));
                        false
                    }
                }
            }
        };

        {
            let mut s = state.lock().unwrap();
            s.running = false;
            s.last_ok = Some(ok);
            s.current.clear();
            s.log.push(if ok {
                tr!("━━━ Tutto completato ✔ ━━━", "━━━ All done ✔ ━━━").into()
            } else {
                tr!("━━━ Terminato con errori ✖ ━━━", "━━━ Finished with errors ✖ ━━━").into()
            });
        }
        notify(ok);
        on_done();
        ctx.request_repaint();
    });
}

/// Notifica di sistema a fine lavoro (notify-send, se disponibile).
fn notify(ok: bool) {
    let (title, body) = if ok {
        (tr!("BoxStart: operazione completata", "BoxStart: operation completed"), tr!("Tutto è andato a buon fine.", "Everything went fine."))
    } else {
        (
            tr!("BoxStart: operazione non riuscita", "BoxStart: operation failed"),
            tr!("Alcuni passaggi non sono andati a buon fine: apri il registro per i dettagli.", "Some steps failed: open the log for details."),
        )
    };
    let _ = Command::new("notify-send")
        .args(["-a", "BoxStart", "-i", "boxstart", title, body])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn open_url(url: &str) {
    let _ = Command::new("xdg-open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Selettore di file .deb tramite zenity (presente di serie su Ubuntu).
pub fn pick_package(ext: &str) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let out = Command::new("zenity")
        .args([
            "--file-selection",
            &trf!(
                "--title=Scegli un pacchetto .{ext} da installare",
                "--title=Choose a .{ext} package to install",
                "--title=Choisissez un paquet .{ext} à installer",
                "--title=Wählen Sie ein .{ext}-Paket zur Installation",
                "--title=Elige un paquete .{ext} para instalar"
            ),
            &format!("--file-filter={} .{ext} | *.{ext}", tr!("Pacchetti", "Packages")),
            &format!("--filename={home}/{}/", downloads_dir()),
        ])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && p.ends_with(&format!(".{ext}"))).then_some(p)
}

/// Selettore per salvare (save=true) o aprire un file di selezione di BoxStart.
pub fn pick_selection_file(save: bool) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let title = if save {
        tr!("Esporta le scelte di BoxStart", "Export BoxStart choices")
    } else {
        tr!("Importa le scelte di BoxStart", "Import BoxStart choices")
    };
    let mut args = vec![
        "--file-selection".to_string(),
        format!("--title={title}"),
        "--file-filter=BoxStart (*.boxstart) | *.boxstart".to_string(),
    ];
    if save {
        args.push("--save".into());
        args.push("--confirm-overwrite".into());
        args.push(format!("--filename={home}/boxstart.boxstart"));
    } else {
        args.push(format!("--filename={home}/"));
    }
    let out = Command::new("zenity").args(&args).stderr(Stdio::null()).output().ok()?;
    let mut p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || p.is_empty() {
        return None;
    }
    if save && !p.ends_with(".boxstart") {
        p.push_str(".boxstart");
    }
    Some(p)
}

fn downloads_dir() -> String {
    let out = output("xdg-user-dir", &["DOWNLOAD"]);
    let home = std::env::var("HOME").unwrap_or_default();
    out.trim()
        .strip_prefix(&home)
        .map(|p| p.trim_start_matches('/').to_string())
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| tr!("Scaricati", "Downloads").into())
}

/// Informazioni sulla distribuzione in uso, lette da /etc/os-release.
#[derive(Clone, Debug, Default)]
pub struct OsInfo {
    pub pretty: String,
    pub id: String,
    pub version_id: String,
    pub logo: String,
    pub family: Option<Family>,
}

pub fn os_info() -> OsInfo {
    // BOXSTART_OS_RELEASE permette di simulare un'altra distro (utile per i test).
    let custom = std::env::var("BOXSTART_OS_RELEASE").unwrap_or_else(|_| "/etc/os-release".into());
    let text = std::fs::read_to_string(custom)
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    parse_os_release(&text)
}

pub fn parse_os_release(text: &str) -> OsInfo {
    let get = |k: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{k}=")))
            .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string())
            .unwrap_or_default()
    };
    let id = get("ID").to_lowercase();
    let id_like = get("ID_LIKE").to_lowercase();
    let words: Vec<&str> = std::iter::once(id.as_str()).chain(id_like.split_whitespace()).collect();
    let family = if words.iter().any(|w| *w == "fedora") {
        Some(Family::Fedora)
    } else if words.iter().any(|w| *w == "ubuntu" || *w == "debian") {
        Some(Family::Ubuntu)
    } else {
        None
    };
    let pretty = get("PRETTY_NAME");
    OsInfo {
        pretty: if pretty.is_empty() { tr!("sconosciuto", "unknown").into() } else { pretty },
        id,
        version_id: get("VERSION_ID"),
        logo: get("LOGO"),
        family,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riconosce_le_distro() {
        let u = parse_os_release("NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\nVERSION_ID=\"26.04\"\nPRETTY_NAME=\"Ubuntu 26.04 LTS\"");
        assert_eq!(u.family, Some(Family::Ubuntu));
        assert_eq!(u.version_id, "26.04");
        let f = parse_os_release("NAME=\"Fedora Linux\"\nID=fedora\nVERSION_ID=42\nPRETTY_NAME=\"Fedora Linux 42 (Workstation Edition)\"");
        assert_eq!(f.family, Some(Family::Fedora));
        let mint = parse_os_release("ID=linuxmint\nID_LIKE=\"ubuntu debian\"");
        assert_eq!(mint.family, Some(Family::Ubuntu));
        let nobara = parse_os_release("ID=nobara\nID_LIKE=\"rhel centos fedora\"");
        assert_eq!(nobara.family, Some(Family::Fedora));
        let arch = parse_os_release("ID=arch");
        assert_eq!(arch.family, None);
    }
}
