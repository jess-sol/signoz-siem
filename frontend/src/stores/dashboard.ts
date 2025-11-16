import { defineStore } from 'pinia'
import { ref } from 'vue'
import apiClient from '@/api/client'
import type { DashboardMetrics, TimeSeriesData, DashboardStats } from '@/types/dashboard'

export const useDashboardStore = defineStore('dashboard', () => {
  const loading = ref(false)
  const eventVolume = ref<{ timestamp: Date, value: number }[]>([])
  const alertTrends = ref<{ timestamp: Date, value: number }[]>([])

  const stats = ref<DashboardStats>({
    totalEvents: { value: 0, subtext: '' },
    activeAlerts: { value: 0, subtext: '' },
    openCases: { value: 0, subtext: '' },
    resolvedCases: { value: 0, subtext: '' },
  })

  async function fetchDashboardMetrics() {
    loading.value = true
    try {
      const response = await apiClient.get<DashboardMetrics>('/dashboard')
      const data = response.data

      eventVolume.value = data.eventVolume.map(d => ({ ...d, timestamp: new Date(d.timestamp) }))
      alertTrends.value = data.alertTrends.map(d => ({ ...d, timestamp: new Date(d.timestamp) }))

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
    stats,
    fetchDashboardMetrics,
  }
})
