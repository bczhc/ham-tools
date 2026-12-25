<template>
  <div class="modal-backdrop" @click.self="emit('close')">
    <div class="modal">
      <header class="modal-header">
        <h3>Manage Station Profiles</h3>
        <button tabindex="-1" class="icon-btn" @click="emit('close')">×</button>
      </header>

      <div class="profile-list">
        <button
          v-for="p in profiles"
          :key="p.id"
          type="button"
          tabindex="-1"
          class="profile-item"
          :class="{ active: p.id === selectedId }"
          @click="selectedId = p.id"
        >
          <span class="profile-op">{{ p.myOp || '(no OP)' }}</span>
          <span class="profile-detail">{{ p.myQth }} · {{ p.myRig }} · {{ p.myAnt }} · {{ p.myPwr }} · {{ p.myGrid }}</span>
        </button>
        <div v-if="profiles.length === 0" class="profile-empty">No saved profiles</div>
      </div>

      <footer class="modal-footer">
        <button tabindex="-1" @click="saveCurrent">Save</button>
        <button tabindex="-1" @click="fillSelected" :disabled="!selectedId">Fill</button>
        <button tabindex="-1" class="danger-btn" @click="deleteSelected" :disabled="!selectedId">Delete</button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from "vue";
import type { Config, StationProfile } from "../types";
import * as api from "../api";

const props = defineProps<{ config: Config }>();
const emit = defineEmits<{ close: []; fill: [p: StationProfile] }>();

const profiles = ref<StationProfile[]>([]);
const selectedId = ref<string | null>(null);

async function load() {
  profiles.value = await api.listProfiles();
}

async function saveCurrent() {
  const p: StationProfile = {
    id: Date.now().toString(),
    myOp: props.config.myOp,
    myQth: props.config.myQth,
    myRig: props.config.myRig,
    myAnt: props.config.myAnt,
    myPwr: props.config.myPwr,
    myGrid: props.config.myGrid,
  };
  await api.saveProfile(p);
  await load();
}

function fillSelected() {
  const p = profiles.value.find((x) => x.id === selectedId.value);
  if (p) emit("fill", p);
}

async function deleteSelected() {
  if (!selectedId.value) return;
  await api.deleteProfile(selectedId.value);
  selectedId.value = null;
  await load();
}

onMounted(load);
</script>

<style scoped>
.profile-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 12px 0;
  max-height: 50vh;
  overflow: auto;
}

.profile-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
  text-align: left;
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 8px 10px;
  background: var(--panel);
  cursor: pointer;
}

.profile-item:hover {
  background: var(--hover);
}

.profile-item.active {
  border-color: var(--primary);
  background: var(--primary-bg);
}

.profile-op {
  font-weight: 600;
}

.profile-detail {
  font-size: 12px;
  color: var(--text-muted);
}

.profile-empty {
  text-align: center;
  color: var(--text-faint);
  padding: 20px;
}

.modal-footer button:disabled {
  opacity: 0.5;
  cursor: default;
}
</style>
