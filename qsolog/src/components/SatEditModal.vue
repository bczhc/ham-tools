<template>
  <div class="modal-backdrop" @click.self="emit('close')">
    <div class="modal edit-modal">
      <header class="modal-header">
        <h3>Edit Satellite QSO</h3>
        <button tabindex="-1" class="icon-btn" @click="emit('close')">×</button>
      </header>

      <div class="edit-grid">
        <label class="field"><span class="label">Call</span><input v-model="form.call" /></label>
        <label class="field"><span class="label">Date</span><input v-model="form.date" /></label>
        <label class="field"><span class="label">Time</span><input v-model="form.time" /></label>
        <label class="field"><span class="label">Mode</span><input v-model="form.mode" /></label>
        <label class="field"><span class="label">Satellite</span><input v-model="form.satName" /></label>
        <label class="field"><span class="label">Uplink</span><input v-model="form.uplinkBand" /></label>
        <label class="field"><span class="label">Downlink</span><input v-model="form.downlinkBand" /></label>
        <label class="field"><span class="label">My Grid</span><input v-model="form.myGrid" /></label>
        <label class="field"><span class="label">Their Grid</span><input v-model="form.theirGrid" /></label>
      </div>

      <label class="field note-field">
        <span class="label">Note</span>
        <textarea v-model="form.note" rows="5"></textarea>
      </label>

      <h4>ADIF</h4>
      <pre class="adi">{{ adi }}</pre>

      <footer class="modal-footer">
        <button tabindex="-1" class="primary" @click="emit('save', { ...form })">Save</button>
        <button tabindex="-1" @click="emit('close')">Cancel</button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import type { SatQso } from "../types";
import { buildSatAdi } from "../api";

const props = defineProps<{ qso: SatQso }>();
const emit = defineEmits<{ close: []; save: [qso: SatQso] }>();

const form = reactive<SatQso>({ ...props.qso });
const adi = ref("");
let timer: number | undefined;

async function refreshAdi() {
  adi.value = await buildSatAdi({ ...form });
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
