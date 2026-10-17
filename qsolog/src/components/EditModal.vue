<template>
  <div class="modal-backdrop" @click.self="emit('save', { ...form })">
    <div class="modal edit-modal">
      <header class="modal-header">
        <h3>Edit QSO</h3>
        <button tabindex="-1" class="icon-btn" @click="emit('close')">×</button>
      </header>

      <fieldset class="edit-group">
        <legend>QSO</legend>
        <div class="edit-grid">
          <label class="field"><span class="label">Call</span><input v-model="form.call" /></label>
          <label class="field"><span class="label">Date</span><input v-model="form.date" /></label>
          <label class="field"><span class="label">Time</span><input v-model="form.time" /></label>
          <label class="field"><span class="label">RSTs</span><input v-model="form.rstSent" /></label>
          <label class="field"><span class="label">RSTr</span><input v-model="form.rstRcvd" /></label>
          <label class="field"><span class="label">Mode</span><input v-model="form.mode" /></label>
          <label class="field"><span class="label">Freq</span><input v-model="form.freq" /></label>
          <label class="field"><span class="label">Freq Rx</span><input v-model="form.freqRx" /></label>
          <label class="field"><span class="label">Band</span><input v-model="form.band" /></label>
          <label class="field"><span class="label">Band Rx</span><input v-model="form.bandRx" /></label>
        </div>
      </fieldset>

      <fieldset class="edit-group">
        <legend>Contact Station</legend>
        <div class="edit-grid">
          <label class="field"><span class="label">OP</span><input v-model="form.op" /></label>
          <label class="field"><span class="label">QTH</span><input v-model="form.qth" /></label>
          <label class="field"><span class="label">RIG</span><input v-model="form.rig" /></label>
          <label class="field"><span class="label">ANT</span><input v-model="form.ant" /></label>
          <label class="field"><span class="label">PWR</span><input type="number" step="any" :value="form.pwr" @input="onPwrInput" /></label>
          <label class="field"><span class="label">Grid</span><input v-model="form.grid" /></label>
        </div>
      </fieldset>

      <fieldset class="edit-group">
        <legend>Logging Station</legend>
        <div class="edit-grid">
          <label class="field"><span class="label">My OP</span><input v-model="form.myOp" /></label>
          <label class="field"><span class="label">My QTH</span><input v-model="form.myQth" /></label>
          <label class="field"><span class="label">My RIG</span><input v-model="form.myRig" /></label>
          <label class="field"><span class="label">My ANT</span><input v-model="form.myAnt" /></label>
          <label class="field"><span class="label">My PWR</span><input type="number" step="any" :value="form.myPwr" @input="onMyPwrInput" /></label>
          <label class="field"><span class="label">My Grid</span><input v-model="form.myGrid" /></label>
        </div>
      </fieldset>

      <fieldset class="edit-group">
        <legend>Notes</legend>
        <div class="edit-grid">
          <label class="field"><span class="label">Comment</span><input v-model="form.comment" /></label>
        </div>
        <label class="field note-field">
          <span class="label">Note</span>
          <textarea v-model="form.note" rows="3"></textarea>
        </label>
      </fieldset>

      <fieldset class="edit-group">
        <legend>More Info</legend>
        <div class="edit-grid">
          <label class="field"><span class="label">Prop Mode</span><input v-model="form.propMode" /></label>
          <label class="field"><span class="label">Sat Name</span><input v-model="form.satName" /></label>
          <label class="field">
            <span class="label">Paper QSL</span>
            <select v-model="form.paperQsl">
              <option value=""></option>
              <option value="Yes">Yes</option>
              <option value="No">No</option>
              <option value="Queued">Queued</option>
            </select>
          </label>
        </div>
      </fieldset>

      <h4>ADIF</h4>
      <pre class="adi">{{ adi }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import type { Qso } from "../types";
import { buildAdi } from "../api";

const props = defineProps<{ qso: Qso }>();
const emit = defineEmits<{ close: []; save: [qso: Qso] }>();

const form = reactive<Qso>({ ...props.qso });
const adi = ref("");
let timer: number | undefined;

function onPwrInput(e: Event) {
  form.pwr = (e.target as HTMLInputElement).value;
}

function onMyPwrInput(e: Event) {
  form.myPwr = (e.target as HTMLInputElement).value;
}

async function refreshAdi() {
  adi.value = await buildAdi({ ...form });
}

watch(form, () => {
  if (timer) clearTimeout(timer);
  timer = window.setTimeout(refreshAdi, 300);
});

onMounted(() => {
  refreshAdi();
});

onBeforeUnmount(() => {
  if (timer) clearTimeout(timer);
});
</script>

<style scoped>
.edit-modal {
  width: min(760px, 92vw);
}

.edit-group {
  border: 1px solid #e3e8ef;
  border-radius: 8px;
  padding: 6px 12px 12px;
  margin: 0 0 12px;
  background: #fbfcfe;
}

.edit-group legend {
  font-size: 12px;
  color: #64748b;
  padding: 0 6px;
}

.edit-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px 12px;
  margin: 8px 0 0;
}

.edit-grid .field input,
.edit-grid .field select {
  width: 100%;
}

.note-field {
  margin: 8px 0 0;
}

.note-field textarea {
  width: 100%;
}
</style>
