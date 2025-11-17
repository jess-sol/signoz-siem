<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { useAlertStore, type AlertStatus, type AlertSeverity } from '@/stores/alerts'
import { formatDistanceToNow } from 'date-fns'
import { Clock, Server } from 'lucide-vue-next'
import Slideover from '@/components/ui/Slideover.vue'

const alertStore = useAlertStore()
const router = useRouter()
const route = useRoute()

const isSlideoverOpen = computed(() => route.params.id != null)

onMounted(() => {
  alertStore.fetchAlerts()
})

const handleAlertClick = (alertId: string) => {
  router.push(`/alerts/${alertId}`)
}

const closeSlideover = () => {
  router.push('/alerts')
}

const formatAlertId = (uid: string) => `ALERT-${uid.substring(0, 8).toUpperCase()}`

const statusColor = computed(() => (status: AlertStatus) => {
  switch (status) {
    case 'Resolved': return 'bg-success/20 text-success'
    case 'InProgress': return 'bg-primary/20 text-primary'
    case 'New': return 'bg-secondary/20 text-secondary-foreground'
    case 'Acknowledged': return 'bg-yellow-500/20 text-yellow-500'
    default: return 'bg-secondary text-secondary-foreground'
  }
})

const severityColor = computed(() => (severity: AlertSeverity) => {
  switch (severity) {
    case 'Low': return 'bg-blue-500/20 text-blue-500'
    case 'Medium': return 'bg-yellow-500/20 text-yellow-500'
    case 'High': return 'bg-warning/20 text-warning'
    case 'Critical': return 'bg-destructive/20 text-destructive'
    default: return 'bg-secondary text-secondary-foreground'
  }
})

const formatTimeAgo = (dateString: string) => {
  if (!dateString) return ''
  return formatDistanceToNow(new Date(dateString), { addSuffix: true, includeSeconds: true })
}
</script>

<template>
  <div>
    <div v-if="alertStore.loading && !alertStore.alerts.length">Loading alerts...</div>
    <div v-else-if="alertStore.error" class="text-destructive">{{ alertStore.error }}</div>
    <ul v-else class="space-y-4">
      <li v-for="alert in alertStore.alerts" :key="alert.uid" @click="handleAlertClick(alert.uid)" class="p-4 border rounded-lg card hover:bg-secondary transition-colors duration-200 cursor-pointer">
        <div class="flex justify-between items-start">
          <div>
            <div class="flex items-center gap-x-4 mb-2">
              <span class="font-mono text-sm text-accent">{{ formatAlertId(alert.uid) }}</span>
              <span
                class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
                :class="statusColor(alert.status)"
              >
                {{ alert.status }}
              </span>
              <span
                class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
                :class="severityColor(alert.severity)"
              >
                {{ alert.severity }}
              </span>
            </div>
            <h2 class="font-semibold text-lg">{{ alert.title }}</h2>
            <p class="text-sm text-muted-foreground mt-1">{{ alert.description }}</p>
          </div>
        </div>
        <div class="flex items-center space-x-4 text-xs text-muted-foreground mt-3">
          <span class="flex items-center gap-x-1.5">
            <Server class="h-4 w-4" />
            <span>{{ alert.source }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <Clock class="h-4 w-4" />
            <span>{{ formatTimeAgo(alert.timestamp) }}</span>
          </span>
        </div>
      </li>
    </ul>
    <Slideover v-if="isSlideoverOpen" @close="closeSlideover">
      <router-view />
    </Slideover>
  </div>
</template>
