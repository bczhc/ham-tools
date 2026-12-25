<template>
  <div class="qso-list">
    <table>
      <thead>
        <tr>
          <th>Date</th>
          <th>Time</th>
          <th>Call</th>
          <th class="rst">RSTs</th>
          <th class="rst">RSTr</th>
          <th>Freq</th>
          <th>Mode</th>
          <th class="last-col-th" title="点击切换此列" @click="emit('configure-column', $event)">
            {{ lastColumnLabel }} <span class="caret">▾</span>
          </th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="q in qsos"
          :key="q.id"
          @click="emit('select', q)"
          @contextmenu.prevent="emit('contextmenu', q, $event)"
        >
          <td class="mono">{{ formatDate(q.date) }}</td>
          <td class="mono">{{ formatTime(q.time) }}</td>
          <td class="call">{{ q.call }}</td>
          <td class="mono rst">{{ q.rstSent }}</td>
          <td class="mono rst">{{ q.rstRcvd }}</td>
          <td class="mono">{{ freqDisplay(q) }}</td>
          <td>{{ q.mode }}</td>
          <td class="last-col">{{ lastColumnValue(q) }}</td>
        </tr>
        <tr v-if="qsos.length === 0">
          <td colspan="8" class="empty">No records</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { LAST_COLUMN_OPTIONS, type Qso, type QsoFieldKey } from "../types";
import { formatDate, formatTime } from "../format";

const props = defineProps<{ qsos: Qso[]; lastColumn: QsoFieldKey }>();
const emit = defineEmits<{
  select: [qso: Qso];
  contextmenu: [qso: Qso, event: MouseEvent];
  "configure-column": [event: MouseEvent];
}>();

const lastColumnLabel = computed(() => {
  return LAST_COLUMN_OPTIONS.find((o) => o.key === props.lastColumn)?.label ?? "";
});

function lastColumnValue(q: Qso): string {
  return q[props.lastColumn];
}

function freqDisplay(q: Qso): string {
  if (q.freqRx) {
    return `${q.freq} MHz ↑ / ${q.freqRx} MHz ↓`;
  }
  if (q.freq) return `${q.freq} MHz`;
  if (q.bandRx) {
    return `${q.band} ↑ / ${q.bandRx} ↓`;
  }
  if (q.band) return q.band;
  return "";
}
</script>
