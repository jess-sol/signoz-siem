<script setup lang="ts">
import { VisXYContainer, VisLine, VisAxis } from '@unovis/vue'
import { differenceInHours } from 'date-fns'

import type { TimeSeriesData } from '@/types/generated'

defineProps<{
  data: TimeSeriesData[]
  alt?: string
}>()

const y = (d: TimeSeriesData) => Number(d.value)
const x = (d: TimeSeriesData) => new Date(d.timestamp)

const xTickFormat = (date: Date) => {
  const hours = differenceInHours(new Date(), date)
  return `-${hours}h`
}
const yTickFormat = (value: number) => {
  if (value >= 1000) {
    return `${(value / 1000).toFixed(1)}k`
  }
  return value.toString()
}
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
    <VisAxis
      type="x"
      :gridLine="false"
      :tickLine="true"
      :tickFormat="xTickFormat"
      :numTicks="24"
    />
    <VisAxis
      type="y"
      :gridLine="false"
      :tickLine="true"
      :tickFormat="yTickFormat"
    />
  </VisXYContainer>
</template>
<style scoped>
@reference "tailwindcss";
@reference "../../assets/main.css";

.unovis-xy-container {
  --vis-line-stroke-color: var(--color-primary);
  --vis-crosshair-line-stroke-color: var(--color-primary);
  --vis-crosshair-circle-stroke-color: var(--color-background);

  --vis-axis-grid-color: var(--color-border);
  --vis-axis-tick-color: var(--color-border);
  --vis-axis-tick-label-color: var(--color-muted-foreground);

  --vis-tooltip-background-color: var(--color-background);
  --vis-tooltip-border-color: var(--color-border);
  --vis-tooltip-text-color: var(--color-foreground);
}
</style>
