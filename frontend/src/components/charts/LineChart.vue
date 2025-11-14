<script setup lang="ts">
import { Line } from 'vue-chartjs'
import { Chart as ChartJS, Title, Tooltip, Legend, LineElement, CategoryScale, LinearScale, PointElement } from 'chart.js'
import { defineProps } from 'vue'

ChartJS.register(Title, Tooltip, Legend, LineElement, CategoryScale, LinearScale, PointElement)

const props = defineProps({
  chartData: {
    type: Object,
    required: true,
  },
  chartOptions: {
    type: Object,
    default: () => ({
      responsive: true,
      maintainAspectRatio: false,
      scales: {
        x: {
          ticks: {
            color: 'hsl(var(--muted-foreground))',
          },
          grid: {
            color: 'hsl(var(--border))',
          },
        },
        y: {
          ticks: {
            color: 'hsl(var(--muted-foreground))',
          },
          grid: {
            color: 'hsl(var(--border))',
          },
        },
      },
      plugins: {
        legend: {
          display: false,
        },
        tooltip: {
          backgroundColor: 'hsl(var(--ui-card-bg))',
          titleColor: 'hsl(var(--ui-fg))',
          bodyColor: 'hsl(var(--ui-fg))',
          borderColor: 'hsl(var(--border))',
          borderWidth: 1,
        },
      },
    }),
  },
})
</script>

<template>
  <Line :data="chartData" :options="chartOptions" />
</template>
