//! Aggiornamento automatico di BoxStart: controlla l'ultima release su GitHub e,
//! se è più recente, installa il nuovo pacchetto (.deb o .rpm) con un clic.

use std::process::{Command, Stdio};

pub const RELEASES_URL: &str = "https://github.com/marcogiannini/boxstart/releases/latest";
const API_URL: &str = "https://api.github.com/repos/marcogiannini/boxstart/releases/latest";
const DOWNLOAD: &str = "https://github.com/marcogiannini/boxstart/releases/latest/download";

/// Come è stato installato BoxStart: decide come aggiornarlo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallKind {
    Deb,
    Rpm,
    /// Binario portabile (tar.gz) o compilato a mano: si aggiorna dal sito.
    Portable,
}

pub fn install_kind() -> InstallKind {
    let exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok());
    let Some(exe) = exe else { return InstallKind::Portable };
    let path = exe.to_string_lossy().to_string();
    if !path.starts_with("/usr/") {
        return InstallKind::Portable;
    }
    let ok = |cmd: &str, args: &[&str]| {
        Command::new(cmd)
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    };
    if ok("dpkg", &["-S", &path]) {
        InstallKind::Deb
    } else if ok("rpm", &["-qf", &path]) {
        InstallKind::Rpm
    } else {
        InstallKind::Portable
    }
}

/// Scarica il JSON dell'ultima release con curl o wget (nessuna dipendenza di rete nel binario).
fn fetch(url: &str) -> Option<String> {
    let out = Command::new("curl")
        .args(["-fsSL", "-m", "15", "-H", "Accept: application/vnd.github+json", url])
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .or_else(|| {
            Command::new("wget")
                .args(["-qO-", "-T", "15", url])
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|o| o.status.success())
        })?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn json_string(json: &str, key: &str) -> Option<String> {
    let k = format!("\"{key}\"");
    let rest = &json[json.find(&k)? + k.len()..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}

/// Confronta due versioni «1.2.3» (con o senza «v» davanti).
pub fn is_newer(remote: &str, local: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.trim_start_matches('v')
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .take(3)
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    let (r, l) = (parse(remote), parse(local));
    for i in 0..3 {
        let (a, b) = (r.get(i).copied().unwrap_or(0), l.get(i).copied().unwrap_or(0));
        if a != b {
            return a > b;
        }
    }
    false
}

#[derive(Clone, Debug)]
pub struct Available {
    pub version: String,
}

/// Restituisce la nuova versione, se ce n'è una più recente di quella in uso.
pub fn check(current: &str) -> Option<Available> {
    // BOXSTART_FAKE_UPDATE=1.9.9 simula una nuova versione (utile per i test dell'interfaccia).
    if let Ok(v) = std::env::var("BOXSTART_FAKE_UPDATE") {
        return is_newer(&v, current).then_some(Available { version: v });
    }
    let json = fetch(API_URL)?;
    let tag = json_string(&json, "tag_name")?;
    is_newer(&tag, current).then(|| Available { version: tag.trim_start_matches('v').to_string() })
}

/// Script (eseguito come root) che installa l'ultima versione con il gestore pacchetti giusto.
pub fn install_script(kind: InstallKind) -> Option<String> {
    let get = "if command -v curl >/dev/null 2>&1; then curl -fL --progress-bar -o \"$F\" \"$URL\"; else wget -nv -O \"$F\" \"$URL\"; fi || exit 1; ";
    match kind {
        InstallKind::Deb => Some(format!(
            "export DEBIAN_FRONTEND=noninteractive; T=$(mktemp -d); chmod 755 \"$T\"; trap 'rm -rf \"$T\"' EXIT; \
             URL={DOWNLOAD}/boxstart_$(dpkg --print-architecture).deb; F=\"$T/boxstart.deb\"; echo \"Download: $URL\"; {get}\
             chmod 644 \"$F\"; apt-get install -y \"$F\""
        )),
        InstallKind::Rpm => Some(format!(
            "T=$(mktemp -d); trap 'rm -rf \"$T\"' EXIT; URL={DOWNLOAD}/boxstart.$(uname -m).rpm; F=\"$T/boxstart.rpm\"; \
             echo \"Download: $URL\"; {get}dnf install -y \"$F\""
        )),
        InstallKind::Portable => None,
    }
}

/// Riavvia BoxStart con il nuovo binario.
pub fn restart() -> ! {
    let exe = std::env::current_exe().unwrap_or_else(|_| "boxstart".into());
    // dopo un aggiornamento il file originale può risultare «(deleted)»: si riparte dal percorso di sistema
    let exe = if exe.exists() { exe } else { "/usr/bin/boxstart".into() };
    let _ = Command::new(exe).spawn();
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confronto_versioni() {
        assert!(is_newer("v1.5.0", "1.4.0"));
        assert!(is_newer("1.10.0", "1.9.3"));
        assert!(is_newer("v2.0.0", "1.99.99"));
        assert!(!is_newer("v1.4.0", "1.4.0"));
        assert!(!is_newer("v1.3.9", "1.4.0"));
    }

    #[test]
    fn legge_il_tag() {
        let j = "{\n  \"url\": \"x\",\n  \"tag_name\": \"v1.5.0\",\n  \"name\": \"BoxStart v1.5.0\"\n}";
        assert_eq!(json_string(j, "tag_name").as_deref(), Some("v1.5.0"));
    }

    #[test]
    fn script_validi() {
        for k in [InstallKind::Deb, InstallKind::Rpm] {
            let s = install_script(k).unwrap();
            let st = Command::new("bash").args(["-n", "-c", &s]).status().unwrap();
            assert!(st.success(), "{s}");
        }
    }
}
