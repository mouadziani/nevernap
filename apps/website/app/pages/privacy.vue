<script setup lang="ts">
const title = 'NeverSnap Privacy'
const description = 'What NeverSnap stores, and why nothing leaves your computer.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
</script>

<template>
  <article class="prose mx-auto max-w-[720px] px-5 py-16 sm:py-20">
    <h1 class="text-3xl sm:text-4xl font-semibold tracking-tight">Privacy</h1>
    <p class="text-lg text-muted">NeverSnap has no account, no telemetry and no advertising. Nothing about you or your work leaves your computer.</p>
    <h2>What is stored on your computer</h2>
    <ul>
      <li>Your settings.</li>
      <li>Sessions that are active right now, so that they survive a crash. They are deleted when they end. There is no history.</li>
      <li>The original lid setting while NeverSnap changes it, so that it can be restored.</li>
      <li>A small log with times, session numbers and the reasons sessions ended. It contains no names or commands.</li>
    </ul>
    <p>When you use <code>neversnap run</code>, only the name of the program is kept with the session, never its arguments.</p>
    <h2>Network</h2>
    <p>The app works offline. The only request it can make is a check for updates. It is off unless you turn it on or choose Check Now, and it sends no identifier.</p>
    <h2>This website</h2>
    <p>This site uses no cookies, no analytics and no third-party scripts. Copy buttons write to your clipboard only when you press them.</p>
    <h2>Removing everything</h2>
    <p>Settings, then Advanced, then Uninstall deletes all data listed above.</p>
  </article>
</template>
