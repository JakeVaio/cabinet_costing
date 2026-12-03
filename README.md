# cabinet_quote

A small Rust learning project that estimates the cost of a cabinet from board area, shelves, handles, and VAT.

## What it does

- Asks for cabinet height, width, and depth (mm)
- Calculates carcass board area (gables, top/bottom, back)
- Adds optional shelf area
- Prices the board at a fixed rate per square metre, plus VAT
- Adds a simple handle cost and prints a grand total

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (Cargo)

## Run
```bash
cargo run