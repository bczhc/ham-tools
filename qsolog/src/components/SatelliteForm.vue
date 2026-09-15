<template>
  <div class="sat-form">
    <div class="entry-body">
      <div class="entry-main">
        <div class="row">
          <label class="field">
            <span class="label">Date</span>
            <input
              ref="dateInput"
              class="w-date"
              v-model="sat.date"
              maxlength="8"
              @input="sat.date = sat.date.replace(/\D/g, '')"
            />
          </label>
          <label class="field">
            <span class="label">Time</span>
            <input
              class="w-time"
              v-model="sat.time"
              maxlength="4"
              @input="sat.time = sat.time.replace(/\D/g, '')"
            />
          </label>
          <label class="field">
            <span class="label">Call</span>
            <input
              ref="callInput"
              class="w-call"
              v-model="sat.call"
              @input="sat.call = sat.call.toUpperCase()"
            />
          </label>
          <label class="field">
            <span class="label">Mode</span>
            <Autocomplete
              v-model="sat.mode"
              :options="ADIF_MODES"
              :input-class="{ 'w-mode': true, invalid: modeInvalid }"
              :uppercase="true"
              @tab-complete="focusNext"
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
          <textarea
            v-model="satPaste"
            :class="{ invalid: !!parseError }"
            rows="14"
            @input="onPasteInput"
          ></textarea>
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

    <button tabindex="-1" class="submit" @click="submitSat">Log QSO</button>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref } from "vue";
import type { Config, SatQso } from "../types";
import { ADIF_MODES, isValidMode } from "../modes";
import * as api from "../api";
import Autocomplete from "./Autocomplete.vue";

const props = defineProps<{ config: Config }>();
const emit = defineEmits<{ submitted: []; toast: [msg: string] }>();

const sat = reactive({ date: "", time: "", call: "", mode: "", theirGrid: "", note: "" });

const modeInvalid = computed(() => sat.mode.trim() !== "" && !isValidMode(sat.mode));

function focusNext() {
  const root = document.querySelector(".entry-panel");
  if (!root) return;
  const els = Array.from(
    root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>(
      "input:not([tabindex='-1']):not(:disabled), textarea"
    )
  );
  const active = document.activeElement as HTMLElement | null;
  const idx = active ? els.indexOf(active as HTMLInputElement) : -1;
  const nextIdx = idx === -1 ? 0 : (idx + 1) % els.length;
  els[nextIdx]?.focus();
}

const dateInput = ref<HTMLInputElement | null>(null);
const callInput = ref<HTMLInputElement | null>(null);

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
      return {
        records: [],
        error: `Block ${bi + 1}: first line must be "YYYYMMDD HHMM SATNAME"`,
      };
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
        records.push({ date, time, satName, call: tokens[1].toUpperCase(), note: block });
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

async function submitSat() {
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

  const qso: SatQso = {
    call: sat.call.trim().toUpperCase(),
    date: sat.date,
    time: sat.time,
    mode: sat.mode.trim().toUpperCase(),
    satName: props.config.satName,
    uplinkBand: props.config.uplinkBand,
    downlinkBand: props.config.downlinkBand,
    myGrid: props.config.myGrid,
    theirGrid: sat.theirGrid,
    note: sat.note,
  };

  await api.insertSatQso(qso);
  await api.saveConfig({ ...props.config });
  emit("submitted");
  clearSat();
}

function clearSat() {
  sat.date = "";
  sat.time = "";
  sat.call = "";
  sat.mode = "";
  sat.theirGrid = "";
  sat.note = "";
  satPaste.value = "";
  parseError.value = null;
  parsedRecords.value = [];
  callInput.value?.focus();
}

defineExpose({ submitSat, clearSat });
</script>

<style scoped>
.sat-form {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.sat-form .submit {
  align-self: flex-start;
  min-width: 120px;
}

.parse-error {
  color: #dc2626;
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
  border: 1px solid #d4dae3;
  background: #fff;
  border-radius: 6px;
  padding: 4px 10px;
  cursor: pointer;
  font-size: 13px;
}

.parsed-item:hover {
  background: #f0f6ff;
  border-color: #2563eb;
}
</style>
