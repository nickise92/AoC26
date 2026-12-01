# Advent of Code 2026

Each day has its own binary under `src/bin/dayXX.rs`, puzzle input under `inputs/dayXX.txt`, and example input under `inputs/dayXX_example.txt` (loaded in unit tests via `include_str!`).

## Running examples as tests

Run tests for a single day:
```bash
cargo test --bin day01
```
Run tests across all days:
```bash
cargo test
```

## Running solutions with full puzzle input

Run a day's solution in debug mode:
```bash
cargo run --bin day01
```
Run a day's solution in release mode (recommended for heavier computations):
```bash
cargo run --release --bin day01
```

## Adding a new day

1. Add the puzzle input to `inputs/dayXX.txt` and the example input to `inputs/dayXX_example.txt`.
2. Copy `src/dayTemplate.rs` to `src/bin/datXX.rs` and update the file paths and expected test values.
3. Run the example test with `cargo test --bin dayXX` and the solution with `cargo run --bin dayXX`.


