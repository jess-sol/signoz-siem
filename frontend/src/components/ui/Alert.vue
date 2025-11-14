<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, CheckCircle } from 'lucide-vue-next'

interface Props {
  variant?: 'default' | 'destructive'
}

const props = withDefaults(defineProps<Props>(), {
  variant: 'default',
})

const alertClasses = computed(() => {
  return {
    'bg-background text-foreground': props.variant === 'default',
    'bg-destructive/20 text-destructive border-destructive/50': props.variant === 'destructive',
  }
})
</script>

<template>
  <div class="relative w-full rounded-lg border px-4 py-3 text-sm" :class="alertClasses">
    <div class="flex items-center gap-x-2">
      <CheckCircle v-if="variant === 'default'" class="h-4 w-4" />
      <AlertCircle v-if="variant === 'destructive'" class="h-4 w-4" />
      <slot />
    </div>
  </div>
</template>
