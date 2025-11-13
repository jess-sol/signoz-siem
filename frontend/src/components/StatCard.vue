<script setup lang="ts">
defineProps({
  title: String,
  value: String,
  subtext: String,
})
</script>

<template>
  <div class="bg-white p-6 rounded-lg border border-gray-200 shadow-sm flex flex-col">
    <div class="flex justify-between items-center mb-4">
      <h3 class="text-lg font-medium text-gray-600">{{ title }}</h3>
      <slot name="icon"></slot>
    </div>
    <div class="text-left">
      <p class="text-4xl font-semibold text-gray-900">{{ value }}</p>
      <p v-if="subtext" class="text-sm text-gray-500 mt-2">{{ subtext }}</p>
    </div>
  </div>
</template>
