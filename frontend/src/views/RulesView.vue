<script setup lang="ts">
import Tooltip from '@/components/ui/Tooltip.vue'
import { formatDistanceToNow } from 'date-fns'
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRuleStore } from '@/stores/rules'
import type { RuleSpec } from '@/types/generated'
import { Upload, ShieldCheck, ShieldOff, Flame, Loader2 } from 'lucide-vue-next'
import Button from '@/components/ui/Button.vue'
import Slideover from '@/components/ui/Slideover.vue'
import Alert from '@/components/ui/Alert.vue'

const ruleStore = useRuleStore()
const isImportOpen = ref(false)
const yamlContent = ref('')
const importStatus = ref<{ message: string; success: boolean } | null>(null)
const isImporting = ref(false)
let pollingInterval: ReturnType<typeof setInterval> | undefined

onMounted(() => {
  ruleStore.fetchRules()
  pollingInterval = setInterval(() => {
    ruleStore.fetchRules()
  }, 10000)
})

onUnmounted(() => {
  if (pollingInterval) {
    clearInterval(pollingInterval)
  }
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
  } catch (e: any) {
    if (e.response && e.response.data && e.response.data.message) {
      importStatus.value = {
        message: e.response.data.message,
        success: false,
      };
    } else {
      importStatus.value = {
        message: 'An unexpected error occurred.',
        success: false,
      };
    }
  } finally {
    isImporting.value = false
  }
}

const formatLastChecked = (date: string | null) => {
  if (!date) return 'Never'
  return `${formatDistanceToNow(new Date(date))} ago`
}

const severityColor = computed(() => (severity: RuleSpec['rule_severity']) => {
  switch (severity) {
    case 'Low': return 'bg-blue-500/20 text-blue-500'
    case 'Medium': return 'bg-yellow-500/20 text-yellow-500'
    case 'High': return 'bg-warning/20 text-warning'
    case 'Critical': return 'bg-destructive/20 text-destructive'
    default: return 'bg-secondary text-secondary-foreground'
  }
})

const maturityColor = computed(() => (maturity: RuleSpec['maturity']) => {
  switch (maturity) {
    case 'development': return 'bg-purple-500/20 text-purple-500'
    case 'testing': return 'bg-orange-500/20 text-orange-500'
    case 'stable': return 'bg-green-500/20 text-green-500'
    default: return 'bg-secondary text-secondary-foreground'
  }
})


</script>

<template>
  <div>
    <div class="flex justify-end items-center gap-x-4">
      <Loader2 v-if="ruleStore.loading" class="h-5 w-5 animate-spin text-muted-foreground" />
      <Button @click="handleImportClick">
        <Upload class="h-4 w-4 mr-2" />
        Import Rules
      </Button>
    </div>

    <div v-if="ruleStore.loading && !ruleStore.rules.length" class="mt-4">Loading rules...</div>
    <div v-else-if="ruleStore.error" class="mt-4 text-destructive">{{ ruleStore.error }}</div>
    <ul v-else class="mt-4 space-y-4">
      <li v-for="rule in ruleStore.rules" :key="rule.uid" class="p-4 border rounded-lg card transition-colors duration-200">
        <div class="flex justify-between items-center mb-2">
          <div class="flex items-center gap-x-4">
            <h2 class="font-semibold text-lg">{{ rule.spec.rule_name }}</h2>
            <span
              class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full"
              :class="severityColor(rule.spec.rule_severity)"
            >
              {{ rule.spec.rule_severity }}
            </span>
            <span class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full" :class="maturityColor(rule.spec.maturity)">
              {{ rule.spec.maturity }}
            </span>
            <span v-for="integ in rule.spec.integration" :key="integ" class="inline-block px-2 py-0.5 text-xs font-semibold rounded-full bg-secondary text-secondary-foreground">
              {{ integ }}
            </span>
          </div>
          <div class="flex items-center gap-x-2">
            <Flame v-if="rule.is_firing" class="h-5 w-5 text-destructive" />
            <Tooltip v-if="rule.enabled" :text="`Last checked: ${formatLastChecked(rule.last_checked_at)}`">
              <ShieldCheck @click="ruleStore.toggleRule(rule.uid, rule.enabled)" class="h-5 w-5 text-success cursor-pointer" />
            </Tooltip>
            <ShieldOff v-else @click="ruleStore.toggleRule(rule.uid, rule.enabled)" class="h-5 w-5 text-muted-foreground cursor-pointer" />
          </div>
        </div>
        <p class="text-sm text-muted-foreground">{{ rule.spec.rule_description }}</p>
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
