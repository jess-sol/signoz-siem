<template>
  <div class="w-full flex flex-col bg-card text-card-foreground border border-border shadow-sm">
    <header v-if="$slots.header">
      <slot name="header" />
    </header>
    <main>
      <slot />
    </main>
    <footer v-if="$slots.footer">
      <slot name="footer" />
    </footer>
  </div>
</template>

<script setup lang="ts">
</script>
