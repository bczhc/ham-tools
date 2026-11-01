<template>
  <div class="modal-backdrop" @click.self="emit('close')">
    <div class="modal quick-log-modal">
      <header class="modal-header">
        <h3>Quick Log — Satellite</h3>
        <button tabindex="-1" class="icon-btn" @click="emit('close')">×</button>
      </header>

      <div class="entry-body">
        <div class="entry-main">
          <div class="row">
            <label class="field">
              <span class="label">Date</span>
              <input ref="dateInput" class="w-date" v-model="sat.date" maxlength="8" @input="sat.date = sat.date.replace(/\D/g, '')" />
            </label>
            <label class="field">
              <span class="label">Time</span>
              <input class="w-time" v-model="sat.time" maxlength="4" @input="sat.time = sat.time.replace(/\D/g, '')" />
            </label>
            <label class="field">
              <span class="label">Call</span>
              <input ref="callInput" class="w-call" v-model="sat.call" @input="sat.call = sat.call.toUpperCase()" />
            </label>
            <label class="field">
              <span class="label">Mode</span>
              <Autocomplete
                v-model="sat.mode"
                :options="ADIF_MODES"
                :input-class="{ 'w-mode': true, invalid: modeInvalid }"
                :uppercase="true"
              />
            </label>
          </div>

          <div class="row">
            <label class="field">
              <span class="label">Satellite</span>
              <input v-model="config.satName" />
            </label>
            <label class="field">
              <span class="label">Uplink</span>
              <input v-model="config.uplinkBand" />
            </label>
            <label class="field">
              <span class="label">Downlink</span>
              <input v-model="config.downlinkBand" />
            </label>
            <label class="field">
              <span class="label">My Grid</span>
              <input :value="config.myGrid" @input="onMyGridInput" />
            </label>
            <label class="field">
              <span class="label">Their Grid</span>
              <input :value="sat.theirGrid" @input="onTheirGridInput" />
            </label>
          </div>
        </div>

        <div class="entry-right">
          <label class="field">
            <span class="label">Paste</span>
            <textarea v-model="satPaste" :class="{ invalid: !!parseError }" rows="12" @input="onPasteInput"></textarea>
          </label>
          <div v-if="parseError" class="parse-error">{{ parseError }}</div>
          <div v-else-if="parsedRecords.length" class="parsed-list">
            <button
              v-for="(r, i) in parsedRecords"
              :key="i"
              type="button"
              tabindex="-1"
              class="parsed-item"
              @click="fillFromParsed(r)"
            >
              {{ r.call }}
            </button>
          </div>
        </div>
      </div>

      <footer class="modal-footer">
        <button tabindex="-1" class="primary" @click="fill">Fill</button>
        <button tabindex="-1" @click="emit('close')">Cancel</button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref } from "vue";
import type { Config } from "../types";
import { ADIF_MODES, isValidMode } from "../modes";
import Autocomplete from "./Autocomplete.vue";

const props = defineProps<{ config: Config }>();
const emit = defineEmits<{
  close: [];
  fill: [payload: SatFillPayload];
  toast: [msg: string];
}>();

interface SatFillPayload {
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
}

const sat = reactive({ date: "", time: "", call: "", mode: "", theirGrid: "", note: "" });

const dateInput = ref<HTMLInputElement | null>(null);
const callInput = ref<HTMLInputElement | null>(null);

const modeInvalid = computed(() => sat.mode.trim() !== "" && !isValidMode(sat.mode));

interface ParsedSatQso {
  date: string;
  time: string;
  satName: string;
  call: string;
  note: string;
}

const satPaste = ref("");
const parseError = ref<string | null>(null);
const parsedRecords = ref<ParsedSatQso[]>([]);

function formatGrid(s: string): string {
  return s
    .split("")
    .map((c, i) => (i < 4 ? c.toUpperCase() : c.toLowerCase()))
    .join("");
}

function onMyGridInput(e: Event) {
  props.config.myGrid = formatGrid((e.target as HTMLInputElement).value);
}

