import './assets/main.css'

import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { createRouter, createWebHistory } from 'vue-router'
import ui from '@nuxt/ui/vue-plugin'
import App from './App.vue'

const app = createApp(App)
const pinia = createPinia()

import MainLayout from '@/layouts/MainLayout.vue'
import DashboardView from './views/DashboardView.vue'
import CasesView from './views/CasesView.vue'
import AlertsView from './views/AlertsView.vue'
import RulesView from './views/RulesView.vue'
import SettingsView from './views/SettingsView.vue'
import AccountView from './views/AccountView.vue'

const router = createRouter({
  routes: [{
    path: '/',
    component: MainLayout,
    children: [
      { path: '', component: DashboardView },
      { path: 'cases', component: CasesView },
      { path: 'alerts', component: AlertsView },
      { path: 'rules', component: RulesView },
      { path: 'settings', component: SettingsView },
      { path: 'account', component: AccountView }
    ]
  }],
  history: createWebHistory()
})

app.use(router)
app.use(pinia)
app.use(ui)

app.mount('#app')
