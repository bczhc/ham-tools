<template>
  <div class="modal-backdrop" @click.self="emit('close')">
    <div class="modal">
      <header class="modal-header">
        <h3>More Info</h3>
        <button tabindex="-1" class="icon-btn" @click="emit('close')">×</button>
      </header>

      <div class="more-grid">
        <label class="field">
          <span class="label">Propagation Mode</span>
          <Autocomplete
            ref="propModeRef"
            :model-value="propMode"
            :options="PROP_MODES"
            :input-class="{ invalid: propModeInvalid }"
            :uppercase="true"
            @update:model-value="emit('update:propMode', $event)"
          />
        </label>
        <label class="field">
          <span class="label">Satellite Name</span>
          <Autocomplete
            :model-value="satName"
            :options="SAT_NAMES"
            :uppercase="true"
            @update:model-value="emit('update:satName', $event)"
          />
        </label>
        <label class="field">
          <span class="label">Paper QSL</span>
          <select :value="paperQsl" @change="emit('update:paperQsl', ($event.target as HTMLSelectElement).value)">
            <option value=""></option>
            <option value="Yes">Yes</option>
            <option value="No">No</option>
            <option value="Queued">Queued</option>
          </select>
        </label>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { PROP_MODES, SAT_NAMES, isValidPropMode } from "../modes";
import Autocomplete from "./Autocomplete.vue";

const props = defineProps<{ propMode: string; satName: string; paperQsl: string }>();
const emit = defineEmits<{
  close: [];
  "update:propMode": [value: string];
  "update:satName": [value: string];
  "update:paperQsl": [value: string];
}>();

const propModeRef = ref<InstanceType<typeof Autocomplete> | null>(null);

const propModeInvalid = computed(
  () => props.propMode.trim() !== "" && !isValidPropMode(props.propMode)
);

function focus() {
  propModeRef.value?.focus();
}

defineExpose({ focus });
</script>

<style scoped>
.more-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px 14px;
  margin: 10px 0;
}

.more-grid .field input,
.more-grid .field select {
  width: 100%;
}
</style>
