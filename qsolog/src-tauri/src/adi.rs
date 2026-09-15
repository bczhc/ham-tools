use crate::model::{Qso, SatQso};

const ADIF_VERSION: &str = "3.1.7";
const PROGRAM_ID: &str = "qsolog";

/// Collapse line breaks to spaces for single-line fields. Non-ASCII text is
/// preserved and emitted as UTF-8 (a widely-supported extension over the
/// strict ASCII-only ADI definition).
fn sanitize_single(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\n' | '\r' => ' ',
            c => c,
        })
        .collect()
}

/// Normalize line breaks to CRLF, as required by the ADI "MultilineString"
/// type. Non-ASCII text is preserved as UTF-8.
fn sanitize_multi(s: &str) -> String {
    let normalized = s.replace("\r\n", "\n").replace('\r', "\n");
    normalized.replace('\n', "\r\n")
}

/// Emit `<TAG:LEN>value` (or `<TAG:LEN:T>value`). Empty values are skipped.
fn emit(out: &mut String, tag: &str, value: &str, type_indicator: Option<char>) {
    if value.is_empty() {
        return;
    }
    match type_indicator {
        Some(t) => out.push_str(&format!("<{}:{}:{}>{}", tag, value.len(), t, value)),
        None => out.push_str(&format!("<{}:{}>{}", tag, value.len(), value)),
    }
}

