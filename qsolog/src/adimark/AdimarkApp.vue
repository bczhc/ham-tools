<template>
  <div class="adimark">
    <header class="toolbar">
      <span class="title">ADIF Mark</span>
      <label class="filter">
        <span class="filter-label">Call</span>
        <input ref="filterInput" v-model="filter" />
        <button v-if="filter" tabindex="-1" class="clear-btn" @click="filter = ''">×</button>
      </label>
      <label class="filter">
        <span class="filter-label">Mode</span>
        <select v-model="modeFilter">
          <option value="__all__">全部</option>
          <option v-for="m in distinctModes" :key="m" :value="m">{{ m }}</option>
        </select>
      </label>
      <label class="filter">
        <span class="filter-label">Paper QSL</span>
        <select v-model="paperFilter">
          <option value="__all__">全部</option>
          <option value="">空</option>
          <option value="Yes">Yes</option>
          <option value="No">No</option>
          <option value="Queued">Queued</option>
        </select>
      </label>
      <span class="count">{{ filtered.length }} / {{ entries.length }}</span>
    </header>

    <div class="qso-list">
      <table>
        <thead>
          <tr>
            <th>Date</th>
            <th>Time</th>
            <th>Call</th>
            <th>N</th>
            <th>RSTs</th>
            <th>RSTr</th>
            <th>Freq</th>
            <th>Mode</th>
            <th>My PWR</th>
            <th>Comment</th>
            <th>Paper QSL</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="x in filtered"
            :key="x.index"
            @click="detail = x.entry"
            @contextmenu.prevent="openCtx(x.entry, $event)"
          >
            <td class="mono">{{ fmtDate(x.entry.fields["QSO_DATE"]) }}</td>
            <td class="mono">{{ fmtTime(x.entry.fields["TIME_ON"]) }}</td>
            <td class="call">{{ x.entry.fields["CALL"] }}</td>
            <td class="mono">{{ callCounts.get((x.entry.fields["CALL"] ?? "").toUpperCase()) ?? 1 }}</td>
            <td class="mono">{{ x.entry.fields["RST_SENT"] }}</td>
            <td class="mono">{{ x.entry.fields["RST_RCVD"] }}</td>
            <td class="mono">{{ freqDisplay(x.entry) }}</td>
            <td>{{ x.entry.fields["MODE"] }}</td>
            <td class="mono">{{ x.entry.fields["TX_PWR"] }}</td>
            <td class="comment">{{ x.entry.fields["COMMENT"] }}</td>
            <td>
              <select :value="x.entry.paperQsl" @change="onPaperQsl(x.index, $event)">
                <option value=""></option>
                <option value="Yes">Yes</option>
                <option value="No">No</option>
                <option value="Queued">Queued</option>
              </select>
            </td>
          </tr>
          <tr v-if="entries.length === 0">
            <td colspan="11" class="empty">No entries</td>
          </tr>
          <tr v-else-if="filtered.length === 0">
            <td colspan="11" class="empty">No matching callsign</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="detail" class="modal-backdrop" @click.self="detail = null">
      <div class="modal">
        <header class="modal-header">
          <h3>{{ detail.fields["CALL"] }}</h3>
          <button tabindex="-1" class="icon-btn" @click="detail = null">×</button>
        </header>
        <dl class="detail-grid">
          <template v-for="[k, v] in detailFields" :key="k">
            <dt>{{ k }}</dt>
            <dd>{{ v }}</dd>
          </template>
        </dl>
      </div>
    </div>

    <div v-if="ctx" class="ctx-layer">
      <div class="ctx-overlay" @click="ctx = null" @contextmenu.prevent="ctx = null"></div>
      <div class="ctx-menu" :style="{ left: ctx.x + 'px', top: ctx.y + 'px' }">
        <button tabindex="-1" @click="filterByCall()">按呼号筛选</button>
        <button tabindex="-1" @click="openQrz()">QRZ.com</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import type { Entry } from "./types";
import * as api from "./api";

