<script setup lang="ts">
import { useConfigStore } from '../composables/useConfigStore';
import { useProxyStore } from '../composables/useProxyStore';
import StatusBadge from './StatusBadge.vue';

const { toggleTarget, isTargetEnabled, isLoading } = useConfigStore();
const { appState } = useProxyStore();

interface TargetConfig {
  id: string;
  name: string;
  description: string;
  category: 'system' | 'tools' | 'ide';
}

const targets: TargetConfig[] = [
  // System level
  { id: 'windows_system_proxy', name: 'Windows 系统代理', description: '系统级代理设置', category: 'system' },
  { id: 'user_env_vars', name: '用户环境变量', description: 'HTTP_PROXY, HTTPS_PROXY 等', category: 'system' },
  // Developer tools
  { id: 'git', name: 'Git', description: '.gitconfig 代理配置', category: 'tools' },
  { id: 'npm', name: 'NPM', description: '.npmrc 代理配置', category: 'tools' },
  { id: 'docker', name: 'Docker', description: 'Docker Desktop 代理', category: 'tools' },
  { id: 'pip', name: 'pip', description: 'pip.ini 代理配置', category: 'tools' },
  // IDEs
  { id: 'vscode', name: 'VS Code', description: 'settings.json 代理', category: 'ide' },
  { id: 'cursor', name: 'Cursor', description: 'Cursor settings.json', category: 'ide' },
  { id: 'jetbrains', name: 'JetBrains IDEs', description: 'IntelliJ IDEA, PyCharm 等', category: 'ide' },
];

function getSyncStatus(targetId: string): 'synced' | 'not_synced' | 'error' | 'disabled' {
  if (!appState.value?.proxy_enabled) {
    return 'disabled';
  }

  if (!isTargetEnabled(targetId)) {
    return 'disabled';
  }

  // Placeholder logic - in real implementation, this would check actual sync status
  return 'synced';
}

async function handleToggle(targetId: string) {
  if (!isLoading.value) {
    await toggleTarget(targetId);
  }
}

function getCategoryName(category: string): string {
  switch (category) {
    case 'system': return '系统级配置';
    case 'tools': return '开发工具';
    case 'ide': return 'IDE 配置';
    default: return '';
  }
}
</script>

<template>
  <div class="space-y-4">
    <h3 class="text-sm font-semibold text-gray-700 mb-3">配置目标</h3>

    <div v-for="category in ['system', 'tools', 'ide']" :key="category" class="space-y-2">
      <div class="text-xs text-gray-500 uppercase tracking-wide mb-1">
        {{ getCategoryName(category) }}
      </div>

      <div
        v-for="target in targets.filter(t => t.category === category)"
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
  </div>
</template>