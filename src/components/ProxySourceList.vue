<script setup lang="ts">
import { useProxyStore } from '../composables/useProxyStore';

const { allSources, appState, switchProxy, isLoading, getProcessStatus } = useProxyStore();

function getProxyUrl(source: typeof allSources.value[0]): string {
  return `http://127.0.0.1:${source.http_port}`;
}

function handleSelect(sourceId: string) {
  if (sourceId !== appState.value?.active_source_id && !isLoading.value) {
    switchProxy(sourceId);
  }
}

function getRunningStatus(sourceId: string): 'running' | 'not_running' | 'unknown' {
  const status = getProcessStatus(sourceId);
  if (!status) return 'unknown';
  return status.is_running ? 'running' : 'not_running';
}
</script>

<template>
  <div class="space-y-3">
    <!-- Section Header -->
    <div class="flex items-center gap-2 mb-3">
      <svg class="w-4 h-4 text-primary-light" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 12h14M5 12a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v4a2 2 0 01-2 2M5 12a2 2 0 00-2 2v4a2 2 0 002 2h14a2 2 0 002-2v-4a2 2 0 00-2-2m-2-4h.01M17 16h.01" />
      </svg>
      <h3 class="text-sm font-semibold text-white">代理源</h3>
    </div>

    <div v-if="allSources.length === 0" class="text-gray-500 text-sm py-8 text-center">
      <svg class="w-8 h-8 mx-auto mb-2 text-gray-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" />
      </svg>
      暂无代理源
    </div>

    <!-- Proxy Source List Items -->
    <div
      v-for="source in allSources"
      :key="source.id"
      role="button"
      tabindex="0"
      class="group flex items-center gap-4 p-3 rounded-lg cursor-pointer transition-smooth focus:outline-none focus:ring-2 focus:ring-primary focus:ring-offset-2 focus:ring-offset-dark-200"
      :class="{
        'bg-primary/10 border border-primary/30 shadow-glow-sm': source.id === appState?.active_source_id,
        'bg-dark-100/50 hover:bg-dark-100 border border-transparent hover:border-dark-50/30': source.id !== appState?.active_source_id
      }"
      :aria-label="`选择代理源 ${source.name}`"
      @click="handleSelect(source.id)"
      @keydown.enter="handleSelect(source.id)"
      @keydown.space.prevent="handleSelect(source.id)"
    >
      <!-- Selection Indicator -->
      <div class="flex items-center justify-center w-5 h-5">
        <div
          v-if="source.id === appState?.active_source_id"
          class="w-4 h-4 rounded-full bg-primary shadow-glow-sm flex items-center justify-center"
        >
          <svg class="w-2.5 h-2.5 text-white" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd" />
          </svg>
        </div>
        <div
          v-else
          class="w-4 h-4 rounded-full border-2 border-gray-600 group-hover:border-gray-500"
        ></div>
      </div>

      <!-- Source Info -->
      <div class="flex-1 min-w-0">
        <div class="flex items-center gap-2">
          <span class="font-medium text-white">{{ source.name }}</span>
          <span
            v-if="source.is_builtin"
            class="text-xs px-1.5 py-0.5 bg-primary/20 text-primary-light rounded"
          >
            内置
          </span>
        </div>
        <div class="text-sm text-gray-500 font-mono mt-0.5">
          {{ getProxyUrl(source) }}
        </div>
      </div>

      <!-- Process Status -->
      <div class="flex items-center gap-2">
        <template v-if="source.process_name">
          <span
            class="w-2.5 h-2.5 rounded-full"
            :class="{
              'bg-success status-pulse': getRunningStatus(source.id) === 'running',
              'bg-gray-600': getRunningStatus(source.id) === 'not_running',
              'bg-gray-700': getRunningStatus(source.id) === 'unknown'
            }"
          ></span>
          <span
            class="text-xs"
            :class="{
              'text-success-light': getRunningStatus(source.id) === 'running',
              'text-gray-500': getRunningStatus(source.id) === 'not_running',
              'text-gray-600': getRunningStatus(source.id) === 'unknown'
            }"
          >
            {{ getRunningStatus(source.id) === 'running' ? '运行中' : getRunningStatus(source.id) === 'not_running' ? '未运行' : '-' }}
          </span>
        </template>
        <span v-else class="text-xs text-gray-600">-</span>
      </div>
    </div>
  </div>
</template>