<template>
  <div class="app">
    <!-- 上半部分：日志列表 -->
    <section class="panel list-panel">
      <header class="list-header">
        <span class="title">{{ typeLabel(qsoType) }} 日志</span>
        <div class="dropdown">
          <button tabindex="-1" @click.stop="exportMenuOpen = !exportMenuOpen">导出 ADI ▾</button>
          <div v-if="exportMenuOpen" class="dropdown-menu" @click.stop>
            <button tabindex="-1" @click="doExport('current')">导出当前类型</button>
            <button tabindex="-1" @click="doExport('all')">导出全部类型</button>
          </div>
        </div>
      </header>
      <QsoList v-if="qsoType === 'general'" :qsos="qsos" @select="openEdit" @contextmenu="onGeneralContext" />
      <SatList v-else :qsos="satQsos" @select="openSatEdit" @contextmenu="onSatContext" />
    </section>

    <!-- 下半部分：记录日志 -->
    <section class="panel entry-panel">
      <div class="type-switch">
        <button
          v-for="t in QSO_TYPES"
          :key="t"
          tabindex="-1"
          :class="{ active: t === qsoType }"
          @click="switchType(t)"
        >
          {{ typeLabel(t) }}
        </button>
      </div>

      <div v-if="qsoType === 'general'" class="entry-body">
        <div class="entry-main">
          <div class="row">
            <label class="field">
              <span class="label">Date</span>
              <input
                ref="dateInput"
                class="w-date"
                :value="auto ? '' : form.date"
                :disabled="auto"
                maxlength="8"
                @input="onDateInput"
              />
            </label>
            <label class="field">
              <span class="label">Time</span>
              <input
                ref="timeInput"
                class="w-time"
                :value="auto ? '' : form.time"
                :disabled="auto"
                maxlength="4"
                @input="onTimeInput"
              />
            </label>
            <label class="check">
              <input type="checkbox" tabindex="-1" v-model="auto" @change="onAutoToggle" />
              <span>Auto</span>
            </label>
            <Clock />
          </div>

          <div class="row">
            <label class="field">
              <span class="label">Call</span>
              <input ref="callInput" class="w-call" :value="form.call" @input="onCallInput" />
            </label>
            <label class="field">
              <span class="label">RSTs</span>
              <input class="w-rst" v-model="form.rstSent" />
            </label>
            <label class="field">
              <span class="label">RSTr</span>
              <input class="w-rst" v-model="form.rstRcvd" />
            </label>
            <label class="field">
              <span class="label">Mode</span>
              <Autocomplete
                v-model="form.mode"
                :options="ADIF_MODES"
                :input-class="{ 'w-mode': true, invalid: modeInvalid }"
                :uppercase="true"
                @tab-complete="focusLinear(1)"
              />
            </label>
            <label class="field">
              <span class="label">Freq</span>
              <span class="input-group">
                <template v-if="!split">
                  <input ref="freqInput" class="w-freq" :value="form.freq" @input="onFreqInput" />
                </template>
                <template v-else>
                  <span class="unit">Rx</span>
                  <input ref="freqRxInput" class="w-freq" :value="form.freqRx" @input="onFreqRxInput" />
                  <span class="unit">Tx</span>
                  <input ref="freqInput" class="w-freq" :value="form.freq" @input="onFreqInput" />
                </template>
                <span class="unit">MHz</span>
              </span>
            </label>
            <label class="field">
              <span class="label">Band</span>
              <span class="input-group">
                <template v-if="!split">
                  <Autocomplete v-model="form.band" :options="BAND_NAMES" input-class="w-band" :uppercase="false" @tab-complete="focusLinear(1)" />
                </template>
                <template v-else>
                  <span class="unit">Rx</span>
                  <Autocomplete v-model="form.bandRx" :options="BAND_NAMES" input-class="w-band" :uppercase="false" @tab-complete="focusLinear(1)" />
                  <span class="unit">Tx</span>
                  <Autocomplete v-model="form.band" :options="BAND_NAMES" input-class="w-band" :uppercase="false" @tab-complete="focusLinear(1)" />
                </template>
              </span>
            </label>
            <label class="check">
              <input type="checkbox" tabindex="-1" :checked="split" @change="onSplitCheck" />
              <span>Split</span>
            </label>
          </div>

          <div class="info-area">
            <fieldset class="info-block">
              <legend>Contact Station</legend>
              <div class="info-row">
                <label class="field"><span class="label">QTH</span><input v-model="form.qth" /></label>
                <label class="field"><span class="label">RIG</span><input v-model="form.rig" /></label>
                <label class="field"><span class="label">ANT</span><input v-model="form.ant" /></label>
                <label class="field"><span class="label">PWR</span><input type="number" step="any" :value="form.pwr" @input="onPwrInput" /></label>
                <label class="field"><span class="label">Grid</span><input :value="form.grid" @input="onGridInput" /></label>
              </div>
            </fieldset>
            <fieldset class="info-block">
              <legend>Logging Station</legend>
              <div class="info-row">
                <label class="field"><span class="label">QTH</span><input v-model="config.myQth" /></label>
                <label class="field"><span class="label">RIG</span><input v-model="config.myRig" /></label>
                <label class="field"><span class="label">ANT</span><input v-model="config.myAnt" /></label>
                <label class="field"><span class="label">PWR</span><input type="number" step="any" :value="config.myPwr" @input="onMyPwrInput" /></label>
                <label class="field"><span class="label">My Grid</span><input :value="config.myGrid" @input="onMyGridInput" /></label>
              </div>
            </fieldset>
          </div>
        </div>

        <div class="entry-right">
          <label class="field">
            <span class="label">Comment</span>
            <input v-model="form.comment" />
          </label>
          <label class="field">
            <span class="label">Note</span>
            <textarea v-model="form.note" rows="10"></textarea>
          </label>
          <button tabindex="-1" class="submit" @click="submit">Log QSO</button>
        </div>
      </div>

      <SatelliteForm
        v-else
        ref="satForm"
        :config="config"
        @submitted="refreshList"
        @toast="showToast"
      />
    </section>

    <EditModal v-if="editing" :qso="editing" @close="closeEdit" @save="saveEdit" />
    <SatEditModal v-if="satEditing" :qso="satEditing" @close="closeSatEdit" @save="saveSatEdit" />
    <DuplicateModal v-if="dups.length" :dups="dups" @confirm="confirmDup" @cancel="cancelDup" />

    <div v-if="modeWarning" class="modal-backdrop">
      <div class="modal">
        <header class="modal-header">
          <h3>Unknown Mode</h3>
        </header>
        <p>Mode "{{ modeWarning.mode }}" is not in the ADIF MODE/SUBMODE enumeration. Save anyway?</p>
        <footer class="modal-footer">
          <button tabindex="-1" class="primary" @click="confirmModeWarning">Save anyway</button>
          <button tabindex="-1" @click="cancelModeWarning">Cancel</button>
        </footer>
      </div>
    </div>

    <!-- 列表右键菜单 -->
    <div v-if="ctxMenu" class="ctx-layer">
      <div class="ctx-overlay" @click="closeCtxMenu" @contextmenu.prevent="closeCtxMenu"></div>
      <div class="ctx-menu" :style="{ left: ctxMenu.x + 'px', top: ctxMenu.y + 'px' }">
        <button tabindex="-1" class="danger" @click="requestDelete()">Delete</button>
      </div>
    </div>

    <!-- 删除确认 -->
    <div v-if="deleteTarget" class="modal-backdrop" @click.self="deleteTarget = null">
      <div class="modal">
        <header class="modal-header">
          <h3>Delete QSO</h3>
        </header>
        <p>
          Delete <strong>{{ deleteTarget.call }}</strong>
          ({{ formatDate(deleteTarget.date) }} {{ formatTime(deleteTarget.time) }})? This cannot be undone.
        </p>
        <footer class="modal-footer">
          <button tabindex="-1" class="danger-btn" @click="confirmDelete">Delete</button>
          <button tabindex="-1" @click="deleteTarget = null">Cancel</button>
        </footer>
      </div>
    </div>

    <div v-if="toastMsg" class="toast">{{ toastMsg }}</div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from "vue";
