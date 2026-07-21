# Strategies

---

## Overview

Strategies define the automated behavior Cryo performs during a match.

A strategy controls things such as:
- the tower loadout
- map selection
- difficulty
- modifiers
- tower placement and upgrades
- match completion behavior

Cryo handles the automation runtime, including screen detection, input control, session recovery,
and logging. Strategies only define what actions should be performed.

---

## Strategy Configuration

The selected strategy is configured through `config.json`.

The strategy name must match a strategy registered in [cryo-strats](../crates/cryo-strats).

Example:

```json
{
  "strategy": "easy_dead_ahead_gso"
}
```

---

## Available Strategies

The identifier is the unique name used to select a strategy in `config.json`.

### Easy Dead Ahead - Golden Soldier

Identifier: `easy_dead_ahead_gso`

Description:  
Triumphs Easy Dead Ahead using Golden Soldier.

It is recommended to have all modifiers, however this strategy may work without some.

Loadout:
1. Golden Soldier

Modifiers:
- Hidden Enemies
- Glass
- Exploding Enemies
- Limitation Makes Creativity
- Committed
- Fog
- Flying Enemies

### Easy Dead Ahead - Golden Soldier, Crook Boss

Identifier: `easy_dead_ahead_gso_crook_boss`

Description:  
Triumphs Easy Dead Ahead using Golden Soldier and places Crook Boss to gain XP for Kingpin. This strategy
is experimental and may be removed in the future.

Loadout:
1. Golden Soldier
2. Crook Boss

Modifiers:
- Hidden Enemies
- Glass
- Exploding Enemies
- Limitation Makes Creativity
- Committed
- Fog
- Flying Enemies

---

## Creating Custom Strategies

Strategies are implemented in the [cryo-strats](../crates/cryo-strats) crate and define:
- loadout
- difficulty
- map
- modifiers
- match goal
- automation logic

A strategy consists of a configuration definition and a function that performs the actions required to complete
the match.

Example:

```rust
pub const STRATEGY: Strategy = Strategy {
    name: "example_strategy",
    loadout: [...],
    difficulty: Difficulty::Easy,
    map: Map::DeadAhead,
    modifiers: &[...],
    goal: Goal::Triumph,
    run,
    match_end_timeout: duration!(1 m),
};
```

For information about developing custom strategies, see [Development](development.md).