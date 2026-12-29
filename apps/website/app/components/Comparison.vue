<script setup lang="ts">
import { Check, Minus, X } from '@lucide/vue'
import type { Component } from 'vue'
import { apps, comparison, type Cell } from '~/data/comparison'

const icons: Partial<Record<Cell[0], Component>> = { yes: Check, partly: Minus, no: X }
</script>

<template>
  <div class="overflow-x-auto" role="region" aria-label="NeverNap compared with other apps" tabindex="0">
    <table class="w-full min-w-[68rem] border-separate border-spacing-0 text-left text-[15px] leading-5">
      <thead>
        <tr>
          <td class="sticky left-0 z-10 w-36 bg-bg sm:w-52"></td>
          <th v-for="({ name }, index) in apps" :key="name" scope="col" class="px-4 py-4 font-semibold whitespace-nowrap" :class="index ? 'text-muted' : 'rounded-t-2xl border-x-2 border-t-2 border-accent bg-subtle text-base'">{{ name }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="([label, cells], row) in comparison" :key="label">
          <th scope="row" class="sticky left-0 z-10 border-t border-border bg-bg py-4 pr-4 align-top font-medium">{{ label }}</th>
          <td v-for="([answer, text], index) in cells" :key="index" class="border-t border-border px-4 py-4 align-top" :class="[index ? 'text-muted' : 'border-x-2 border-x-accent bg-subtle font-medium', !index && row === comparison.length - 1 && 'rounded-b-2xl border-b-2 border-b-accent']">
            <span class="flex gap-2">
              <component :is="icons[answer]" v-if="icons[answer]" :size="18" :stroke-width="2.25" class="mt-px flex-none" :class="answer === 'yes' && 'text-accent-text'" aria-hidden="true" />
              {{ text }}
            </span>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
