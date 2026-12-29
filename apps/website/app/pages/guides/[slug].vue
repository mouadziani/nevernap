<script setup lang="ts">
import { guides } from '~/data/guides'

const slug = useRoute().params.slug
const guide = guides.find((entry) => entry.slug === slug)!
if (!guide) throw createError({ statusCode: 404, fatal: true })
const others = guides.filter((entry) => entry !== guide)
const path = `/guides/${guide.slug}`
useSeo(guide.title, guide.description, [
  { '@type': 'TechArticle', headline: guide.heading, description: guide.description, url: address(path), image: `${site}/og.png`, inLanguage: 'en', author: { '@type': 'Organization', name: 'NeverNap', url: address('/') } },
  breadcrumbs(['Guides', '/guides'], [guide.title, path]),
])
</script>

<template>
  <article class="prose mx-auto max-w-[720px] px-5 py-12 sm:py-16">
    <p class="text-sm text-muted"><NuxtLink to="/guides">Guides</NuxtLink></p>
    <h1 class="mt-3 text-3xl leading-tight font-semibold tracking-tight sm:text-4xl">{{ guide.heading }}</h1>
    <p class="text-lg leading-8 text-pretty">{{ guide.answer }}</p>
    <section v-for="{ title, text, code, after } in guide.sections" :key="title">
      <h2>{{ title }}</h2>
      <p v-for="paragraph in text" :key="paragraph">{{ paragraph }}</p>
      <pre v-if="code" tabindex="0"><code>{{ code }}</code></pre>
      <p v-if="after">{{ after }}</p>
    </section>
    <p class="mt-10!"><NuxtLink to="/downloads" class="ns-button ns-button-primary h-11 px-6 text-base no-underline!">Download NeverNap</NuxtLink></p>
    <p class="text-sm text-muted">Free and open source. To see how it differs from other apps, read the <NuxtLink to="/compare">comparison</NuxtLink>.</p>
    <h2>Sources</h2>
    <ul><li v-for="[name, url] in guide.sources" :key="url"><a :href="url">{{ name }}</a></li></ul>
    <h2>More guides</h2>
    <ul><li v-for="other in others" :key="other.slug"><NuxtLink :to="`/guides/${other.slug}`">{{ other.title }}</NuxtLink></li></ul>
  </article>
</template>
