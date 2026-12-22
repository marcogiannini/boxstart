//! Riga di comando: `boxstart --install vlc,steam`, `boxstart --profile gaming`, `boxstart --list`…
//! Utile negli script e per preparare più computer allo stesso modo.

use crate::catalog::{Check, GUIDES, Guide, Item, PROFILES, SNAPSHOT};
use crate::runner::{self, Status};
use crate::{extras, i18n, theme};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const HELP: &str = "BoxStart — Linux post-installation in one click (Marco's Box)

USAGE:
    boxstart                          open the graphical interface
    boxstart --list                   list every item for this system and its status
    boxstart --check ID[,ID…]         exit 0 if every item is installed, 1 otherwise
    boxstart --profiles               list the ready-made profiles
    boxstart --install ID[,ID…]       install one or more items
    boxstart --remove ID[,ID…]        remove one or more items
    boxstart --profile NAME           install a profile (gaming, office, creative, developer)
    boxstart --import FILE            install the items saved in a .boxstart file
    boxstart --report                 print a system report to share when asking for help

OPTIONS:
    -y, --yes                         do not ask for confirmation
    --no-snapshot                     skip the Timeshift restore point
    --offline                         do not download the updated catalog
    -V, --version                     print the version
    -h, --help                        print this help

Items already installed are skipped. The administrator password is asked once (pkexec).
https://github.com/marcogiannini/boxstart";

fn guide() -> Result<&'static Guide, String> {
    let os = runner::os_info();
    let fam = os.family.ok_or_else(|| format!("{}: {}", os.pretty, tr!("distribuzione non supportata", "unsupported distribution")))?;
    GUIDES.iter().find(|g| g.family == fam).ok_or_else(|| "?".into())
}

fn split_ids(v: &str) -> Vec<String> {
    v.split([',', ' ']).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

fn status_word(s: Option<Status>) -> &'static str {
    match s {
        Some(Status::Installed) => tr!("installato", "installed"),
        Some(Status::NotInstalled) => tr!("non installato", "not installed"),
        _ => "—",
    }
}

