<template>
  <div class="ac-wrap">
    <input
      :value="modelValue"
      :class="inputClass"
      @input="onInput"
      @focus="onFocus"
      @blur="onBlur"
      @keydown="onKeydown"
    />
    <div v-if="open && filtered.length" class="ac-dropdown">
      <button
        v-for="(o, i) in filtered"
        :key="o"
        type="button"
        tabindex="-1"
        :class="{ active: i === idx }"
        @mousedown.prevent="pick(o)"
      >
        {{ o }}
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";

const props = withDefaults(
  defineProps<{
    modelValue: string;
    options: string[];
    inputClass?: string | Record<string, boolean>;
    uppercase?: boolean;
  }>(),
  {
    uppercase: true,
  }
);

const emit = defineEmits<{
  "update:modelValue": [value: string];
  "tab-complete": [];
}>();

const open = ref(false);
const idx = ref(-1);

const filtered = computed(() => {
  const q = props.modelValue.trim().toUpperCase();
  if (!q) return [];
  return props.options
    .filter((o) => o.toUpperCase().startsWith(q) && o.toUpperCase() !== q)
    .slice(0, 20);
});

function onInput(e: Event) {
  const v = (e.target as HTMLInputElement).value;
  emit("update:modelValue", props.uppercase ? v.toUpperCase() : v);
  open.value = true;
  idx.value = -1;
}

function onFocus() {
  if (props.modelValue.trim()) open.value = true;
}

function onBlur() {
  window.setTimeout(() => {
    open.value = false;
  }, 150);
}

function pick(o: string) {
  emit("update:modelValue", o);
  open.value = false;
  idx.value = -1;
}

function onKeydown(e: KeyboardEvent) {
  if (e.ctrlKey || e.altKey || e.metaKey) return;
  const opts = filtered.value;
  if (e.key === "ArrowDown") {
    if (opts.length) {
      e.preventDefault();
      open.value = true;
      idx.value = (idx.value + 1) % opts.length;
    }
  } else if (e.key === "ArrowUp") {
    if (opts.length) {
      e.preventDefault();
      open.value = true;
      idx.value = idx.value <= 0 ? opts.length - 1 : idx.value - 1;
    }
  } else if (e.key === "Enter") {
    e.preventDefault();
    e.stopPropagation();
    if (idx.value >= 0 && opts.length) {
      pick(opts[idx.value]);
    }
  } else if (e.key === "Tab") {
    if (idx.value >= 0 && opts.length) {
      e.preventDefault();
      pick(opts[idx.value]);
      emit("tab-complete");
    }
  } else if (e.key === "Escape") {
    if (open.value) {
      e.preventDefault();
      e.stopPropagation();
      open.value = false;
    }
  }
}
</script>
