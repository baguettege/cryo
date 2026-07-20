# Configuration

---

## Overview

Cryo is configured through `config.json`.

The configuration file controls which strategy Cryo runs and how the automation runtime behaves.

Cryo will fail to start if required fields are missing or contain invalid values.

---

## Configuration File

`config.json` must be in the same directory as `cryo.exe`.

Example directory:

```
Cryo/
├── cryo.exe
└── config.json
```

---

## Fields

### `strategy`

Type: `string`

The identifier of the strategy Cryo should run.

Available strategy identifiers are listed in [Strategies](strategies.md).

Example:

```json
{
  "strategy": "easy_dead_ahead_gso"
}
```

### `monitor`

Type: `object`

Specifies which monitor Cryo should use.

#### Primary Monitor

Uses the system's primary display.

```json
{
  "monitor": {
    "type": "primary"
  }
}
```

#### Monitor Index

Uses a specific monitor by index.

```json
{
  "monitor": {
    "type": "index",
    "index": 1
  }
}
```

Monitor indexes start at `0` (the first monitor is index `0`).

### `load_timeout`

Type: `number`

Maximum number of seconds Cryo waits for Roblox or a match to finish loading.

Example:

```json
{
  "load_timeout": 60
}
```

### `max_join_attempts`

Type: `number`

Maximum number of Roblox join attempts before Cryo gives up.

Example:

```json
{
  "max_join_attempts": 30
}
```

---

## Example Configuration

```json
{
  "strategy": "easy_dead_ahead_gso",
  "monitor": {
    "type": "primary"
  },
  "load_timeout": 45,
  "max_join_attempts": 50
}
```

An example configuration file is provided [here](../config.example.json). If you copy this file, rename it to
`config.json` so that Cryo can recognize it.

---

## Environment Variables

Environment variables can be configured using a `.env` file placed in the same directory as `cryo.exe`.

| Variable | Description                               |
|----------|-------------------------------------------|
| `DEBUG`  | Enables debug logging when set to `true`. |

Example:

```env
DEBUG=true
```