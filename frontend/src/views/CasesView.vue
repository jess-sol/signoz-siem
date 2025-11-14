<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useCaseStore, type Case, type CaseStatus, type CasePriority } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'

const caseStore = useCaseStore()

onMounted(() => {
  caseStore.fetchCases()
})

const formatCaseId = (id: number) => `CASE-${String(id).padStart(3, '0')}`

const statusColor = computed(() => (status: CaseStatus) => {
  switch (status) {
    case 'Resolved': return 'bg-green-900 text-green-300'
    case 'InProgress': return 'bg-pink-900 text-pink-300'
    case 'New': return 'bg-gray-800 text-gray-400'
    case 'Closed': return 'bg-yellow-900 text-yellow-300'
    default: return 'bg-gray-700 text-gray-300'
  }
})

const priorityColor = computed(() => (priority: CasePriority) => {
  switch (priority) {
    case 'Low': return 'bg-sky-900 text-sky-300'
    case 'Medium': return 'bg-indigo-900 text-indigo-300'
    case 'High': return 'bg-orange-900 text-orange-300'
    case 'Critical': return 'bg-red-900 text-red-200'
    default: return 'bg-gray-700 text-gray-300'
  }
})

const formatTimeAgo = (dateString: string) => {
  if (!dateString) return ''
  return formatDistanceToNow(new Date(dateString), { addSuffix: true, includeSeconds: true })
}
</script>

<template>
  <div>
    <h1 class="text-3xl font-bold">Cases</h1>
    <div v-if="caseStore.loading" class="mt-4">Loading cases...</div>
    <div v-else-if="caseStore.error" class="mt-4 text-red-500">{{ caseStore.error }}</div>
    <ul v-else class="mt-4 space-y-4">
      <li v-for="c in caseStore.cases" :key="c.id" class="p-4 border rounded-lg bg-card">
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
        <div class="flex items-center space-x-4 text-xs text-muted mt-3">
          <span class="flex items-center gap-x-1.5" :class="{ 'text-accent italic text-muted-foreground': !c.owner }">
            <NuxtIcon name="i-lucide-user" class="h-4 w-4 text-muted" />
            {{ c.owner || 'Unassigned' }}
          </span>
          <span class="flex items-center gap-x-1.5">
            <NuxtIcon name="i-lucide-clock" class="h-4 w-4 text-muted" />
            {{ formatTimeAgo(c.created_at) }}
          </span>
          <span class="flex items-center gap-x-1.5">
            <NuxtIcon name="i-lucide-refresh-cw" class="h-4 w-4 text-muted" />
            {{ formatTimeAgo(c.updated_at) }}
          </span>
          <span class="flex items-center gap-x-1.5">
            <NuxtIcon name="i-lucide-message-square" class="h-4 w-4 text-muted" />
            {{ c.comments_count }}
          </span>
        </div>
      </li>
    </ul>
  </div>
</template>
