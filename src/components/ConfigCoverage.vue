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
  icon: string;
}

const targets: TargetConfig[] = [
  // System level
  { id: 'windows_system_proxy', name: 'Windows 系统代理', description: '系统级代理设置', category: 'system', icon: 'windows' },
  { id: 'user_env_vars', name: '用户环境变量', description: 'HTTP_PROXY, HTTPS_PROXY 等', category: 'system', icon: 'terminal' },
  // Developer tools
  { id: 'git', name: 'Git', description: '.gitconfig 代理配置', category: 'tools', icon: 'git' },
  { id: 'npm', name: 'NPM', description: '.npmrc 代理配置', category: 'tools', icon: 'npm' },
  { id: 'docker', name: 'Docker', description: 'Docker Desktop 代理', category: 'tools', icon: 'docker' },
  { id: 'pip', name: 'pip', description: 'pip.ini 代理配置', category: 'tools', icon: 'python' },
  // IDEs
  { id: 'vscode', name: 'VS Code', description: 'settings.json 代理', category: 'ide', icon: 'vscode' },
  { id: 'cursor', name: 'Cursor', description: 'Cursor settings.json', category: 'ide', icon: 'cursor' },
  { id: 'jetbrains', name: 'JetBrains IDEs', description: 'IntelliJ IDEA, PyCharm 等', category: 'ide', icon: 'jetbrains' },
];

function getSyncStatus(targetId: string): 'synced' | 'not_synced' | 'error' | 'disabled' {
  if (!appState.value?.proxy_enabled) {
    return 'disabled';
  }

  if (!isTargetEnabled(targetId)) {
    return 'disabled';
  }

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

function getCategoryIcon(category: string): string {
  switch (category) {
    case 'system': return `<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 3v2m6-2v2M9 19v2m6-2v2M5 9H3m2 6H3m18-6h-2m2 6h-2M7 19h10a2 2 0 002-2V7a2 2 0 00-2-2H7a2 2 0 00-2 2v10a2 2 0 002 2zM9 9h6v6H9V9z" />`;
    case 'tools': return `<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" /><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />`;
    case 'ide': return `<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />`;
    default: return '';
  }
}
</script>

<template>
  <div class="space-y-4">
    <!-- Section Header -->
    <div class="flex items-center gap-2 mb-3">
      <svg class="w-4 h-4 text-primary-light" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
      </svg>
      <h3 class="text-sm font-semibold text-white">配置目标</h3>
    </div>

    <!-- Categories -->
    <div v-for="category in ['system', 'tools', 'ide']" :key="category" class="space-y-2">
      <!-- Category Header -->
      <div class="flex items-center gap-2 px-1">
        <svg class="w-3.5 h-3.5 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24" v-html="getCategoryIcon(category)"></svg>
        <span class="text-xs text-gray-500 uppercase tracking-wider">{{ getCategoryName(category) }}</span>
      </div>

      <!-- Target Items -->
      <div
        v-for="target in targets.filter(t => t.category === category)"
        :key="target.id"
        class="group flex items-center gap-4 p-3 rounded-lg transition-smooth"
        :class="{
          'bg-primary/5 border border-primary/20': isTargetEnabled(target.id),
          'bg-dark-100/30 hover:bg-dark-100/50 border border-transparent': !isTargetEnabled(target.id)
        }"
      >
        <!-- Checkbox -->
        <label class="relative flex items-center justify-center cursor-pointer">
          <input
            type="checkbox"
            :checked="isTargetEnabled(target.id)"
            :disabled="isLoading"
            :aria-label="`启用 ${target.name}`"
            class="sr-only peer"
            @change="handleToggle(target.id)"
          />
          <div class="w-5 h-5 rounded border-2 transition-smooth peer-checked:bg-primary peer-checked:border-primary peer-focus-visible:ring-2 peer-focus-visible:ring-primary peer-focus-visible:ring-offset-2 peer-focus-visible:ring-offset-dark-200 peer-disabled:opacity-40 peer-disabled:cursor-not-allowed"
            :class="isTargetEnabled(target.id) ? 'bg-primary border-primary' : 'border-gray-600 bg-transparent'"
          >
            <svg v-if="isTargetEnabled(target.id)" class="w-full h-full p-0.5 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
            </svg>
          </div>
        </label>

        <!-- Target Info -->
        <div class="flex-1 min-w-0">
          <div class="font-medium text-white">{{ target.name }}</div>
          <div class="text-xs text-gray-500 mt-0.5">{{ target.description }}</div>
        </div>

        <!-- Status Badge -->
        <StatusBadge :status="getSyncStatus(target.id)" />
      </div>
    </div>
  </div>
</template>