<template>
  <div class="provider-select">
    <label class="label">服务商</label>
    <select
      :value="modelValue"
      @change="handleChange"
      class="select"
    >
      <option value="" disabled>选择服务商...</option>
      <option v-for="p in providers" :key="p.id" :value="p.id">
        {{ p.name }}
      </option>
    </select>
  </div>
</template>

<script setup lang="ts">
import type { ProviderPreset } from "@/types";

const props = defineProps<{
  providers: ProviderPreset[];
  modelValue: string;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: string];
  select: [preset: ProviderPreset];
}>();

function handleChange(e: Event) {
  const target = e.target as HTMLSelectElement;
  const id = target.value;
  emit("update:modelValue", id);
  const preset = props.providers.find((p) => p.id === id);
  if (preset) emit("select", preset);
}
</script>

<style scoped>
.provider-select {
  display: flex;
  flex-direction: column;
  gap: var(--spacing-xs);
}

.label {
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--color-text-secondary);
}

.select {
  padding: var(--spacing-sm) var(--spacing-md);
  border: 1px solid var(--color-border);
  border-radius: var(--radius-md);
  background: var(--color-surface);
  color: var(--color-text-primary);
  font-size: var(--font-size-base);
  outline: none;
  transition: border-color var(--transition-fast);
  appearance: none;
  background-image: url("data:image/svg+xml,%3Csvg width='12' height='12' viewBox='0 0 12 12' fill='none' xmlns='http://www.w3.org/2000/svg'%3E%3Cpath d='M3 4.5L6 7.5L9 4.5' stroke='%236b6b6b' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
  background-repeat: no-repeat;
  background-position: right 12px center;
  padding-right: 36px;
}

.select:focus {
  border-color: var(--color-accent);
  box-shadow: 0 0 0 3px rgba(45, 45, 45, 0.08);
}
</style>
