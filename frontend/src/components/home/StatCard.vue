<script setup lang="ts">
import Card from '@/components/ui/Card.vue'

const props = defineProps({
  title: String,
  value: String,
  subtext: String,
  icon: String,
  iconClass: String,
})
</script>

<template>
  <Card class="bg-card rounded-sm">
    <template #header>
      <div class="flex flex-row items-center justify-between space-y-0">
        <h3 class="text-md font-medium">{{ title }}</h3>
        <!-- TODO: Replace with a proper lucide-vue-next icon -->
        <span :class="['h-4 w-4', iconClass || 'text-muted-foreground']">[I]</span>
      </div>
    </template>
    <div>
      <div class="text-2xl font-bold">{{ value }}</div>
      <p class="text-xs text-muted-foreground">{{ subtext }}</p>
    </div>
  </Card>
</template>
