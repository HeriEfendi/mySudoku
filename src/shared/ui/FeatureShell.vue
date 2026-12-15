<script setup lang="ts">
defineProps<{
  eyebrow: string
  title: string
  ariaLabel?: string
  heroAriaLabel?: string
  panelAriaLabel?: string
  unlocked?: boolean
  sidebarLayout?: boolean
}>()
</script>

<template>
  <section
    class="feature-shell"
    :class="{ 'feature-shell--sidebar': sidebarLayout }"
    :aria-label="ariaLabel ?? title"
  >
    <aside
      class="feature-hero"
      :class="{
        'feature-hero--unlocked': unlocked,
        'feature-hero--sidebar': sidebarLayout,
      }"
      :aria-label="heroAriaLabel ?? `Ringkasan ${title}`"
    >
      <header class="feature-hero__header">
        <p class="feature-hero__eyebrow">{{ eyebrow }}</p>
        <h2>{{ title }}</h2>
        <slot name="hero-header-extra" />
      </header>

      <slot name="hero" />

      <div v-if="$slots['hero-footer']" class="feature-hero__footer">
        <slot name="hero-footer" />
      </div>
    </aside>

    <section class="feature-panel" :aria-label="panelAriaLabel ?? `Konten ${title}`">
      <slot />
    </section>
  </section>
</template>
