<script setup lang="ts">
const title = 'NeverNap Privacy'
const description = 'What the NeverNap app stores on your computer, and what this website measures if you allow it.'
useSeoMeta({ title, description, ogTitle: title, ogDescription: description })
</script>

<template>
  <article class="prose mx-auto max-w-[720px] px-5 py-16 sm:py-20">
    <h1 class="text-3xl sm:text-4xl font-semibold tracking-tight">Privacy</h1>
    <p class="text-lg text-muted">The NeverNap app has no account, no telemetry and no advertising. Nothing about you or your work leaves your computer.</p>
    <h2>What is stored on your computer</h2>
    <ul>
      <li>Your settings.</li>
      <li>Sessions that are active right now, so that they survive a crash. They are deleted when they end. There is no history.</li>
      <li>The original lid setting while NeverNap changes it, so that it can be restored.</li>
      <li>A small log with times, session numbers and the reasons sessions ended. It contains no names or commands.</li>
    </ul>
    <p>When you use <code>nevernap run</code>, only the name of the program is kept with the session, never its arguments.</p>
    <h2>Network</h2>
    <p>The app works offline. The only request it can make is a check for updates. It is off unless you turn it on or choose Check Now, and it sends no identifier.</p>
    <h2 id="website">This website</h2>
    <p>This site uses Google Analytics only if you accept it. Until then, nothing is loaded from Google and no cookies are set.</p>
    <p>If you accept, Google receives the pages you visit, the links you follow, your browser and device type, and your approximate location. It sets cookies whose names start with <code>_ga</code>. Advertising features are turned off. To change your mind, choose Cookies at the bottom of any page. Declining deletes those cookies.</p>
    <p>Your answer and your light or dark choice are kept in your browser. Copy buttons write to your clipboard only when you press them.</p>
    <h2>Removing everything</h2>
    <p>Settings, then Advanced, then Uninstall deletes all data listed above.</p>
  </article>
</template>
