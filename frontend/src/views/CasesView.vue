<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { User, Clock, RefreshCw, MessageSquare } from 'lucide-vue-next'
import { useCaseStore, type CaseStatus, type CasePriority } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'
import Slideover from '@/components/ui/Slideover.vue'
import CaseSlideover from '@/components/cases/CaseSlideover.vue'

const caseStore = useCaseStore()
const router = useRouter()
const route = useRoute()

const isSlideoverOpen = computed(() => route.params.id != null)

onMounted(() => {
  caseStore.fetchCases()
})

const handleCaseClick = (caseId: number) => {
  router.push(`/cases/${caseId}`)
}

const closeSlideover = () => {
  router.push('/cases')
}

const formatCaseId = (id: number) => `CASE-${String(id).padStart(3, '0')}`

const statusColor = computed(() => (status: CaseStatus) => {
  switch (status) {
    case 'Resolved': return 'bg-success/20 text-success'
    case 'InProgress': return 'bg-primary/20 text-primary'
    case 'New': return 'bg-secondary/20 text-secondary-foreground'
    case 'Closed': return 'bg-muted text-muted-foreground'
    default: return 'bg-secondary text-secondary-foreground'
  }
})

const priorityColor = computed(() => (priority: CasePriority) => {
  switch (priority) {
    case 'Low': return 'bg-success/20 text-success'
    case 'Medium': return 'bg-primary/20 text-primary'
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
    <div v-if="caseStore.loading && !caseStore.cases.length">Loading cases...</div>
    <div v-else-if="caseStore.error" class="mt-4 text-destructive">{{ caseStore.error }}</div>
    <ul v-else class="space-y-4">
      <li v-for="c in caseStore.cases" :key="c.id" @click="handleCaseClick(c.id)" class="p-4 border rounded-lg card hover:bg-secondary transition-colors duration-200 cursor-pointer">
        <div class="flex justify-between items-start">
          <div>
            <div class="flex items-center gap-x-4 mb-2">
              <span class="font-mono text-sm text-accent">{{ formatCaseId(c.id) }}</span>
              <span
                class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
                :class="statusColor(c.status)"
              >
                {{ c.status }}
              </span>
              <span
                class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
                :class="priorityColor(c.priority)"
              >
                {{ c.priority }}
              </span>
            </div>
            <h2 class="font-semibold text-lg">{{ c.title }}</h2>
            <p class="text-sm text-muted-foreground mt-1">{{ c.description }}</p>
          </div>
        </div>
        <div class="flex items-center space-x-4 text-xs text-muted-foreground mt-3">
          <span class="flex items-center gap-x-1.5" :class="{ 'text-accent italic text-muted-foreground': !c.owner }">
            <User class="h-4 w-4" />
            <span>{{ c.owner || 'Unassigned' }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <Clock class="h-4 w-4" />
            <span>{{ formatTimeAgo(c.created_at) }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <RefreshCw class="h-4 w-4" />
            <span>{{ formatTimeAgo(c.updated_at) }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <MessageSquare class="h-4 w-4" />
            <span>{{ c.comments_count }}</span>
          </span>
        </div>
      </li>
    </ul>

    <Slideover v-if="isSlideoverOpen" @close="closeSlideover">
      <router-view />
    </Slideover>
  </div>
</template>