/// Gestisce gli argomenti; `None` = nessun comando, si apre l'interfaccia grafica.
pub fn run(args: &[String], version: &str) -> Option<i32> {
    if args.is_empty() {
        return None;
    }
    let mut yes = false;
    let mut snapshot = theme::Settings::load().snapshot;
    let mut install: Vec<String> = Vec::new();
    let mut remove: Vec<String> = Vec::new();
    let mut action: Option<&str> = None;
    let mut check: Vec<String> = Vec::new();
    let mut offline = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Some(0);
            }
            "-V" | "--version" => {
                println!("BoxStart {version}");
                return Some(0);
            }
            "-y" | "--yes" => yes = true,
            "--no-snapshot" => snapshot = false,
            "--offline" => offline = true,
            "--check" => {
                action = Some("check");
                check.extend(it.next().map(|v| split_ids(v)).unwrap_or_default());
            }
            "--list" => action = Some("list"),
            "--profiles" => action = Some("profiles"),
            "--report" => action = Some("report"),
            "--install" => install.extend(it.next().map(|v| split_ids(v)).unwrap_or_default()),
            "--remove" => remove.extend(it.next().map(|v| split_ids(v)).unwrap_or_default()),
            "--profile" => {
                let name = it.next().cloned().unwrap_or_default();
                match PROFILES.iter().find(|p| p.0 == name) {
                    Some(p) => install.extend(p.2.iter().map(|s| s.to_string())),
                    None => {
                        eprintln!("✖ {}: {name}", tr!("profilo sconosciuto", "unknown profile"));
                        return Some(2);
                    }
                }
            }
            "--import" => {
                let file = it.next().cloned().unwrap_or_default();
                match std::fs::read_to_string(&file) {
                    Ok(t) => install.extend(extras::read_selection(&t)),
                    Err(e) => {
                        eprintln!("✖ {file}: {e}");
                        return Some(2);
                    }
                }
            }
            // opzioni interne di eframe/winit o sconosciute: si apre la GUI solo se non ci sono azioni
            other if other.starts_with("--") => {
                eprintln!("✖ {}: {other}\n\n{HELP}", tr!("opzione sconosciuta", "unknown option"));
                return Some(2);
            }
            _ => {}
        }
    }

    // catalogo aggiornato online (quello salvato è già stato caricato da main)
    let needs_catalog = action.is_some_and(|a| a == "list" || a == "check") || !install.is_empty() || !remove.is_empty();
    if needs_catalog && !offline && theme::Settings::load().online_catalog {
        if let Some(t) = crate::remote::refresh() {
            if let Err(e) = crate::catalog::load_overlay(&t) {
                eprintln!("⚠ {}: {e}", tr!("Catalogo online", "Online catalog"));
            }
        }
    }

    let g = match guide() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("✖ {e}");
            return Some(1);
        }
    };

    match action {
        Some("profiles") => {
            let mut out = std::io::stdout().lock();
            for (key, _, ids) in PROFILES {
                let _ = writeln!(out, "{key:<10} {}", ids.join(", "));
            }
            return Some(0);
        }
        Some("report") => {
            let os = runner::os_info();
            println!("{}", extras::system_report(version, &os.pretty, "cli", &format!("{:?}", i18n::lang()), &[]));
            return Some(0);
        }
        Some("check") => {
            let st = runner::detect_all(g.ordered());
            let mut all = !check.is_empty();
            for id in &check {
                let s = match g.find(id) {
                    Some(_) => st.get(id.as_str()).copied(),
                    None => None,
                };
                if s != Some(Status::Installed) {
                    all = false;
                }
                println!("{id:<16} {}", if g.find(id).is_none() { tr!("sconosciuto", "unknown") } else { status_word(s) });
            }
            return Some(if all { 0 } else { 1 });
        }
        Some("list") => {
            let st = runner::detect_all(g.ordered());
            let mut out = std::io::stdout().lock();
            for i in g.ordered() {
                if writeln!(out, "{:<16} {:<16} {}", i.id, status_word(st.get(i.id).copied()), i18n::name(i)).is_err() {
                    break;
                }
            }
            return Some(0);
        }
        _ => {}
    }

    if install.is_empty() && remove.is_empty() {
        return None;
    }

    let st = runner::detect_all(g.ordered());
    let mut steps: Vec<(String, String)> = Vec::new();
    let mut confirms: Vec<&Item> = Vec::new();
    let mut unknown = Vec::new();
    for item in g.ordered() {
        if install.iter().any(|x| x == item.id) {
            if item.install.is_empty() {
                println!("· {}: {}", i18n::name(item), item.url);
                continue;
            }
            if st.get(item.id) == Some(&Status::Installed) && !matches!(item.check, Check::None) {
                println!("✔ {} — {}", i18n::name(item), tr!("già installato", "already installed"));
                continue;
            }
            if !item.confirm.is_empty() {
                confirms.push(item);
            }
            steps.push((i18n::name(item).to_string(), item.install.to_string()));
        }
        if remove.iter().any(|x| x == item.id) && !item.remove.is_empty() {
            steps.push((format!("{} {}", tr!("Rimozione di", "Removing"), i18n::name(item)), item.remove.to_string()));
        }
    }
    for id in install.iter().chain(remove.iter()) {
        if g.find(id).is_none() {
            unknown.push(id.clone());
        }
    }
    if !unknown.is_empty() {
        eprintln!("⚠ {}: {}", tr!("voci sconosciute (vedi --list)", "unknown items (see --list)"), unknown.join(", "));
    }
    if steps.is_empty() {
        println!("{}", tr!("Niente da fare.", "Nothing to do."));
        return Some(0);
    }

    println!("{}", tr!("Operazioni:", "Operations:"));
    for (t, _) in &steps {
        println!("  ▶ {t}");
    }
    for c in &confirms {
        println!("⚠ {}", i18n::confirm(c));
    }
    if !yes {
        print!("{} ", tr!("Procedere? [s/N]", "Proceed? [y/N]"));
        let _ = std::io::stdout().flush();
        let mut ans = String::new();
        let _ = std::io::stdin().read_line(&mut ans);
        if !matches!(ans.trim().to_lowercase().as_str(), "s" | "si" | "sì" | "y" | "yes" | "o" | "oui" | "j" | "ja") {
            println!("{}", tr!("Annullato.", "Cancelled."));
            return Some(1);
        }
    }
    if snapshot {
        steps.insert(0, (tr!("Punto di ripristino (Timeshift)", "Restore point (Timeshift)").to_string(), SNAPSHOT.to_string()));
    }

    let script = runner::build_script(&steps);
    let is_root = Command::new("id").arg("-u").output().map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0").unwrap_or(false);
    let mut cmd = if is_root {
        let mut c = Command::new("/bin/bash");
        c.args(["-c", &script]);
        c
    } else {
        let mut c = Command::new("pkexec");
        c.args(["/bin/bash", "-c", &script]);
        c
    };
    let mut child = match cmd.stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("✖ {} {e}", tr!("Impossibile avviare pkexec:", "Unable to start pkexec:"));
            return Some(1);
        }
    };
    if let Some(out) = child.stdout.take() {
        for raw in BufReader::new(out).split(b'\n').map_while(Result::ok) {
            let l = String::from_utf8_lossy(&raw);
            match l.strip_prefix("@@STEP ") {
                Some(t) => println!("\n▶ {t}"),
                None => println!("{l}"),
            }
        }
    }
    let ok = child.wait().map(|s| s.success()).unwrap_or(false);
    println!(
        "\n{}",
        if ok { tr!("━━━ Tutto completato ✔ ━━━", "━━━ All done ✔ ━━━") } else { tr!("━━━ Terminato con errori ✖ ━━━", "━━━ Finished with errors ✖ ━━━") }
    );
    Some(if ok { 0 } else { 1 })
}
