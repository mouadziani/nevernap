<script setup lang="ts">
const title = 'NeverSnap Changelog'
const description = 'What is new in NeverSnap.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
</script>

<template>
  <article class="prose mx-auto max-w-[720px] px-5 py-16 sm:py-20">
    <h1 class="text-3xl sm:text-4xl font-semibold tracking-tight">Changelog</h1>
    <h2>0.1.0, not yet released</h2>
    <ul>
      <li>Timed, unlimited and process sessions, several at the same time.</li>
      <li>Ends sessions when the charger is disconnected, at a battery level you choose, or when your computer gets too hot.</li>
      <li>Optional operation with the lid closed, confirmed on your own computer.</li>
      <li>Command line tool with JSON output, and an MCP server for AI agents.</li>
      <li>A watchdog that restores power settings after a crash.</li>
    </ul>
  </article>
</template>
