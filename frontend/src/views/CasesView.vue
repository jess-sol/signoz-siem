<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useCaseStore, type Case } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'

const caseStore = useCaseStore()

onMounted(() => {
  caseStore.fetchCases()
})

const statusColor = computed(() => {
  return (status: Case['status']) => {
    switch (status) {
      case 'Open':
        return 'bg-green-500'
      case 'InProgress':
        return 'bg-yellow-500'
      case 'Closed':
        return 'bg-red-500'
      default:
        return 'bg-gray-500'
    }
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
      <li v-for="c in caseStore.cases" :key="c.id" class="p-4 border rounded-lg flex justify-between items-center bg-card">
        <div>
          <h2 class="font-semibold">{{ c.title }}</h2>
          <p class="text-sm text-gray-400">{{ c.description }}</p>
          <div class="flex space-x-4 text-xs text-gray-500 mt-2">
            <span>Created: {{ formatTimeAgo(c.created_at) }}</span>
            <span>Last Updated: {{ formatTimeAgo(c.updated_at) }}</span>
          </div>
        </div>
        <span
          class="inline-block px-2 py-1 text-xs font-semibold text-white rounded-full"
          :class="statusColor(c.status)"
        >
          {{ c.status.toLowerCase() }}
        </span>
      </li>
    </ul>
  </div>
</template>
