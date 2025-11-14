import './assets/main.css'

import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createRouter, createWebHistory } from 'vue-router'
import App from './App.vue'

const pinia = createPinia()

import MainLayout from '@/layouts/MainLayout.vue'

const router = createRouter({
  routes: [{
    path: '/',
    component: MainLayout,
    children: [
      { path: '', component: () => import('./views/DashboardView.vue') },
      {
        path: 'cases', name: 'Case Management', component: () => import('./views/CasesView.vue'), children: [
          { path: ':id', component: () => import('./components/cases/CaseSlideover.vue') }
        ]
      },
      {
        path: 'alerts', name: 'Alerts', component: () => import('./views/AlertsView.vue'), children: [
          { path: ':id', component: () => import('./components/alerts/ViewAlert.vue') }
        ]
      },
      { path: 'rules', name: 'Rule Library', component: () => import('./views/RulesView.vue') },
      { path: 'settings', name: 'Settings', component: () => import('./views/SettingsView.vue') },
      { path: 'account', name: 'Account', component: () => import('./views/AccountView.vue') }
    ]
  }],
  history: createWebHistory()
})

const app = createApp(App)
app.use(router)
app.use(pinia)

app.mount('#app')