import { QSO_TYPES, type Config, type Qso, type QsoType, type SatQso } from "./types";
import { ADIF_MODES, isValidMode } from "./modes";
import { BAND_NAMES, freqToBand } from "./bands";
import { formatDate, formatTime } from "./format";
import * as api from "./api";
import QsoList from "./components/QsoList.vue";
import EditModal from "./components/EditModal.vue";
import DuplicateModal from "./components/DuplicateModal.vue";
import Clock from "./components/Clock.vue";
import SatList from "./components/SatList.vue";
import SatEditModal from "./components/SatEditModal.vue";
import SatelliteForm from "./components/SatelliteForm.vue";
import Autocomplete from "./components/Autocomplete.vue";

const qsoType = ref<QsoType>("general");
const qsos = ref<Qso[]>([]);
const satQsos = ref<SatQso[]>([]);
const satForm = ref<InstanceType<typeof SatelliteForm> | null>(null);

const EMPTY: Qso = {
  call: "",
  date: "",
  time: "",
  rstSent: "",
  rstRcvd: "",
  mode: "",
  freq: "",
  freqRx: "",
  band: "",
  bandRx: "",
  grid: "",
  myGrid: "",
  comment: "",
  note: "",
  qth: "",
  rig: "",
  ant: "",
  pwr: "",
  myQth: "",
  myRig: "",
  myAnt: "",
  myPwr: "",
};

