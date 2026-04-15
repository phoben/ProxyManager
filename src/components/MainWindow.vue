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
  <div class="min-h-screen bg-gray-50 p-4">
    <!-- Header: Current Status -->
    <div class="bg-white rounded-lg shadow-sm p-4 mb-4">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-lg font-semibold text-gray-900">Proxy Manager</h2>
          <p v-if="activeSource && appState?.proxy_enabled" class="text-sm text-gray-600">
            {{ activeSource.name }} - {{ currentProxyUrl }}
          </p>
          <p v-else class="text-sm text-gray-500">
            代理未启用
          </p>
        </div>
        <div
          v-if="appState?.proxy_enabled"
          class="px-2 py-1 bg-green-100 text-green-800 text-xs font-medium rounded"
        >
          运行中
        </div>
        <div
          v-else
          class="px-2 py-1 bg-gray-100 text-gray-600 text-xs font-medium rounded"
        >
          已禁用
        </div>
      </div>
    </div>

    <!-- Error Display -->
    <div
      v-if="error"
      class="bg-red-50 border border-red-200 text-red-700 px-4 py-3 rounded mb-4 text-sm"
    >
      {{ error }}
    </div>

    <!-- Proxy Source List -->
    <div class="bg-white rounded-lg shadow-sm p-4 mb-4">
      <ProxySourceList />
    </div>

    <!-- Config Coverage -->
    <div class="bg-white rounded-lg shadow-sm p-4 mb-4">
      <ConfigCoverage />
    </div>

    <!-- Action Buttons -->
    <div class="flex gap-3">
      <button
        aria-label="禁用当前代理"
        class="flex-1 px-4 py-2 bg-red-500 text-white rounded font-medium hover:bg-red-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
        :disabled="isLoading || !appState?.proxy_enabled"
        @click="handleDisableProxy"
      >
        禁用代理
      </button>
      <button
        aria-label="恢复上次使用的代理"
        class="flex-1 px-4 py-2 bg-green-500 text-white rounded font-medium hover:bg-green-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
        :disabled="isLoading || appState?.proxy_enabled"
        @click="handleRestoreProxy"
      >
        恢复代理
      </button>
      <button
        aria-label="最小化窗口"
        class="px-4 py-2 bg-gray-200 text-gray-700 rounded font-medium hover:bg-gray-300 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
        :disabled="isLoading"
        @click="handleMinimize"
      >
        最小化
      </button>
    </div>
  </div>
</template>