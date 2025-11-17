import { defineStore } from 'pinia'
import apiClient from '@/api/client'
import type { ApiRule } from '@/types/generated'

export const useRuleStore = defineStore('rules', {
  state: () => ({
    rules: [] as ApiRule[],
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
    async toggleRule(ruleId: string, enabled: boolean) {
      const endpoint = enabled ? `/rules/${ruleId}/disable` : `/rules/${ruleId}/enable`;
      try {
        const response = await apiClient.post(endpoint);
        const updatedRule = response.data as ApiRule;
        const ruleIndex = this.rules.findIndex(r => r.uid === ruleId);
        if (ruleIndex !== -1) {
          this.rules[ruleIndex] = updatedRule;
        }
      } catch (e) {
        console.error("Failed to toggle rule", e);
        // Optionally, set an error state to show in the UI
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
