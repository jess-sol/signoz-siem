<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useCaseStore } from '@/stores/cases'
import { formatDistanceToNow } from 'date-fns'
import { AlertTriangle, AlertCircle, Clock, FileText, Send } from 'lucide-vue-next'
import type { AlertTag } from '@/stores/cases'

const caseStore = useCaseStore()
const route = useRoute()
const router = useRouter()
const newComment = ref('')
const isCommentBoxFocused = ref(false)

const fetchCase = () => {
  const caseId = Number(route.params.id)
  if (!isNaN(caseId)) {
    caseStore.fetchCaseById(caseId)
  }
}

onMounted(fetchCase)
watch(() => route.params.id, fetchCase)

const closeSlideover = () => {
  router.push('/cases')
}

const handleKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') {
    closeSlideover()
  }
}

onMounted(() => {
  fetchCase()
  window.addEventListener('keydown', handleKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})

watch(() => route.params.id, fetchCase)

const formatTimeAgo = (dateString: string) => {
  if (!dateString) return ''
  return formatDistanceToNow(new Date(dateString), { addSuffix: true, includeSeconds: true })
}

const handleAddComment = () => {
  if (newComment.value.trim() && caseStore.selectedCase) {
    caseStore.addComment(caseStore.selectedCase.id, newComment.value.trim())
    newComment.value = ''
    isCommentBoxFocused.value = false
  }
}

const getTagClass = (tag: 'New' | 'High') => {
  return tag === 'New' ? 'bg-primary/20 text-primary' : 'bg-warning/20 text-warning'
}

const getAlertTagClass = (tag: AlertTag) => {
  switch (tag) {
    case 'Critical': return 'bg-destructive/20 text-destructive'
    case 'High': return 'bg-warning/20 text-warning'
    case 'Medium': return 'bg-yellow-500/20 text-yellow-500'
    case 'Low': return 'bg-blue-500/20 text-blue-500'
    default: return 'bg-secondary'
  }
}
</script>

<template>
  <div class="fixed inset-0 z-50">
    <!-- Backdrop -->
    <div class="absolute inset-0 bg-black/50" @click="closeSlideover"></div>
    <!-- Panel -->
    <div class="absolute top-0 right-0 h-full bg-card w-full max-w-4xl shadow-xl container">
      <button @click="closeSlideover" class="absolute top-4 right-4 text-muted-foreground hover:text-foreground">
        &times;
      </button>
      <div v-if="caseStore.selectedCase" class="h-full flex flex-col">
        <div class="p-8">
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
        <div class="border-t border-border px-8 pt-6 flex-1 flex flex-col gap-y-6 overflow-y-auto">
          <!-- Comment Form -->
            <div class="flex items-end w-full rounded-md border border-border bg-secondary focus-within:ring-1 focus-within:ring-primary focus-within:border-primary transition-all duration-200">
              <textarea
                v-model="newComment"
                @keydown.enter.shift.exact.prevent="handleAddComment"
                :rows="isCommentBoxFocused || newComment.length > 0 ? 3 : 1"
                @focus="isCommentBoxFocused = true"
                @blur="isCommentBoxFocused = false"
                class="w-full bg-transparent p-3 text-sm resize-none focus:outline-none transition-all duration-200"
                placeholder="Add a comment..."
              ></textarea>
              <button
                @click="handleAddComment"
                class="p-2 border-l border-border self-stretch flex items-center transition-colors"
                :class="{ 'bg-primary text-primary-foreground hover:bg-primary/90 cursor-pointer': newComment.trim(), 'text-muted-foreground': !newComment.trim() }"
                :disabled="!newComment.trim()"
              >
                <Send class="h-5 w-5" />
              </button>
            </div>

          <!-- Timeline -->
          <div class="relative">
            <div>
              <template v-for="(item, index) in caseStore.selectedCase.timeline" :key="item.id">
                <div class="timeline-item relative py-2 first:pt-0 last:pb-0">
                  <div class="line"></div>

                  <div v-if="item.item_type === 'Comment'" class="relative pl-10">
                    <div class="absolute top-2 left-4 -translate-x-1/2">
                      <span class="flex h-8 w-8 items-center justify-center rounded-full bg-secondary text-sm">{{ item.author.charAt(0) }}</span>
                    </div>
                    <div class="bg-card border border-border rounded-lg p-3">
                      <div class="flex items-baseline justify-between">
                        <span class="font-semibold">{{ item.author }}</span>
                        <div class="flex items-center text-xs text-muted-foreground">
                          <Clock class="h-3 w-3 mr-1" />
                          <span>{{ formatTimeAgo(item.created_at) }}</span>
                        </div>
                      </div>
                      <p class="text-sm mt-1">{{ item.content }}</p>
                    </div>
                  </div>
                  <div v-else class="pl-14 relative flex items-start">
                    <div class="ml-px -translate-x-1/2">
                      <div class="grid h-9 w-9 place-items-center rounded-full bg-secondary">
                        <AlertCircle v-if="item.item_type === 'Alert'" class="mt-px h-5 w-5 text-destructive" />
                        <FileText v-else-if="item.item_type === 'Analysis'" class="h-5 w-5 text-muted-foreground" />
                        <AlertTriangle v-else class="h-5 w-5 -mt-px" />
                      </div>
                    </div>
                    <div class="w-full -ml-1">
                      <div class="flex items-center gap-x-2 text-xs text-muted-foreground flex-wrap">
                        <span class="font-semibold text-foreground">{{ item.author }}</span>
                        <template v-if="item.item_type === 'Alert'">
                          <span>·</span>
                          <span class="font-mono text-sm text-accent">{{ item.alert_id }}</span>
                          <span
                            v-for="tag in item.tags"
                            :key="tag"
                            :class="getAlertTagClass(tag)"
                            class="inline-block px-2 py-0.5 font-semibold rounded-full text-xs"
                          >
                            {{ tag }}
                          </span>
                        </template>
                        <span>·</span>
                        <span>{{ formatTimeAgo(item.created_at) }}</span>
                      </div>
                      <p class="text-sm mt-1 text-foreground">{{ item.content }}</p>
                    </div>
                  </div>
                </div>
              </template>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style>
@reference "../../assets/main.css";

.line {
  @apply h-full absolute left-14 top-0 w-px bg-border;
}

.timeline-item:first-child .line {
  @apply top-1/2 h-1/2;
}

.timeline-item:last-child .line {
  @apply h-1/2;
}
</style>
