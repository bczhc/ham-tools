export interface Config {
  myOp: string;
  myQth: string;
  myRig: string;
  myAnt: string;
  myPwr: string;
  myGrid: string;
  satName: string;
  uplinkBand: string;
  downlinkBand: string;
}

export interface StationProfile {
  id: string;
  myOp: string;
  myQth: string;
  myRig: string;
  myAnt: string;
  myPwr: string;
  myGrid: string;
}

export interface Qso {
  id?: number;
  call: string;
  date: string;
  time: string;
  rstSent: string;
  rstRcvd: string;
  mode: string;
  freq: string;
  freqRx: string;
  band: string;
  bandRx: string;
  grid: string;
  myGrid: string;
  comment: string;
  note: string;
  op: string;
  qth: string;
  rig: string;
  ant: string;
  pwr: string;
  myOp: string;
  myQth: string;
  myRig: string;
  myAnt: string;
  myPwr: string;
  propMode: string;
  satName: string;
  paperQsl: string;
}

export type QsoFieldKey = Exclude<keyof Qso, "id">;

export interface ColumnOption {
  key: QsoFieldKey;
  label: string;
}

export const LAST_COLUMN_OPTIONS: ColumnOption[] = [
  { key: "comment", label: "Comment" },
  { key: "note", label: "Note" },
  { key: "op", label: "OP" },
  { key: "qth", label: "QTH" },
  { key: "rig", label: "RIG" },
  { key: "ant", label: "ANT" },
  { key: "pwr", label: "PWR" },
  { key: "grid", label: "Grid" },
  { key: "myOp", label: "My OP" },
  { key: "myQth", label: "My QTH" },
  { key: "myRig", label: "My RIG" },
  { key: "myAnt", label: "My ANT" },
  { key: "myPwr", label: "My PWR" },
  { key: "myGrid", label: "My Grid" },
  { key: "satName", label: "Sat Name" },
  { key: "propMode", label: "Prop Mode" },
  { key: "paperQsl", label: "Paper QSL" },
];
