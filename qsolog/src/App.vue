<template>
  <div class="app">
    <!-- 上半部分：日志列表 -->
    <section class="panel list-panel">
      <header class="list-header">
        <span class="title">QSO Log</span>
        <button tabindex="-1" class="export-btn" @click="doExport">导出 ADI</button>
      </header>
      <QsoList :qsos="filteredQsos" :last-column="lastColumn" @select="openEdit" @contextmenu="onListContext" @configure-column="onConfigureColumn" />
    </section>

    <!-- 下半部分：记录日志 -->
    <section class="panel entry-panel">
      <div class="entry-body">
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
            <div class="dropdown">
              <button tabindex="-1" @click.stop="quickLogMenuOpen = !quickLogMenuOpen">Quick Log ▾</button>
              <div v-if="quickLogMenuOpen" class="dropdown-menu" @click.stop>
                <button tabindex="-1" @click="openQuickLog">Satellite</button>
              </div>
            </div>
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
                  <Autocomplete v-model="form.band" :options="BAND_NAMES" :input-class="{ 'w-band': true, invalid: bandInvalid }" :uppercase="false" @tab-complete="focusLinear(1)" />
                </template>
                <template v-else>
                  <span class="unit">Rx</span>
                  <Autocomplete v-model="form.bandRx" :options="BAND_NAMES" :input-class="{ 'w-band': true, invalid: bandRxInvalid }" :uppercase="false" @tab-complete="focusLinear(1)" />
                  <span class="unit">Tx</span>
                  <Autocomplete v-model="form.band" :options="BAND_NAMES" :input-class="{ 'w-band': true, invalid: bandInvalid }" :uppercase="false" @tab-complete="focusLinear(1)" />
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
                <label class="field"><span class="label">OP</span><input v-model="form.op" /></label>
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
                <label class="field"><span class="label">OP</span><input v-model="config.myOp" /></label>
                <label class="field"><span class="label">QTH</span><input v-model="config.myQth" /></label>
                <label class="field"><span class="label">RIG</span><input v-model="config.myRig" /></label>
                <label class="field"><span class="label">ANT</span><input v-model="config.myAnt" /></label>
                <label class="field"><span class="label">PWR</span><input type="number" step="any" :value="config.myPwr" @input="onMyPwrInput" /></label>
                <label class="field"><span class="label">My Grid</span><input :value="config.myGrid" @input="onMyGridInput" /></label>
              </div>
              <div class="manage-row">
                <button tabindex="-1" class="manage-btn" @click="manageOpen = true">Manage</button>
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
            <textarea ref="noteInput" v-model="form.note" rows="8"></textarea>
          </label>
          <button tabindex="-1" class="submit" @click="submit">Log QSO</button>
          <button tabindex="-1" class="more-btn" @click="toggleMoreInfo">More Info</button>
        </div>
      </div>
    </section>

    <EditModal v-if="editing" :qso="editing" @close="closeEdit" @save="saveEdit" />
    <DuplicateModal v-if="dups.length" :dups="dups" @confirm="confirmDup" @cancel="cancelDup" />

    <div v-if="enumWarning" class="modal-backdrop">
      <div class="modal">
        <header class="modal-header">
          <h3>Invalid Enum Values</h3>
        </header>
        <p>The following values are not in the ADIF enumeration:</p>
        <ul class="dup-list">
          <li v-for="m in enumWarning.messages" :key="m" class="mono">{{ m }}</li>
        </ul>
        <p>Continue anyway?</p>
        <footer class="modal-footer">
          <button tabindex="-1" class="primary" @click="confirmEnumWarning">Continue anyway</button>
          <button tabindex="-1" @click="enumWarning = null">Cancel</button>
        </footer>
      </div>
    </div>

    <MoreInfoModal
      v-if="moreInfoOpen"
      ref="moreInfoRef"
      :prop-mode="form.propMode"
      :sat-name="form.satName"
      @update:prop-mode="form.propMode = $event"
      @update:sat-name="form.satName = $event"
      @close="moreInfoOpen = false"
    />

    <QuickLogModal
      v-if="quickLogOpen"
      :config="config"
      @fill="onQuickLogFill"
      @toast="showToast"
      @close="quickLogOpen = false"
    />

    <ManageModal
      v-if="manageOpen"
      :config="config"
      @fill="onProfileFill"
      @close="manageOpen = false"
    />

    <!-- 列表右键菜单 -->
    <div v-if="ctxMenu" class="ctx-layer">
      <div class="ctx-overlay" @click="closeCtxMenu" @contextmenu.prevent="closeCtxMenu"></div>
      <div class="ctx-menu" :style="{ left: ctxMenu.x + 'px', top: ctxMenu.y + 'px' }">
        <button tabindex="-1" @click="openQrz()">QRZ.com</button>
        <button tabindex="-1" class="danger" @click="requestDelete()">Delete</button>
      </div>
    </div>

    <!-- 末列切换菜单 -->
    <div v-if="columnMenu" class="ctx-layer">
      <div class="ctx-overlay" @click="columnMenu = null" @contextmenu.prevent="columnMenu = null"></div>
      <div class="ctx-menu" :style="{ left: columnMenu.x + 'px', top: columnMenu.y + 'px' }">
        <button v-for="opt in LAST_COLUMN_OPTIONS" :key="opt.key" tabindex="-1" @click="setLastColumn(opt.key)">{{ opt.label }}</button>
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
import { LAST_COLUMN_OPTIONS, type Config, type Qso, type QsoFieldKey, type StationProfile } from "./types";
import { ADIF_MODES, isValidMode, isValidPropMode } from "./modes";
import { BAND_NAMES, freqToBand, isValidBand } from "./bands";
import { formatDate, formatTime } from "./format";
import * as api from "./api";
import QsoList from "./components/QsoList.vue";
import EditModal from "./components/EditModal.vue";
import DuplicateModal from "./components/DuplicateModal.vue";
import Clock from "./components/Clock.vue";
import Autocomplete from "./components/Autocomplete.vue";
import MoreInfoModal from "./components/MoreInfoModal.vue";
import QuickLogModal from "./components/QuickLogModal.vue";
import ManageModal from "./components/ManageModal.vue";

