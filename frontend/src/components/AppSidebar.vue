<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import { ShieldHalf, LayoutDashboard, FileText, ShieldAlert, ListOrdered, Settings, UserCircle, Menu, X } from 'lucide-vue-next'

const route = useRoute()
const isMobileMenuOpen = ref(false)
const pageTitle = computed(() => route.name as string || 'Dashboard')
</script>

<template>
  <div>
    <!-- Desktop Sidebar -->
    <aside class="hidden h-full w-64 flex-shrink-0 flex-col overflow-y-auto border-r border-border bg-card md:flex">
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

    <!-- Mobile Header -->
    <header class="sticky top-0 z-10 flex items-center justify-between border-b border-border bg-card px-4 py-2 md:hidden">
      <div class="flex items-center gap-2">
        <ShieldHalf class="h-6 w-6 text-primary" />
        <span class="text-lg font-bold">{{ pageTitle }}</span>
      </div>
      <button @click="isMobileMenuOpen = !isMobileMenuOpen" class="cursor-pointer">
        <Menu v-if="!isMobileMenuOpen" class="h-6 w-6" />
        <X v-else class="h-6 w-6" />
      </button>
    </header>

    <!-- Mobile Nav Menu -->
    <nav v-if="isMobileMenuOpen" class="bg-card p-4 md:hidden">
        <router-link to="/" class="nav-link" exact-active-class="router-link-active" @click="isMobileMenuOpen = false">
            <LayoutDashboard class="h-5 w-5" />
            <span>Dashboard</span>
        </router-link>
        <router-link to="/cases" class="nav-link" @click="isMobileMenuOpen = false">
            <FileText class="h-5 w-5" />
            <span>Cases</span>
        </router-link>
        <router-link to="/alerts" class="nav-link" @click="isMobileMenuOpen = false">
            <ShieldAlert class="h-5 w-5" />
            <span>Alerts</span>
        </router-link>
        <router-link to="/rules" class="nav-link" @click="isMobileMenuOpen = false">
            <ListOrdered class="h-5 w-5" />
            <span>Rules</span>
        </router-link>
        <hr class="my-2 border-border">
        <router-link to="/settings" class="nav-link" @click="isMobileMenuOpen = false">
            <Settings class="h-5 w-5" />
            <span>Settings</span>
        </router-link>
        <router-link to="/account" class="nav-link" @click="isMobileMenuOpen = false">
            <UserCircle class="h-5 w-5" />
            <span>Account</span>
        </router-link>
    </nav>
  </div>
</template>

<style scoped>
@reference "tailwindcss";
@reference "../assets/main.css";

.nav-link-header {
  @apply flex items-center gap-2 p-3 text-lg text-foreground;
}

.nav-link {
  @apply flex items-center gap-2 rounded-md p-3 text-sm font-medium transition-colors duration-200 text-muted-foreground hover:bg-secondary hover:text-foreground;
}

.router-link-active {
  @apply bg-secondary text-foreground;
}
</style>

