<script setup lang="ts">
import StatCard from '../components/StatCard.vue'
import TotalEventsIcon from '../components/icons/TotalEventsIcon.vue'
import ActiveAlertsIcon from '../components/icons/ActiveAlertsIcon.vue'
import OpenCasesIcon from '../components/icons/OpenCasesIcon.vue'
import ResolvedIcon from '../components/icons/ResolvedIcon.vue'
</script>

<template>
  <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-6">
    <StatCard title="Total Events (24h)" value="45,231" subtext="+12.5% from yesterday">
      <template #icon>
        <TotalEventsIcon class="text-gray-400" />
      </template>
    </StatCard>
    <StatCard title="Active Alerts" value="23" subtext="4 critical, 19 medium">
      <template #icon>
        <ActiveAlertsIcon class="text-gray-400" />
      </template>
    </StatCard>
    <StatCard title="Open Cases" value="8" subtext="2 in progress, 6 new">
      <template #icon>
        <OpenCasesIcon class="text-gray-400" />
      </template>
    </StatCard>
    <StatCard title="Resolved (7d)" value="142" subtext="+8.2% from last week">
      <template #icon>
        <ResolvedIcon class="text-gray-400" />
      </template>
    </StatCard>
  </div>
</template>
