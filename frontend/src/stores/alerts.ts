import apiClient from '@/api/client'
import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export type AlertSeverity = 'Critical' | 'High' | 'Medium' | 'Low'
export type AlertStatus = 'New' | 'Acknowledged' | 'InProgress' | 'Resolved'

export interface Alert {
  uid: string
  title: string
  description: string
  severity: AlertSeverity
  status: AlertStatus
  source: string
  timestamp: string
}

export const useAlertStore = defineStore('alerts', () => {
  const alerts = ref<Alert[]>([])
  const selectedAlertId = ref<string | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  const selectedAlert = computed(() => {
    return alerts.value.find(alert => alert.uid === selectedAlertId.value) || null
  })

  const fetchAlerts = async () => {
    if (alerts.value.length > 0) return

    loading.value = true
    error.value = null
    try {
      const response = await apiClient.get('/alerts')
      alerts.value = response.data
    } catch (e) {
      error.value = 'Failed to fetch alerts.'
    } finally {
      loading.value = false
    }
  }

  const fetchAlertById = async (uid: string) => {
    selectedAlertId.value = uid
    if (alerts.value.length === 0) {
      await fetchAlerts()
    }
  }

  return {
    alerts,
    loading,
    error,
    selectedAlert,
    fetchAlerts,
    fetchAlertById,
  }
})
