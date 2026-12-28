<script setup lang="ts">
defineProps<{ label: string; hint?: string; disabled?: boolean }>()
const model = defineModel<boolean>({ required: true })

function change(event: Event) {
  const input = event.target as HTMLInputElement
  const wanted = input.checked
  input.checked = model.value
  model.value = wanted
}
</script>

<template>
  <label class="flex min-h-8 items-center justify-between gap-4 text-[13px]" :class="disabled && 'text-muted'">
    <span v-if="$slots.default" class="-mr-1.5 flex-none text-muted" aria-hidden="true"><slot /></span>
    <span class="flex-1">
      {{ label }}
      <span v-if="hint" class="block text-xs text-muted">{{ hint }}</span>
    </span>
    <input :checked="model" type="checkbox" role="switch" :disabled="disabled" class="ns-switch" @change="change" />
  </label>
</template>

<style>
.ns-switch {
  appearance: none;
  flex: none;
  position: relative;
  width: 40px;
  height: 20px;
  border-radius: 999px;
  background: var(--ns-control);
  box-shadow: inset 0 0.5px 2px rgb(0 0 0 / 0.18);
  transition: background-color 0.2s;
}
.ns-switch::after {
  content: '';
  position: absolute;
  inset: 2px auto auto 2px;
  width: 23px;
  height: 16px;
  border-radius: 999px;
  background: #fff;
  box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
  transition: transform 0.22s cubic-bezier(0.3, 1.3, 0.5, 1);
}
.ns-switch:checked,
.ns-switch[aria-checked='true'] {
  background: var(--ns-accent);
}
.ns-switch:checked::after,
.ns-switch[aria-checked='true']::after {
  transform: translateX(13px);
}
.ns-switch.large {
  width: 54px;
  height: 28px;
}
.ns-switch.large::after {
  width: 32px;
  height: 24px;
}
.ns-switch.large[aria-checked='true']::after {
  transform: translateX(18px);
}
.ns-switch svg {
  position: absolute;
  z-index: 1;
  top: 8px;
  left: 12px;
  color: #3a3f4a;
}
.ns-switch[aria-disabled='true'] {
  background: color-mix(in srgb, var(--ns-control) 55%, transparent);
}
.ns-switch:disabled {
  opacity: 0.5;
}
@media (forced-colors: active) {
  .ns-switch {
    border: 1px solid ButtonText;
  }
  .ns-switch::after {
    margin: -1px;
    background: ButtonText;
  }
  .ns-switch:checked,
  .ns-switch[aria-checked='true'] {
    forced-color-adjust: none;
    background: Highlight;
  }
  .ns-switch:checked::after,
  .ns-switch[aria-checked='true']::after {
    background: HighlightText;
  }
}
</style>
