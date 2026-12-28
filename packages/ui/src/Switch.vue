<script setup lang="ts">
defineProps<{ label: string; hint?: string; disabled?: boolean }>()
const model = defineModel<boolean>({ required: true })
</script>

<template>
  <label class="flex min-h-8 items-center justify-between gap-4 text-[13px]" :class="disabled && 'text-muted'">
    <span>
      {{ label }}
      <span v-if="hint" class="block text-xs text-muted">{{ hint }}</span>
    </span>
    <input v-model="model" type="checkbox" role="switch" :disabled="disabled" class="ns-switch" />
  </label>
</template>

<style>
.ns-switch {
  appearance: none;
  flex: none;
  position: relative;
  width: 32px;
  height: 20px;
  border-radius: 10px;
  background: var(--ns-control);
  transition: background-color 0.15s;
}
.ns-switch::after {
  content: '';
  position: absolute;
  inset: 2px auto auto 2px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: #fff;
  transition: transform 0.15s;
}
.ns-switch:checked {
  background: var(--ns-accent);
}
.ns-switch:checked::after {
  transform: translateX(12px);
}
.ns-switch:disabled {
  opacity: 0.4;
}
</style>
