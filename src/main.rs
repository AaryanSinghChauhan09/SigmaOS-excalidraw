use clap::{Parser, Subcommand};
use sigmaos_excalidraw::ExcalidrawFile;
use std::fs;
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-excalidraw", about = "Excalidraw JSON file parser and validator")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate an .excalidraw JSON file
    Validate { path: String },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Validate { path } => {
            let raw = fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("Failed to read {}: {}", path, e);
                process::exit(1);
            });
            let file = ExcalidrawFile::from_json(&raw).unwrap_or_else(|e| {
                eprintln!("Parse error: {}", e);
                process::exit(1);
            });
            if let Err(e) = file.validate() {
                eprintln!("Validation error: {}", e);
                process::exit(1);
            }
            println!("Valid Excalidraw file ({} elements)", file.elements.len());
        }
    }
}
