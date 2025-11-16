import { defineStore } from 'pinia'
import { ref } from 'vue'
import apiClient from '@/api/client'
import type { DashboardMetrics, TimeSeriesData, DashboardStats } from '@/types/generated'

export const useDashboardStore = defineStore('dashboard', () => {
  const loading = ref(false)
  const eventVolume = ref<TimeSeriesData[]>([])
  const alertTrends = ref<TimeSeriesData[]>([])

  const stats = ref<DashboardStats>({
    totalEvents: { value: BigInt(0), subtext: '' },
    activeAlerts: { value: BigInt(0), subtext: '' },
    openCases: { value: BigInt(0), subtext: '' },
    resolvedCases: { value: BigInt(0), subtext: '' },
  })

  async function fetchDashboardMetrics() {
    loading.value = true
    try {
      const response = await apiClient.get<DashboardMetrics>('/dashboard')
      const data = response.data

      eventVolume.value = data.eventVolume
      alertTrends.value = data.alertTrends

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
