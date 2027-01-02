#![forbid(unsafe_code)]

//! pacman-alternatives — update-alternatives model CLI.
//!
//! Commands (state persisted to --state FILE, default
//! $XDG_STATE_HOME/sigmaos/pacman-alternatives.json):
//!   install <link> <path> <prio> [--slave <slink> <spath>]...
//!   remove <link> <path>
//!   auto <link> | manual <link> <path>
//!   list | show <link>
//!   demo

use sigmaos_pacman_alternatives_lib::alternatives::{AlternativesDb, Mode, Slave};
use std::path::PathBuf;
use std::process::ExitCode;

fn state_path(arg: Option<&String>) -> PathBuf {
    if let Some(p) = arg {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/var/lib/sigmaos"));
    base.join("pacman-alternatives").join("alternatives.json")
}

fn load(path: &PathBuf) -> AlternativesDb {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(path: &PathBuf, db: &AlternativesDb) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(
        &tmp,
        serde_json::to_string_pretty(db).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("rename: {e}"))
}

fn show(db: &AlternativesDb, link: &str) -> Result<String, String> {
    let g = db
        .group(link)
        .ok_or_else(|| format!("no alternatives for {link}"))?;
    let mut out = format!(
        "{} - {} mode\n",
        g.link,
        match g.mode {
            Mode::Auto => "auto",
            Mode::Manual => "manual",
        }
    );
    for (p, m) in &g.members {
        let mark = if g.selected() == Some(p.as_str()) {
            "*"
        } else {
            " "
        };
        out.push_str(&format!(" {mark} {p} (priority { })\n", m.priority));
        for s in &m.slaves {
            out.push_str(&format!("     slave {} -> {}\n", s.link, s.path));
        }
    }
    Ok(out)
}

fn run(args: &[String]) -> Result<String, String> {
    // global --state may appear anywhere; extract it first
    let mut rest: Vec<String> = Vec::new();
    let mut state: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--state" {
            state = args.get(i + 1).cloned();
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    let sp = state_path(state.as_ref());
    let mut db = load(&sp);
    let cmd = rest.first().map(String::as_str).unwrap_or("");
    let out = match cmd {
        "install" => {
            let link = rest
                .get(1)
                .ok_or("usage: install <link> <path> <prio> [--slave l p]...")?;
            let path = rest.get(2).ok_or("missing path")?;
            let prio: i32 = rest
                .get(3)
                .and_then(|s| s.parse().ok())
                .ok_or("bad priority")?;
            let mut slaves = Vec::new();
            let mut j = 4;
            while j < rest.len() {
                if rest[j] == "--slave" {
                    let sl = rest.get(j + 1).ok_or("--slave needs link")?;
                    let sp = rest.get(j + 2).ok_or("--slave needs path")?;
                    slaves.push(Slave {
                        link: sl.clone(),
                        path: sp.clone(),
                    });
                    j += 3;
                } else {
                    return Err(format!("unexpected arg {}", rest[j]));
                }
            }
            db.install(link, path, prio, slaves)
                .map_err(|e| e.to_string())?;
            format!("installed {path} for {link} (priority {prio})")
        }
        "remove" => {
            let link = rest.get(1).ok_or("usage: remove <link> <path>")?;
            let path = rest.get(2).ok_or("missing path")?;
            db.remove(link, path).map_err(|e| e.to_string())?;
            format!("removed {path} from {link}")
        }
        "auto" => {
            let link = rest.get(1).ok_or("usage: auto <link>")?;
            db.set_auto(link).map_err(|e| e.to_string())?;
            format!("{link}: auto mode")
        }
        "manual" => {
            let link = rest.get(1).ok_or("usage: manual <link> <path>")?;
            let path = rest.get(2).ok_or("missing path")?;
            db.set_manual(link, path).map_err(|e| e.to_string())?;
            format!("{link}: manual -> {path}")
        }
        "list" => {
            let links = db.links();
            if links.is_empty() {
                "(no link groups)".to_string()
            } else {
                links.join("\n")
            }
        }
        "show" => {
            let link = rest.get(1).ok_or("usage: show <link>")?;
            show(&db, link)?
        }
        "demo" => {
            let mut d = AlternativesDb::new();
            d.install("/usr/bin/editor", "/usr/bin/nano", 20, vec![])
                .unwrap();
            d.install(
                "/usr/bin/editor",
                "/usr/bin/vim",
                30,
                vec![Slave {
                    link: "/usr/share/man/man1/editor.1".into(),
                    path: "/usr/share/man/man1/vim.1".into(),
                }],
            )
            .unwrap();
            let mut o = show(&d, "/usr/bin/editor")?;
            d.set_manual("/usr/bin/editor", "/usr/bin/nano").unwrap();
            o.push_str(&show(&d, "/usr/bin/editor")?);
            d.set_auto("/usr/bin/editor").unwrap();
            d.install("/usr/bin/editor", "/usr/bin/emacs", 40, vec![])
                .unwrap();
            o.push_str(&show(&d, "/usr/bin/editor")?);
            d.remove("/usr/bin/editor", "/usr/bin/emacs").unwrap();
            o.push_str(&show(&d, "/usr/bin/editor")?);
            o
        }
        "" => return Err(
            "usage: pacman-alternatives install|remove|auto|manual|list|show|demo [--state FILE]"
                .into(),
        ),
        other => return Err(format!("unknown command: {other}")),
    };
    if !matches!(cmd, "list" | "show" | "demo") {
        save(&sp, &db)?;
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
