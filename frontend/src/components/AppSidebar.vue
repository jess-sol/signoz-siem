<script setup lang="ts">
// TODO: Replace span with a proper icon component from lucide-vue-next
</script>

<template>
  <aside class="flex h-full w-64 flex-shrink-0 flex-col overflow-y-auto border-r border-border bg-card">
    <div class="flex flex-1 flex-col justify-between">
      <nav class="flex flex-col space-y-2 p-4">
        <router-link to="/" class="nav-link-header">
          <span class="h-5 w-5 text-primary">[S]</span>
          <span class="font-bold">Signoz SIEM</span>
        </router-link>
        <router-link to="/cases" class="nav-link">
          <span class="h-5 w-5">[C]</span>
          <span>Cases</span>
        </router-link>
        <router-link to="/alerts" class="nav-link">
          <span class="h-5 w-5">[A]</span>
          <span>Alerts</span>
        </router-link>
        <router-link to="/rules" class="nav-link">
          <span class="h-5 w-5">[R]</span>
          <span>Rules</span>
        </router-link>
      </nav>

      <div class="p-4">
        <router-link to="/settings" class="nav-link">
          <span class="h-5 w-5">[S]</span>
          <span>Settings</span>
        </router-link>
        <router-link to="/account" class="nav-link">
          <span class="h-5 w-5">[A]</span>
          <span>Account</span>
        </router-link>
      </div>
    </div>
  </aside>
</template>

<style lang="postcss" scoped>
.nav-link-header {
  @apply flex items-center gap-2 px-4 py-2 text-lg text-foreground;
}

.nav-link {
  @apply flex items-center gap-2 rounded-md px-4 py-2 text-sm font-medium text-muted-foreground transition-colors duration-200 hover:bg-secondary hover:text-foreground;
}

.nav-link.router-link-exact-active {
  @apply bg-secondary text-foreground;
}
</style>

