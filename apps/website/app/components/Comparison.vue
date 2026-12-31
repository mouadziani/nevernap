<script setup lang="ts">
import { Check, Minus, X } from '@lucide/vue'
import { Logo } from '@nevernap/ui'
import type { Component } from 'vue'
import { apps, comparison, type Cell } from '~/data/comparison'

const icons: Partial<Record<Cell[0], Component>> = { yes: Check, partly: Minus, no: X }
const other = ref(1)
</script>

<template>
  <div>
    <fieldset class="mb-6 flex flex-wrap gap-2 xl:hidden">
      <legend class="mb-3 text-sm text-muted">Compare NeverNap with</legend>
      <label v-for="({ name }, index) in apps.slice(1)" :key="name" class="flex h-10 items-center rounded-full border border-border px-4 text-sm font-medium text-muted has-checked:border-text has-checked:bg-text has-checked:text-bg has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent-text"><input v-model="other" type="radio" name="other-app" :value="index + 1" class="sr-only" />{{ name }}</label>
    </fieldset>
    <div class="overflow-x-auto" role="region" aria-label="NeverNap compared with other apps" tabindex="0">
      <table class="w-full table-fixed border-separate border-spacing-0 text-left text-sm leading-5">
        <thead>
          <tr>
            <td class="w-[28%] xl:w-[19%]"></td>
            <th v-for="({ name }, index) in apps" :key="name" scope="col" class="px-2.5 align-bottom font-semibold wrap-anywhere sm:px-4" :class="index ? ['pt-5 pb-5 text-muted max-[22rem]:text-xs', index !== other && 'max-xl:hidden'] : 'rounded-t-2xl bg-subtle pt-5 pb-5 text-base xl:w-[20%] xl:px-6 xl:text-lg'">
              <span class="flex items-center gap-2.5"><span v-if="!index" class="hidden size-8 flex-none place-items-center rounded-[8px] bg-accent text-on-accent xl:grid"><Logo class="size-6" awake /></span>{{ name }}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="[label, cells] in comparison" :key="label">
            <th scope="row" class="border-t border-border py-4 pr-3 align-top font-medium xl:pr-6 xl:text-[15px]">{{ label }}</th>
            <td v-for="([answer, text], index) in cells" :key="index" class="border-t border-border px-2.5 py-4 align-top sm:px-4" :class="index ? ['text-muted', index !== other && 'max-xl:hidden'] : 'bg-subtle font-medium xl:px-6 xl:text-[15px]'">
              <span class="flex gap-2.5 max-sm:flex-col max-sm:gap-1.5">
                <span v-if="icons[answer]" class="grid size-5 flex-none place-items-center rounded-full" :class="answer === 'yes' ? (index ? 'bg-(--ns-well) text-text' : 'bg-accent text-on-accent') : 'border border-border'"><component :is="icons[answer]" :size="13" :stroke-width="3" aria-hidden="true" /></span>
                {{ text }}
              </span>
            </td>
          </tr>
        </tbody>
        <tfoot>
          <tr>
            <td class="border-t border-border"></td>
            <td class="rounded-b-2xl border-t border-border bg-subtle px-2.5 py-5 sm:px-4 xl:px-6"><NuxtLink to="/#download" class="ns-button ns-button-primary h-10 px-4 text-sm max-sm:w-full max-sm:px-0">Download</NuxtLink></td>
            <td class="border-t border-border xl:hidden"></td>
            <td class="border-t border-border max-xl:hidden" colspan="5"></td>
          </tr>
        </tfoot>
      </table>
    </div>
  </div>
</template>
