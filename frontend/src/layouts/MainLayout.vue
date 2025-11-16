<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import AppSidebar from '@/components/AppSidebar.vue'

const route = useRoute()
const pageTitle = computed(() => {
  if (route.name === 'Case Details' && route.params.id) {
    return `Case #${route.params.id}`
  }
  const matched = route.matched
  for (let i = matched.length - 1; i >= 0; i--) {
    const record = matched[i]
    if (record && record.name) {
      return record.name as string
    }
  }
  return 'Security Information & Event Management'
})
</script>

<template>
  <div class="flex h-screen flex-col bg-background text-foreground md:flex-row">
    <AppSidebar />
    <div class="flex flex-1 flex-col overflow-y-auto">
      <header class="sticky top-0 z-10 hidden items-center gap-4 border-b border-border bg-card px-6 py-4 md:flex">
        <h1 class="text-xl font-semibold">{{ pageTitle }}</h1>
      </header>
      <main class="flex-1 p-6">
        <router-view />
      </main>
    </div>
  </div>
</template>
