# hamlog

Unified, zero-dependency Python 3 ADIF log management CLI for `~/Documents/业余无线电/日志`.

Replaces the scattered `update-all-log`, `merge_adi.py`, `lotw-upload-all`, `gridsquare-stats`, `wsjtx/update`, and `wsjtx/merge_adi.rb` scripts with a single shared pure-byte ADIF state-machine parser ([adif.py](./adif.py)).

## Commands

```bash
# 1. Full daily sync:
#    - Export qsolog SQLite -> qsolog.adi
#    - Backup qsolog/not1mm SQLite DBs -> .backups/
#    - Losslessly sync ~/.local/share/WSJT-X/wsjtx_log.adi -> wsjtx/current.adi
#      (auto-preserves rotated/cleared QSOs into wsjtx/archive.adi)
#    - Deduplicate & chronologically merge all .adi -> merged_all.adi
hamlog sync
hamlog sync -c          # same, plus auto-commit to the log git repo

# 2. Quick log overview (total QSOs, bands, modes, recent QSOs, git status)
hamlog status

# 3. Upload merged_all.adi (or a specific file) to LoTW grouped by MY_GRIDSQUARE
hamlog lotw
hamlog lotw path/to/file.adi -a compliant

# 4. Inspect MY_GRIDSQUARE distribution and find QSOs missing grid
hamlog grids
hamlog grids path/to/file.adi

# 5. Standalone recursive ADIF merge
hamlog merge [DIR] [OUTPUT]
```

Compatibility wrappers in `~/bin`: `update-all-log` (`hamlog sync`), `lotw-upload-all` (`hamlog lotw`), `gridsquare-stats` (`hamlog grids`).
