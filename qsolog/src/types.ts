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
}
