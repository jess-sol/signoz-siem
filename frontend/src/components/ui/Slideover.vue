<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'

interface Emits {
  (e: 'close'): void
}

const emit = defineEmits<Emits>()

const close = () => {
  emit('close')
}

const handleKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') {
    close()
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <teleport to="body">
    <div class="fixed inset-0 z-50">
      <!-- Backdrop -->
      <div class="absolute inset-0 bg-black/50" @click="close"></div>
      <!-- Panel -->
      <div class="absolute top-0 right-0 h-full bg-card w-full max-w-4xl shadow-xl container">
        <button @click="close" class="absolute top-4 right-4 text-muted-foreground hover:text-foreground">
          &times;
        </button>
        <slot />
      </div>
    </div>
  </teleport>
</template>
