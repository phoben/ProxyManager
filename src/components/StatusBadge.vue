<script setup lang="ts">
defineProps<{
  status: 'synced' | 'not_synced' | 'error' | 'disabled';
}>();

const statusConfig = {
  synced: {
    text: '已同步',
    bgClass: 'bg-success-bg',
    textClass: 'text-success-light',
    iconPath: 'M5 13l4 4L19 7'
  },
  not_synced: {
    text: '未同步',
    bgClass: 'bg-warning-bg',
    textClass: 'text-warning-light',
    iconPath: 'M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z'
  },
  error: {
    text: '读取失败',
    bgClass: 'bg-error-bg',
    textClass: 'text-error-light',
    iconPath: 'M6 18L18 6M6 6l12 12'
  },
  disabled: {
    text: '未启用',
    bgClass: 'bg-disabled-bg',
    textClass: 'text-gray-400',
    iconPath: 'M10 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2m7-2a9 9 0 11-18 0 9 9 0 0118 0z'
  },
};
</script>

<template>
  <span
    class="inline-flex items-center gap-1.5 px-2 py-1 text-xs font-medium rounded-full"
    :class="[statusConfig[status].bgClass]"
  >
    <svg class="w-3 h-3" :class="statusConfig[status].textClass" fill="none" stroke="currentColor" viewBox="0 0 24 24">
      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" :d="statusConfig[status].iconPath" />
    </svg>
    <span :class="statusConfig[status].textClass">{{ statusConfig[status].text }}</span>
  </span>
</template>