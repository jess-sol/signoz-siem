<script setup lang="ts">
import { RouterView, RouterLink } from 'vue-router'
import DashboardIcon from './icons/DashboardIcon.vue'
import AlertsIcon from './icons/AlertsIcon.vue'
import RulesIcon from './icons/RulesIcon.vue'
import CasesIcon from './icons/CasesIcon.vue'
</script>

<template>
  <div class="layout">
    <aside class="sidebar">
      <h1>Signoz SIEM</h1>
      <nav>
        <RouterLink to="/dashboard">
          <DashboardIcon />
          <span>Dashboard</span>
        </RouterLink>
        <RouterLink to="/alerts">
          <AlertsIcon />
          <span>Alerts</span>
        </RouterLink>
        <RouterLink to="/rules">
          <RulesIcon />
          <span>Rules</span>
        </RouterLink>
        <RouterLink to="/cases">
          <CasesIcon />
          <span>Cases</span>
        </RouterLink>
      </nav>
    </aside>
    <main class="main-content">
      <header class="top-bar">
        <h2>{{ $route.name?.toString().charAt(0).toUpperCase() + $route.name?.toString().slice(1) }}</h2>
      </header>
      <div class="content">
        <RouterView />
      </div>
    </main>
  </div>
</template>

<style scoped>
.layout {
  display: flex;
  height: 100vh;
}

.sidebar {
  width: 250px;
  background-color: #f4f4f4;
  padding: 20px;
  border-right: 1px solid #ddd;
}

.sidebar h1 {
  font-size: 1.5rem;
  margin-bottom: 20px;
}

.sidebar nav {
  display: flex;
  flex-direction: column;
}

.sidebar nav a {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px;
  text-decoration: none;
  color: #333;
  border-radius: 4px;
  margin-bottom: 10px;
}

.sidebar nav a:hover {
  background-color: #ddd;
}

.sidebar nav a.router-link-exact-active {
  background-color: #007bff;
  color: white;
}

.main-content {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.top-bar {
  padding: 20px;
  border-bottom: 1px solid #ddd;
}

.content {
  padding: 20px;
  flex: 1;
  overflow-y: auto;
}
</style>
