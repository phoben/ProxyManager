<script setup lang="ts">
import { computed } from 'vue';
import { useConfigStore } from '../composables/useConfigStore';
import { useProxyStore } from '../composables/useProxyStore';
import StatusBadge from './StatusBadge.vue';

const { appConfig, toggleTarget, isTargetEnabled, isLoading } = useConfigStore();
const { allStatus, appState } = useProxyStore();

interface TargetConfig {
  id: string;
  name: string;
  description: string;
}

const targets: TargetConfig[] = [
  { id: 'windows_system_proxy', name: 'Windows 系统代理', description: '系统级代理设置' },
  { id: 'user_env_vars', name: '用户环境变量', description: 'HTTP_PROXY, HTTPS_PROXY 等' },
  { id: 'system_env_vars', name: '系统环境变量', description: '全局环境变量设置' },
  { id: 'git', name: 'Git', description: 'Git 代理配置' },
  { id: 'npm', name: 'NPM', description: 'NPM 代理配置' },
];

function getSyncStatus(targetId: string): 'synced' | 'not_synced' | 'error' | 'disabled' {
  if (!appState.value?.proxy_enabled) {
    return 'disabled';
  }

  if (!isTargetEnabled(targetId)) {
    return 'disabled';
  }

  // Placeholder logic - in real implementation, this would check actual sync status
  // For now, return 'synced' if proxy is enabled and target is enabled
  return 'synced';
}

async function handleToggle(targetId: string) {
  if (!isLoading.value) {
    await toggleTarget(targetId);
  }
}
</script>

<template>
  <div class="space-y-2">
    <h3 class="text-sm font-semibold text-gray-700 mb-3">配置目标</h3>

    <div
      v-for="target in targets"
      :key="target.id"
      class="flex items-center gap-3 p-2 rounded hover:bg-gray-50 transition-colors"
    >
      <input
        type="checkbox"
        :checked="isTargetEnabled(target.id)"
        :disabled="isLoading"
        :aria-label="`启用 ${target.name}`"
        class="w-4 h-4 text-blue-600 rounded focus:ring-blue-500"
        @change="handleToggle(target.id)"
      />

      <div class="flex-1 min-w-0">
        <div class="font-medium text-gray-900">{{ target.name }}</div>
        <div class="text-xs text-gray-500">{{ target.description }}</div>
      </div>

      <StatusBadge :status="getSyncStatus(target.id)" />
    </div>
  </div>
</template>