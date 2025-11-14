<script setup lang="ts">
import { ref } from 'vue'
import { useCaseStore } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'

const caseStore = useCaseStore()
const newComment = ref('')

const formatTimeAgo = (dateString: string) => {
  if (!dateString) return ''
  return formatDistanceToNow(new Date(dateString), { addSuffix: true, includeSeconds: true })
}

const handleAddComment = () => {
  if (newComment.value.trim() && caseStore.selectedCase) {
    caseStore.addComment(caseStore.selectedCase.id, newComment.value.trim())
    newComment.value = ''
  }
}

const getTagClass = (tag: 'New' | 'High') => {
  return tag === 'New' ? 'bg-primary/20 text-primary' : 'bg-warning/20 text-warning'
}
</script>

<template>
  <div v-if="caseStore.selectedCase" class="p-8 h-full flex flex-col">
    <div>
      <div class="flex items-center justify-between">
        <h2 class="text-2xl font-semibold">{{ caseStore.selectedCase.title }}</h2>
      </div>

      <div class="mt-2 flex items-center gap-x-2">
        <span v-if="caseStore.selectedCase.status === 'New'" :class="getTagClass('New')" class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full">New</span>
        <span v-if="caseStore.selectedCase.priority === 'High'" :class="getTagClass('High')" class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full">High</span>
      </div>

      <p class="text-sm text-muted-foreground mt-4">{{ caseStore.selectedCase.description }}</p>
    </div>

    <!-- Discussion Area -->
    <div class="mt-6 border-t border-border pt-6 flex-1 flex flex-col gap-y-4 overflow-y-auto">
      <h3 class="text-lg font-semibold">Discussion</h3>

      <!-- Comment Form -->
      <div class="mt-4">
        <textarea v-model="newComment" @keydown.enter.shift.exact.prevent="handleAddComment" rows="3" class="w-full bg-secondary border border-border rounded-md p-2 text-sm" placeholder="Add a comment..."></textarea>
        <button @click="handleAddComment" class="mt-2 px-4 py-2 bg-primary text-primary-foreground rounded-md text-sm font-semibold">Add Comment</button>
      </div>
      
      <!-- Timeline -->
      <ul class="space-y-6">
        <li v-for="item in caseStore.selectedCase.timeline" :key="item.id">
          <!-- Comment Card -->
          <div v-if="item.item_type === 'Comment'" class="flex gap-x-3">
            <div class="flex-shrink-0 w-8 h-8 rounded-full bg-secondary flex items-center justify-center text-muted-foreground">
              <span>{{ item.author.charAt(0) }}</span>
            </div>
            <div class="flex-1 bg-secondary rounded-lg p-3">
              <div class="flex items-center justify-between">
                <span class="font-semibold text-sm">{{ item.author }}</span>
                <span class="text-xs text-muted-foreground">{{ formatTimeAgo(item.created_at) }}</span>
              </div>
              <p class="text-sm mt-1">{{ item.content }}</p>
            </div>
          </div>
          <!-- Event Text -->
          <div v-else class="text-center text-xs text-muted-foreground italic">
            {{ item.content }} - {{ formatTimeAgo(item.created_at) }}
          </div>
        </li>
      </ul>
    </div>
  </div>
</template>
