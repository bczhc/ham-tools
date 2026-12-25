# ham-tools

Personal amateur radio (BD4WMQ) station software, RP2040 hardware firmware, and log management toolkit.

> Full station architecture, dual-RP2040 silent-battery / TX-charger gating workflow, and daily cheat sheet: **[STATION.md](./STATION.md)** (中文).

## Repository Layout

| Directory | What it is |
|---|---|
| [ft710-ctl](./ft710-ctl) | Pure-Rust Yaesu FT-710 CAT + CW keying TCP daemon (`server`) and unified CW station console (`cw-tui`: PipeWire 700 Hz CW squelch, Wayland red-dot overlay, 14 sidetone styles, Pico paddle/LED/charger integration, RX JSONL event log). |
| [pico-interface](./pico-interface) | RP2040 Embassy firmware (`c0de:cafe` USB CDC): dit/dah paddle inputs (`GP2`/`GP3`), active-LOW TX/charger control (`GP4`), and active-LOW PWM afterglow CW signal LED (`GP14`). Canonical spec: [PROTOCOL.md](./pico-interface/PROTOCOL.md). |
| [pico-xt60-controller](./pico-xt60-controller) | Minimal RP2040 Embassy firmware for XT60 charger gating (`GP1 = !GP20`). |
| [qsolog](./qsolog) | Tauri 2 + Vue 3 + SQLite daily QSO logger, plus `--adimark` mode for paper QSL card tracking over arbitrary ADIF files and `--export-adi` CLI. |
| [hamlog](./hamlog) | Config-driven Python 3 ADIF log toolkit (`config`, `sync`, `lotw`, `grids`, `status`, `adimark`) backed by `~/.config/hamlog.toml`. |
| [archive/dsp-demo-and-utemonitoring](./archive/dsp-demo-and-utemonitoring) | Archived legacy SDR / DSP / IQ / utility-monitoring Rust & Python utilities. |
| [archive/mulan-logger](./archive/mulan-logger) | Archived Android contest logger used for 2026-10 Mulan DX CW. |

## Related Repositories

- **WSJT-X fork + `ft8-tui`**: `/mnt/nvme/open-source/wsjtx` (`git@github.com:bczhc/wsjtx.git`)
- **Not1MM fork**: `/mnt/nvme/open-source/not1mm` (`git@github.com:bczhc/not1mm.git`)
- **CW Keyer library**: `/home/bczhc/code/cw-keyer` (`git@github.com:bczhc/cw-keyer.git`)
- **Config file (single source of truth)**: `~/.config/hamlog.toml` (template: [hamlog/hamlog.example.toml](./hamlog/hamlog.example.toml))

## Building

```bash
# FT-710 daemon & CW TUI
cd ft710-ctl && cargo build --release

# RP2040 firmware
cd pico-interface && ./flash-pico
cd pico-xt60-controller && ./flash-pico

# qsolog AppImage -> ~/bin/qsolog.AppImage
cd qsolog && ./install
```