/// Map an ADIF SUBMODE value to its parent MODE. Returns `None` for values
/// that are already main MODE enumeration values.
fn submode_parent(mode: &str) -> Option<&'static str> {
    match mode {
        "8PSK1000" => Some("PSK"),
        "8PSK1000F" => Some("PSK"),
        "8PSK1200F" => Some("PSK"),
        "8PSK125" => Some("PSK"),
        "8PSK125F" => Some("PSK"),
        "8PSK125FL" => Some("PSK"),
        "8PSK250" => Some("PSK"),
        "8PSK250F" => Some("PSK"),
        "8PSK250FL" => Some("PSK"),
        "8PSK500" => Some("PSK"),
        "8PSK500F" => Some("PSK"),
        "AMTORFEC" => Some("TOR"),
        "ASCI" => Some("RTTY"),
        "C4FM" => Some("DIGITALVOICE"),
        "CHIP128" => Some("CHIP"),
        "CHIP64" => Some("CHIP"),
        "DMR" => Some("DIGITALVOICE"),
        "DOM-M" => Some("DOMINO"),
        "DOM11" => Some("DOMINO"),
        "DOM16" => Some("DOMINO"),
        "DOM22" => Some("DOMINO"),
        "DOM4" => Some("DOMINO"),
        "DOM44" => Some("DOMINO"),
        "DOM5" => Some("DOMINO"),
        "DOM8" => Some("DOMINO"),
        "DOM88" => Some("DOMINO"),
        "DOMINOEX" => Some("DOMINO"),
        "DOMINOF" => Some("DOMINO"),
        "DSTAR" => Some("DIGITALVOICE"),
        "FMHELL" => Some("HELL"),
        "FREEDATA" => Some("DYNAMIC"),
        "FREEDV" => Some("DIGITALVOICE"),
        "FSK31" => Some("PSK"),
        "FSKH105" => Some("HELL"),
        "FSKH245" => Some("HELL"),
        "FSKHELL" => Some("HELL"),
        "FSQCALL" => Some("MFSK"),
        "FST4" => Some("MFSK"),
        "FST4W" => Some("MFSK"),
        "FT2" => Some("MFSK"),
        "FT4" => Some("MFSK"),
        "GTOR" => Some("TOR"),
        "HELL80" => Some("HELL"),
        "HELLX5" => Some("HELL"),
        "HELLX9" => Some("HELL"),
        "HFSK" => Some("HELL"),
        "ISCAT-A" => Some("ISCAT"),
        "ISCAT-B" => Some("ISCAT"),
        "JS8" => Some("MFSK"),
        "JT4A" => Some("JT4"),
        "JT4B" => Some("JT4"),
        "JT4C" => Some("JT4"),
        "JT4D" => Some("JT4"),
        "JT4E" => Some("JT4"),
        "JT4F" => Some("JT4"),
        "JT4G" => Some("JT4"),
        "JT65A" => Some("JT65"),
        "JT65B" => Some("JT65"),
        "JT65B2" => Some("JT65"),
        "JT65C" => Some("JT65"),
        "JT65C2" => Some("JT65"),
        "JT9-1" => Some("JT9"),
        "JT9-10" => Some("JT9"),
        "JT9-2" => Some("JT9"),
        "JT9-30" => Some("JT9"),
        "JT9-5" => Some("JT9"),
        "JT9A" => Some("JT9"),
        "JT9B" => Some("JT9"),
        "JT9C" => Some("JT9"),
        "JT9D" => Some("JT9"),
        "JT9E" => Some("JT9"),
        "JT9E FAST" => Some("JT9"),
        "JT9F" => Some("JT9"),
        "JT9F FAST" => Some("JT9"),
        "JT9G" => Some("JT9"),
        "JT9G FAST" => Some("JT9"),
        "JT9H" => Some("JT9"),
        "JT9H FAST" => Some("JT9"),
        "JTMS" => Some("MFSK"),
        "LSB" => Some("SSB"),
        "M17" => Some("DIGITALVOICE"),
        "MFSK11" => Some("MFSK"),
        "MFSK128" => Some("MFSK"),
        "MFSK128L" => Some("MFSK"),
        "MFSK16" => Some("MFSK"),
        "MFSK22" => Some("MFSK"),
        "MFSK31" => Some("MFSK"),
        "MFSK32" => Some("MFSK"),
        "MFSK4" => Some("MFSK"),
        "MFSK64" => Some("MFSK"),
        "MFSK64L" => Some("MFSK"),
        "MFSK8" => Some("MFSK"),
        "NAVTEX" => Some("TOR"),
        "OLIVIA 16/1000" => Some("OLIVIA"),
        "OLIVIA 16/500" => Some("OLIVIA"),
        "OLIVIA 32/1000" => Some("OLIVIA"),
        "OLIVIA 4/125" => Some("OLIVIA"),
        "OLIVIA 4/250" => Some("OLIVIA"),
        "OLIVIA 8/250" => Some("OLIVIA"),
        "OLIVIA 8/500" => Some("OLIVIA"),
        "OPERA-BEACON" => Some("OPERA"),
        "OPERA-QSO" => Some("OPERA"),
        "PAC2" => Some("PAC"),
        "PAC3" => Some("PAC"),
        "PAC4" => Some("PAC"),
        "PAX2" => Some("PAX"),
        "PCW" => Some("CW"),
        "PSK10" => Some("PSK"),
        "PSK1000" => Some("PSK"),
        "PSK1000C2" => Some("PSK"),
        "PSK1000R" => Some("PSK"),
        "PSK1000RC2" => Some("PSK"),
        "PSK125" => Some("PSK"),
        "PSK125C12" => Some("PSK"),
        "PSK125R" => Some("PSK"),
        "PSK125RC10" => Some("PSK"),
        "PSK125RC12" => Some("PSK"),
        "PSK125RC16" => Some("PSK"),
        "PSK125RC4" => Some("PSK"),
        "PSK125RC5" => Some("PSK"),
        "PSK250" => Some("PSK"),
        "PSK250C6" => Some("PSK"),
        "PSK250R" => Some("PSK"),
        "PSK250RC2" => Some("PSK"),
        "PSK250RC3" => Some("PSK"),
        "PSK250RC5" => Some("PSK"),
        "PSK250RC6" => Some("PSK"),
        "PSK250RC7" => Some("PSK"),
        "PSK31" => Some("PSK"),
        "PSK500" => Some("PSK"),
        "PSK500C2" => Some("PSK"),
        "PSK500C4" => Some("PSK"),
        "PSK500R" => Some("PSK"),
        "PSK500RC2" => Some("PSK"),
        "PSK500RC3" => Some("PSK"),
        "PSK500RC4" => Some("PSK"),
        "PSK63" => Some("PSK"),
        "PSK63F" => Some("PSK"),
        "PSK63RC10" => Some("PSK"),
        "PSK63RC20" => Some("PSK"),
        "PSK63RC32" => Some("PSK"),
        "PSK63RC4" => Some("PSK"),
        "PSK63RC5" => Some("PSK"),
        "PSK800C2" => Some("PSK"),
        "PSK800RC2" => Some("PSK"),
        "PSKAM10" => Some("PSK"),
        "PSKAM31" => Some("PSK"),
        "PSKAM50" => Some("PSK"),
        "PSKFEC31" => Some("PSK"),
        "PSKHELL" => Some("HELL"),
        "Q65" => Some("MFSK"),
        "QPSK125" => Some("PSK"),
        "QPSK250" => Some("PSK"),
        "QPSK31" => Some("PSK"),
        "QPSK500" => Some("PSK"),
        "QPSK63" => Some("PSK"),
        "QRA64A" => Some("QRA64"),
        "QRA64B" => Some("QRA64"),
        "QRA64C" => Some("QRA64"),
        "QRA64D" => Some("QRA64"),
        "QRA64E" => Some("QRA64"),
        "RIBBIT_PIX" => Some("OFDM"),
        "RIBBIT_SMS" => Some("OFDM"),
        "ROS-EME" => Some("ROS"),
        "ROS-HF" => Some("ROS"),
        "ROS-MF" => Some("ROS"),
        "SCAMP_FAST" => Some("FSK"),
        "SCAMP_OO" => Some("MTONE"),
        "SCAMP_OO_SLW" => Some("MTONE"),
        "SCAMP_SLOW" => Some("FSK"),
        "SCAMP_VSLOW" => Some("FSK"),
        "SIM31" => Some("PSK"),
        "SITORB" => Some("TOR"),
        "SLOWHELL" => Some("HELL"),
        "THOR-M" => Some("THOR"),
        "THOR100" => Some("THOR"),
        "THOR11" => Some("THOR"),
        "THOR16" => Some("THOR"),
        "THOR22" => Some("THOR"),
        "THOR25X4" => Some("THOR"),
        "THOR4" => Some("THOR"),
        "THOR5" => Some("THOR"),
        "THOR50X1" => Some("THOR"),
        "THOR50X2" => Some("THOR"),
        "THOR8" => Some("THOR"),
        "THRBX" => Some("THRB"),
        "THRBX1" => Some("THRB"),
        "THRBX2" => Some("THRB"),
        "THRBX4" => Some("THRB"),
        "THROB1" => Some("THRB"),
        "THROB2" => Some("THRB"),
        "THROB4" => Some("THRB"),
        "USB" => Some("SSB"),
        "VARA FM 1200" => Some("DYNAMIC"),
        "VARA FM 9600" => Some("DYNAMIC"),
        "VARA HF" => Some("DYNAMIC"),
        "VARA SATELLITE" => Some("DYNAMIC"),
        _ => None,
    }
}

