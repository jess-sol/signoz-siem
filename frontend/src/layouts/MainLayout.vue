<script setup lang="ts">
import AppSidebar from '@/components/AppSidebar.vue'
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
