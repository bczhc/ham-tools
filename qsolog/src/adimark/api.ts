import { invoke } from "@tauri-apps/api/core";
import type { Entry } from "./types";

export function adimarkLoad(): Promise<Entry[]> {
  return invoke<Entry[]>("adimark_load");
}

export function adimarkSetPaperQsl(index: number, value: string): Promise<void> {
  return invoke<void>("adimark_set_paper_qsl", { index, value });
}

export function openUrl(url: string): Promise<void> {
  return invoke<void>("open_url", { url });
}

export function adimarkSaveCalls(calls: string[]): Promise<string> {
  return invoke<string>("adimark_save_calls", { calls });
}