function onTheirGridInput(e: Event) {
  sat.theirGrid = formatGrid((e.target as HTMLInputElement).value);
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

function isValidTime(t: string): boolean {
  if (!/^\d{4}$/.test(t)) return false;
  const h = parseInt(t.slice(0, 2), 10);
  const m = parseInt(t.slice(2, 4), 10);
  return h <= 23 && m <= 59;
}

function parseSatPaste(text: string): { records: ParsedSatQso[]; error: string | null } {
  const normalized = text.replace(/\r\n/g, "\n");
  const blocks = normalized.split("\n\n").filter((b) => b.trim() !== "");
  const records: ParsedSatQso[] = [];

  for (let bi = 0; bi < blocks.length; bi++) {
    const block = blocks[bi];
    const lines = block
      .split("\n")
      .map((l) => l.trim())
      .filter((l) => l !== "");
    if (lines.length === 0) continue;

    const header = lines[0].split(/\s+/);
    if (header.length < 3) {
      return { records: [], error: `Block ${bi + 1}: first line must be "YYYYMMDD HHMM SATNAME"` };
    }
    const date = header[0];
    const time = header[1];
    const satName = header[2];
    if (!/^\d{8}$/.test(date)) {
      return { records: [], error: `Block ${bi + 1}: invalid date "${date}"` };
    }
    if (!/^\d{4}$/.test(time)) {
      return { records: [], error: `Block ${bi + 1}: invalid time "${time}"` };
    }

    for (let li = 1; li < lines.length; li++) {
      const tokens = lines[li].split(/\s+/);
      if (tokens.length === 0) continue;
      const tag = tokens[0].toUpperCase();
      if (tag === "QSO") {
        if (tokens.length < 2) {
          return { records: [], error: `Block ${bi + 1}: QSO line missing callsign` };
        }
        for (let ti = 1; ti < tokens.length; ti++) {
          records.push({ date, time, satName, call: tokens[ti].toUpperCase(), note: block });
        }
      }
    }
  }

  if (records.length === 0) {
    return { records: [], error: "No QSO records found" };
  }
  return { records, error: null };
}

function onPasteInput() {
  const result = parseSatPaste(satPaste.value);
  parseError.value = result.error;
  parsedRecords.value = result.records;
}

function fillFromParsed(r: ParsedSatQso) {
  sat.date = r.date;
  sat.time = r.time;
  sat.call = r.call;
  sat.note = r.note;
  props.config.satName = r.satName;
  callInput.value?.focus();
}

function fill() {
  if (!sat.call.trim()) {
    emit("toast", "Call is required");
    callInput.value?.focus();
    return;
  }
  if (!isValidDate(sat.date)) {
    emit("toast", "Date must be yyyyMMdd");
    dateInput.value?.focus();
    return;
  }
  if (!isValidTime(sat.time)) {
    emit("toast", "Time must be HHMM");
    return;
  }

  emit("fill", {
    date: sat.date,
    time: sat.time,
    call: sat.call.trim().toUpperCase(),
    mode: sat.mode.trim().toUpperCase(),
    satName: props.config.satName,
    uplinkBand: props.config.uplinkBand,
    downlinkBand: props.config.downlinkBand,
    myGrid: props.config.myGrid,
    theirGrid: sat.theirGrid,
    note: sat.note,
  });
}
</script>

<style scoped>
.quick-log-modal .entry-body {
  margin-top: 4px;
}

.quick-log-modal .modal-footer {
  margin-top: 12px;
}

.parse-error {
  color: var(--danger);
  font-size: 12px;
  margin-top: 4px;
  white-space: pre-wrap;
}

.parsed-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 4px;
}

.parsed-item {
  border: 1px solid var(--border-strong);
  background: var(--panel);
  border-radius: 6px;
  padding: 4px 10px;
  cursor: pointer;
  font-size: 13px;
}

.parsed-item:hover {
  background: var(--hover);
  border-color: var(--primary);
}
</style>
