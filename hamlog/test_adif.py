"""Unit tests for hamlog ADIF parser and lossless WSJT-X sync."""

from __future__ import annotations

import importlib.machinery
import importlib.util
import tempfile
import unittest
from pathlib import Path

import adif

_HAMLOG_PATH = Path(__file__).resolve().parent / "hamlog"
_loader = importlib.machinery.SourceFileLoader("hamlog_cli", str(_HAMLOG_PATH))
_spec = importlib.util.spec_from_loader("hamlog_cli", _loader)
assert _spec is not None
hamlog_cli = importlib.util.module_from_spec(_spec)
_loader.exec_module(hamlog_cli)


class AdifTests(unittest.TestCase):
    def test_utf8_and_embedded_angle_brackets(self) -> None:
        note = "中文备注 <not-a-tag>\n第二行".encode("utf-8")
        raw = (
            b"Header text\n<eoh>\n"
            b"<CALL:6>BD4WMQ <QSO_DATE:8:d>20261225 <TIME_ON:6>070000 "
            + f"<NOTES:{len(note)}>".encode()
            + note
            + b" <APP_TEST:3:S>abc <eor>\n"
        )
        header, recs, anoms = adif.parse_adi_bytes(raw)
        self.assertIn(b"<eoh>", header)
        self.assertEqual(anoms, [])
        self.assertEqual(len(recs), 1)
        self.assertEqual(adif.field_value(recs[0], b"notes"), note)
        encoded = adif.encode_record(recs[0], strip_date_type=True)
        self.assertIn(b"<QSO_DATE:8>20261225", encoded)
        self.assertIn(b"<APP_TEST:3:S>abc", encoded)

    def test_dedup_and_chronological_sort(self) -> None:
        r1 = [(b"CALL", b"JA1XYZ", b""), (b"QSO_DATE", b"20261202", b""), (b"TIME_ON", b"100000", b"")]
        r2 = [(b"call", b"JA1XYZ", b""), (b"qso_date", b"20261202", b""), (b"time_on", b"100000", b"")]
        r3 = [(b"CALL", b"BG4ABC", b""), (b"QSO_DATE", b"20261201", b""), (b"TIME_ON", b"080000", b"")]
        merged, total, dups = adif.merge_records([[r1, r2], [r3]])
        self.assertEqual(total, 3)
        self.assertEqual(dups, 1)
        self.assertEqual(len(merged), 2)
        self.assertEqual(adif.field_value(merged[0], b"CALL"), b"BG4ABC")
        self.assertEqual(adif.field_value(merged[1], b"CALL"), b"JA1XYZ")

    def test_lossless_wsjtx_rotation(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            live = root / "wsjtx_log.adi"
            wsjtx_dir = root / "wsjtx"

            rec_old = b"<eoh>\n<call:6>JA1OLD <qso_date:8>20261201 <time_on:6>010000 <eor>\n"
            rec_new = b"<eoh>\n<call:6>JA1NEW <qso_date:8>20261202 <time_on:6>020000 <eor>\n"

            # First sync with old record
            live.write_bytes(rec_old)
            n1, arch1 = hamlog_cli.sync_wsjtx_lossless(live, wsjtx_dir)
            self.assertEqual((n1, arch1), (1, 0))

            # Simulate user clearing WSJT-X log and logging a new QSO
            live.write_bytes(rec_new)
            n2, arch2 = hamlog_cli.sync_wsjtx_lossless(live, wsjtx_dir)
            self.assertEqual((n2, arch2), (1, 1))

            # Verify old QSO was preserved in archive.adi and new is in current.adi
            _, arch_recs, _ = adif.parse_adi_file(wsjtx_dir / "archive.adi")
            _, curr_recs, _ = adif.parse_adi_file(wsjtx_dir / "current.adi")
            self.assertEqual(adif.field_value(arch_recs[0], b"CALL"), b"JA1OLD")
            self.assertEqual(adif.field_value(curr_recs[0], b"CALL"), b"JA1NEW")


if __name__ == "__main__":
    unittest.main()
