<template>
  <div ref="wrapper" class="relative inline-block">
    <div @mouseenter="onMouseEnter" @mouseleave="show = false">
      <slot></slot>
    </div>
    <div
      v-if="show"
      ref="tooltip"
      :style="tooltipStyle"
      class="absolute z-10 px-3 py-2 text-sm font-medium text-white bg-gray-900 rounded-lg shadow-sm opacity-90 dark:bg-gray-700 w-max max-w-xs"
    >
      {{ text }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, nextTick } from 'vue'

const props = defineProps({
  text: {
    type: String,
    required: true,
  },
  position: {
    type: String,
    default: 'top',
  },
})

const show = ref(false)
const wrapper = ref<HTMLElement | null>(null)
const tooltip = ref<HTMLElement | null>(null)
const tooltipStyle = ref({})

const onMouseEnter = async () => {
  show.value = true
  await nextTick()

  if (!wrapper.value || !tooltip.value) return

  const wrapperRect = wrapper.value.getBoundingClientRect()
  const tooltipRect = tooltip.value.getBoundingClientRect()
  const spacing = 8

  const pos = {
    top: {
      top: -tooltipRect.height - spacing,
      left: (wrapperRect.width - tooltipRect.width) / 2,
    },
    bottom: {
      top: wrapperRect.height + spacing,
      left: (wrapperRect.width - tooltipRect.width) / 2,
    },
    left: {
      top: (wrapperRect.height - tooltipRect.height) / 2,
      left: -tooltipRect.width - spacing,
    },
    right: {
      top: (wrapperRect.height - tooltipRect.height) / 2,
      left: wrapperRect.width + spacing,
    },
  }[props.position]

  if (!pos) return;

  let top = pos.top
  let left = pos.left

  // Prevent tooltip from going off-screen
  left = Math.max(
    -wrapperRect.left + spacing,
    Math.min(
      left,
      window.innerWidth - wrapperRect.left - tooltipRect.width - spacing,
    ),
  )
  top = Math.max(
    -wrapperRect.top + spacing,
    Math.min(
      top,
      window.innerHeight - wrapperRect.top - tooltipRect.height - spacing,
    ),
  )

  tooltipStyle.value = {
    top: `${top}px`,
    left: `${left}px`,
  }
}
</script>
