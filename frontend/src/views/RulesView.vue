<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRuleStore, type Rule } from '@/stores/rules'
import { formatDistanceToNow } from 'date-fns'
import { CheckCircle, XCircle, Clock } from 'lucide-vue-next'

const ruleStore = useRuleStore()

onMounted(() => {
  ruleStore.fetchRules()
})

const formatTimeAgo = (dateString: string) => {
  if (!dateString) return ''
  return formatDistanceToNow(new Date(dateString), { addSuffix: true, includeSeconds: true })
}

const severityColor = computed(() => (severity: Rule['severity']) => {
  switch (severity) {
    case 'Low': return 'bg-blue-500/20 text-blue-500'
    case 'Medium': return 'bg-yellow-500/20 text-yellow-500'
    case 'High': return 'bg-warning/20 text-warning'
    case 'Critical': return 'bg-destructive/20 text-destructive'
    default: return 'bg-secondary text-secondary-foreground'
  }
})

const formatRuleId = (id: number) => `RULE-${String(id).padStart(4, '0')}`
</script>

<template>
  <div>
    <div v-if="ruleStore.loading && !ruleStore.rules.length" class="mt-4">Loading rules...</div>
    <div v-else-if="ruleStore.error" class="mt-4 text-destructive">{{ ruleStore.error }}</div>
    <ul v-else class="mt-4 space-y-4">
      <li v-for="rule in ruleStore.rules" :key="rule.id" class="p-4 border rounded-lg card transition-colors duration-200">
        <div class="flex justify-between items-start">
          <div>
            <div class="flex items-center gap-x-4 mb-2">
              <span class="font-mono text-sm text-accent">{{ formatRuleId(rule.id) }}</span>
              <span
                class="inline-flex items-center gap-x-1.5 px-2 py-0.5 text-xs font-semibold rounded-full"
                :class="rule.enabled ? 'bg-success/20 text-success' : 'bg-secondary/20 text-secondary-foreground'"
              >
                <CheckCircle v-if="rule.enabled" class="h-3 w-3" />
                <XCircle v-else class="h-3 w-3" />
                {{ rule.enabled ? 'Enabled' : 'Disabled' }}
              </span>
              <span
                class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
                :class="severityColor(rule.severity)"
              >
                {{ rule.severity }}
              </span>
            </div>
            <h2 class="font-semibold text-lg">{{ rule.title }}</h2>
            <p class="text-sm text-muted-foreground mt-1">{{ rule.description }}</p>
          </div>
        </div>
        <div class="flex items-center space-x-4 text-xs text-muted-foreground mt-3">
          <span class="flex items-center gap-x-1.5">
            <Clock class="h-4 w-4" />
            <span>Created {{ formatTimeAgo(rule.created_at) }}</span>
          </span>
        </div>
      </li>
    </ul>
  </div>
</template>
