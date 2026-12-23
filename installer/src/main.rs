//! Standalone GUI Installer, Updater & Diagnostics for GTA6-RO.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod archive_fmt;
mod gui;
mod payload;
mod ports;

use std::env;
use std::fs;
use std::path::PathBuf;

use ports::{
    diagnose_port, install_to_port, install_to_port_selective, resolve_user_selection,
    scan_common_ports, scan_for_ports, uninstall_from_port,
};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        gui::run_gui();
        return;
    }

    let mut report_out: Option<PathBuf> = None;
    let mut only_list: Option<String> = None;
    let mut i = 0usize;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            report_out = Some(PathBuf::from(&args[i + 1]));
            i += 2;
            continue;
        }
        if args[i] == "--only" && i + 1 < args.len() {
            only_list = Some(args[i + 1].clone());
            i += 2;
            continue;
        }
        i += 1;
    }

    let write_report = |txt: &str, code: i32| -> ! {
        if let Some(p) = &report_out {
            let _ = fs::write(p, txt);
        } else {
            println!("{txt}");
        }
        std::process::exit(code);
    };

    match args.first().map(|s| s.as_str()) {
        Some("--license") => write_report(include_str!("../../LICENSE"), 0),
        Some("--scan") => {
            let found = scan_common_ports();
            let lines: Vec<String> = found
                .iter()
                .map(|p| {
                    format!(
                        "{}\t{}\t{}",
                        p.variant.display_name(),
                        if p.is_installed() { "INSTALLED" } else { "NOT_INSTALLED" },
                        p.root_dir.display()
                    )
                })
                .collect();
            write_report(&lines.join("\n"), 0);
        }
        Some("--scan-all") => {
            let found = scan_for_ports();
            let lines: Vec<String> = found
                .iter()
                .map(|p| {
                    format!(
                        "{}\t{}\t{}",
                        p.variant.display_name(),
                        if p.is_installed() { "INSTALLED" } else { "NOT_INSTALLED" },
                        p.root_dir.display()
                    )
                })
                .collect();
            write_report(&lines.join("\n"), 0);
        }
        Some("--install") if args.len() >= 2 => {
            let target = match resolve_user_selection(&PathBuf::from(&args[1])) {
                Ok(t) => t,
                Err(e) => write_report(&e.to_ro_message(), 2),
            };
            let entries = match payload::get_payload() {
                Ok(e) => e,
                Err(e) => write_report(&e, 3),
            };
            let install_res = if let Some(ref only) = only_list {
                let wanted: Vec<&str> = only
                    .split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect();
                install_to_port_selective(&target, entries, &wanted, |_, _| {})
            } else {
                install_to_port(&target, entries)
            };
            match install_res {
                Ok(rep) => write_report(
                    &format!(
                        "OK\t{}\t{}\t{}/7\tdefender_blocked={}",
                        rep.variant.display_name(),
                        rep.dll_path.display(),
                        rep.tsv_written,
                        rep.defender_blocked
                    ),
                    if rep.defender_blocked { 4 } else { 0 },
                ),
                Err(e) => write_report(&e, 5),
            }
        }
        Some("--diag") if args.len() >= 2 => {
            let target = match resolve_user_selection(&PathBuf::from(&args[1])) {
                Ok(t) => t,
                Err(e) => write_report(&e.to_ro_message(), 2),
            };
            let rep = diagnose_port(&target, payload::expected_dll_sha256());
            write_report(&format!("{}\n{}", rep.summary, rep.details), 0);
        }
        Some("--uninstall") if args.len() >= 2 => {
            let target = match resolve_user_selection(&PathBuf::from(&args[1])) {
                Ok(t) => t,
                Err(e) => write_report(&e.to_ro_message(), 2),
            };
            match uninstall_from_port(&target) {
                Ok(msg) => write_report(&msg, 0),
                Err(e) => write_report(&e, 6),
            }
        }
        _ => {
            gui::run_gui();
        }
    }
}
