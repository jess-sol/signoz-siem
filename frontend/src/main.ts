import './assets/main.css'

import { createApp } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import ui from '@nuxt/ui/vue-plugin'
import App from './App.vue'

const app = createApp(App)

import IndexView from './views/IndexView.vue'

const router = createRouter({
  routes: [{
    path: '/',
    component: IndexView
  }],
  history: createWebHistory()
})

app.use(router)
app.use(ui)

app.mount('#app')
