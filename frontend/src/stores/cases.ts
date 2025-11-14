import { defineStore } from 'pinia'

export type CaseStatus = 'New' | 'InProgress' | 'Resolved' | 'Closed'
export type CasePriority = 'Low' | 'Medium' | 'High' | 'Critical'

export type TimelineItemType = 'Comment' | 'Event'

export interface TimelineItem {
  id: number
  type: TimelineItemType
  content: string
  author: string
  created_at: string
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
        // NOTE: This is a temporary mock for demonstration purposes
        if (id === 1 && data.timeline.length > 1) {
          const mockEvent: TimelineItem = {
            id: Date.now(),
            type: 'Event',
            content: 'Severity changed from High to Critical',
            author: 'System',
            created_at: new Date(new Date(data.timeline[0].created_at).getTime() + 1000).toISOString(),
          }
          data.timeline.splice(1, 0, mockEvent)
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
