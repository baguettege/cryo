# Development

This guide assumes familiarity with Rust.

---

## Prerequisites

Development requires:

- Rust stable toolchain
- Git

---

## Building

It is recommended to always build Cryo in release mode, as OCR performance is significantly slower
without compiler optimizations.

```bash
cargo build --release
```

---

## Project Structure

The workspace is split into binaries and libraries:

- [bin/](../bin) contains applications.
- [crates/](../crates) contains libraries.
- [resources/](../resources) contains runtime assets.
- [docs/](../docs) contains documentation.

---

## Development Tools

### `cryo-cam`

[cryo-cam](../bin/cryo-cam) is used to calibrate the player's camera the same way that Cryo does.

This is useful to ensure tower placement coordinates are consistent between runs.

### `cryo-spy`

[cryo-spy](../bin/cryo-spy) is used to record input events.

This is useful for mapping tower placement coordinates used by strategies.

---

## Adding Strategies

Strategies are implemented in [cryo-strats](../crates/cryo-strats).

To add a new strategy:

1. Create a new strategy module.
2. Implement the strategy `run` function.
3. Define the `Strategy`.
4. Register the strategy in the `strategies` function.

For example:

```rust
pub const STRATEGY: Strategy = Strategy {
    name: "easy_dead_ahead_gso",
    loadout: [...],
    difficulty: Difficulty::Easy,
    map: Map::DeadAhead,
    modifiers: &[...],
    goal: Goal::Triumph,
    run,
    match_end_timeout: duration!(1 m),
};

fn run(game: &mut Game) -> Result<()> {
    // Logic goes here...
    Ok(())
}
```

See existing strategies in [cryo-strats](../crates/cryo-strats) for complete examples.