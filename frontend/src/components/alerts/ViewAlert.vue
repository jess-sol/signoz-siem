<script setup lang="ts">
import { onMounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useAlertStore } from '@/stores/alerts'

const alertStore = useAlertStore()
const route = useRoute()

const fetchAlert = () => {
  const alertId = Number(route.params.id)
  if (!isNaN(alertId)) {
    alertStore.fetchAlertById(alertId)
  }
}

onMounted(fetchAlert)
watch(() => route.params.id, fetchAlert)
</script>

<template>
  <div v-if="alertStore.selectedAlert" class="h-full flex flex-col pt-12">
    <div class="p-8">
      <h2 class="text-2xl font-semibold">{{ alertStore.selectedAlert.title }}</h2>
      <p class="text-sm text-muted-foreground mt-4">{{ alertStore.selectedAlert.description }}</p>
    </div>
  </div>
</template>
