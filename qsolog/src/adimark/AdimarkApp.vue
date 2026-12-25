<template>
  <div class="adimark">
    <header class="toolbar">
      <span class="title">ADIF Mark</span>
      <label class="filter">
        <span class="filter-label">Call</span>
        <input ref="filterInput" v-model="filter" />
        <button tabindex="-1" class="list-btn" :class="{ active: callList.length > 0 }" @click="openList" title="粘贴呼号列表（每行一个）">☰</button>
        <button v-if="filter || callList.length" tabindex="-1" class="clear-btn" @click="clearFilter">×</button>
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
      <button tabindex="-1" class="bulk-btn" @click="openBulk">置空为 No</button>
      <button tabindex="-1" class="bulk-btn" @click="saveCalls">导出呼号</button>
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

    <div v-if="listOpen" class="modal-backdrop" @click.self="listOpen = false">
      <div class="modal">
        <header class="modal-header">
          <h3>Filter by callsign list</h3>
          <button tabindex="-1" class="icon-btn" @click="listOpen = false">×</button>
        </header>
        <p class="hint">Paste callsigns, one per line:</p>
        <textarea v-model="listDraft" rows="10"></textarea>
        <footer class="modal-footer">
          <button tabindex="-1" class="primary" @click="applyList">Apply</button>
          <button tabindex="-1" @click="listOpen = false">Cancel</button>
        </footer>
      </div>
    </div>

    <div v-if="bulkOpen" class="modal-backdrop" @click.self="bulkOpen = false">
      <div class="modal">
        <header class="modal-header">
          <h3>确认操作</h3>
        </header>
        <p>把当前显示的 {{ bulkTargets.length }} 条 Paper QSL 为空的条目置为 No？</p>
        <footer class="modal-footer">
          <button tabindex="-1" class="primary" @click="confirmBulk">确认</button>
          <button tabindex="-1" @click="bulkOpen = false">取消</button>
        </footer>
      </div>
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

    <div v-if="toast" class="toast">{{ toast }}</div>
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
const callList = ref<string[]>([]);
const listOpen = ref(false);
const listDraft = ref("");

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
  return entries.value
    .map((entry, index) => ({ entry, index }))
    .filter((x) => {
      const call = (x.entry.fields["CALL"] ?? "").toUpperCase();
      if (callList.value.length > 0) {
        if (!callList.value.includes(call)) return false;
      } else {
        const q = filter.value.trim().toUpperCase();
        if (q && !call.includes(q)) return false;
      }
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
    callList.value = [];
    modeFilter.value = "__all__";
    paperFilter.value = "__all__";
  }
}

function openList() {
  listDraft.value = callList.value.join("\n");
  listOpen.value = true;
}

function applyList() {
  callList.value = Array.from(
    new Set(
      listDraft.value
        .split(/\s+/)
        .map((c) => c.toUpperCase())
        .filter(Boolean)
    )
  );
  filter.value = "";
  listOpen.value = false;
}

function clearFilter() {
  filter.value = "";
  callList.value = [];
}

const bulkOpen = ref(false);

const bulkTargets = computed(() => filtered.value.filter((x) => x.entry.paperQsl === ""));

function openBulk() {
  bulkOpen.value = true;
}

async function confirmBulk() {
  const targets = bulkTargets.value;
  bulkOpen.value = false;
  for (const t of targets) {
    await api.adimarkSetPaperQsl(t.index, "No");
    entries.value[t.index].paperQsl = "No";
  }
}

const toast = ref("");
let toastTimer: number | undefined;

const filteredCalls = computed(() => {
  const set = new Set<string>();
  for (const x of filtered.value) {
    const c = (x.entry.fields["CALL"] ?? "").toUpperCase();
    if (c) set.add(c);
  }
  return Array.from(set);
});

function showToast(msg: string) {
  toast.value = msg;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    toast.value = "";
  }, 4000);
}

async function saveCalls() {
  const calls = filteredCalls.value;
  if (calls.length === 0) {
    showToast("没有呼号可保存");
    return;
  }
  const path = await api.adimarkSaveCalls(calls);
  showToast(`已保存 ${calls.length} 个呼号到 ${path}`);
}

async function onPaperQsl(i: number, ev: Event) {
  const value = (ev.target as HTMLSelectElement).value;
  await api.adimarkSetPaperQsl(i, value);
  entries.value[i].paperQsl = value;
}

