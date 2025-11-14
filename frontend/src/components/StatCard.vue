<script setup lang="ts">

const props = defineProps({
  title: String,
  value: String,
  subtext: String,
  icon: String,
  iconClass: String,
})
</script>

<template>
  <NuxtCard class="bg-card">
    <template #header>
      <div class="flex flex-row items-center justify-between space-y-0 pb-2">
        <h3 class="text-sm font-medium">{{ title }}</h3>
        <NuxtIcon :name="icon" :class="['h-4 w-4 text-muted-foreground', iconClass]" />
      </div>
    </template>
    <div>
      <div class="text-2xl font-bold">{{ value }}</div>
      <p class="text-xs text-muted-foreground">{{ subtext }}</p>
    </div>
  </NuxtCard>
</template>
