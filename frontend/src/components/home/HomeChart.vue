<script setup lang="ts">
import { computed } from 'vue'
import { VisXYContainer, VisLine, VisAxis, VisCrosshair, VisTooltip } from '@unovis/vue'
import { differenceInHours, format, subHours } from 'date-fns'

import type { TimeSeriesData } from '@/types/generated'

defineProps<{
  data: TimeSeriesData[]
  alt?: string
}>()

const y = (d: TimeSeriesData) => Number(d.value)
const x = (d: TimeSeriesData) => new Date(d.timestamp)
const color = (d: TimeSeriesData) => 'var(--color-primary)'

const tickValues = computed(() => {
  const now = new Date()
  return Array.from({ length: 24 }, (_, i) => subHours(now, i))
})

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

const tooltipTemplate = (d: TimeSeriesData) => {
  const date = new Date(d.timestamp)
  const formattedTime = format(date, 'HH:MM')
  const formattedValue = Number(d.value)
  return `${formattedTime}<br/><span style="color: var(--color-primary)">events: ${formattedValue}</span>`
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
    <VisLine color="var(--color-primary)" :x="x" :y="y" />
    <VisAxis
      type="x"
      :gridLine="false"
      :tickLine="true"
      :tickFormat="xTickFormat"
      :tickValues="tickValues"
    />
    <VisAxis
      type="y"
      :gridLine="false"
      :tickLine="true"
      :tickFormat="yTickFormat"
    />
    <VisCrosshair :template="tooltipTemplate" :color=color :strokeColor=color />
    <VisTooltip />
  </VisXYContainer>
</template>
<style scoped>
@reference "tailwindcss";
@reference "../../assets/main.css";

.unovis-xy-container {
  --vis-crosshair-line-stroke-color: var(--color-primary);

  --vis-axis-grid-color: var(--color-border);
  --vis-axis-tick-color: var(--color-border);
  --vis-axis-tick-label-color: var(--color-muted-foreground);

  --vis-tooltip-background-color: var(--color-background);
  --vis-tooltip-border-color: var(--color-border);
  --vis-tooltip-text-color: var(--color-foreground);
}
</style>
