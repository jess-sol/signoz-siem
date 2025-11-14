import { defineStore } from 'pinia'

export type CaseStatus = 'New' | 'InProgress' | 'Resolved' | 'Closed'
export type CasePriority = 'Low' | 'Medium' | 'High' | 'Critical'

export interface Case {
  id: number
  title: string
  description: string
  status: CaseStatus
  priority: CasePriority
  created_at: string
  updated_at: string
  owner: string | null
  comments_count: number
}

export const useCaseStore = defineStore('cases', {
  state: () => ({
    cases: [] as Case[],
    loading: false,
    error: null as string | null,
  }),
  actions: {
    async fetchCases() {
      this.loading = true
      this.error = null
      try {
        const apiUrl = import.meta.env.VITE_API_URL || '/api'
        const response = await fetch(`${apiUrl}/cases`)
        if (!response.ok) {
          throw new Error('Network response was not ok')
        }
        const data = await response.json()
        this.cases = data
      } catch (error) {
        this.error = 'Failed to fetch cases'
        console.error(error)
      } finally {
        this.loading = false
      }
    },
  },
})