const form = reactive<Qso>({ ...EMPTY });

const config = reactive<Config>({
  myQth: "",
  myRig: "",
  myAnt: "",
  myPwr: "",
  satName: "",
  uplinkBand: "",
  downlinkBand: "",
  myGrid: "",
});

const auto = ref(true);
const split = ref(false);

const modeInvalid = computed(() => form.mode.trim() !== "" && !isValidMode(form.mode));

const callInput = ref<HTMLInputElement | null>(null);
const dateInput = ref<HTMLInputElement | null>(null);
const timeInput = ref<HTMLInputElement | null>(null);
const freqInput = ref<HTMLInputElement | null>(null);
const freqRxInput = ref<HTMLInputElement | null>(null);

const editing = ref<Qso | null>(null);
const satEditing = ref<SatQso | null>(null);
const dups = ref<Qso[]>([]);
const pendingQso = ref<Qso | null>(null);
const clearSnapshot = ref<Partial<Qso> | null>(null);

const toastMsg = ref("");
let toastTimer: number | undefined;

const exportMenuOpen = ref(false);

interface CtxItem {
  kind: "general" | "satellite";
  id: number;
  call: string;
  date: string;
  time: string;
}
const ctxMenu = ref<{ item: CtxItem; x: number; y: number } | null>(null);
const deleteTarget = ref<CtxItem | null>(null);
const modeWarning = ref<{ qso: Qso; mode: string } | null>(null);

function pad(n: number): string {
  return n.toString().padStart(2, "0");
}

function utcDate(): string {
  const d = new Date();
  return `${d.getUTCFullYear()}${pad(d.getUTCMonth() + 1)}${pad(d.getUTCDate())}`;
}

function utcTime(): string {
  const d = new Date();
  return `${pad(d.getUTCHours())}${pad(d.getUTCMinutes())}`;
}

function typeLabel(t: string): string {
  return t.charAt(0).toUpperCase() + t.slice(1);
}

function formatGrid(s: string): string {
  return s
    .split("")
    .map((c, i) => (i < 4 ? c.toUpperCase() : c.toLowerCase()))
    .join("");
}

function focusCall() {
  callInput.value?.focus();
}

function focusDate() {
  dateInput.value?.focus();
}

function focusableInputs(): (HTMLInputElement | HTMLTextAreaElement)[] {
  const root = document.querySelector(".entry-panel");
  if (!root) return [];
  return Array.from(
    root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>(
      "input:not([tabindex='-1']):not(:disabled), textarea"
    )
  );
}

function focusLinear(dir: 1 | -1) {
  const els = focusableInputs();
  if (els.length === 0) return;
  const active = document.activeElement as HTMLInputElement | HTMLTextAreaElement | null;
  const idx = active ? els.indexOf(active) : -1;
  const nextIdx =
    idx === -1 ? (dir === 1 ? 0 : els.length - 1) : (idx + dir + els.length) % els.length;
  els[nextIdx].focus();
}

