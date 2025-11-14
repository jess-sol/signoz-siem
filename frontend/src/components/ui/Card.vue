<template>
  <div class="flex flex-col bg-card text-card-foreground rounded-lg border border-border shadow-sm p-4 sm:p-6">
    <header v-if="$slots.header">
      <slot name="header" />
    </header>
    <main class="flex-1">
      <slot />
    </main>
    <footer v-if="$slots.footer">
      <slot name="footer" />
    </footer>
  </div>
</template>

<script setup lang="ts">
</script>