const qsos = ref<Qso[]>([]);

const filteredQsos = computed(() => {
  const q = form.call.trim().toUpperCase();
  if (!q) return qsos.value;
  return qsos.value.filter((x) => x.call.toUpperCase().includes(q));
});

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
  op: "",
  qth: "",
  rig: "",
  ant: "",
  pwr: "",
  myOp: "",
  myQth: "",
  myRig: "",
  myAnt: "",
  myPwr: "",
  propMode: "",
  satName: "",
};

const form = reactive<Qso>({ ...EMPTY });

const config = reactive<Config>({
  myOp: "",
  myQth: "",
  myRig: "",
  myAnt: "",
  myPwr: "",
  myGrid: "",
  satName: "",
  uplinkBand: "",
  downlinkBand: "",
});

const auto = ref(true);
const split = ref(false);

const modeInvalid = computed(() => form.mode.trim() !== "" && !isValidMode(form.mode));
const bandInvalid = computed(() => form.band.trim() !== "" && !isValidBand(form.band));
const bandRxInvalid = computed(() => form.bandRx.trim() !== "" && !isValidBand(form.bandRx));
const propModeInvalid = computed(
  () => form.propMode.trim() !== "" && !isValidPropMode(form.propMode)
);

const lastColumnLabel = computed(() => {
  return LAST_COLUMN_OPTIONS.find((o) => o.key === lastColumn.value)?.label ?? "Comment";
});

const callInput = ref<HTMLInputElement | null>(null);
const dateInput = ref<HTMLInputElement | null>(null);
const timeInput = ref<HTMLInputElement | null>(null);
const freqInput = ref<HTMLInputElement | null>(null);
const freqRxInput = ref<HTMLInputElement | null>(null);
const noteInput = ref<HTMLTextAreaElement | null>(null);