const entries = ref<Entry[]>([]);
const filter = ref("");
const filterInput = ref<HTMLInputElement | null>(null);
const ctx = ref<{ call: string; x: number; y: number } | null>(null);
const detail = ref<Entry | null>(null);
const modeFilter = ref("__all__");
const paperFilter = ref("__all__");

const distinctModes = computed(() => {
  const set = new Set<string>();
  for (const e of entries.value) {
    const m = e.fields["MODE"];
    if (m) set.add(m);
  }
  return Array.from(set).sort();
});

const callCounts = computed(() => {
  const map = new Map<string, number>();
  for (const e of entries.value) {
    const c = (e.fields["CALL"] ?? "").toUpperCase();
    if (c) map.set(c, (map.get(c) ?? 0) + 1);
  }
  return map;
});

const filtered = computed<{ entry: Entry; index: number }[]>(() => {
  const q = filter.value.trim().toUpperCase();
  return entries.value
    .map((entry, index) => ({ entry, index }))
    .filter((x) => {
      if (q && !(x.entry.fields["CALL"] ?? "").toUpperCase().includes(q)) return false;
      if (modeFilter.value !== "__all__" && (x.entry.fields["MODE"] ?? "") !== modeFilter.value) {
        return false;
      }
      if (paperFilter.value !== "__all__" && x.entry.paperQsl !== paperFilter.value) {
        return false;
      }
      return true;
    });
});

const detailFields = computed<[string, string][]>(() => {
  if (!detail.value) return [];
  const pairs: [string, string][] = Object.entries(detail.value.fields).sort((a, b) =>
    a[0].localeCompare(b[0])
  );
  if (detail.value.paperQsl) {
    pairs.push(["Paper QSL", detail.value.paperQsl]);
  }
  return pairs;
});

function fmtDate(d?: string): string {
  if (!d || d.length !== 8) return d ?? "";
  return `${d.slice(0, 4)}-${d.slice(4, 6)}-${d.slice(6, 8)}`;
}

function fmtTime(t?: string): string {
  if (!t) return "";
  if (t.length === 4) return `${t.slice(0, 2)}:${t.slice(2)}`;
  if (t.length === 6) return `${t.slice(0, 2)}:${t.slice(2, 4)}:${t.slice(4)}`;
  return t;
}

function freqDisplay(e: Entry): string {
  const f = e.fields;
  if (f["FREQ_RX"]) {
    return `${f["FREQ"]} MHz ↑ / ${f["FREQ_RX"]} MHz ↓`;
  }
  if (f["FREQ"]) return `${f["FREQ"]} MHz`;
  if (f["BAND_RX"]) {
    return `${f["BAND"]} ↑ / ${f["BAND_RX"]} ↓`;
  }
  if (f["BAND"]) return f["BAND"];
  return "";
}

function openCtx(e: Entry, ev: MouseEvent) {
  ctx.value = { call: e.fields["CALL"] ?? "", x: ev.clientX, y: ev.clientY };
}

function openQrz() {
  const call = ctx.value?.call;
  ctx.value = null;
  if (call) api.openUrl(`https://www.qrz.com/db/${call}`);
}

function filterByCall() {
  const call = ctx.value?.call;
  ctx.value = null;
  if (call) {
    filter.value = call;
    modeFilter.value = "__all__";
    paperFilter.value = "__all__";
  }
}

async function onPaperQsl(i: number, ev: Event) {
  const value = (ev.target as HTMLSelectElement).value;
  await api.adimarkSetPaperQsl(i, value);
  entries.value[i].paperQsl = value;
}

function onKeydown(e: KeyboardEvent) {
  if (e.ctrlKey && (e.key === "f" || e.key === "F")) {
    e.preventDefault();
    filterInput.value?.focus();
  }
}

onMounted(async () => {
  entries.value = await api.adimarkLoad();
  window.addEventListener("keydown", onKeydown);
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
});
</script>

<style>
:root {
  color-scheme: light;
}

* {
  box-sizing: border-box;
}

html,
body,
#app {
  margin: 0;
  height: 100%;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", "Helvetica Neue", sans-serif;
  font-size: 14px;
  color: #1f2937;
  background: #e9edf3;
}

