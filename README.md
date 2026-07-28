# kicad_parser

Fast KiCad PCB and schematic parser for geometry, connectivity, and electrical semantics extraction — designed for ML/RL pipelines.

Parses `.kicad_pcb` and `.kicad_sch` files (S-expression format) and produces structured JSON or MessagePack output with component placement, net connectivity, board geometry, and classified electrical semantics.

## Features

- **S-expression parser** — Recursive-descent parser with line/column tracking, comment handling, and escape sequences
- **PCB extraction** — Footprints, pads, nets, Edge.Cuts geometry, keepout zones, holes, vias
- **Schematic extraction** — Library symbols, pin definitions, symbol instances with nested multi-unit support
- **Geometry module** — Board outline chaining, arc interpolation, bounding boxes, point-in-polygon, polygon area (backed by the `geo` crate)
- **Semantics module** — Net classification (power/ground/signal/no-connect) via regex heuristics, differential pair detection
- **Schematic enrichment** — Optionally load a `.kicad_sch` to populate pin names and electrical types on PCB pads
- **Dual output** — JSON (pretty or compact) and MessagePack
- **Library + CLI** — Usable as a Rust crate or as a command-line tool

## Installation

```bash
cargo install --path .
```

## CLI Usage

```bash
# Parse a PCB file to JSON (stdout)
kicad-parser board.kicad_pcb

# Parse with schematic enrichment
kicad-parser board.kicad_pcb -s board.kicad_sch

# Output MessagePack to a file
kicad-parser board.kicad_pcb -f msgpack -o board.msgpack

# Parse a schematic file
kicad-parser board.kicad_sch -o sch.json

# Help
kicad-parser --help
```

### Options

| Flag | Description |
|------|-------------|
| `<INPUT>` | Path to `.kicad_pcb` or `.kicad_sch` file (required) |
| `-s, --schematic <PATH>` | Optional `.kicad_sch` for pin enrichment |
| `-f, --format <FORMAT>` | Output format: `json` (default) or `msgpack` |
| `-o, --output <PATH>` | Output file (default: stdout) |
| `--pretty` | Pretty-print JSON (default: true) |

## Library Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
kicad_parser = { path = "path/to/kicad_parser" }
```

```rust
use kicad_parser::{parse_pcb_to_output, Error};

fn main() -> Result<(), Error> {
    let pcb = std::fs::read_to_string("board.kicad_pcb")?;
    let sch = std::fs::read_to_string("board.kicad_sch").ok();

    let output = parse_pcb_to_output(
        &pcb,
        "board.kicad_pcb",
        sch.as_deref(),
        Some("board.kicad_sch"),
    )?;

    println!("Components: {}", output.components.len());
    println!("Nets: {}", output.nets.len());
    println!("Board area: {:.1} mm²", output.board_geometry.bounding_box.area());

    for comp in &output.components {
        println!("  {} ({}) at ({:.1}, {:.1})",
            comp.ref_des, comp.value, comp.position.x, comp.position.y);
    }

    Ok(())
}
```

### Lower-level API

```rust
use kicad_parser::{parse_pcb, parse_schematic, build_board_output};

let raw_pcb = parse_pcb(&pcb_content)?;
let raw_sch = parse_schematic(&sch_content)?;
let output = build_board_output(&raw_pcb, Some(&raw_sch), "board.kicad_pcb", Some("board.kicad_sch"));
```

## Output Structure

### `BoardOutput`

| Field | Type | Description |
|-------|------|-------------|
| `metadata` | `BoardMetadata` | File version, generator, thickness |
| `board_geometry` | `BoardGeometry` | Outline polygon, bounding box, holes, keepout zones |
| `components` | `Vec<ComponentRecord>` | Footprints with pins, positions, bounding boxes |
| `nets` | `Vec<NetRecord>` | Classified nets with member pins and diff-pair info |

### Net Classification

Nets are classified into categories using name heuristics, net class, and connected pin types:

| Category | Examples |
|----------|---------|
| **Ground** | `GND`, `AGND`, `DGND`, `VSS`, `AVSS`, `DVSS` |
| **Power** | `VCC`, `VDD`, `+3V3`, `+5V`, `AVDD`, `VDDIO`, `VBAT` |
| **Signal** | Everything else (e.g. `SPI_MOSI`, `I2C_SDA`) |
| **NoConnect** | Empty, `NC`, `unconnected-*` |

### Differential Pairs

Automatically detected by matching suffix patterns:
- `_P` / `_N` (e.g. `CLK_P` ↔ `CLK_N`)
- `+` / `-` (e.g. `USB_D+` ↔ `USB_D-`)
- `_POS` / `_NEG`, `_HIGH` / `_LOW`

## Architecture

```
src/
├── lib.rs              # Public API, re-exports
├── main.rs             # CLI binary (clap)
├── error.rs            # Error types (thiserror)
├── models/mod.rs       # Output data types (BoardOutput, ComponentRecord, ...)
├── parser/
│   ├── mod.rs          # Module root + RawPcbData → BoardOutput pipeline
│   ├── sexpr.rs        # S-expression tokenizer/parser
│   ├── pcb.rs          # .kicad_pcb extraction
│   └── sch.rs          # .kicad_sch extraction
├── geometry/mod.rs     # Transforms, bbox, outline chaining, polygon ops (geo)
└── semantics/mod.rs    # Net classification, differential pair detection
```

## Running Tests

```bash
cargo test
```

## License

MIT