const editing = ref<Qso | null>(null);
const dups = ref<Qso[]>([]);
const pendingQso = ref<Qso | null>(null);
const clearSnapshot = ref<Partial<Qso> | null>(null);
const enumWarning = ref<{ qso: Qso; messages: string[] } | null>(null);

const toastMsg = ref("");
let toastTimer: number | undefined;

const quickLogMenuOpen = ref(false);
const quickLogOpen = ref(false);
const moreInfoOpen = ref(false);
const manageOpen = ref(false);
const moreInfoRef = ref<InstanceType<typeof MoreInfoModal> | null>(null);
const lastColumn = ref<QsoFieldKey>("comment");
const columnMenu = ref<{ x: number; y: number } | null>(null);

interface CtxItem {
  id: number;
  call: string;
  date: string;
  time: string;
}
const ctxMenu = ref<{ item: CtxItem; x: number; y: number } | null>(null);
const deleteTarget = ref<CtxItem | null>(null);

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
  const el = e.target as HTMLInputElement;
  const start = el.selectionStart ?? el.value.length;
  const end = el.selectionEnd ?? el.value.length;
  form.call = el.value.toUpperCase();
  nextTick(() => {
    el.setSelectionRange(start, end);
  });
}

function onGridInput(e: Event) {
  const el = e.target as HTMLInputElement;
  const start = el.selectionStart ?? el.value.length;
  const end = el.selectionEnd ?? el.value.length;
  form.grid = formatGrid(el.value);
  nextTick(() => {
    el.setSelectionRange(start, end);
  });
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
  q.myOp = config.myOp;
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

function invalidEnumMessages(): string[] {
  const msgs: string[] = [];
  if (form.mode.trim() && !isValidMode(form.mode)) msgs.push(`MODE: ${form.mode}`);
  if (form.band.trim() && !isValidBand(form.band)) msgs.push(`BAND: ${form.band}`);
  if (form.bandRx.trim() && !isValidBand(form.bandRx)) msgs.push(`BAND_RX: ${form.bandRx}`);
  if (form.propMode.trim() && !isValidPropMode(form.propMode))
    msgs.push(`PROP_MODE: ${form.propMode}`);
  return msgs;
}

async function submit() {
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
  const invalidMsgs = invalidEnumMessages();
  if (invalidMsgs.length > 0) {
    enumWarning.value = { qso: q, messages: invalidMsgs };
    return;
  }
  await dedupAndInsert(q);
}

async function dedupAndInsert(q: Qso) {
  const found = await api.checkDuplicate(q);
  if (found.length > 0) {
    dups.value = found;
    pendingQso.value = q;
    return;
  }
  await doInsert(q);
}

async function doInsert(q: Qso) {
  await api.insertQso(q);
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
    op: "",
    qth: "",
    rig: "",
    ant: "",
    pwr: "",
    propMode: "",
    satName: "",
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
    op: form.op,
    qth: form.qth,
    rig: form.rig,
    ant: form.ant,
    pwr: form.pwr,
    propMode: form.propMode,
    satName: form.satName,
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
    op: "",
    qth: "",
    rig: "",
    ant: "",
    pwr: "",
    propMode: "",
    satName: "",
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

async function confirmEnumWarning() {
  const w = enumWarning.value;
  enumWarning.value = null;
  if (w) await dedupAndInsert(w.qso);
}

function openEdit(q: Qso) {
  editing.value = q;
}

function closeEdit() {
  editing.value = null;
}

async function saveEdit(q: Qso) {
  await api.updateQso(q);
  await refreshList();
  editing.value = null;
}

async function refreshList() {
  qsos.value = await api.listQsos();
}

function onListContext(qso: Qso, e: MouseEvent) {
  ctxMenu.value = {
    item: { id: qso.id!, call: qso.call, date: qso.date, time: qso.time },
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

function openQrz() {
  const call = ctxMenu.value?.item.call;
  closeCtxMenu();
  if (call) api.openUrl(`https://www.qrz.com/db/${call}`);
}

async function confirmDelete() {
  const item = deleteTarget.value;
  deleteTarget.value = null;
  if (!item) return;
  await api.deleteQso(item.id);
  await refreshList();
  showToast(`Deleted ${item.call}`);
}

async function doExport() {
  try {
    const p = await api.exportAdi();
    if (p) showToast(`Exported to ${p}`);
  } catch (e) {
    showToast(`Export failed: ${e}`);
  }
}

function openQuickLog() {
  quickLogMenuOpen.value = false;
  quickLogOpen.value = true;
}

async function toggleMoreInfo() {
  moreInfoOpen.value = !moreInfoOpen.value;
  if (moreInfoOpen.value) {
    await nextTick();
    moreInfoRef.value?.focus();
  }
}

function setLastColumn(key: QsoFieldKey) {
  lastColumn.value = key;
  columnMenu.value = null;
  localStorage.setItem("qsolog.lastColumn", key);
}

function onConfigureColumn(e: MouseEvent) {
  columnMenu.value = { x: e.clientX, y: e.clientY };
}

function onQuickLogFill(payload: {
  date: string;
  time: string;
  call: string;
  mode: string;
  satName: string;
  uplinkBand: string;
  downlinkBand: string;
  myGrid: string;
  theirGrid: string;
  note: string;
}) {
  form.date = payload.date;
  form.time = payload.time;
  form.call = payload.call;
  form.mode = payload.mode;
  form.band = payload.uplinkBand;
  form.bandRx = payload.downlinkBand;
  form.grid = payload.theirGrid;
  form.note = payload.note;
  form.satName = payload.satName;
  form.propMode = "SAT";
  config.myGrid = payload.myGrid;
  auto.value = false;
  quickLogOpen.value = false;
  focusCall();
}

function onProfileFill(p: StationProfile) {
  config.myOp = p.myOp;
  config.myQth = p.myQth;
  config.myRig = p.myRig;
  config.myAnt = p.myAnt;
  config.myPwr = p.myPwr;
  config.myGrid = p.myGrid;
  manageOpen.value = false;
  showToast("Profile filled");
}

function showToast(msg: string) {
  toastMsg.value = msg;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    toastMsg.value = "";
  }, 5000);
}

function onWindowClick() {
  quickLogMenuOpen.value = false;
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
  if (enumWarning.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      enumWarning.value = null;
    } else if (e.key === "Enter") {
      e.preventDefault();
      confirmEnumWarning();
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
  if (columnMenu.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      columnMenu.value = null;
    }
    return;
  }

  const key = e.key.toLowerCase();
  if (e.ctrlKey && key === "m") {
    e.preventDefault();
    toggleMoreInfo();
    return;
  }
  if (moreInfoOpen.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      moreInfoOpen.value = false;
    }
    return;
  }
  if (quickLogOpen.value) {
    if (e.key === "Escape") {
      e.preventDefault();
      quickLogOpen.value = false;
    }
    return;
  }
  if (e.ctrlKey && key === "enter") {
    e.preventDefault();
    submit();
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
  if (e.ctrlKey && key === "n") {
    e.preventDefault();
    noteInput.value?.focus();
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
    e.preventDefault();
    submit();
    return;
  }
  if (e.key === "Escape") {
    e.preventDefault();
    clearForm();
  }
}

onMounted(async () => {
  const info = await api.getConfig();
  Object.assign(config, info);
  const savedCol = localStorage.getItem("qsolog.lastColumn");
  if (savedCol) lastColumn.value = savedCol as QsoFieldKey;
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
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: var(--shadow-sm);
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
  border-bottom: 1px solid var(--border-subtle);
}

.list-header .title {
  font-weight: 600;
  font-size: 15px;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.export-btn {
  padding: 6px 14px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  cursor: pointer;
  font-size: 13px;
}

.export-btn:hover {
  background: var(--hover-2);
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
  border-bottom: 1px solid var(--border-subtle);
  white-space: nowrap;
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

.qso-list th.rst {
  text-transform: none;
}

.qso-list th.last-col-th {
  text-transform: none;
  cursor: pointer;
}

.qso-list th.last-col-th:hover {
  color: var(--primary-hover);
}

.qso-list th.last-col-th .caret {
  font-size: 10px;
  color: var(--text-faint);
}

.qso-list th.rst,
.qso-list td.rst {
  max-width: 52px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.qso-list tbody tr {
  cursor: pointer;
}

.qso-list tbody tr:hover {
  background: var(--hover);
}

.qso-list td.call {
  font-weight: 600;
}

.qso-list td.comment,
.qso-list td.last-col {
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

/* 记录区 */
.entry-panel {
  flex: 0 0 auto;
  padding: 12px 14px 14px;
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
  color: var(--text-muted);
  letter-spacing: 0.03em;
}

.field input,
.field textarea,
.field select {
  font: inherit;
  padding: 6px 9px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  color: var(--text);
}

.field input:focus,
.field textarea:focus {
  outline: 2px solid var(--focus);
  outline-offset: -1px;
  border-color: var(--focus);
}

.field input:disabled {
  background: var(--disabled-bg);
  color: var(--text-faint);
}

.field textarea {
  resize: vertical;
  width: 100%;
}

.field input.invalid {
  border-color: var(--danger);
}

.field input.invalid:focus {
  outline-color: var(--danger);
  border-color: var(--danger);
}

.ac-wrap {
  position: relative;
}

.ac-dropdown {
  position: fixed;
  z-index: 300;
  min-width: 140px;
  max-height: 220px;
  overflow: auto;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 6px;
  box-shadow: var(--shadow);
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
  background: var(--hover);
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

.input-group {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.unit {
  font-size: 12px;
  color: var(--text-muted);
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
  color: var(--text-mid);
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
  color: var(--text-strong);
  letter-spacing: 0.01em;
  padding-bottom: 4px;
}

.info-area {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.info-block {
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 6px 12px 12px;
  margin: 0;
  background: var(--panel-2);
}

.info-block legend {
  font-size: 12px;
  color: var(--text-muted);
  padding: 0 6px;
}

.info-row {
  display: flex;
  gap: 12px;
}

.info-row .field {
  flex: 1;
  min-width: 70px;
}

.info-row .field input {
  width: 100%;
}

.manage-row {
  display: flex;
  justify-content: flex-end;
  margin-top: 6px;
}

.manage-btn {
  padding: 3px 10px;
  font-size: 12px;
  border: 1px solid var(--border-strong);
  border-radius: 5px;
  background: var(--panel);
  cursor: pointer;
  color: var(--text-mid);
}

.manage-btn:hover {
  background: var(--hover-2);
}

.submit {
  padding: 11px;
  font-size: 15px;
  font-weight: 600;
  background: var(--primary);
  color: var(--on-primary);
  border: none;
  border-radius: 8px;
  cursor: pointer;
}

.submit:hover {
  background: var(--primary-hover);
}

.more-btn {
  padding: 8px;
  font-size: 13px;
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  background: var(--panel);
  cursor: pointer;
  color: var(--text-mid);
}

.more-btn:hover {
  background: var(--hover-2);
}

/* 下拉菜单 */
.dropdown {
  position: relative;
}

.dropdown-menu {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  min-width: 150px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: var(--shadow);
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
  background: var(--hover);
}

.dropdown > button {
  padding: 6px 14px;
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  cursor: pointer;
  font-size: 13px;
}

.dropdown > button:hover {
  background: var(--hover-2);
}

/* 模态框 */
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
  width: min(680px, 90vw);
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

.modal h4 {
  margin: 16px 0 6px;
  font-size: 13px;
  color: var(--text-mid);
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

.adi {
  background: var(--code-bg);
  color: var(--code-text);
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
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  background: var(--panel);
  cursor: pointer;
}

.modal-footer button.primary {
  background: var(--primary);
  color: var(--on-primary);
  border-color: var(--primary);
}

.modal-footer button.danger-btn {
  background: var(--danger);
  color: var(--on-primary);
  border-color: var(--danger);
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
}

.ctx-menu button:hover {
  background: var(--hover);
}

.ctx-menu button.danger {
  color: var(--danger);
}

.ctx-menu button.danger:hover {
  background: var(--danger-bg);
}

/* Toast */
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
</style>
