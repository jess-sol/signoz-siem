import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export type AlertSeverity = 'Critical' | 'High' | 'Medium' | 'Low'
export type AlertStatus = 'New' | 'Acknowledged' | 'InProgress' | 'Resolved'

export interface Alert {
  id: number
  title: string
  description: string
  severity: AlertSeverity
  status: AlertStatus
  source: string
  timestamp: string
}

export const useAlertStore = defineStore('alerts', () => {
  const alerts = ref<Alert[]>([])
  const selectedAlertId = ref<number | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)

  const selectedAlert = computed(() => {
    return alerts.value.find(alert => alert.id === selectedAlertId.value) || null
  })

  const fetchAlerts = async () => {
    if (alerts.value.length > 0) return

    loading.value = true
    error.value = null
    const apiUrl = import.meta.env.VITE_API_URL || '/api'
    try {
      const response = await fetch(`${apiUrl}/alerts`)
      if (!response.ok) {
        throw new Error('Network response was not ok')
      }
      alerts.value = await response.json()
    } catch (e) {
      error.value = 'Failed to fetch alerts.'
    } finally {
      loading.value = false
    }
  }

  const fetchAlertById = async (id: number) => {
    selectedAlertId.value = id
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
