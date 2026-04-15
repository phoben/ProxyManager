<script setup lang="ts">
defineProps<{
  status: 'synced' | 'not_synced' | 'error' | 'disabled';
}>();

const statusConfig = {
  synced: { icon: '\u2705', text: '\u5df2\u540c\u6b65', class: 'bg-green-100 text-green-800 border-green-300' },
  not_synced: { icon: '\u26a0\ufe0f', text: '\u672a\u540c\u6b65', class: 'bg-yellow-100 text-yellow-800 border-yellow-300' },
  error: { icon: '\u274c', text: '\u8bfb\u53d6\u5931\u8d25', class: 'bg-red-100 text-red-800 border-red-300' },
  disabled: { icon: '\ud83d\udd18', text: '\u672a\u542f\u7528', class: 'bg-gray-100 text-gray-600 border-gray-300' },
};
</script>

<template>
  <span
    class="inline-flex items-center gap-1 px-2 py-0.5 text-xs font-medium rounded border"
    :class="statusConfig[status].class"
  >
    <span>{{ statusConfig[status].icon }}</span>
    <span>{{ statusConfig[status].text }}</span>
  </span>
</template>