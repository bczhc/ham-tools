<template>
  <div class="ac-wrap">
    <input
      ref="inputEl"
      :value="modelValue"
      :class="inputClass"
      @input="onInput"
      @focus="onFocus"
      @blur="onBlur"
      @keydown="onKeydown"
    />
    <div v-if="open && filtered.length" class="ac-dropdown" :style="dropStyle">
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
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";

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

const inputEl = ref<HTMLInputElement | null>(null);
const open = ref(false);
const idx = ref(-1);

const filtered = computed(() => {
  const q = props.modelValue.trim().toUpperCase();
  if (!q) return [];
  return props.options.filter((o) => o.toUpperCase().startsWith(q)).slice(0, 20);
});

const dropPos = ref<{ top: number; left: number; width: number } | null>(null);
const dropStyle = computed(() => {
  if (!dropPos.value) return {};
  return {
    top: `${dropPos.value.top}px`,
    left: `${dropPos.value.left}px`,
    minWidth: `${dropPos.value.width}px`,
  };
});

function positionDropdown() {
  const el = inputEl.value;
  if (!el) return;
  const r = el.getBoundingClientRect();
  dropPos.value = { top: r.bottom + 2, left: r.left, width: r.width };
}

watch(open, async (v) => {
  if (v) {
    await nextTick();
    positionDropdown();
  }
});

function onWindowScroll() {
  if (open.value) positionDropdown();
}

onMounted(() => {
  window.addEventListener("scroll", onWindowScroll, true);
  window.addEventListener("resize", onWindowScroll);
});

onBeforeUnmount(() => {
  window.removeEventListener("scroll", onWindowScroll, true);
  window.removeEventListener("resize", onWindowScroll);
});

function onInput(e: Event) {
  const el = e.target as HTMLInputElement;
  const start = el.selectionStart ?? el.value.length;
  const end = el.selectionEnd ?? el.value.length;
  emit("update:modelValue", props.uppercase ? el.value.toUpperCase() : el.value);
  open.value = true;
  idx.value = -1;
  nextTick(() => {
    el.setSelectionRange(start, end);
  });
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

function focus() {
  inputEl.value?.focus();
}

defineExpose({ focus });
</script>
