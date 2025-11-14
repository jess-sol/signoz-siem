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
      { path: 'cases', component: () => import('./views/CasesView.vue') },
      { path: 'alerts', component: () => import('./views/AlertsView.vue') },
      { path: 'rules', component: () => import('./views/RulesView.vue') },
      { path: 'settings', component: () => import('./views/SettingsView.vue') },
      { path: 'account', component: () => import('./views/AccountView.vue') }
    ]
  }],
  history: createWebHistory()
})

const app = createApp(App)
app.use(router)
app.use(pinia)

app.mount('#app')