function moveFocusSpatial(dir: "up" | "down" | "left" | "right") {
  const els = focusableInputs();
  if (els.length === 0) return;
  const active = document.activeElement as HTMLElement | null;
  const cur = active ? active.getBoundingClientRect() : null;
  if (!cur) {
    els[0].focus();
    return;
  }
  const cx = cur.left + cur.width / 2;
  const cy = cur.top + cur.height / 2;

  const horizontal = dir === "left" || dir === "right";
  let bestOverlap: { el: HTMLElement; score: number } | null = null;
  let bestFallback: { el: HTMLElement; score: number } | null = null;

  for (const el of els) {
    if (el === active) continue;
    const r = el.getBoundingClientRect();
    const ex = r.left + r.width / 2;
    const ey = r.top + r.height / 2;
    const dx = ex - cx;
    const dy = ey - cy;

    let inDir: boolean;
    switch (dir) {
      case "left":
        inDir = dx < -1;
        break;
      case "right":
        inDir = dx > 1;
        break;
      case "up":
        inDir = dy < -1;
        break;
      case "down":
        inDir = dy > 1;
        break;
      default:
        continue;
    }
    if (!inDir) continue;

    // For horizontal movement prefer fields on the same row (vertical overlap);
    // for vertical movement prefer fields in the same column (horizontal overlap).
    const overlap = horizontal
      ? r.top < cur.bottom && r.bottom > cur.top
      : r.left < cur.right && r.right > cur.left;

    const primary = horizontal ? Math.abs(dx) : Math.abs(dy);
    const secondary = horizontal ? Math.abs(dy) : Math.abs(dx);
    const score = primary + secondary * 3;

    if (overlap) {
      if (!bestOverlap || score < bestOverlap.score) bestOverlap = { el, score };
    } else {
      if (!bestFallback || score < bestFallback.score) bestFallback = { el, score };
    }
  }

  const best = bestOverlap ?? bestFallback;
  if (best) best.el.focus();
}

function onCallInput(e: Event) {
  form.call = (e.target as HTMLInputElement).value.toUpperCase();
}

function onGridInput(e: Event) {
  form.grid = formatGrid((e.target as HTMLInputElement).value);
}

function onMyGridInput(e: Event) {
  config.myGrid = formatGrid((e.target as HTMLInputElement).value);
}

function onPwrInput(e: Event) {
  form.pwr = (e.target as HTMLInputElement).value;
}

function onMyPwrInput(e: Event) {
  config.myPwr = (e.target as HTMLInputElement).value;
}

function onDateInput(e: Event) {
  form.date = (e.target as HTMLInputElement).value.replace(/\D/g, "");
}

function onTimeInput(e: Event) {
  form.time = (e.target as HTMLInputElement).value.replace(/\D/g, "");
}

function onFreqInput(e: Event) {
  const v = (e.target as HTMLInputElement).value;
  form.freq = v;
  const mhz = parseFloat(v);
  if (v.trim() && !isNaN(mhz)) {
    form.band = freqToBand(mhz) ?? "";
  }
}

function onFreqRxInput(e: Event) {
  const v = (e.target as HTMLInputElement).value;
  form.freqRx = v;
  const mhz = parseFloat(v);
  if (v.trim() && !isNaN(mhz)) {
    form.bandRx = freqToBand(mhz) ?? "";
  }
}

function onAutoToggle() {
  if (!auto.value) {
    form.date = utcDate();
    form.time = utcTime();
  }
}

function onCtrlL() {
  focusCall();
}

async function onCtrlD() {
  const active = document.activeElement;
  if (active === dateInput.value || active === timeInput.value) {
    auto.value = true;
    focusCall();
  } else {
    if (auto.value) {
      form.date = utcDate();
      form.time = utcTime();
    }
    auto.value = false;
    await nextTick();
    focusDate();
  }
}

function setSplit(on: boolean) {
  if (on === split.value) return;
  if (on) {
    if (form.freq.trim()) {
      form.freqRx = form.freq;
      form.bandRx = form.band;
      form.freq = "";
      form.band = "";
    }
  } else {
    form.freqRx = "";
    form.bandRx = "";
  }
  split.value = on;
}

function onSplitCheck(e: Event) {
  setSplit((e.target as HTMLInputElement).checked);
}

async function onCtrlS() {
  if (!split.value) {
    setSplit(true);
    await nextTick();
    freqRxInput.value?.focus();
  } else {
    setSplit(false);
    await nextTick();
    freqInput.value?.focus();
  }
}

