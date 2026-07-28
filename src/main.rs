//! CLI binary for the KiCad parser.
//!
//! Parses `.kicad_pcb` and `.kicad_sch` files and outputs structured data
//! as JSON or MessagePack.

use clap::{Parser, ValueEnum};
use kicad_parser::{parse_pcb_to_output, parse_sch_to_output, Error};
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "kicad-parser",
    about = "Parse KiCad PCB and schematic files into structured JSON or MessagePack",
    version
)]
struct Cli {
    /// Path to a `.kicad_pcb` or `.kicad_sch` file.
    input: PathBuf,

    /// Optional path to a `.kicad_sch` file for pin enrichment (PCB input only).
    #[arg(short, long)]
    schematic: Option<PathBuf>,

    /// Output format.
    #[arg(short, long, default_value = "json")]
    format: OutputFormat,

    /// Output file path. Defaults to stdout.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Pretty-print JSON output (ignored for MessagePack).
    #[arg(long, default_value_t = true)]
    pretty: bool,
}

#[derive(ValueEnum, Clone, Debug)]
enum OutputFormat {
    Json,
    #[value(name = "msgpack")]
    MessagePack,
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let input_path = &cli.input;
    let input_content = std::fs::read_to_string(input_path).map_err(|e| {
        Error::FileError(format!(
            "Failed to read {}: {}",
            input_path.display(),
            e
        ))
    })?;

    let filename = input_path
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
        .unwrap_or_else(|| input_path.display().to_string());

    let extension = input_path
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_default();

    let json_value = match extension.as_str() {
        "kicad_pcb" => {
            let sch_content = match &cli.schematic {
                Some(sch_path) => {
                    let content = std::fs::read_to_string(sch_path).map_err(|e| {
                        Error::FileError(format!(
                            "Failed to read schematic {}: {}",
                            sch_path.display(),
                            e
                        ))
                    })?;
                    Some(content)
                }
                None => None,
            };
            let sch_filename = cli.schematic.as_ref().map(|p| {
                p.file_name()
                    .map(|f| f.to_string_lossy().to_string())
                    .unwrap_or_else(|| p.display().to_string())
            });

            let output = parse_pcb_to_output(
                &input_content,
                &filename,
                sch_content.as_deref(),
                sch_filename.as_deref(),
            )?;
            serde_json::to_value(&output).map_err(|e| Error::Serialization(e.to_string()))?
        }
        "kicad_sch" => {
            let output = parse_sch_to_output(&input_content)?;
            serde_json::to_value(&output).map_err(|e| Error::Serialization(e.to_string()))?
        }
        _ => {
            return Err(Box::new(Error::FileError(format!(
                "Unrecognized file extension '{}'. Expected .kicad_pcb or .kicad_sch",
                extension
            ))));
        }
    };

    // Serialize to requested format
    let output_bytes = match cli.format {
        OutputFormat::Json => {
            if cli.pretty {
                serde_json::to_string_pretty(&json_value)
                    .map_err(|e| Error::Serialization(e.to_string()))?
                    .into_bytes()
            } else {
                serde_json::to_string(&json_value)
                    .map_err(|e| Error::Serialization(e.to_string()))?
                    .into_bytes()
            }
        }
        OutputFormat::MessagePack => rmp_serde::to_vec(&json_value)
            .map_err(|e| Error::Serialization(e.to_string()))?,
    };

    // Write to output file or stdout
    match &cli.output {
        Some(output_path) => {
            let mut file = std::fs::File::create(output_path)?;
            file.write_all(&output_bytes)?;
            eprintln!(
                "Wrote {} bytes to {}",
                output_bytes.len(),
                output_path.display()
            );
        }
        None => {
            let stdout = std::io::stdout();
            let mut handle = stdout.lock();
            handle.write_all(&output_bytes)?;
            // Add newline for JSON output to stdout
            if matches!(cli.format, OutputFormat::Json) {
                handle.write_all(b"\n")?;
            }
        }
    }

    Ok(())
}
