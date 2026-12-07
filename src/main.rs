#![forbid(unsafe_code)]
//! sigmaos-wifi — Wi-Fi management CLI for SigmaOS.
//!
//! Wraps `nmcli` (NetworkManager) with a SigmaOS-native interface.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn nmcli(args: &[String]) -> i32 {
    let Some(path) = which("nmcli") else {
        eprintln!("sigmaos-wifi: nmcli not found; install network-manager");
        return 1;
    };
    match Command::new(&path).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("sigmaos-wifi: failed to run nmcli: {e}");
            1
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-wifi <command> [args]");
    eprintln!("commands:");
    eprintln!("  list [rescan]          list Wi-Fi networks");
    eprintln!("  status                 show Wi-Fi radio/device state");
    eprintln!("  connect <ssid> [psk]   connect to a network");
    eprintln!("  disconnect             disconnect from current network");
    eprintln!("  off | on               radio off/on");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let code = match args[0].as_str() {
        "list" => {
            let mut a = vec!["device".to_string(), "wifi".to_string(), "list".to_string()];
            if args.iter().any(|x| x == "rescan") {
                a.push("rescan".to_string());
                a.push("yes".to_string());
            }
            nmcli(&a)
        }
        "status" => nmcli(&["device".to_string(), "status".to_string()]),
        "connect" => {
            let Some(ssid) = args.get(1) else {
                eprintln!("sigmaos-wifi: missing ssid");
                exit(2);
            };
            let mut a = vec![
                "device".to_string(),
                "wifi".to_string(),
                "connect".to_string(),
                ssid.clone(),
            ];
            if let Some(psk) = args.get(2) {
                a.push(psk.clone());
            }
            nmcli(&a)
        }
        "disconnect" => nmcli(&[
            "device".to_string(),
            "disconnect".to_string(),
            "wlan0".to_string(),
        ]),
        "off" => nmcli(&["radio".to_string(), "wifi".to_string(), "off".to_string()]),
        "on" => nmcli(&["radio".to_string(), "wifi".to_string(), "on".to_string()]),
        other => {
            eprintln!("sigmaos-wifi: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
