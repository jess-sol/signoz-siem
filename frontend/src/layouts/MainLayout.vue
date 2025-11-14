<script setup lang="ts">
import AppSidebar from '@/components/AppSidebar.vue'
</script>

<template>
  <div class="flex w-full bg-background text-foreground">
    <div class="fixed top-0 left-0 h-screen">
      <AppSidebar />
    </div>
    <div class="flex flex-1 flex-col ml-64"> <!-- Offset for the fixed sidebar -->
      <header class="sticky top-0 z-10 flex h-14 items-center gap-4 bg-card px-6">
        <h1 class="text-xl font-semibold">Security Information & Event Management</h1>
      </header>
      <main class="flex-1 p-6">
        <router-view />
      </main>
    </div>
  </div>
</template>