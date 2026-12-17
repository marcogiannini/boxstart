//! Funzioni di contorno: ultime novità di Marco's Box (feed RSS), rapporto di sistema
//! da condividere quando serve aiuto, file di esportazione/importazione delle scelte.

use std::process::{Command, Stdio};

pub const FEED_URL: &str = "https://www.marcosbox.com/feed/";
pub const BLOG_URL: &str = "https://www.marcosbox.com/";

/// Un articolo del blog.
#[derive(Clone, Debug, PartialEq)]
pub struct Post {
    pub title: String,
    pub link: String,
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Scarica gli ultimi articoli (curl o wget, come per gli aggiornamenti).
pub fn fetch_posts(max: usize) -> Vec<Post> {
    // BOXSTART_FEED_FILE legge il feed da un file locale (test dell'interfaccia)
    if let Ok(f) = std::env::var("BOXSTART_FEED_FILE") {
        return std::fs::read_to_string(f).map(|x| parse_feed(&x, max)).unwrap_or_default();
    }
    let xml = run("curl", &["-fsSL", "-m", "15", FEED_URL]).or_else(|| run("wget", &["-qO-", "-T", "15", FEED_URL]));
    xml.map(|x| parse_feed(&x, max)).unwrap_or_default()
}

fn tag<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let a = s.find(&open)? + open.len();
    let b = a + s[a..].find(&close)?;
    Some(&s[a..b])
}

fn decode(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix("<![CDATA[").and_then(|x| x.strip_suffix("]]>")).unwrap_or(s);
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|e| *e <= 10) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let ent = &rest[1..end];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if ent.starts_with("#x") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32),
            _ if ent.starts_with('#') => ent[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match ch {
            Some(c) => out.push(c),
            None => out.push_str(&rest[..=end]),
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

pub fn parse_feed(xml: &str, max: usize) -> Vec<Post> {
    xml.split("<item>")
        .skip(1)
        .filter_map(|item| {
            let title = decode(tag(item, "title")?);
            let link = decode(tag(item, "link")?);
            (!title.is_empty() && link.starts_with("http")).then_some(Post { title, link })
        })
        .take(max)
        .collect()
}

/// Rapporto di sistema da incollare nella community quando qualcosa non funziona.
pub fn system_report(version: &str, os: &str, install: &str, lang: &str, log: &[String]) -> String {
    let kernel = run("uname", &["-r"]).unwrap_or_default();
    let arch = run("uname", &["-m"]).unwrap_or_default();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "?".into());
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "?".into());
    let gpu = run("sh", &["-c", "lspci 2>/dev/null | grep -iE 'vga|3d|display' | cut -d: -f3-"]).unwrap_or_default();
    let mem = std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|m| m.lines().find(|l| l.starts_with("MemTotal")).map(|l| l.split_whitespace().nth(1).unwrap_or("0").to_string()))
        .and_then(|kb| kb.parse::<f64>().ok())
        .map(|kb| format!("{:.1} GB", kb / 1024.0 / 1024.0))
        .unwrap_or_else(|| "?".into());
    let tail: Vec<&String> = log.iter().rev().take(60).collect::<Vec<_>>().into_iter().rev().collect();
    let mut r = String::new();
    r.push_str("=== BoxStart — system report ===\n");
    r.push_str(&format!("BoxStart: {version} ({install})\n"));
    r.push_str(&format!("OS: {os}\nKernel: {} ({})\n", kernel.trim(), arch.trim()));
    r.push_str(&format!("Desktop: {desktop} · {session}\nRAM: {mem}\nLanguage: {lang}\n"));
    for g in gpu.lines().filter(|l| !l.trim().is_empty()) {
        r.push_str(&format!("GPU: {}\n", g.trim()));
    }
    r.push_str("\n--- Log (last lines) ---\n");
    for l in tail {
        r.push_str(l);
        r.push('\n');
    }
    r
}

/// File di esportazione: una riga per voce, commenti con #.
pub fn write_selection(path: &str, distro: &str, ids: &[&str]) -> std::io::Result<()> {
    let mut s = format!("# BoxStart — {distro}\n# https://github.com/marcogiannini/boxstart\n");
    for id in ids {
        s.push_str(id);
        s.push('\n');
    }
    std::fs::write(path, s)
}

pub fn read_selection(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .flat_map(|l| l.split([',', ' ']))
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legge_il_feed() {
        let xml = r#"<rss><channel><title>Marco's Box</title>
<item><title>CachyOS vuole giocare con te &#8211; Il Podcast di Marco&#8217;s Box #231</title><link>https://www.marcosbox.com/2026/11/29/podcast-231/</link></item>
<item><title><![CDATA[BoxStart & Fedora]]></title><link>https://www.marcosbox.com/2026/12/10/boxstart/</link></item>
</channel></rss>"#;
        let p = parse_feed(xml, 5);
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].title, "CachyOS vuole giocare con te – Il Podcast di Marco’s Box #231");
        assert_eq!(p[1].title, "BoxStart & Fedora");
        assert!(p[1].link.ends_with("/boxstart/"));
    }

    #[test]
    fn legge_la_selezione() {
        let t = "# BoxStart — Ubuntu\nvlc\nsteam # giochi\n\ngimp, inkscape\n";
        assert_eq!(read_selection(t), vec!["vlc", "steam", "gimp", "inkscape"]);
    }
}
