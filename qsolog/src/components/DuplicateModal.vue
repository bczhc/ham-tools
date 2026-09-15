<template>
  <div class="modal-backdrop">
    <div class="modal">
      <header class="modal-header">
        <h3>Possible Duplicate QSO</h3>
      </header>

      <p>{{ dups.length }} matching record(s) found:</p>
      <ul class="dup-list">
        <li v-for="d in dups" :key="d.id">
          <span class="call">{{ d.call }}</span>
          <span class="mono">{{ formatDate(d.date) }} {{ formatTime(d.time) }}</span>
          <span class="mono">{{ d.freq }}</span>
          <span>{{ d.mode }}</span>
        </li>
      </ul>
      <p>Save anyway?</p>

      <footer class="modal-footer">
        <button tabindex="-1" class="primary" @click="emit('confirm')">Save anyway</button>
        <button tabindex="-1" @click="emit('cancel')">Cancel</button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Qso } from "../types";
import { formatDate, formatTime } from "../format";

defineProps<{ dups: Qso[] }>();
const emit = defineEmits<{ confirm: []; cancel: [] }>();
</script>
