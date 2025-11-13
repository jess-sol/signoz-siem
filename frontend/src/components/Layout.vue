<script setup lang="ts">
import { RouterView, RouterLink } from 'vue-router'
import DashboardIcon from './icons/DashboardIcon.vue'
import AlertsIcon from './icons/AlertsIcon.vue'
import RulesIcon from './icons/RulesIcon.vue'
import CasesIcon from './icons/CasesIcon.vue'
</script>

<template>
  <div class="flex h-screen bg-gray-50">
    <!-- Sidebar -->
    <aside class="w-64 shrink-0 bg-gray-800 text-gray-300 flex flex-col">
      <div class="h-16 flex items-center justify-center text-2xl font-semibold text-white border-b border-gray-700">
        Signoz SIEM
      </div>
      <nav class="flex-grow p-4 space-y-2">
        <RouterLink
          to="/dashboard"
          class="flex items-center gap-3 px-4 py-2 rounded-lg hover:bg-gray-700 hover:text-white transition-colors duration-200"
          active-class="bg-gray-900 text-white"
        >
          <DashboardIcon />
          <span>Dashboard</span>
        </RouterLink>
        <RouterLink
          to="/cases"
          class="flex items-center gap-3 px-4 py-2 rounded-lg hover:bg-gray-700 hover:text-white transition-colors duration-200"
          active-class="bg-gray-900 text-white"
        >
          <CasesIcon />
          <span>Cases</span>
        </RouterLink>
        <RouterLink
          to="/alerts"
          class="flex items-center gap-3 px-4 py-2 rounded-lg hover:bg-gray-700 hover:text-white transition-colors duration-200"
          active-class="bg-gray-900 text-white"
        >
          <AlertsIcon />
          <span>Alerts</span>
        </RouterLink>
        <RouterLink
          to="/rules"
          class="flex items-center gap-3 px-4 py-2 rounded-lg hover:bg-gray-700 hover:text-white transition-colors duration-200"
          active-class="bg-gray-900 text-white"
        >
          <RulesIcon />
          <span>Rules</span>
        </RouterLink>
      </nav>
    </aside>

    <!-- Main Content -->
    <div class="flex-1 flex flex-col overflow-hidden">
      <!-- Top Bar -->
      <header class="bg-white shadow-sm p-4 border-b border-gray-200">
        <h2 class="text-xl font-semibold text-gray-800">
          {{ $route.name?.toString().charAt(0).toUpperCase() + $route.name?.toString().slice(1) }}
        </h2>
      </header>
      <!-- Content Area -->
      <main class="p-6 flex-1 overflow-y-auto">
        <RouterView />
      </main>
    </div>
  </div>
</template>
