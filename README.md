# Cryo

Cryo is a Windows automation framework for Tower Defense Simulator on Roblox that allows users to create and
run automated strategies.

---

## Features

- Create and run automated TDS strategies
- Automated keyboard and mouse control
- Screen-based game state detection using OCR and template matching
- Automatic recovery from failed sessions
- Configurable behavior through JSON
- Extensible framework for custom strategies

---

## Requirements

### System

- Windows 11
- Display resolution: 1920x1080
- Display scaling: 100%

### Roblox

- Official Roblox client
- Fullscreen
- Graphics quality: 1
- Camera sensitivity: 4
- Body scale:
    - Height: 90%
    - Width: 80%
    - Head: 100%
    - Proportions: 50%

### Tower Defense Simulator

- Character Scale: Largest
- Prefer Vertical Upgrades: Enabled
- UI Scale: Default

### Keybinds

- Tower 1: `1`
- Tower 2: `2`
- Tower 3: `3`
- Tower 4: `4`
- Tower 5: `5`
- Upgrade Tower: `E`
- Upgrade Bottom Path: `Z`
- Sell Tower: `X`

Cryo relies on screen coordinates, OCR, and template matching. Changing resolution, display scaling,
UI settings, or Roblox settings may cause strategies to fail.

---

## Installation

### Download

1. Download the latest Cryo release from the [Releases](https://github.com/baguettege/cryo/releases) page.
2. Extract the `.zip` file to a location of your choice.
3. Open `config.json` and configure your settings.
4. Run `cryo.exe`.

### From Source

Building Cryo requires:

- Rust stable toolchain
- Git

Clone the repository:

```bash
git clone https://github.com/baguettege/cryo.git
cd cryo
```

Build the release binary:

```bash
cargo build --release
```

The executable will be located at:

```bash
target/release/cryo.exe
```

The executable requires a `config.json` file in the same directory as the binary.

Copy `config.example.json` to `config.json` and configure your settings before starting Cryo.

---

## Quick Start

1. Complete the [Installation](#installation) steps.
2. Ensure your settings match the [Requirements](#requirements).
3. Run `cryo.exe`.
4. Press `F8` to stop Cryo.

---

## Documentation

- [Strategies](docs/strategies.md)
- [Configuration](docs/configuration.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Architecture](docs/architecture.md)
- [Development](docs/development.md)

---

## Support

For questions, bug reports, or help with Cryo, contact me on [Discord](https://discord.com/users/744915651059253249).

---

## Credits

Thanks to:

- @semicol.n - proving that automating TDS was possible
- @ilovebunnys999 - testing, feedback, and identifying issues
- @fvactorial - testing, feedback, and identifying issues
- @gg_ninja7. - testing, feedback, and identifying issues

---

## Disclaimer

Cryo is provided as-is. Users are responsible for ensuring their use of Cryo complies with the rules and terms
of any software or services they interact with.

---

## License

This project is licensed under the MIT license.