use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/archive_fmt.rs"]
mod archive_fmt;

fn locate_dll(repo_root: &Path, profile: &str) -> PathBuf {
    if let Ok(custom) = env::var("GTA6_RO_DLL") {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return p;
        }
    }
    let rel = repo_root.join("target").join("release").join("winmm.dll");
    if rel.is_file() {
        return rel;
    }
    if profile != "release" {
        let dbg = repo_root.join("target").join("debug").join("winmm.dll");
        if dbg.is_file() {
            println!("cargo:warning=Folosesc target/debug/winmm.dll pentru build-ul debug de installer.");
            return dbg;
        }
    }
    panic!(
        "Nu am gasit target/release/winmm.dll. Ruleaza mai intai 'cargo build --release -p gta6-ro'."
    );
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir.parent().expect("installer must sit in repo root");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());

    println!("cargo:rerun-if-env-changed=GTA6_RO_DLL");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/archive_fmt.rs");

    let dll_path = locate_dll(repo_root, &profile);
    println!("cargo:rerun-if-changed={}", dll_path.display());

    let tr_dir = repo_root.join("tr_yama");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    files.push((
        "winmm.dll".to_string(),
        fs::read(&dll_path).expect("failed reading winmm.dll"),
    ));

    let mut tr_entries: Vec<PathBuf> = fs::read_dir(&tr_dir)
        .expect("failed reading tr_yama")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            p.is_file()
                && ((name.len() > 4
                    && name.as_bytes()[0].is_ascii_digit()
                    && name.as_bytes()[1].is_ascii_digit()
                    && name.ends_with(".tsv"))
                    || name.eq_ignore_ascii_case("tr_yama.ini"))
        })
        .collect();
    tr_entries.sort();

    assert!(
        tr_entries.iter().filter(|p| p.extension().is_some_and(|e| e == "tsv")).count() == 7,
        "Expected all 7 numbered TSV files in {}",
        tr_dir.display()
    );

    for path in tr_entries {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(&path).expect("failed reading tr_yama file");
        files.push((format!("tr_yama/{name}"), data));
    }

    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, d)| (p.as_str(), d.as_slice())).collect();
    let blob = archive_fmt::pack_entries(&refs);
    let payload_path = out_dir.join("payload.bin");
    fs::write(&payload_path, &blob).expect("failed writing payload.bin");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest_path = manifest_dir.join("app.manifest");
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
            manifest_path.display()
        );
    }
}
