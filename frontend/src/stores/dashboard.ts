import { defineStore } from 'pinia'
import { ref } from 'vue'
import apiClient from '@/api/client'

export const useDashboardStore = defineStore('dashboard', () => {
  const loading = ref(false)
  const eventVolume = ref([])
  const alertTrends = ref([])
  const recentEvents = ref([])
  const stats = ref({
    totalEvents: { value: 0, subtext: '' },
    activeAlerts: { value: 0, subtext: '' },
    openCases: { value: 0, subtext: '' },
    resolvedCases: { value: 0, subtext: '' },
  })

  async function fetchDashboardMetrics() {
    loading.value = true
    try {
      const response = await apiClient.get('/dashboard')
      const data = response.data

      console.log('DATA', data);

      eventVolume.value = data.eventVolume.map((d: any) => ({ ...d, name: new Date(d.name) }))
      alertTrends.value = data.alertTrends.map((d: any) => ({ ...d, name: new Date(d.name) }))
      recentEvents.value = data.recentEvents
      stats.value = data.stats
    } catch (error) {
      console.error('Error fetching dashboard metrics:', error)
    } finally {
      loading.value = false
    }
  }

  return {
    loading,
    eventVolume,
    alertTrends,
    recentEvents,
    stats,
    fetchDashboardMetrics,
  }
})
