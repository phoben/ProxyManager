<script setup lang="ts">
import { onMounted, computed } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useProxyStore } from '../composables/useProxyStore';
import { useConfigStore } from '../composables/useConfigStore';
import ProxySourceList from './ProxySourceList.vue';
import ConfigCoverage from './ConfigCoverage.vue';

const { activeSource, appState, isLoading, error, disableProxy, restoreProxy, initialize } = useProxyStore();
const { initialize: initConfig } = useConfigStore();

const currentProxyUrl = computed(() => {
  if (!activeSource.value) return null;
  return `http://127.0.0.1:${activeSource.value.http_port}`;
});

async function handleDisableProxy() {
  await disableProxy();
}

async function handleRestoreProxy() {
  await restoreProxy();
}

async function handleMinimize() {
  const win = getCurrentWindow();
  await win.hide();
}

onMounted(async () => {
  await Promise.all([
    initialize(),
    initConfig(),
  ]);
});
</script>

<template>
  <div class="min-h-screen bg-dark-400 p-4 space-y-4 animate-fade-in">
    <!-- Header Card: Current Status -->
    <div class="bg-dark-200 rounded-xl shadow-card p-4 border border-dark-100/50 card-hover">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-3">
          <!-- Proxy Icon -->
          <div class="w-10 h-10 rounded-lg bg-primary/20 flex items-center justify-center">
            <svg class="w-5 h-5 text-primary-light" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 12a9 9 0 01-9 9m9-9a9 9 0 00-9-9m9 9H3m9 9a9 9 0 01-9-9m9 9c1.657 0 3-4.03 3-9s-1.343-9-3-9m0 18c-1.657 0-3-4.03-3-9s1.343-9 3-9m-9 9a9 9 0 019-9" />
            </svg>
          </div>
          <div>
            <h1 class="text-lg font-semibold text-white tracking-tight">Proxy Manager</h1>
            <p v-if="activeSource && appState?.proxy_enabled" class="text-sm text-gray-400 mt-0.5">
              {{ activeSource.name }} · <span class="text-primary-light font-mono text-xs">{{ currentProxyUrl }}</span>
            </p>
            <p v-else class="text-sm text-gray-500 mt-0.5">
              代理未启用
            </p>
          </div>
        </div>
        <!-- Status Badge -->
        <div
          v-if="appState?.proxy_enabled"
          class="flex items-center gap-1.5 px-2.5 py-1.5 bg-success-bg rounded-full"
        >
          <span class="w-2 h-2 rounded-full bg-success status-pulse"></span>
          <span class="text-xs font-medium text-success-light">运行中</span>
        </div>
        <div
          v-else
          class="flex items-center gap-1.5 px-2.5 py-1.5 bg-disabled-bg rounded-full"
        >
          <span class="w-2 h-2 rounded-full bg-disabled"></span>
          <span class="text-xs font-medium text-gray-400">已禁用</span>
        </div>
      </div>
    </div>

    <!-- Error Display -->
    <div
      v-if="error"
      class="bg-error-bg/50 border border-error/30 rounded-xl px-4 py-3 flex items-center gap-2"
    >
      <svg class="w-5 h-5 text-error" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
      </svg>
      <span class="text-sm text-error-light">{{ error }}</span>
    </div>

    <!-- Proxy Source List Card -->
    <div class="bg-dark-200 rounded-xl shadow-card p-4 border border-dark-100/50 card-hover">
      <ProxySourceList />
    </div>

    <!-- Config Coverage Card -->
    <div class="bg-dark-200 rounded-xl shadow-card p-4 border border-dark-100/50 card-hover">
      <ConfigCoverage />
    </div>

    <!-- Action Buttons -->
    <div class="flex gap-3 pt-1">
      <button
        aria-label="禁用当前代理"
        class="flex-1 px-4 py-3 bg-error/80 hover:bg-error text-white rounded-xl font-medium transition-smooth disabled:opacity-40 disabled:cursor-not-allowed flex items-center justify-center gap-2"
        :disabled="isLoading || !appState?.proxy_enabled"
        @click="handleDisableProxy"
      >
        <svg v-if="isLoading" class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
          <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
          <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
        </svg>
        <svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M18.364 18.364A9 9 0 005.636 5.636m12.728 12.728A9 9 0 015.636 5.636m12.728 12.728L5.636 5.636" />
        </svg>
        <span>禁用代理</span>
      </button>
      <button
        aria-label="恢复上次使用的代理"
        class="flex-1 px-4 py-3 bg-success/80 hover:bg-success text-white rounded-xl font-medium transition-smooth disabled:opacity-40 disabled:cursor-not-allowed flex items-center justify-center gap-2"
        :disabled="isLoading || appState?.proxy_enabled"
        @click="handleRestoreProxy"
      >
        <svg v-if="isLoading" class="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24">
          <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
          <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
        </svg>
        <svg v-else class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
        </svg>
        <span>恢复代理</span>
      </button>
      <button
        aria-label="最小化窗口"
        class="px-4 py-3 bg-dark-100 hover:bg-dark-50 text-gray-300 rounded-xl font-medium transition-smooth disabled:opacity-40 disabled:cursor-not-allowed flex items-center justify-center"
        :disabled="isLoading"
        @click="handleMinimize"
      >
        <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 9l-7 7-7-7" />
        </svg>
      </button>
    </div>
  </div>
</template>