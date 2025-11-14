import { defineStore } from 'pinia'
import type { AlertSeverity } from './alerts' // Reusing severity from alerts

export interface Rule {
  id: number
  title: string
  description: string
  severity: AlertSeverity
  enabled: boolean
  created_at: string
}

export const useRuleStore = defineStore('rules', {
  state: () => ({
    rules: [] as Rule[],
    loading: false,
    error: null as string | null,
  }),
  actions: {
    async fetchRules() {
      this.loading = true
      this.error = null
      try {
        const apiUrl = import.meta.env.VITE_API_URL || 'http://localhost:3000/api'
        const response = await fetch(`${apiUrl}/rules`)
        if (!response.ok) {
          throw new Error('Failed to fetch rules')
        }
        const data = await response.json()
        this.rules = data
      } catch (e) {
        if (e instanceof Error) {
          this.error = e.message
        } else {
          this.error = 'An unknown error occurred'
        }
      } finally {
        this.loading = false
      }
    },
  },
})
