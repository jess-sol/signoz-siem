<script setup lang="ts">
import { VisXYContainer, VisLine, VisAxis } from '@unovis/vue'
import { timeFormat } from 'd3-time-format'

import type { TimeSeriesData } from '@/types/generated'

defineProps<{
  data: TimeSeriesData[]
  alt?: string
}>()

const y = (d: TimeSeriesData) => Number(d.value)
const x = (d: TimeSeriesData) => new Date(d.timestamp)


const tickFormat = (date: Date) => timeFormat('%b')(date)
</script>

<template>
  <VisXYContainer
    height="20rem"
    :data="data"
    :x="x"
    :y="y"
    :aria-label="alt"
  >
    <VisLine :x="x" :y="y" />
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
