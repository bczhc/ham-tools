use serde::{Deserialize, Serialize};

/// All retained settings: the logging station's own info plus satellite quick-log
/// defaults.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub my_op: String,
    pub my_qth: String,
    pub my_rig: String,
    pub my_ant: String,
    pub my_pwr: String,
    pub my_grid: String,
    pub sat_name: String,
    pub uplink_band: String,
    pub downlink_band: String,
}

/// A single QSO record. This is the only record type (no separate satellite type).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Qso {
    pub id: Option<i64>,
    pub call: String,
    pub date: String,
    pub time: String,
    pub rst_sent: String,
    pub rst_rcvd: String,
    pub mode: String,
    pub freq: String,
    pub freq_rx: String,
    pub band: String,
    pub band_rx: String,
    pub grid: String,
    pub my_grid: String,
    pub comment: String,
    pub note: String,
    pub op: String,
    pub qth: String,
    pub rig: String,
    pub ant: String,
    pub pwr: String,
    pub my_op: String,
    pub my_qth: String,
    pub my_rig: String,
    pub my_ant: String,
    pub my_pwr: String,
    pub prop_mode: String,
    pub sat_name: String,
    pub paper_qsl: String,
}