function onKeydown(e: KeyboardEvent) {
  if (e.ctrlKey && (e.key === "l" || e.key === "L")) {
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
  color: var(--text);
  background: var(--bg);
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
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 10px 14px;
}

.toolbar .title {
  font-weight: 600;
  font-size: 15px;
}

.toolbar .count {
  color: var(--text-muted);
  font-size: 13px;
}

.filter {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.filter-label {
  font-size: 12px;
  color: var(--text-muted);
}

.filter input {
  font: inherit;
  padding: 5px 8px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  width: 130px;
}

.clear-btn {
  border: none;
  background: transparent;
  cursor: pointer;
  color: var(--text-faint);
  font-size: 16px;
  line-height: 1;
  padding: 0 2px;
}

.clear-btn:hover {
  color: var(--danger);
}

.list-btn {
  border: none;
  background: transparent;
  cursor: pointer;
  color: var(--text-muted);
  font-size: 14px;
  line-height: 1;
  padding: 0 2px;
}

.list-btn:hover {
  color: var(--primary-hover);
}

.list-btn.active {
  color: var(--primary);
  font-weight: 700;
}

.bulk-btn {
  padding: 6px 12px;
  font: inherit;
  font-size: 13px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  cursor: pointer;
}

.bulk-btn:hover {
  background: var(--hover-2);
}

.filter input:focus {
  outline: 2px solid var(--focus);
  outline-offset: -1px;
  border-color: var(--focus);
}

.filter select {
  font: inherit;
  padding: 5px 8px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
}

.qso-list {
  flex: 1;
  overflow: auto;
  background: var(--panel);
  border: 1px solid var(--border);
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
  border-bottom: 1px solid var(--border-subtle);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.qso-list th {
  position: sticky;
  top: 0;
  background: var(--header-bg);
  font-weight: 600;
  font-size: 12px;
  color: var(--text-muted);
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.qso-list tbody tr:hover {
  background: var(--hover);
}

.qso-list td.call {
  font-weight: 600;
}

.qso-list td.comment {
  max-width: 280px;
  overflow: hidden;
  text-overflow: ellipsis;
  color: var(--text-muted);
}

.qso-list td.empty {
  text-align: center;
  color: var(--text-faint);
  padding: 24px;
}

.qso-list select {
  font: inherit;
  padding: 3px 6px;
  border: 1px solid var(--border-strong);
  border-radius: 5px;
  background: var(--panel);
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
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: var(--shadow);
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
  background: var(--hover);
}

.toast {
  position: fixed;
  bottom: 22px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--toast-bg);
  color: var(--on-primary);
  padding: 10px 18px;
  border-radius: 8px;
  z-index: 200;
  font-size: 13px;
  max-width: 80vw;
  word-break: break-all;
}

.modal-backdrop {
  position: fixed;
  inset: 0;
  background: var(--backdrop);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}

.modal {
  background: var(--panel);
  border-radius: 10px;
  padding: 18px;
  width: min(520px, 90vw);
  max-height: 90vh;
  overflow: auto;
  box-shadow: var(--shadow-lg);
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
  color: var(--text-muted);
}

.detail-grid {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 5px 16px;
  margin: 12px 0;
}

.detail-grid dt {
  color: var(--text-muted);
  font-size: 12px;
}

.detail-grid dd {
  margin: 0;
  white-space: pre-wrap;
  word-break: break-all;
}

.modal .hint {
  margin: 8px 0 4px;
  color: var(--text-muted);
  font-size: 13px;
}

.modal textarea {
  width: 100%;
  font: inherit;
  font-family: ui-monospace, "SF Mono", "JetBrains Mono", Menlo, Consolas, monospace;
  padding: 8px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  resize: vertical;
}

.modal textarea:focus {
  outline: 2px solid var(--focus);
  outline-offset: -1px;
  border-color: var(--focus);
}

.modal-footer {
  display: flex;
  gap: 10px;
  justify-content: flex-end;
  margin-top: 12px;
}

.modal-footer button {
  padding: 6px 14px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  cursor: pointer;
  font: inherit;
}

.modal-footer button.primary {
  background: var(--primary);
  color: var(--on-primary);
  border-color: var(--primary);
}
</style>
