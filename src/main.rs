//! sigmaos-excalidraw — SigmaOS .excalidraw diagram file CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_excalidraw::{ExcalidrawFile, ExcalidrawError}`.
//! `validate`/`stats`/`export` work on `.excalidraw` JSON files directly.

use sigmaos_excalidraw::ExcalidrawFile;
use std::env;
use std::fs;
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigmaos-excalidraw <command> <file.excalidraw>");
    eprintln!("commands:");
    eprintln!("  validate <file>   validate file structure and elements");
    eprintln!("  stats <file>      element counts by type");
    eprintln!("  export <file>     print normalized JSON");
    exit(2);
}

fn load(path: &str) -> Result<ExcalidrawFile, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    ExcalidrawFile::from_json(&text).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "validate" => {
                let f = load(&args[1])?;
                f.validate().map_err(|e| e.to_string())?;
                println!(
                    "valid: {} elements, version {}",
                    f.elements.len(),
                    f.version
                );
            }
            "stats" => {
                let f = load(&args[1])?;
                f.validate().map_err(|e| e.to_string())?;
                let mut counts: Vec<(String, usize)> =
                    f.element_count_by_type().into_iter().collect();
                counts.sort();
                for (t, n) in counts {
                    println!("{t}: {n}");
                }
            }
            "export" => {
                let f = load(&args[1])?;
                let out = serde_json::to_string_pretty(&f).map_err(|e| e.to_string())?;
                println!("{out}");
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-excalidraw: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
