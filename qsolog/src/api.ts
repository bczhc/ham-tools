import { invoke } from "@tauri-apps/api/core";
import type { Config, Qso, SatQso } from "./types";

export function getConfig(): Promise<Config> {
  return invoke<Config>("get_config");
}

export function saveConfig(info: Config): Promise<void> {
  return invoke<void>("save_config", { info });
}

export function listQsos(qsoType: string): Promise<Qso[]> {
  return invoke<Qso[]>("list_qsos", { qsoType });
}

export function insertQso(qsoType: string, qso: Qso): Promise<number> {
  return invoke<number>("insert_qso", { qsoType, qso });
}

export function checkDuplicate(qsoType: string, qso: Qso): Promise<Qso[]> {
  return invoke<Qso[]>("check_duplicate", { qsoType, qso });
}

export function buildAdi(qso: Qso): Promise<string> {
  return invoke<string>("build_adi", { qso });
}

export function deleteQso(qsoType: string, id: number): Promise<void> {
  return invoke<void>("delete_qso", { qsoType, id });
}

export function updateQso(qsoType: string, qso: Qso): Promise<void> {
  return invoke<void>("update_qso", { qsoType, qso });
}

export function listSatQsos(): Promise<SatQso[]> {
  return invoke<SatQso[]>("list_sat_qsos");
}

export function insertSatQso(qso: SatQso): Promise<number> {
  return invoke<number>("insert_sat_qso", { qso });
}

export function updateSatQso(qso: SatQso): Promise<void> {
  return invoke<void>("update_sat_qso", { qso });
}

export function deleteSatQso(id: number): Promise<void> {
  return invoke<void>("delete_sat_qso", { id });
}

export function buildSatAdi(qso: SatQso): Promise<string> {
  return invoke<string>("build_sat_adi", { qso });
}

export function exportAdi(qsoType: string | null): Promise<string | null> {
  return invoke<string | null>("export_adi", { qsoType });
}
