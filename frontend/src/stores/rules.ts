import { defineStore } from 'pinia'
import apiClient from '@/api/client'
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
        const response = await apiClient.get('/rules')
        this.rules = response.data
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
    async importRules(yamlContent: string) {
      // This action will be called from the component
      // It returns the response data to the component for handling status messages
      const response = await apiClient.post('/rules/import', yamlContent, {
        headers: { 'Content-Type': 'text/plain' },
      });
      return response.data;
    }
  },
})