pub fn header() -> String {
    let mut s = String::new();
    s.push_str("Generated by qsolog\n");
    s.push_str(&format!("<ADIF_VER:{}>{}\n", ADIF_VERSION.len(), ADIF_VERSION));
    s.push_str(&format!("<PROGRAMID:{}>{}\n", PROGRAM_ID.len(), PROGRAM_ID));
    s.push_str("<EOH>\n");
    s
}

/// Render a single QSO as an ADI data-specifier sequence (no header, no EOR).
fn qso_record(q: &Qso) -> String {
    let mut s = String::new();
    emit(&mut s, "CALL", &sanitize_single(&q.call).to_uppercase(), None);
    let date = q.date.replace('-', "");
    if !date.is_empty() {
        emit(&mut s, "QSO_DATE", &date, None);
    }
    emit(&mut s, "TIME_ON", &sanitize_single(&q.time), None);
    emit(&mut s, "RST_SENT", &sanitize_single(&q.rst_sent), None);
    emit(&mut s, "RST_RCVD", &sanitize_single(&q.rst_rcvd), None);
    let mode_upper = sanitize_single(&q.mode).trim().to_uppercase();
    match submode_parent(&mode_upper) {
        Some(parent) => {
            emit(&mut s, "MODE", parent, None);
            emit(&mut s, "SUBMODE", &mode_upper, None);
        }
        None => emit(&mut s, "MODE", &mode_upper, None),
    }
    emit(&mut s, "FREQ", &sanitize_single(&q.freq), None);
    emit(&mut s, "FREQ_RX", &sanitize_single(&q.freq_rx), None);
    emit(&mut s, "BAND", &sanitize_single(&q.band), None);
    emit(&mut s, "BAND_RX", &sanitize_single(&q.band_rx), None);
    emit(&mut s, "GRIDSQUARE", &sanitize_single(&q.grid).to_uppercase(), None);
    emit(
        &mut s,
        "MY_GRIDSQUARE",
        &sanitize_single(&q.my_grid).to_uppercase(),
        None,
    );
    emit(&mut s, "COMMENT", &sanitize_single(&q.comment), None);
    emit(&mut s, "NOTES", &sanitize_multi(&q.note), None);
    emit(&mut s, "QTH", &sanitize_single(&q.qth), None);
    emit(&mut s, "RIG", &sanitize_multi(&q.rig), None);
    emit(&mut s, "APP_QSOLOG_ANT", &sanitize_single(&q.ant), Some('S'));
    emit(&mut s, "RX_PWR", &sanitize_single(&q.pwr), None);
    emit(&mut s, "APP_QSOLOG_MY_QTH", &sanitize_single(&q.my_qth), Some('S'));
    emit(&mut s, "MY_RIG", &sanitize_multi(&q.my_rig), None);
    emit(&mut s, "MY_ANTENNA", &sanitize_single(&q.my_ant), None);
    emit(&mut s, "TX_PWR", &sanitize_single(&q.my_pwr), None);
    s
}

/// Render a single QSO as an ADI record (no header, no EOR) — used for the
/// detail-view preview.
pub fn record(q: &Qso) -> String {
    qso_record(q)
}