function buildQso(): Qso {
  const q: Qso = { ...form };
  if (auto.value) {
    q.date = utcDate();
    q.time = utcTime();
  }
  if (!split.value) {
    q.freqRx = "";
    q.bandRx = "";
  }
  q.call = q.call.trim().toUpperCase();
  q.mode = q.mode.trim().toUpperCase();
  q.grid = formatGrid(q.grid.trim());
  q.myQth = config.myQth;
  q.myRig = config.myRig;
  q.myAnt = config.myAnt;
  q.myPwr = config.myPwr;
  q.myGrid = formatGrid(config.myGrid.trim());
  return q;
}

function isValidTime(t: string): boolean {
  if (!/^\d{4}$/.test(t)) return false;
  const h = parseInt(t.slice(0, 2), 10);
  const m = parseInt(t.slice(2, 4), 10);
  return h <= 23 && m <= 59;
}

function isValidDate(d: string): boolean {
  if (!/^\d{8}$/.test(d)) return false;
  const y = parseInt(d.slice(0, 4), 10);
  const m = parseInt(d.slice(4, 6), 10);
  const day = parseInt(d.slice(6, 8), 10);
  if (m < 1 || m > 12) return false;
  const dim = new Date(y, m, 0).getDate();
  return day >= 1 && day <= dim;
}

async function submit() {
  if (qsoType.value !== "general") return; // Satellite 表单尚未实现
  if (!form.call.trim()) {
    showToast("Call is required");
    focusCall();
    return;
  }
  if (!auto.value) {
    if (!isValidDate(form.date)) {
      showToast("Date must be yyyyMMdd");
      focusDate();
      return;
    }
    if (!isValidTime(form.time)) {
      showToast("Time must be HHMM");
      return;
    }
  }

  const q = buildQso();
  if (form.mode.trim() !== "" && !isValidMode(q.mode)) {
    modeWarning.value = { qso: q, mode: q.mode };
    return;
  }
  await dedupAndInsert(q);
}

async function dedupAndInsert(q: Qso) {
  const found = await api.checkDuplicate(qsoType.value, q);
  if (found.length > 0) {
    dups.value = found;
    pendingQso.value = q;
    return;
  }
  await doInsert(q);
}

async function confirmModeWarning() {
  const m = modeWarning.value;
  modeWarning.value = null;
  if (!m) return;
  await dedupAndInsert(m.qso);
}

function cancelModeWarning() {
  modeWarning.value = null;
}

async function doInsert(q: Qso) {
  await api.insertQso(qsoType.value, q);
  await api.saveConfig({ ...config });
  await refreshList();
  resetAfterSubmit();
}

function resetAfterSubmit() {
  Object.assign(form, {
    call: "",
    date: "",
    time: "",
    rstSent: "",
    rstRcvd: "",
    mode: "",
    freq: "",
    freqRx: "",
    band: "",
    bandRx: "",
    grid: "",
    comment: "",
    note: "",
    qth: "",
    rig: "",
    ant: "",
    pwr: "",
  });
  auto.value = true;
  clearSnapshot.value = null;
  focusCall();
}

function clearForm() {
  clearSnapshot.value = {
    call: form.call,
    date: form.date,
    time: form.time,
    rstSent: form.rstSent,
    rstRcvd: form.rstRcvd,
    mode: form.mode,
    freq: form.freq,
    freqRx: form.freqRx,
    band: form.band,
    bandRx: form.bandRx,
    grid: form.grid,
    comment: form.comment,
    note: form.note,
    qth: form.qth,
    rig: form.rig,
    ant: form.ant,
    pwr: form.pwr,
  };
  Object.assign(form, {
    call: "",
    date: "",
    time: "",
    rstSent: "",
    rstRcvd: "",
    mode: "",
    freq: "",
    freqRx: "",
    band: "",
    bandRx: "",
    grid: "",
    comment: "",
    note: "",
    qth: "",
    rig: "",
    ant: "",
    pwr: "",
  });
}

function undoClear() {
  if (clearSnapshot.value) {
    Object.assign(form, clearSnapshot.value);
    clearSnapshot.value = null;
  }
}

async function confirmDup() {
  const q = pendingQso.value;
  dups.value = [];
  pendingQso.value = null;
  if (q) await doInsert(q);
}

function cancelDup() {
  dups.value = [];
  pendingQso.value = null;
}

function openEdit(q: Qso) {
  editing.value = q;
}

function closeEdit() {
  editing.value = null;
}

async function saveEdit(q: Qso) {
  await api.updateQso(qsoType.value, q);
  await refreshList();
  editing.value = null;
  showToast("Saved");
}

