<script setup lang="ts">
import { computed, onMounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useAlertStore, type AlertStatus, type AlertSeverity } from '@/stores/alerts'
import { formatDistanceToNow } from 'date-fns'
import { Clock, Server, Link, Plus } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Dropdown from '@/components/ui/Dropdown.vue'

const alertStore = useAlertStore()
const route = useRoute()

const fetchAlert = () => {
  const alertId = Number(route.params.id)
  if (!isNaN(alertId)) {
    alertStore.fetchAlertById(alertId)
  }
}

onMounted(fetchAlert)
watch(() => route.params.id, fetchAlert)

const formatAlertId = (id: number) => `ALERT-${String(id).padStart(4, '0')}`

const formatTimeAgo = (dateString: string) => {
  if (!dateString) return ''
  return formatDistanceToNow(new Date(dateString), { addSuffix: true, includeSeconds: true })
}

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

const handleLinkToCase = () => {
  console.log('Linking to an existing case...')
  // Placeholder for future implementation
}

const handleCreateCase = () => {
  console.log('Creating a new case from this alert...')
  // Placeholder for future implementation
}
</script>

<template>
  <div v-if="alertStore.selectedAlert" class="h-full flex flex-col pt-12">
    <!-- Header -->
    <div class="p-8 border-b border-border">
      <div class="flex items-center justify-between">
        <h2 class="text-2xl font-semibold">{{ alertStore.selectedAlert.title }}</h2>
        <div class="flex items-center gap-x-2">
          <Dropdown>
            <template #button>
              Actions
            </template>
            <a @click="handleLinkToCase" href="#" class="text-gray-300 block px-4 py-2 text-sm hover:bg-gray-700" role="menuitem">
              <Link class="h-4 w-4 mr-2 inline" />
              Link to Case
            </a>
            <a @click="handleCreateCase" href="#" class="text-gray-300 block px-4 py-2 text-sm hover:bg-gray-700" role="menuitem">
              <Plus class="h-4 w-4 mr-2 inline" />
              Create New Case
            </a>
          </Dropdown>
        </div>
      </div>
      <div class="flex items-center gap-x-4 mt-2 mb-1">
        <span class="font-mono text-sm text-accent">{{ formatAlertId(alertStore.selectedAlert.id) }}</span>
         <span
           class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
           :class="statusColor(alertStore.selectedAlert.status)"
         >
           {{ alertStore.selectedAlert.status }}
         </span>
         <span
           class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
           :class="severityColor(alertStore.selectedAlert.severity)"
         >
           {{ alertStore.selectedAlert.severity }}
         </span>
      </div>
      <p class="text-sm text-muted-foreground mt-2">{{ alertStore.selectedAlert.description }}</p>
       <div class="flex items-center space-x-4 text-xs text-muted-foreground mt-4">
         <span class="flex items-center gap-x-1.5">
           <Server class="h-4 w-4" />
           <span>{{ alertStore.selectedAlert.source }}</span>
         </span>
         <span class="flex items-center gap-x-1.5">
           <Clock class="h-4 w-4" />
           <span>{{ formatTimeAgo(alertStore.selectedAlert.timestamp) }}</span>
         </span>
       </div>
    </div>

    <!-- Body -->
    <div class="p-8 overflow-y-auto flex-1">
      <h3 class="font-semibold text-lg mb-4">Details</h3>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
        <div class="bg-secondary p-4 rounded-lg">
          <p class="text-muted-foreground">Status</p>
          <p class="font-semibold">{{ alertStore.selectedAlert.status }}</p>
        </div>
        <div class="bg-secondary p-4 rounded-lg">
          <p class="text-muted-foreground">Severity</p>
          <p class="font-semibold">{{ alertStore.selectedAlert.severity }}</p>
        </div>
        <div class="bg-secondary p-4 rounded-lg">
          <p class="text-muted-foreground">Source</p>
          <p class="font-semibold">{{ alertStore.selectedAlert.source }}</p>
        </div>
        <div class="bg-secondary p-4 rounded-lg">
          <p class="text-muted-foreground">Timestamp</p>
          <p class="font-semibold">{{ new Date(alertStore.selectedAlert.timestamp).toLocaleString() }}</p>
        </div>
      </div>
    </div>
  </div>
</template>
