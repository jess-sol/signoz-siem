<script setup lang="ts">
import { ShieldHalf, LayoutDashboard, FileText, ShieldAlert, ListOrdered, Settings, UserCircle } from 'lucide-vue-next'
</script>

<template>
  <aside class="flex h-full w-64 flex-shrink-0 flex-col overflow-y-auto border-r border-border bg-card">
    <div class="flex flex-1 flex-col justify-between">
      <nav class="flex flex-col">
        <div class="nav-link-header">
          <ShieldHalf class="h-5 w-5 text-primary" />
          <span class="font-bold">Signoz SIEM</span>
        </div>
        <router-link to="/" class="nav-link" exact-active-class="router-link-active">
          <LayoutDashboard class="h-5 w-5" />
          <span>Dashboard</span>
        </router-link>
        <router-link to="/cases" class="nav-link">
          <FileText class="h-5 w-5" />
          <span>Cases</span>
        </router-link>
        <router-link to="/alerts" class="nav-link">
          <ShieldAlert class="h-5 w-5" />
          <span>Alerts</span>
        </router-link>
        <router-link to="/rules" class="nav-link">
          <ListOrdered class="h-5 w-5" />
          <span>Rules</span>
        </router-link>
      </nav>

      <div class="p-4">
        <router-link to="/settings" class="nav-link">
          <Settings class="h-5 w-5" />
          <span>Settings</span>
        </router-link>
        <router-link to="/account" class="nav-link">
          <UserCircle class="h-5 w-5" />
          <span>Account</span>
        </router-link>
      </div>
    </div>
  </aside>
</template>

<style scoped>
@reference "tailwindcss";
@reference "../assets/main.css";

.nav-link-header {
  @apply flex items-center gap-2 p-3 text-lg text-foreground;
}

.nav-link {
  @apply flex items-center gap-2 p-3 text-sm font-medium transition-colors duration-200 text-muted-foreground hover:bg-secondary hover:text-foreground;
}

.router-link-active {
  @apply bg-secondary text-foreground;
}
</style>