function openSatEdit(q: SatQso) {
  satEditing.value = q;
}

function closeSatEdit() {
  satEditing.value = null;
}

async function saveSatEdit(q: SatQso) {
  await api.updateSatQso(q);
  await refreshList();
  satEditing.value = null;
  showToast("Saved");
}

async function switchType(t: QsoType) {
  qsoType.value = t;
  await refreshList();
}

async function refreshList() {
  if (qsoType.value === "satellite") {
    satQsos.value = await api.listSatQsos();
  } else {
    qsos.value = await api.listQsos(qsoType.value);
  }
}

function onGeneralContext(qso: Qso, e: MouseEvent) {
  ctxMenu.value = {
    item: { kind: "general", id: qso.id!, call: qso.call, date: qso.date, time: qso.time },
    x: e.clientX,
    y: e.clientY,
  };
}

function onSatContext(qso: SatQso, e: MouseEvent) {
  ctxMenu.value = {
    item: { kind: "satellite", id: qso.id!, call: qso.call, date: qso.date, time: qso.time },
    x: e.clientX,
    y: e.clientY,
  };
}

function closeCtxMenu() {
  ctxMenu.value = null;
}

function requestDelete() {
  const item = ctxMenu.value?.item;
  closeCtxMenu();
  if (item) deleteTarget.value = item;
}

async function confirmDelete() {
  const item = deleteTarget.value;
  deleteTarget.value = null;
  if (!item) return;
  if (item.kind === "satellite") {
    await api.deleteSatQso(item.id);
  } else {
    await api.deleteQso(qsoType.value, item.id);
  }
  await refreshList();
  showToast(`Deleted ${item.call}`);
}

async function doExport(kind: "current" | "all") {
  exportMenuOpen.value = false;
  try {
    const p = await api.exportAdi(kind === "current" ? qsoType.value : null);
    if (p) showToast(`Exported to ${p}`);
  } catch (e) {
    showToast(`Export failed: ${e}`);
  }
}

function showToast(msg: string) {
  toastMsg.value = msg;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    toastMsg.value = "";
  }, 5000);
}

function onWindowClick() {
  exportMenuOpen.value = false;
}

function onKeydown(e: KeyboardEvent) {
  if (dups.value.length > 0) {
    if (e.key === "Escape") {
      e.preventDefault();
      cancelDup();
    } else if (e.key === "Enter") {
      e.preventDefault();
      confirmDup();
    }
    return;
  }
  if (modeWarning.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      cancelModeWarning();
    } else if (e.key === "Enter") {
      e.preventDefault();
      confirmModeWarning();
    }
    return;
  }
  if (editing.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      closeEdit();
    }
    return;
  }
  if (satEditing.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      closeSatEdit();
    }
    return;
  }
  if (deleteTarget.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      deleteTarget.value = null;
    }
    return;
  }
  if (ctxMenu.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      closeCtxMenu();
    }
    return;
  }

  const key = e.key.toLowerCase();
  if (e.ctrlKey && key === "enter") {
    e.preventDefault();
    if (qsoType.value === "satellite") satForm.value?.submitSat();
    else submit();
    return;
  }
  if (e.ctrlKey && key === "l") {
    e.preventDefault();
    onCtrlL();
    return;
  }
  if (e.ctrlKey && key === "d") {
    e.preventDefault();
    onCtrlD();
    return;
  }
  if (e.ctrlKey && key === "s") {
    e.preventDefault();
    onCtrlS();
    return;
  }
  if (e.ctrlKey && key === "f") {
    e.preventDefault();
    if (split.value) {
      freqRxInput.value?.focus();
    } else {
      freqInput.value?.focus();
    }
    return;
  }
  if (
    e.altKey &&
    (key === "arrowleft" || key === "arrowright" || key === "arrowup" || key === "arrowdown")
  ) {
    e.preventDefault();
    moveFocusSpatial(key.slice(5) as "left" | "right" | "up" | "down");
    return;
  }
  if (e.ctrlKey && key === "z") {
    if (clearSnapshot.value) {
      e.preventDefault();
      undoClear();
    }
    return;
  }
  if (e.key === "Enter") {
    const t = e.target as HTMLElement | null;
    if (t && t.tagName === "TEXTAREA") return; // Note 内 Enter 换行
    if (qsoType.value === "satellite") {
      e.preventDefault();
      satForm.value?.submitSat();
      return;
    }
    e.preventDefault();
    submit();
    return;
  }
  if (e.key === "Escape") {
    e.preventDefault();
    if (qsoType.value === "satellite") satForm.value?.clearSat();
    else clearForm();
  }
}

