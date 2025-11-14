<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useCaseStore, type Case, type CaseStatus, type CasePriority } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'
import CaseSlideover from '@/components/cases/CaseSlideover.vue'

const caseStore = useCaseStore()
const isSlideoverOpen = ref(false)

onMounted(() => {
  caseStore.fetchCases()
})

const handleCaseClick = async (caseId: number) => {
  await caseStore.fetchCaseById(caseId)
  isSlideoverOpen.value = true
}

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
    <div v-if="caseStore.loading && !caseStore.cases.length" class="mt-4">Loading cases...</div>
    <div v-else-if="caseStore.error" class="mt-4 text-red-500">{{ caseStore.error }}</div>
    <ul v-else class="mt-4 space-y-4">
      <li v-for="c in caseStore.cases" :key="c.id" @click="handleCaseClick(c.id)" class="p-4 border rounded-lg bg-card hover:bg-gray-800 transition-colors duration-200 cursor-pointer">
        <div class="flex justify-between items-start">
          <div>
            <div class="flex items-center gap-x-4 mb-2">
              <span class="font-mono text-sm text-accent-DEFAULT">{{ formatCaseId(c.id) }}</span>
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
          <span class="flex items-center gap-x-1.5" :class="{ 'text-accent-DEFAULT italic text-muted-foreground': !c.owner }">
            <span>{{ c.owner || 'Unassigned' }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <span>{{ formatTimeAgo(c.created_at) }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <span>{{ formatTimeAgo(c.updated_at) }}</span>
          </span>
          <span class="flex items-center gap-x-1.5">
            <span>{{ c.comments_count }}</span>
          </span>
        </div>
      </li>
    </ul>

    <!-- Slideover -->
    <div v-if="isSlideoverOpen" class="fixed inset-0 z-50">
      <!-- Backdrop -->
      <div class="absolute inset-0 bg-black/50" @click="isSlideoverOpen = false"></div>
      <!-- Panel -->
      <div class="absolute top-0 right-0 h-full bg-card w-full max-w-4xl shadow-xl">
        <button @click="isSlideoverOpen = false" class="absolute top-4 right-4 text-gray-400 hover:text-white">
          &times;
        </button>
        <CaseSlideover />
      </div>
    </div>
  </div>
</template>

