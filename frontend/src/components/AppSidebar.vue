<script setup lang="ts">
</script>

<template>
  <aside>
    <div class="flex flex-1 flex-col justify-between">
      <nav>
        <router-link to="/" class="nav-link">
          <NuxtIcon name="i-lucide-shield-half" class="h-5 w-5 logo-icon" />
          <span>Signoz SIEM</span>
        </router-link>
        <router-link to="/cases" class="nav-link">
          <NuxtIcon name="i-lucide-file-text" class="h-5 w-5" aria-hidden="true" />
          <span>Cases</span>
        </router-link>
        <router-link to="/alerts" class="nav-link">
          <NuxtIcon name="i-lucide-shield-alert" class="h-5 w-5" aria-hidden="true" />
          <span>Alerts</span>
        </router-link>
        <router-link to="/rules" class="nav-link">
          <NuxtIcon name="i-lucide-list-ordered" class="h-5 w-5" aria-hidden="true" />
          <span>Rules</span>
        </router-link>
      </nav>

      <div>
        <router-link to="/settings" class="nav-link">
          <NuxtIcon name="i-lucide-settings" class="h-5 w-5" aria-hidden="true" />
          <span>Settings</span>
        </router-link>
        <router-link to="/account" class="nav-link">
          <NuxtIcon name="i-lucide-user-circle" class="h-5 w-5" aria-hidden="true" />
          <span>Account</span>
        </router-link>
      </div>
    </div>
  </aside>
</template>

<style scoped>
@reference "tailwindcss";

aside {
  @apply flex h-full w-64 flex-col overflow-y-auto border-r;
  background-color: var(--ui-sidebar-bg);
}

.logo-icon {
  color: var(--ui-accent);
}

.nav-link {
  @apply flex transform items-center py-3 px-8 transition-colors duration-300; /*hover:bg-sidebar-accent hover:text-sidebar-accent-foreground;*/
  color: hsl(210 20% 92%);
  background-color: var(--ui-sidebar-bg);
  /*background-color: hsl(210 25% 14%);*/
}

.nav-link span {
  @apply mx-2 text-sm font-medium;
}

.nav-link.router-link-exact-active {
  color: hsl(210 20% 92%);
  background-color: hsl(210 25% 14%);
}
</style>