onMounted(async () => {
  const info = await api.getConfig();
  Object.assign(config, info);
  await refreshList();
  window.addEventListener("keydown", onKeydown);
  window.addEventListener("click", onWindowClick);
  focusCall();
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
  window.removeEventListener("click", onWindowClick);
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

.app {
  display: flex;
  flex-direction: column;
  height: 100vh;
  padding: 12px;
  gap: 12px;
}

.mono {
  font-family: ui-monospace, "SF Mono", "JetBrains Mono", Menlo, Consolas, monospace;
}

.panel {
  background: #fff;
  border: 1px solid #e3e8ef;
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(16, 24, 40, 0.06);
  overflow: hidden;
}

/* 列表 */
.list-panel {
  flex: 1 1 45%;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.list-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  border-bottom: 1px solid #edf0f4;
}

.list-header .title {
  font-weight: 600;
  font-size: 15px;
}

.qso-list {
  flex: 1;
  overflow: auto;
}

.qso-list table {
  width: 100%;
  border-collapse: collapse;
}

.qso-list th,
.qso-list td {
  text-align: left;
  padding: 6px 14px;
  border-bottom: 1px solid #f1f4f8;
  white-space: nowrap;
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

.qso-list tbody tr {
  cursor: pointer;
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

/* 记录区 */
.entry-panel {
  flex: 0 0 auto;
  padding: 12px 14px 14px;
}

.type-switch {
  display: inline-flex;
  background: #eef2f7;
  border-radius: 8px;
  padding: 3px;
  margin-bottom: 12px;
}

.type-switch button {
  border: none;
  background: transparent;
  padding: 6px 18px;
  cursor: pointer;
  font-size: 13px;
  border-radius: 6px;
  color: #475569;
}

.type-switch button.active {
  background: #fff;
  color: #1d4ed8;
  font-weight: 600;
  box-shadow: 0 1px 2px rgba(16, 24, 40, 0.12);
}

.entry-body {
  display: flex;
  gap: 16px;
  align-items: flex-start;
}

.entry-main {
  flex: 1;
  min-width: 0;
}

.entry-right {
  flex: 0 0 250px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.row {
  display: flex;
  align-items: flex-end;
  gap: 12px;
  margin-bottom: 12px;
  flex-wrap: wrap;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.field .label {
  font-size: 11px;
  color: #64748b;
  letter-spacing: 0.03em;
}

.field input,
.field textarea {
  font: inherit;
  padding: 6px 9px;
  border: 1px solid #d4dae3;
  border-radius: 6px;
  background: #fff;
  color: #1f2937;
}

.field input:focus,
.field textarea:focus {
  outline: 2px solid #3b82f6;
  outline-offset: -1px;
  border-color: #3b82f6;
}

.field input.invalid {
  border-color: #dc2626;
}

.field input.invalid:focus {
  outline-color: #dc2626;
  border-color: #dc2626;
}

.ac-wrap {
  position: relative;
}

.ac-dropdown {
  position: absolute;
  top: 100%;
  left: 0;
  z-index: 70;
  min-width: 140px;
  max-height: 220px;
  overflow: auto;
  background: #fff;
  border: 1px solid #e3e8ef;
  border-radius: 6px;
  box-shadow: 0 6px 24px rgba(16, 24, 40, 0.14);
  padding: 4px;
}

.ac-dropdown button {
  display: block;
  width: 100%;
  text-align: left;
  border: none;
  background: transparent;
  padding: 6px 8px;
  border-radius: 4px;
  cursor: pointer;
  font-size: 13px;
}

.ac-dropdown button.active,
.ac-dropdown button:hover {
  background: #f0f6ff;
}

.edit-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px 12px;
  margin: 10px 0;
}

.edit-grid .field input {
  width: 100%;
}

.note-field {
  margin: 4px 0 0;
}

.note-field textarea {
  width: 100%;
}

.field input:disabled {
  background: #f1f4f8;
  color: #94a3b8;
}

.field textarea {
  resize: vertical;
  width: 100%;
}

.w-date {
  width: 116px;
}
.w-time {
  width: 66px;
}
.w-call {
  width: 128px;
}
.w-rst {
  width: 52px;
}
.w-mode {
  width: 84px;
}
.w-freq {
  width: 96px;
}
.w-band {
  width: 72px;
}
.w-grid {
  width: 96px;
}

.input-group {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.unit {
  font-size: 12px;
  color: #64748b;
  white-space: nowrap;
}

.entry-right .field input,
.entry-right .field textarea {
  width: 100%;
}

.check {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 13px;
  color: #475569;
  padding-bottom: 7px;
  cursor: pointer;
  white-space: nowrap;
}

.check input {
  cursor: pointer;
}

.clock {
  margin-left: auto;
  font-size: 30px;
  font-weight: 700;
  color: #0f172a;
  letter-spacing: 0.01em;
  padding-bottom: 4px;
}

.info-area {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.info-block {
  border: 1px solid #e3e8ef;
  border-radius: 8px;
  padding: 6px 12px 12px;
  margin: 0;
  background: #fbfcfe;
}

.info-block legend {
  font-size: 12px;
  color: #64748b;
  padding: 0 6px;
}

.info-row {
  display: flex;
  gap: 12px;
}

.info-row .field {
  flex: 1;
  min-width: 80px;
}

.info-row .field input {
  width: 100%;
}

.submit {
  padding: 11px;
  font-size: 15px;
  font-weight: 600;
  background: #2563eb;
  color: #fff;
  border: none;
  border-radius: 8px;
  cursor: pointer;
}

.submit:hover {
  background: #1d4ed8;
}

.entry-placeholder {
  padding: 40px;
  text-align: center;
  color: #94a3b8;
  font-size: 15px;
}

/* 下拉菜单 */
.dropdown {
  position: relative;
}

.dropdown-menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  min-width: 150px;
  background: #fff;
  border: 1px solid #e3e8ef;
  border-radius: 8px;
  box-shadow: 0 6px 24px rgba(16, 24, 40, 0.14);
  padding: 4px;
  z-index: 60;
}

.dropdown-menu button {
  display: block;
  width: 100%;
  text-align: left;
  border: none;
  background: transparent;
  padding: 8px 10px;
  border-radius: 6px;
  cursor: pointer;
}

.dropdown-menu button:hover {
  background: #f0f6ff;
}

/* 按钮 */
.list-header button,
.export-buttons button {
  padding: 6px 14px;
  border: 1px solid #d4dae3;
  border-radius: 6px;
  background: #fff;
  cursor: pointer;
  font-size: 13px;
}

.list-header button:hover {
  background: #f4f7fb;
}

/* 模态框 */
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
  width: min(680px, 90vw);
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

.modal h4 {
  margin: 16px 0 6px;
  font-size: 13px;
  color: #475569;
}

.detail-grid dl {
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
}

.adi {
  background: #0f172a;
  color: #cfe1ff;
  padding: 14px;
  border-radius: 8px;
  overflow: auto;
  font-size: 12px;
  white-space: pre-wrap;
  word-break: break-all;
}

.dup-list {
  margin: 8px 0;
  padding-left: 20px;
}

.dup-list li {
  margin-bottom: 4px;
}

.dup-list span {
  margin-right: 10px;
}

.dup-list .call {
  font-weight: 600;
}

.modal-footer {
  display: flex;
  gap: 10px;
  justify-content: flex-end;
  margin-top: 14px;
}

.modal-footer button {
  padding: 7px 16px;
  border: 1px solid #d4dae3;
  border-radius: 6px;
  background: #fff;
  cursor: pointer;
}

.modal-footer button.primary {
  background: #2563eb;
  color: #fff;
  border-color: #2563eb;
}

.modal-footer button.danger-btn {
  background: #dc2626;
  color: #fff;
  border-color: #dc2626;
}

/* 右键菜单 */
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
}

.ctx-menu button:hover {
  background: #f0f6ff;
}

.ctx-menu button.danger {
  color: #dc2626;
}

.ctx-menu button.danger:hover {
  background: #fef2f2;
}

/* Toast */
.toast {
  position: fixed;
  bottom: 22px;
  left: 50%;
  transform: translateX(-50%);
  background: #111827;
  color: #fff;
  padding: 10px 18px;
  border-radius: 8px;
  z-index: 200;
  font-size: 13px;
  max-width: 80vw;
  word-break: break-all;
}
</style>
