<script setup lang="ts">
import { onMounted } from 'vue'
import { storeToRefs } from 'pinia'
import { useDashboardStore } from '@/stores/dashboard'
import StatCard from '@/components/home/StatCard.vue'
import HomeChart from '@/components/home/HomeChart.vue'
import Card from '@/components/ui/Card.vue'

const dashboardStore = useDashboardStore()
const { fetchDashboardMetrics } = dashboardStore
const {
  loading,
  eventVolume,
  alertTrends,
  recentEvents,
  stats,
} = storeToRefs(dashboardStore)

onMounted(() => {
  fetchDashboardMetrics()
})

const severityClasses: { [key: string]: string } = {
  critical: 'bg-destructive/20 text-destructive',
  high: 'bg-warning/20 text-warning',
  medium: 'bg-primary/20 text-primary',
}
</script>

<template>
  <div class="flex flex-col gap-y-6">
    <div>
      <h2 class="text-3xl font-bold tracking-tight">Security Dashboard</h2>
      <p class="text-muted-foreground">Real-time overview of your security posture</p>
    </div>
    <div v-if="loading">Loading...</div>
    <template v-else>
      <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        <StatCard title="Total Events" :value="stats.totalEvents.value" :subtext="stats.totalEvents.subtext" icon="i-lucide-activity" />
        <StatCard title="Active Alerts" :value="stats.activeAlerts.value" :subtext="stats.activeAlerts.subtext" icon="i-lucide-shield-alert" icon-class="text-warning" />
        <StatCard title="Open Cases" :value="stats.openCases.value" :subtext="stats.openCases.subtext" icon="i-lucide-file-text" icon-class="text-accent" />
        <StatCard title="Resolved Cases" :value="stats.resolvedCases.value" :subtext="stats.resolvedCases.subtext" icon="i-lucide-shield-check" icon-class="text-success" />
      </div>
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <Card>
          <template #header>
            <h3 class="text-xl font-semibold">
              Event Volume
            </h3>
          </template>
          <HomeChart :data="eventVolume" alt="security squiggles 😎" />
        </Card>
        <Card>
          <template #header>
            <h3 class="text-xl font-semibold">
              Alert Trends
            </h3>
          </template>
          <HomeChart :data="alertTrends" alt="security squiggles 😎" />
        </Card>
      </div>

      <Card class="rounded-sm">
        <template #header>
          <h3 class="text-base font-semibold">Recent Critical Events</h3>
        </template>
        <template #default>
          <ul class="-mx-4 sm:-mx-6">
            <li v-for="event in recentEvents" :key="event.event" class="flex items-start justify-between border-b last:border-b-0 py-3 px-4 sm:px-6">
              <div>
                <p class="text-sm font-medium">{{ event.event }}</p>
                <p class="text-xs text-muted-foreground">{{ event.timestamp }}</p>
              </div>
              <div :class="['rounded-full px-2 py-0.5 text-xs', severityClasses[event.severity]]">{{ event.severity }}</div>
            </li>
          </ul>
        </template>
      </Card>
    </template>
  </div>
</template>
