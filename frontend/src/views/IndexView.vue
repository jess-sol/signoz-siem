<script setup lang="ts">
import StatCard from '@/components/StatCard.vue'
import LineChart from '@/components/charts/LineChart.vue'

const recentEvents = [
  {
    event: 'Failed login attempt from IP 123.45.67.89',
    timestamp: '2 minutes ago',
    severity: 'critical',
  },
  {
    event: 'Unusual network traffic detected on port 8080',
    timestamp: '5 minutes ago',
    severity: 'high',
  },
  {
    event: 'User "admin" accessed sensitive file "credentials.txt"',
    timestamp: '10 minutes ago',
    severity: 'medium',
  },
]

const severityClasses = {
  critical: 'bg-destructive/20 text-destructive',
  high: 'bg-warning/20 text-warning',
  medium: 'bg-primary/20 text-primary',
}

const eventVolumeData = {
  labels: ['January', 'February', 'March', 'April', 'May', 'June', 'July'],
  datasets: [
    {
      label: 'Event Volume',
      borderColor: 'hsl(var(--primary))',
      borderWidth: 2,
      data: [65, 59, 80, 81, 56, 55, 40],
      tension: 0.4,
      pointRadius: 0,
    },
  ],
}

const alertTrendsData = {
  labels: ['January', 'February', 'March', 'April', 'May', 'June', 'July'],
  datasets: [
    {
      label: 'Alert Trends',
      borderColor: 'hsl(var(--warning))',
      borderWidth: 2,
      data: [28, 48, 40, 19, 86, 27, 90],
      tension: 0.4,
      pointRadius: 0,
    },
  ],
}
</script>

<template>
  <div class="space-y-6">
    <div>
      <h2 class="text-3xl font-bold tracking-tight">Security Dashboard</h2>
      <p class="text-muted-foreground">Real-time overview of your security posture</p>
    </div>
    <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
      <StatCard title="Total Events" value="1,234,567" subtext="+20.1% from last month" icon="i-lucide-activity" />
      <StatCard title="Active Alerts" value="57" subtext="+180.1% from last month" icon="i-lucide-alert-triangle" icon-class="text-warning" />
      <StatCard title="Open Cases" value="12" subtext="+19% from last month" icon="i-lucide-file-text" icon-class="text-primary" />
      <StatCard title="Resolved Cases" value="23" subtext="+201 since last hour" icon="i-lucide-check-circle" icon-class="text-success" />
    </div>
    <div class="grid gap-4 md:grid-cols-2">
      <NuxtCard>
        <template #header>
          <h3 class="text-base font-semibold">Event Volume</h3>
        </template>
        <div class="h-64">
          <LineChart :chart-data="eventVolumeData" />
        </div>
      </NuxtCard>
      <NuxtCard>
        <template #header>
          <h3 class="text-base font-semibold">Alert Trends</h3>
        </template>
        <div class="h-64">
          <LineChart :chart-data="alertTrendsData" />
        </div>
      </NuxtCard>
    </div>
    <NuxtCard>
      <template #header>
        <h3 class="text-base font-semibold">Recent Critical Events</h3>
      </template>
      <ul>
        <li v-for="event in recentEvents" :key="event.event" class="flex items-start justify-between border-b last:border-b-0 py-3">
          <div>
            <p class="text-sm font-medium">{{ event.event }}</p>
            <p class="text-xs text-muted-foreground">{{ event.timestamp }}</p>
          </div>
          <div :class="['rounded-full px-2 py-0.5 text-xs', severityClasses[event.severity]]">{{ event.severity }}</div>
        </li>
      </ul>
    </NuxtCard>
  </div>
</template>
