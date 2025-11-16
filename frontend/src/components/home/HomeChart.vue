<script setup lang="ts">
import { VisXYContainer, VisLine, VisAxis } from '@unovis/vue'
import { Axis } from '@unovis/ts'
import { timeFormat } from 'd3-time-format'

defineProps<{
  data: { timestamp: string, value: number }[]
  alt?: string
}>()

const tickFormat = (date: Date) => timeFormat('%b')(date)
</script>

<template>
  <VisXYContainer
    height="20rem"
    :data="data"
    :x="(d: any) => d.timestamp"
    :y="(d: any) => d.value"
    :aria-label="alt"
  >
    <VisLine :x="(d: any) => d.timestamp" :y="(d: any) => d.value" />
    <VisAxis type="x" :tick-format="tickFormat" />
    <VisAxis type="y" />
  </VisXYContainer>
</template>
<style scoped>
.unovis-xy-container {
  --vis-line-stroke-color: hsl(var(--primary));
  --vis-crosshair-line-stroke-color: hsl(var(--primary));
  --vis-crosshair-circle-stroke-color: hsl(var(--background));

  --vis-axis-grid-color: hsl(var(--border));
  --vis-axis-tick-color: hsl(var(--border));
  --vis-axis-tick-label-color: hsl(var(--muted-foreground));

  --vis-tooltip-background-color: hsl(var(--background));
  --vis-tooltip-border-color: hsl(var(--border));
  --vis-tooltip-text-color: hsl(var(--foreground));
}
</style>
