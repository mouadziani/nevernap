<script setup lang="ts">
defineProps<{ awake?: boolean }>()
</script>

<template>
  <svg viewBox="0 0 24 24" fill="none" aria-hidden="true" class="ns-logo" :class="{ awake }">
    <path d="M5.5 6h13l-13 12h13" stroke="currentColor" stroke-width="3.4" stroke-linejoin="round" stroke-linecap="round" />
  </svg>
</template>

<style>
.ns-logo path {
  transform-origin: 12px 12px;
  transition: transform 0.35s cubic-bezier(0.3, 1.4, 0.5, 1);
}
.ns-logo.awake path {
  transform: rotate(90deg);
}
</style>
