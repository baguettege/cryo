# Troubleshooting

---

## Cryo Does Not Start

If Cryo immediately closes, check:

- `config.json` exists next to `cryo.exe`
- The configuration file is valid JSON
- All required fields are present
- The selected strategy identifier exists

See [Configuration](configuration.md) for more information.

---

## Cryo Cannot Find Configuration

Cryo expects `config.json` to be located in the same directory as `cryo.exe`.

Ensure that:
- the file is named exactly `config.json`
- it was not left as `config.example.json`
- it is not inside another folder

---

## OCR Is Slow

Cryo requires release-mode optimizations for acceptable OCR performance.

If running from source, build with:

```bash
cargo build --release
```

Debug builds may perform significantly worse.

---

## Detection Is Incorrect

Cryo relies on screen-based detection using OCR and template matching.

Verify that your environment matches the [Requirements](../README.md#requirements).

---

## Tower Placement Is Incorrect

Incorrect tower placement usually indicates that screen coordinates do not match the expected environment.

Verify that your environment matches the [Requirements](../README.md#requirements).

For development and debugging, ensure [cryo-cam](../bin/cryo-cam) has been used to verify camera alignment.

---

## Cryo Cannot Join Roblox

If Cryo fails to join Roblox:

Check:
- Roblox is installed correctly
- The Roblox client is updated
- Roblox is able to launch normally
- [max_join_attempts](configuration.md#max_join_attempts) is large enough

---

## Cryo Stops During A Match

If Cryo exits or becomes stuck:

1. Check the latest log file.
2. Verify the issue is reproducible.
3. Ensure Roblox settings match the [Requirements](../README.md#requirements).
4. Report the issue with:
    - strategy used
    - logs (`DEBUG=true` recommended)
    - screenshots if relevant

---

## Logs

Cryo writes logs to `latest.log` in the working directory.

Include this file when reporting issues.

---

## Known Limitations

The following limitations may affect Cryo's behavior:

- Cryo requires specific Roblox body scale settings because screen coordinates are mapped directly to
  in-game placement positions.
- Only the official Roblox client is supported. If an unofficial client has previously been used, Roblox
  may need to be reinstalled and its configuration files cleared before using Cryo.