<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRuleStore, type Rule } from '@/stores/rules'
import { formatDistanceToNow } from 'date-fns'
import { CheckCircle, XCircle, Clock, Upload } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Slideover from '@/components/ui/Slideover.vue'
import Alert from '@/components/ui/Alert.vue'

const ruleStore = useRuleStore()
const isImportOpen = ref(false)
const yamlContent = ref('')
const importStatus = ref<{ message: string; success: boolean } | null>(null)
const isImporting = ref(false)

onMounted(() => {
  ruleStore.fetchRules()
})

const handleImportClick = () => {
  isImportOpen.value = true
  importStatus.value = null
  yamlContent.value = ''
}

const closeImportSlideover = () => {
  isImportOpen.value = false
}

const submitImport = async () => {
  isImporting.value = true
  importStatus.value = null
  try {
    const result = await ruleStore.importRules(yamlContent.value)
    importStatus.value = result
    if (result.success) {
      ruleStore.fetchRules()
    }
  } catch (e) {
    importStatus.value = {
      message: 'An unexpected error occurred.',
      success: false,
    }
  } finally {
    isImporting.value = false
  }
}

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
    <div class="flex justify-end">
      <Button @click="handleImportClick">
        <Upload class="h-4 w-4 mr-2" />
        Import Rules
      </Button>
    </div>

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

    <Slideover v-if="isImportOpen" @close="closeImportSlideover">
      <div class="h-full flex flex-col pt-12">
        <div class="p-8 border-b border-border">
          <h2 class="text-2xl font-semibold">Import Rules</h2>
          <p class="text-sm text-muted-foreground mt-2">
            Paste the raw YAML content of your rules below.
          </p>
        </div>
        <div class="p-8 flex-1 flex flex-col gap-y-4">
          <Alert v-if="importStatus" :variant="importStatus.success ? 'default' : 'destructive'">
            {{ importStatus.message }}
          </Alert>
          <textarea
            v-model="yamlContent"
            class="w-full h-full bg-secondary p-4 rounded-md border border-border text-sm resize-none focus:outline-none focus:ring-1 focus:ring-primary focus:border-primary font-mono"
            placeholder="---
- name: high_failed_logins
  ...
"
          ></textarea>
        </div>
        <div class="p-8 border-t border-border bg-card flex justify-end gap-x-2">
          <Button variant="outline" @click="closeImportSlideover">Cancel</Button>
          <Button @click="submitImport" :disabled="isImporting || !yamlContent.trim()">
            <span v-if="isImporting">Importing...</span>
            <span v-else>Submit for Processing</span>
          </Button>
        </div>
      </div>
    </Slideover>
  </div>
</template>
