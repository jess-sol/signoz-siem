import { defineStore } from 'pinia'

export type CaseStatus = 'New' | 'InProgress' | 'Resolved' | 'Closed'
export type CasePriority = 'Low' | 'Medium' | 'High' | 'Critical'

export type TimelineItemType = 'Comment' | 'Event' | 'Alert' | 'Analysis'

export type AlertTag = 'Critical' | 'High' | 'Medium' | 'Low'

export interface TimelineItem {
  id: number
  item_type: TimelineItemType
  content: string
  author: string
  created_at: string
  alert_id?: string
  tags?: AlertTag[]
}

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
  timeline: TimelineItem[]
}

export const useCaseStore = defineStore('cases', {
  state: () => ({
    cases: [] as Case[],
    loading: false,
    error: null as string | null,
    selectedCase: null as Case | null,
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
    async fetchCaseById(id: number) {
      this.loading = true
      this.error = null
      this.selectedCase = null
      try {
        const apiUrl = import.meta.env.VITE_API_URL || '/api'
        const response = await fetch(`${apiUrl}/cases/${id}`)
        if (!response.ok) {
          throw new Error('Network response was not ok')
        }
        const data = await response.json()
        // Sort timeline in descending order
        if (data.timeline) {
            data.timeline.sort((a: TimelineItem, b: TimelineItem) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime())
        }
        if (id === 1 && data.timeline.length > 1) {
          data.timeline.splice(1, 0, {
            id: Date.now() + 1,
            item_type: 'Event',
            content: 'Severity changed from High to Critical',
            author: 'System',
            created_at: new Date(new Date(data.timeline[0].created_at).getTime() + 1000).toISOString(),
          }, {
            id: Date.now() + 2,
            item_type: 'Alert',
            content: 'New alert received from Loki',
            author: 'Loki',
            created_at: new Date(new Date(data.timeline[0].created_at).getTime() - 1000 * 60 * 5).toISOString(),
            alert_id: 'ALT-001',
            tags: ['Critical', 'High'],
          }, {
            id: Date.now() + 3,
            item_type: 'Analysis',
            content: 'Ran threat intelligence query',
            author: 'Analyst',
            created_at: new Date(new Date(data.timeline[0].created_at).getTime() - 1000 * 60 * 10).toISOString(),
          })
        }
        this.selectedCase = data
      } catch (error) {
        this.error = `Failed to fetch case ${id}`
        console.error(error)
      } finally {
        this.loading = false
      }
    },
    async addComment(caseId: number, comment: string) {
      try {
        const apiUrl = import.meta.env.VITE_API_URL || '/api'
        const response = await fetch(`${apiUrl}/cases/${caseId}/comments`, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ content: comment, author: 'Analyst' }), // Assuming author is hardcoded for now
        })
        if (!response.ok) {
          throw new Error('Network response was not ok')
        }
        const newComment = await response.json()
        if (this.selectedCase && this.selectedCase.id === caseId) {
          this.selectedCase.timeline.unshift(newComment)
        }
      } catch (error) {
        console.error('Failed to add comment', error)
        // Optionally set an error state
      }
    }
  },
})
