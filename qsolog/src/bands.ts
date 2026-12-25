// ADIF Band enumeration: frequency range (MHz) -> band name (lowercase, as in
// the ADIF spec's display form).
export interface BandRange {
  lower: number;
  upper: number;
  name: string;
}

export const BANDS: BandRange[] = [
  { lower: 0.1357, upper: 0.1378, name: "2190m" },
  { lower: 0.472, upper: 0.479, name: "630m" },
  { lower: 0.501, upper: 0.504, name: "560m" },
  { lower: 1.8, upper: 2.0, name: "160m" },
  { lower: 3.5, upper: 4.0, name: "80m" },
  { lower: 5.06, upper: 5.45, name: "60m" },
  { lower: 7.0, upper: 7.3, name: "40m" },
  { lower: 10.1, upper: 10.15, name: "30m" },
  { lower: 14.0, upper: 14.35, name: "20m" },
  { lower: 18.068, upper: 18.168, name: "17m" },
  { lower: 21.0, upper: 21.45, name: "15m" },
  { lower: 24.89, upper: 24.99, name: "12m" },
  { lower: 28.0, upper: 29.7, name: "10m" },
  { lower: 40.0, upper: 45.0, name: "8m" },
  { lower: 50.0, upper: 54.0, name: "6m" },
  { lower: 54.000001, upper: 69.9, name: "5m" },
  { lower: 70.0, upper: 71.0, name: "4m" },
  { lower: 144.0, upper: 148.0, name: "2m" },
  { lower: 222.0, upper: 225.0, name: "1.25m" },
  { lower: 420.0, upper: 450.0, name: "70cm" },
  { lower: 902.0, upper: 928.0, name: "33cm" },
  { lower: 1240.0, upper: 1300.0, name: "23cm" },
  { lower: 2300.0, upper: 2450.0, name: "13cm" },
  { lower: 3300.0, upper: 3500.0, name: "9cm" },
  { lower: 5650.0, upper: 5925.0, name: "6cm" },
  { lower: 10000.0, upper: 10500.0, name: "3cm" },
  { lower: 24000.0, upper: 24250.0, name: "1.25cm" },
  { lower: 47000.0, upper: 47200.0, name: "6mm" },
  { lower: 75500.0, upper: 81000.0, name: "4mm" },
  { lower: 119980.0, upper: 123000.0, name: "2.5mm" },
  { lower: 134000.0, upper: 149000.0, name: "2mm" },
  { lower: 241000.0, upper: 250000.0, name: "1mm" },
  { lower: 300000.0, upper: 7500000.0, name: "submm" },
];

export const BAND_NAMES = BANDS.map((b) => b.name);

export function freqToBand(mhz: number): string | null {
  for (const b of BANDS) {
    if (mhz >= b.lower && mhz <= b.upper) return b.name;
  }
  return null;
}

export function isValidBand(band: string): boolean {
  return BAND_NAMES.includes(band.trim().toLowerCase());
}
