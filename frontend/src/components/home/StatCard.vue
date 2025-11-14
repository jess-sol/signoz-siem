<script setup lang="ts">
import { computed } from 'vue'
import { icons } from 'lucide-vue-next'
import Card from '@/components/ui/Card.vue'

const props = defineProps({
  title: String,
  value: String,
  subtext: String,
  icon: String,
  iconClass: String,
})

const LucideIcon = computed(() => {
  const iconName = props.icon?.replace('i-lucide-', '')
  if (!iconName)
    return null
  const pascalCaseName = iconName
    .split('-')
    .map(word => word.charAt(0).toUpperCase() + word.slice(1))
    .join('')
  // @ts-expect-error - icons is not typed
  return icons[pascalCaseName]
})
</script>

<template>
  <Card class="rounded-sm">
    <template #header>
      <div class="flex flex-row items-center justify-between space-y-0">
        <h3 class="text-md font-medium">{{ title }}</h3>
        <component :is="LucideIcon" :class="['h-4 w-4', iconClass || 'text-muted-foreground']" />
      </div>
    </template>
    <div>
      <div class="text-2xl font-bold">{{ value }}</div>
      <p class="text-xs text-muted-foreground">{{ subtext }}</p>
    </div>
  </Card>
</template>
