# hamlog

Config-driven, zero-dependency Python 3 ADIF log management CLI using a single pure-byte ADIF state-machine parser ([adif.py](./adif.py)).

## Configuration (Single Source of Truth)

All paths and defaults live in `~/.config/hamlog.toml` (override with `--config <path>` or `$HAMLOG_CONFIG`). There are no hidden hardcoded paths in code.

```bash
hamlog init-config   # create starter ~/.config/hamlog.toml from hamlog.example.toml
hamlog config        # inspect every resolved path and check existence
```

See [hamlog.example.toml](./hamlog.example.toml) for all keys.

## Commands

```bash
hamlog config           # show active config & resolved paths
hamlog sync             # export qsolog, backup configured DBs, sync WSJT-X, merge all .adi
hamlog sync -c          # same, plus auto-commit to the log git repo
hamlog status           # QSO count, mode/band breakdown, recent QSOs, git status
hamlog adimark [FILE]   # launch qsolog --adimark on configured merged_adi (or FILE)
hamlog lotw [FILE]      # split by MY_GRIDSQUARE and upload to LoTW via tqsl
hamlog grids [FILE]     # show MY_GRIDSQUARE distribution and missing-grid QSOs
hamlog merge [DIR] [OUT]# standalone recursive ADIF merge
```
