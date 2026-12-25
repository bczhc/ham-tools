# radio-and-ham-tools

Personal amateur radio (BD4WMQ) station software, RP2040 hardware firmware, and log management toolkit.

## Repository Layout

| Directory | What it is |
|---|---|
| [ft710-ctl](./ft710-ctl) | Pure-Rust Yaesu FT-710 CAT + CW keying TCP daemon (`server`) and unified CW station console (`cw-tui`: PipeWire 700 Hz CW squelch, Wayland red-dot overlay, 14 sidetone styles, Pico paddle/LED/charger integration, RX JSONL event log). |
| [pico-interface](./pico-interface) | RP2040 Embassy firmware (`c0de:cafe` USB CDC): dit/dah paddle inputs (`GP2`/`GP3`), active-LOW TX/charger control (`GP4`), and active-LOW PWM afterglow CW signal LED (`GP14`). |
| [pico-xt60-controller](./pico-xt60-controller) | Minimal RP2040 Embassy firmware for XT60 charger gating (`GP1 = !GP20`). |
| [qsolog](./qsolog) | Tauri 2 + Vue 3 + SQLite daily QSO logger, plus `--adimark` mode for paper QSL card tracking over arbitrary ADIF files and `--export-adi` CLI. |
| [hamlog](./hamlog) | Unified zero-dependency Python 3 ADIF log toolkit (`sync`, `merge`, `lotw`, `grids`, `status`) with a shared pure-byte ADIF state-machine parser. |
| [archive/utility-monitoring](./archive/utility-monitoring) | Archived legacy SDR / IQ / utility-monitoring Rust & Python utilities. |
| [archive/mulan-logger](./archive/mulan-logger) | Archived Android contest logger used for 2026-10 Mulan DX CW. |

## Related Repositories (Not in This Repo)

- **WSJT-X fork + `ft8-tui`**: `/mnt/nvme/open-source/wsjtx` (`git@github.com:bczhc/wsjtx.git`) — kept together because `ft8-tui` is tightly coupled to the custom `ControlServer` NDJSON Unix socket protocol.
- **Not1MM fork**: `/mnt/nvme/open-source/not1mm` (`git@github.com:bczhc/not1mm.git`) — thin contest-logging fork talking to `ft710-ctl` `server` over TCP `127.0.0.1:6789`.
- **CW Keyer library**: `/home/bczhc/code/cw-keyer` (`git@github.com:bczhc/cw-keyer.git`) — provides `keyer-lib` used by `ft710-ctl`.
- **Personal logs & QSL print assets**: `~/Documents/业余无线电` (`印刷/` + Git-versioned `日志/`).

## Quick Commands (`~/bin`)

| Command | Action |
|---|---|
| `ft710-server` | Start FT-710 CAT + CW keying TCP daemon (`ft710-ctl` `server`) |
| `cw-tui` | Launch unified CW station TUI (`ft710-ctl` `cw-tui`) |
| `ft8-tui` | Launch FT8 TUI client for custom WSJT-X |
| `not1mm` | Launch Not1MM contest logger |
| `qsolog` | Launch daily QSO logger GUI (`qsolog --export-adi ...` for CLI) |
| `adimark` | Launch paper QSL marker GUI (defaults to `~/Documents/业余无线电/日志/merged_all.adi`) |
| `hamlog sync [-c]` | Export `qsolog`, backup SQLite DBs, losslessly sync WSJT-X, rebuild `merged_all.adi` |
| `hamlog status` | Show QSO count, mode/band breakdown, recent QSOs, and log git status |
| `hamlog lotw` | Split by `MY_GRIDSQUARE` and upload to LoTW via `tqsl` |
| `hamlog grids` | Show `MY_GRIDSQUARE` distribution and QSOs missing grid |

Compatibility shortcuts also exist in `~/bin`: `update-all-log`, `lotw-upload-all`, `gridsquare-stats`.

## Building

```bash
# FT-710 daemon & CW TUI
cd ft710-ctl && cargo build --release

# RP2040 firmware
cd pico-interface && ./flash-pico
cd pico-xt60-controller && ./flash-pico

# qsolog AppImage -> ~/bin/qsolog_0.1.0_amd64.AppImage
cd qsolog && ./install
```