.adimark {
  display: flex;
  flex-direction: column;
  height: 100vh;
  padding: 12px;
  gap: 12px;
}

.mono {
  font-family: ui-monospace, "SF Mono", "JetBrains Mono", Menlo, Consolas, monospace;
}

.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  background: #fff;
  border: 1px solid #e3e8ef;
  border-radius: 10px;
  padding: 10px 14px;
}

.toolbar .title {
  font-weight: 600;
  font-size: 15px;
}

.toolbar .count {
  color: #64748b;
  font-size: 13px;
}

.filter {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.filter-label {
  font-size: 12px;
  color: #64748b;
}

.filter input {
  font: inherit;
  padding: 5px 8px;
  border: 1px solid #d4dae3;
  border-radius: 6px;
  background: #fff;
  width: 130px;
}

.clear-btn {
  border: none;
  background: transparent;
  cursor: pointer;
  color: #94a3b8;
  font-size: 16px;
  line-height: 1;
  padding: 0 2px;
}

.clear-btn:hover {
  color: #dc2626;
}

.filter input:focus {
  outline: 2px solid #3b82f6;
  outline-offset: -1px;
  border-color: #3b82f6;
}

.filter select {
  font: inherit;
  padding: 5px 8px;
  border: 1px solid #d4dae3;
  border-radius: 6px;
  background: #fff;
}

.qso-list {
  flex: 1;
  overflow: auto;
  background: #fff;
  border: 1px solid #e3e8ef;
  border-radius: 10px;
}

.qso-list table {
  width: 100%;
  border-collapse: collapse;
  table-layout: fixed;
}

.qso-list th,
.qso-list td {
  text-align: left;
  padding: 6px 10px;
  border-bottom: 1px solid #f1f4f8;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.qso-list th {
  position: sticky;
  top: 0;
  background: #f8fafc;
  font-weight: 600;
  font-size: 12px;
  color: #64748b;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.qso-list tbody tr:hover {
  background: #f0f6ff;
}

.qso-list td.call {
  font-weight: 600;
}

.qso-list td.comment {
  max-width: 280px;
  overflow: hidden;
  text-overflow: ellipsis;
  color: #64748b;
}

.qso-list td.empty {
  text-align: center;
  color: #94a3b8;
  padding: 24px;
}

.qso-list select {
  font: inherit;
  padding: 3px 6px;
  border: 1px solid #d4dae3;
  border-radius: 5px;
  background: #fff;
  width: 100%;
}

.ctx-layer {
  position: fixed;
  inset: 0;
  z-index: 80;
}

.ctx-overlay {
  position: absolute;
  inset: 0;
}

.ctx-menu {
  position: absolute;
  min-width: 120px;
  background: #fff;
  border: 1px solid #e3e8ef;
  border-radius: 8px;
  box-shadow: 0 6px 24px rgba(16, 24, 40, 0.16);
  padding: 4px;
}

.ctx-menu button {
  display: block;
  width: 100%;
  text-align: left;
  border: none;
  background: transparent;
  padding: 8px 10px;
  border-radius: 6px;
  cursor: pointer;
  font-size: 13px;
}

.ctx-menu button:hover {
  background: #f0f6ff;
}

.modal-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(15, 23, 42, 0.45);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}

.modal {
  background: #fff;
  border-radius: 10px;
  padding: 18px;
  width: min(520px, 90vw);
  max-height: 90vh;
  overflow: auto;
  box-shadow: 0 20px 60px rgba(16, 24, 40, 0.3);
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.modal-header h3 {
  margin: 0;
  font-size: 16px;
}

.icon-btn {
  border: none;
  background: transparent;
  font-size: 24px;
  line-height: 1;
  cursor: pointer;
  color: #64748b;
}

.detail-grid {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 5px 16px;
  margin: 12px 0;
}

.detail-grid dt {
  color: #64748b;
  font-size: 12px;
}

.detail-grid dd {
  margin: 0;
  white-space: pre-wrap;
  word-break: break-all;
}
</style>
