import { invoke } from "@tauri-apps/api/core";
import type { Config, Qso, StationProfile } from "./types";

export function getConfig(): Promise<Config> {
  return invoke<Config>("get_config");
}

export function saveConfig(info: Config): Promise<void> {
  return invoke<void>("save_config", { info });
}

export function listProfiles(): Promise<StationProfile[]> {
  return invoke<StationProfile[]>("list_profiles");
}

export function saveProfile(profile: StationProfile): Promise<void> {
  return invoke<void>("save_profile", { profile });
}

export function deleteProfile(id: string): Promise<void> {
  return invoke<void>("delete_profile", { id });
}

export function openUrl(url: string): Promise<void> {
  return invoke<void>("open_url", { url });
}

export function listQsos(): Promise<Qso[]> {
  return invoke<Qso[]>("list_qsos");
}

export function insertQso(qso: Qso): Promise<number> {
  return invoke<number>("insert_qso", { qso });
}

export function checkDuplicate(qso: Qso): Promise<Qso[]> {
  return invoke<Qso[]>("check_duplicate", { qso });
}

export function buildAdi(qso: Qso): Promise<string> {
  return invoke<string>("build_adi", { qso });
}

export function deleteQso(id: number): Promise<void> {
  return invoke<void>("delete_qso", { id });
}

export function updateQso(qso: Qso): Promise<void> {
  return invoke<void>("update_qso", { qso });
}

export function exportAdi(): Promise<string | null> {
  return invoke<string | null>("export_adi");
}
