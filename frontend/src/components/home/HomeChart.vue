<script setup lang="ts">
import { VisXYContainer, VisLine, VisAxis } from '@unovis/vue'

defineProps<{
  data: { name: string, total: number }[]
}>()
</script>

<template>
  <VisXYContainer
    height="20rem"
    :data="data"
    :x="(d: any) => d.name"
    :y="(d: any) => d.total"
  >
    <VisLine :x="(d: any) => d.name" :y="(d: any) => d.total" />
    <VisAxis type="x" />
    <VisAxis type="y" />
  </VisXYContainer>
</template>
<style scoped>
.unovis-xy-container {
  --vis-crosshair-line-stroke-color: var(--ui-primary);
  --vis-crosshair-circle-stroke-color: var(--ui-bg);

  --vis-axis-grid-color: var(--ui-border);
  --vis-axis-tick-color: var(--ui-border);
  --vis-axis-tick-label-color: var(--ui-text-dimmed);

  --vis-tooltip-background-color: var(--ui-bg);
  --vis-tooltip-border-color: var(--ui-border);
  --vis-tooltip-text-color: var(--ui-text-highlighted);
}
</style>
