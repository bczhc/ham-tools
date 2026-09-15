export interface Config {
  myQth: string;
  myRig: string;
  myAnt: string;
  myPwr: string;
  satName: string;
  uplinkBand: string;
  downlinkBand: string;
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
  qth: string;
  rig: string;
  ant: string;
  pwr: string;
  myQth: string;
  myRig: string;
  myAnt: string;
  myPwr: string;
}

export interface SatQso {
  id?: number;
  call: string;
  date: string;
  time: string;
  mode: string;
  satName: string;
  uplinkBand: string;
  downlinkBand: string;
  myGrid: string;
  theirGrid: string;
  note: string;
}

export const QSO_TYPES = ["general", "satellite"] as const;
export type QsoType = (typeof QSO_TYPES)[number];
