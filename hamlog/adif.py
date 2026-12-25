"""Pure byte-oriented ADIF parser, canonicalizer, and encoder.

Uses a byte-accurate field reader (no regex) so multi-byte UTF-8 values,
multi-line NOTES/COMMENT fields, embedded '<'/'>' characters, and CRLF
endings never misalign field lengths.
"""

from __future__ import annotations

import time
from pathlib import Path
from typing import Iterable, Sequence

Field = tuple[bytes, bytes, bytes]  # (name, value, data_type)
Record = list[Field]

_GT = 0x3E      # '>'
_LT = 0x3C      # '<'
_COLON = 0x3A   # ':'

_NAME_OK = frozenset(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_")
_DIGITS = frozenset(b"0123456789")


def _read_field(data: bytes, start: int) -> tuple[bytes | None, bytes, bytes, int, bool]:
    """Read a single ADIF field starting at '<' (data[start]).

    Returns (name, value, typ, next_pos, truncated).
    If data[start] does not begin a valid ADIF tag, returns
    (None, b"", b"", start + 1, False) so the caller can skip one byte.
    """
    n = len(data)
    i = start + 1

    j = i
    while j < n and data[j] in _NAME_OK:
        j += 1
    name = data[i:j]
    if not name or j >= n or data[j] not in (_COLON, _GT):
        return None, b"", b"", start + 1, False
    i = j

    # Tag without length, e.g. <EOR> or <EOH>
    if data[i] == _GT:
        return name, b"", b"", i + 1, False

    i += 1  # skip ':'
    j = i
    while j < n and data[j] in _DIGITS:
        j += 1
    if j == i or j >= n or data[j] not in (_COLON, _GT):
        return None, b"", b"", start + 1, False
    length = int(data[i:j])
    i = j

    typ = b""
    if data[i] == _COLON:
        i += 1
        j = i
        while j < n and data[j] != _GT:
            if data[j] == _LT:
                return None, b"", b"", start + 1, False
            j += 1
        if j >= n:
            return None, b"", b"", start + 1, False
        typ = data[i:j]
        i = j

    val_start = i + 1
    val_end = val_start + length
    truncated = val_end > n
    if truncated:
        val_end = n
    return name, data[val_start:val_end], typ, val_end, truncated


def _find_eoh(data: bytes) -> int:
    """Return index immediately after <EOH> (case-insensitive), or -1 if absent."""
    idx = data.lower().find(b"<eoh>")
    return idx + 5 if idx >= 0 else -1


def parse_adi_bytes(data: bytes, source: str = "<memory>") -> tuple[bytes, list[Record], list[str]]:
    """Parse raw ADIF bytes into (header, records, anomalies)."""
    records: list[Record] = []
    fields: Record = []
    anomalies: list[str] = []

    def report(pos: int, msg: str) -> None:
        line = data.count(b"\n", 0, pos) + 1
        seg = data[pos : pos + 24]
        anomalies.append(f"{source} 行{line}(偏移{pos}): {msg} (上下文 {seg!r})")

    eoh_end = _find_eoh(data)
    if eoh_end < 0:
        header = b""
        pos = 0
        if data.strip():
            anomalies.append(f"{source}: 未找到 <EOH>, 整个文件按记录体解析")
    else:
        header = data[:eoh_end]
        pos = eoh_end

    while True:
        lt = data.find(b"<", pos)
        if lt < 0:
            break
        name, value, typ, pos, truncated = _read_field(data, lt)
        if name is None:
            report(lt, "无法解析的 '<' 起始字节, 已跳过该字节")
            continue
        if truncated:
            report(
                lt,
                f"字段 {name.decode(errors='replace')!r} 的值长度超出文件末尾, 已按可用字节截断",
            )
        if name.upper() == b"EOR":
            if fields:
                records.append(fields)
                fields = []
        else:
            fields.append((name, value, typ))

    if fields:
        anomalies.append(f"{source}: 文件末尾缺少 <EOR>, 最后 {len(fields)} 个字段按一条记录收尾")
        records.append(fields)

    return header, records, anomalies


def parse_adi_file(path: Path) -> tuple[bytes, list[Record], list[str]]:
    """Parse an ADIF file from disk."""
    return parse_adi_bytes(path.read_bytes(), source=str(path))


def canonical_key(fields: Sequence[Field]) -> tuple[tuple[bytes, bytes], ...]:
    """Deduplication key: case-insensitive field names + exact byte values."""
    return tuple(sorted((name.upper(), value) for name, value, _ in fields))


def field_value(fields: Sequence[Field], wanted: bytes) -> bytes:
    """Return byte value of the first matching field (case-insensitive), or b''."""
    wanted_up = wanted.upper()
    for name, value, _ in fields:
        if name.upper() == wanted_up:
            return value
    return b""


def sort_key(fields: Sequence[Field]) -> tuple[bytes, bytes]:
    """Chronological sort key (QSO_DATE, TIME_ON)."""
    return (field_value(fields, b"QSO_DATE"), field_value(fields, b"TIME_ON"))


def encode_record(fields: Sequence[Field], strip_date_type: bool = True) -> bytes:
    """Encode a record back to a single-line ADIF string terminated by <eor>\\n."""
    parts: list[bytes] = []
    for name, value, typ in fields:
        head = b"<" + name + b":" + str(len(value)).encode()
        if typ and (not strip_date_type or typ.upper() != b"D"):
            head += b":" + typ
        parts.append(head + b">" + value)
    return b" ".join(parts) + b" <eor>\n"


def make_header(program_id: str = "HAMLOG", adif_ver: str = "3.1.1") -> bytes:
    """Generate a standard ADIF header with UTC timestamp."""
    ts = time.strftime("%Y%m%d %H%M%S", time.gmtime()).encode()
    pid = program_id.encode()
    ver = adif_ver.encode()
    return (
        b"ADIF Export\n"
        + b"<adif_ver:" + str(len(ver)).encode() + b">" + ver + b"\n"
        + b"<created_timestamp:15>" + ts + b"\n"
        + b"<programid:" + str(len(pid)).encode() + b">" + pid + b"\n"
        + b"<eoh>\n"
    )


def merge_records(
    record_lists: Iterable[Iterable[Record]],
    *,
    sort: bool = True,
) -> tuple[list[Record], int, int]:
    """Deduplicate records preserving first occurrence; optionally sort by QSO time."""
    seen: set[tuple[tuple[bytes, bytes], ...]] = set()
    unique: list[Record] = []
    total = 0
    dups = 0
    for recs in record_lists:
        for fields in recs:
            total += 1
            key = canonical_key(fields)
            if key in seen:
                dups += 1
            else:
                seen.add(key)
                unique.append(list(fields))
    if sort:
        unique.sort(key=sort_key)
    return unique, total, dups


def write_adi_file(
    path: Path,
    records: Sequence[Record],
    *,
    header: bytes | None = None,
    strip_date_type: bool = True,
) -> None:
    """Write ADIF header and records atomically via a temporary sibling file."""
    hdr = header if header is not None else make_header()
    if hdr and not hdr.endswith(b"\n"):
        hdr = hdr + b"\n"
    payload = hdr + b"".join(encode_record(r, strip_date_type=strip_date_type) for r in records)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_bytes(payload)
    tmp.replace(path)


def readable_record(fields: Sequence[Field]) -> str:
    """Format a compact one-line summary for terminal display."""
    def get(name: bytes) -> str:
        return field_value(fields, name).decode("utf-8", "replace").strip()

    date = get(b"QSO_DATE")
    qtime = get(b"TIME_ON")
    call = get(b"CALL")
    mode = get(b"MODE")
    band = get(b"BAND")
    freq = get(b"FREQ")
    comment = get(b"COMMENT") or get(b"NOTES")

    stamp = ""
    if len(date) >= 8:
        stamp = f"{date[:4]}-{date[4:6]}-{date[6:8]}"
    if qtime:
        t = qtime
        if len(t) >= 4:
            t = f"{t[:2]}:{t[2:4]}" + (f":{t[4:6]}" if len(t) >= 6 else "")
        stamp = f"{stamp} {t}".strip()

    parts = [p for p in (stamp, call, mode, band, freq, comment) if p]
    return "  ".join(" ".join(p.split()) for p in parts)