/// Build a complete ADI document for the given QSOs (header + records).
pub fn export(qsos: &[Qso]) -> String {
    let mut s = header();
    for q in qsos {
        s.push_str(&qso_record(q));
        s.push_str("<EOR>\n");
    }
    s
}

/// Render a single satellite QSO as an ADI record (no header, no EOR).
pub fn sat_record(q: &SatQso) -> String {
    let mut s = String::new();
    emit(&mut s, "CALL", &sanitize_single(&q.call).to_uppercase(), None);
    let date = q.date.replace('-', "");
    if !date.is_empty() {
        emit(&mut s, "QSO_DATE", &date, None);
    }
    emit(&mut s, "TIME_ON", &sanitize_single(&q.time), None);
    let mode_upper = sanitize_single(&q.mode).trim().to_uppercase();
    match submode_parent(&mode_upper) {
        Some(parent) => {
            emit(&mut s, "MODE", parent, None);
            emit(&mut s, "SUBMODE", &mode_upper, None);
        }
        None => emit(&mut s, "MODE", &mode_upper, None),
    }
    emit(
        &mut s,
        "SAT_NAME",
        &sanitize_single(&q.sat_name).to_uppercase(),
        None,
    );
    emit(&mut s, "BAND", &sanitize_single(&q.uplink_band), None);
    emit(&mut s, "BAND_RX", &sanitize_single(&q.downlink_band), None);
    emit(
        &mut s,
        "MY_GRIDSQUARE",
        &sanitize_single(&q.my_grid).to_uppercase(),
        None,
    );
    emit(
        &mut s,
        "GRIDSQUARE",
        &sanitize_single(&q.their_grid).to_uppercase(),
        None,
    );
    emit(&mut s, "PROP_MODE", "SAT", None);
    emit(&mut s, "NOTES", &sanitize_multi(&q.note), None);
    s
}

/// Build a complete ADI document for the given satellite QSOs.
pub fn export_sat(qsos: &[SatQso]) -> String {
    let mut s = header();
    for q in qsos {
        s.push_str(&sat_record(q));
        s.push_str("<EOR>\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Qso {
        Qso {
            call: "w1aw".into(),
            date: "2026-09-08".into(),
            time: "1930".into(),
            rst_sent: "599".into(),
            rst_rcvd: "599".into(),
            mode: "ft8".into(),
            freq: "14.074".into(),
            grid: "fn42".into(),
            comment: "hi".into(),
            note: "line1\nline2".into(),
            qth: "Boston".into(),
            rig: "K3".into(),
            ant: "yagi".into(),
            pwr: "100".into(),
            my_qth: "MyCity".into(),
            my_rig: "IC-7300".into(),
            my_ant: "dipole".into(),
            my_pwr: "50".into(),
            ..Default::default()
        }
    }

    #[test]
    fn adi_record_shape() {
        let out = export(&[sample()]);
        assert!(out.starts_with("Generated by qsolog\n"));
        assert!(out.contains("<ADIF_VER:5>3.1.7"));
        assert!(out.contains("<PROGRAMID:6>qsolog"));
        assert!(out.contains("<EOH>"));
        assert!(out.contains("<CALL:4>W1AW"));
        assert!(out.contains("<QSO_DATE:8>20260908"));
        assert!(out.contains("<TIME_ON:4>1930"));
        assert!(out.contains("<GRIDSQUARE:4>FN42"));
        assert!(out.contains("<NOTES:12>line1\r\nline2"));
        assert!(out.contains("<APP_QSOLOG_ANT:4:S>yagi"));
        assert!(out.contains("<APP_QSOLOG_MY_QTH:6:S>MyCity"));
        assert!(out.contains("<RX_PWR:3>100"));
        assert!(out.contains("<TX_PWR:2>50"));
        assert!(out.contains("<MY_ANTENNA:6>dipole"));
        assert!(out.ends_with("<EOR>\n"));
    }

    #[test]
    fn preserves_non_ascii() {
        let q = Qso {
            comment: "你好".into(),
            ..Default::default()
        };
        let out = export(&[q]);
        assert!(out.contains("<COMMENT:6>你好"));
    }

    #[test]
    fn submode_split() {
        let q = Qso {
            mode: "usb".into(),
            ..Default::default()
        };
        let out = export(&[q]);
        assert!(out.contains("<MODE:3>SSB"));
        assert!(out.contains("<SUBMODE:3>USB"));
    }

    #[test]
    fn general_record_has_band() {
        let q = Qso {
            freq: "14.074".into(),
            band: "20m".into(),
            ..Default::default()
        };
        let out = export(&[q]);
        assert!(out.contains("<FREQ:6>14.074"));
        assert!(out.contains("<BAND:3>20m"));
    }
}
