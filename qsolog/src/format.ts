// Date is stored in ADIF-native "yyyyMMdd"; format for display as "yyyy-MM-dd".
export function formatDate(d: string): string {
  if (d.length === 8) return `${d.slice(0, 4)}-${d.slice(4, 6)}-${d.slice(6, 8)}`;
  return d;
}

// Time is stored as "HHMM"; format for display as "HH:MM".
export function formatTime(t: string): string {
  return t.length === 4 ? `${t.slice(0, 2)}:${t.slice(2)}` : t;
}
