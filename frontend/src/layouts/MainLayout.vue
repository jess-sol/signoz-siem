<script setup lang="ts">
import AppSidebar from '@/components/AppSidebar.vue'
</script>

<template>
  <div class="flex min-h-screen w-full bg-background text-foreground">
    <AppSidebar />
    <div class="flex flex-1 flex-col">
      <header class="sticky top-0 z-10 flex h-14 items-center gap-4 border-b bg-card px-6">
        <h1 class="text-xl font-semibold">Security Information & Event Management</h1>
      </header>
      <main class="flex-1 overflow-y-auto p-6">
        <router-view />
      </main>
    </div>
  </div>
</template>