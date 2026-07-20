# Architecture

---

## Overview

Cryo is split into multiple crates with separate responsibilities.

The core runtime provides automation functionality, while the CLI handles configuration and execution, and
strategies define match-specific behavior.

---

## Workspace Structure

```
cryo/
├── bin/
│   ├── cryo-cam/
│   ├── cryo-cli/
│   └── cryo-spy/
├── crates/
│   ├── cryo/
│   ├── cryo-io/
│   ├── cryo-log/
│   ├── cryo-strats/
│   └── cryo-tds/
├── docs/
├── resources/
└── Cargo.toml
```

---

## Components

### Applications

- [cryo-cam](../bin/cryo-cam) Development tool for calibrating the camera
- [cryo-cli](../bin/cryo-cli) Command-line application for running Cryo with a selected configuration
- [cryo-spy](../bin/cryo-spy) Development tool for recording input events

### Libraries

- [cryo](../crates/cryo) Core automation runtime
- [cryo-io](../crates/cryo-io) I/O primitives
- [cryo-log](../crates/cryo-log) Logging utilities
- [cryo-strats](../crates/cryo-strats) Collection of strategies built with Cryo
- [cryo-tds](../crates/cryo-tds) TDS specific data