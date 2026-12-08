#![forbid(unsafe_code)]
//! sigmaos-7-days-to-die — survival game CLI.
//!
//! Commands:
//!   resource add <id> <name> <type> <qty> | resource list | resource get <id>
//!   spend <id> <qty> | day [advance] | stats
//! Store: --store PATH | $SIGMAOS_7_DAYS_TO_DIE_STORE | $XDG_STATE_HOME/sigmaos/7d2d.json

use sigmaos_7_days_to_die::{GameResource, SurvivalGame};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_7_DAYS_TO_DIE_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/state")
        });
    base.join("sigmaos").join("7d2d.json")
}

fn load(args: &[String]) -> Result<SurvivalGame, String> {
    let p = store_path(args);
    if p.exists() {
        SurvivalGame::load_from(&p)
    } else {
        Ok(SurvivalGame::new("sigmaos-survival"))
    }
}

fn save(g: &SurvivalGame, args: &[String]) -> Result<(), String> {
    let p = store_path(args);
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    g.save_to(&p).map_err(|e| e.to_string())
}

fn positional(args: &[String]) -> Vec<String> {
    let mut pos = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            it.next();
            continue;
        }
        if !a.starts_with('-') {
            pos.push(a.clone());
        }
    }
    pos
}

fn persist(g: &SurvivalGame, args: &[String]) -> ExitCode {
    match save(g, args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pos = positional(&args);
    if pos.is_empty() {
        eprintln!("usage: sigmaos-7-days-to-die resource|spend|day|stats ...");
        return ExitCode::from(2);
    }
    let mut g = match load(&args) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match pos[0].as_str() {
        "resource" => match pos.get(1).map(String::as_str) {
            Some("add") => {
                if pos.len() < 6 {
                    eprintln!("usage: sigmaos-7-days-to-die resource add <id> <name> <type> <qty>");
                    return ExitCode::from(2);
                }
                let r = GameResource {
                    id: pos[2].clone(),
                    name: pos[3].clone(),
                    resource_type: pos[4].clone(),
                    quantity: match pos[5].parse() {
                        Ok(q) => q,
                        Err(_) => {
                            eprintln!("bad qty: {}", pos[5]);
                            return ExitCode::from(2);
                        }
                    },
                };
                match g.add_resource(r) {
                    Ok(()) => {
                        out("added");
                        persist(&g, &args)
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::FAILURE
                    }
                }
            }
            Some("list") => {
                for r in g.resources() {
                    out(&format!(
                        "{}\t{}\t{}\t{}",
                        r.id, r.name, r.resource_type, r.quantity
                    ));
                }
                ExitCode::SUCCESS
            }
            Some("get") => {
                if pos.len() < 3 {
                    eprintln!("usage: sigmaos-7-days-to-die resource get <id>");
                    return ExitCode::from(2);
                }
                match g.get_resource(&pos[2]) {
                    Some(r) => {
                        out(&format!(
                            "{}\t{}\t{}\t{}",
                            r.id, r.name, r.resource_type, r.quantity
                        ));
                        ExitCode::SUCCESS
                    }
                    None => {
                        eprintln!("no resource {}", pos[2]);
                        ExitCode::FAILURE
                    }
                }
            }
            _ => {
                eprintln!("usage: sigmaos-7-days-to-die resource add|list|get ...");
                ExitCode::from(2)
            }
        },
        "spend" => {
            if pos.len() < 3 {
                eprintln!("usage: sigmaos-7-days-to-die spend <id> <qty>");
                return ExitCode::from(2);
            }
            let qty: u32 = match pos[2].parse() {
                Ok(q) => q,
                Err(_) => {
                    eprintln!("bad qty: {}", pos[2]);
                    return ExitCode::from(2);
                }
            };
            match g.spend(&pos[1], qty) {
                Ok(left) => {
                    out(&format!("{} remaining={left}", pos[1]));
                    persist(&g, &args)
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "day" => {
            if pos.get(1).map(String::as_str) == Some("advance") {
                g.advance_day();
                out(&format!("day {}", g.current_day()));
                persist(&g, &args)
            } else {
                out(&format!("day {}", g.current_day()));
                ExitCode::SUCCESS
            }
        }
        "stats" => {
            out(&format!(
                "name={} day={} resources={} store={}",
                g.name,
                g.current_day(),
                g.resource_count(),
                store_path(&args).display()
            ));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", pos[0]);
            ExitCode::from(2)
        }
    }
}
