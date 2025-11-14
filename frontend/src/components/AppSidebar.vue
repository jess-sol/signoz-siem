<script setup lang="ts">
import { ref } from 'vue'

const links = ref([
  {
    name: 'Dashboard',
    href: '/',
    icon: 'i-lucide-layout-dashboard',
  },
  {
    name: 'Cases',
    href: '/cases',
    icon: 'i-lucide-file-text',
  },
  {
    name: 'Alerts',
    href: '/alerts',
    icon: 'i-lucide-shield-alert',
  },
  {
    name: 'Rules',
    href: '/rules',
    icon: 'i-lucide-list-ordered',
  },
])
</script>

<template>
  <aside
    class="flex h-screen w-64 flex-col overflow-y-auto border-r border-sidebar-border bg-sidebar px-5 py-8"
  >
    <div class="mt-6 flex flex-1 flex-col justify-between">
      <nav class="-mx-3 space-y-6">
        <div class="space-y-3">
          <label class="px-3 text-xs font-semibold uppercase text-sidebar-foreground"
            >analytics</label
          >
          <router-link
            v-for="link in links"
            :key="link.name"
            class="flex transform items-center rounded-lg px-3 py-2 text-sidebar-foreground transition-colors duration-300 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground"
            :to="link.href"
            active-class="bg-sidebar-accent text-sidebar-accent-foreground"
          >
            <NuxtIcon :name="link.icon" class="h-5 w-5" aria-hidden="true" />
            <span class="mx-2 text-sm font-medium">{{ link.name }}</span>
          </router-link>
        </div>
      </nav>
    </div>
  </aside>
</template>

