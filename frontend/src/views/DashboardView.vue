<script setup lang="ts">
import StatCard from '@/components/StatCard.vue'
import HomeChart from '@/components/home/HomeChart.vue'
import Card from '@/components/ui/Card.vue'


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

const eventVolumeData = [
  { name: new Date('2023-01-01'), total: 65 },
  { name: new Date('2023-02-01'), total: 59 },
  { name: new Date('2023-03-01'), total: 80 },
  { name: new Date('2023-04-01'), total: 81 },
  { name: new Date('2023-05-01'), total: 56 },
  { name: new Date('2023-06-01'), total: 55 },
  { name: new Date('2023-07-01'), total: 40 },
  { name: new Date('2023-08-01'), total: 62 },
  { name: new Date('2023-09-01'), total: 75 },
  { name: new Date('2023-10-01'), total: 90 },
  { name: new Date('2023-11-01'), total: 85 },
  { name: new Date('2023-12-01'), total: 105 },
]

const alertTrendsData = [
  { name: new Date('2023-01-01'), total: 28 },
  { name: new Date('2023-02-01'), total: 48 },
  { name: new Date('2023-03-01'), total: 40 },
  { name: new Date('2023-04-01'), total: 19 },
  { name: new Date('2023-05-01'), total: 86 },
  { name: new Date('2023-06-01'), total: 27 },
  { name: new Date('2023-07-01'), total: 90 },
  { name: new Date('2023-08-01'), total: 45 },
  { name: new Date('2023-09-01'), total: 60 },
  { name: new Date('2023-10-01'), total: 78 },
  { name: new Date('2023-11-01'), total: 55 },
  { name: new Date('2023-12-01'), total: 95 },
]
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
      <StatCard title="Open Cases" value="12" subtext="+19% from last month" icon="i-lucide-file-text" icon-class="text-accent" />
      <StatCard title="Resolved Cases" value="23" subtext="+201 since last hour" icon="i-lucide-check-circle" icon-class="text-success" />
    </div>
    <div class="grid grid-cols-2 gap-4">
      <Card>
        <template #header>
          <h3 class="text-xl font-semibold">
            Event Volume
          </h3>
        </template>
        <HomeChart :data="eventVolumeData" />
      </Card>
      <Card>
        <template #header>
          <h3 class="text-xl font-semibold">
            Alert Trends
          </h3>
        </template>
        <HomeChart :data="alertTrendsData" />
      </Card>
    </div>

    <Card class="rounded-sm">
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
    </Card>
  </div>
</template>
