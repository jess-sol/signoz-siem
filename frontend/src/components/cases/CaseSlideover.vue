<script setup lang="ts">
import { ref } from 'vue'
import { useCaseStore } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'
import { AlertTriangle } from 'lucide-vue-next'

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
      <div class="relative my-4">
        <div class="absolute left-14 top-0 h-full w-px bg-border"></div>
        <div>
          <template v-for="item in caseStore.selectedCase.timeline" :key="item.id">
            <!-- Event -->
            <div v-if="item.item_type !== 'Comment'" class="relative pl-14 right-0 py-2 first:pt-0 last:pb-0 flex items-center">
              <div class="-translate-x-1/2">
                <div class="flex h-8 w-8 items-center justify-center rounded-full bg-secondary">
                  <AlertTriangle class="h-5 w-5 text-warning" />
                </div>
              </div>
              <div class="text-sm -ml-1">
                <span>{{ item.content }}</span> - <span class="text-muted-foreground">{{ formatTimeAgo(item.created_at) }}</span>
              </div>
            </div>

            <!-- Comment -->
            <div v-if="item.item_type === 'Comment'" class="relative pl-10 py-3 first:pt-0 last:pb-0">
              <div class="absolute top-2 left-4 -translate-x-1/2">
                <span class="flex h-8 w-8 items-center justify-center rounded-full bg-secondary text-sm">{{ item.author.charAt(0) }}</span>
              </div>
              <div class="bg-card rounded-lg p-3">
                <div class="flex items-baseline justify-between">
                  <span class="font-semibold">{{ item.author }}</span>
                  <span class="text-xs text-muted-foreground">{{ formatTimeAgo(item.created_at) }}</span>
                </div>
                <p class="text-sm mt-1">{{ item.content }}</p>
              </div>
            </div>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>
