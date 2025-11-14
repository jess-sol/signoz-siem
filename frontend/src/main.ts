import './assets/main.css'

import { createApp } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import ui from '@nuxt/ui/vue-plugin'
import App from './App.vue'

const app = createApp(App)

import MainLayout from '@/layouts/MainLayout.vue'
import IndexView from './views/IndexView.vue'
import CasesView from './views/CasesView.vue'
import AlertsView from './views/AlertsView.vue'
import RulesView from './views/RulesView.vue'

const router = createRouter({
  routes: [{
    path: '/',
    component: MainLayout,
    children: [
      { path: '', component: IndexView },
      { path: 'cases', component: CasesView },
      { path: 'alerts', component: AlertsView },
      { path: 'rules', component: RulesView }
    ]
  }],
  history: createWebHistory()
})

app.use(router)
app.use(ui)

app.mount('#app')
