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
  <div class="space-y-2">
    <h3 class="text-sm font-semibold text-gray-700 mb-3">代理源</h3>

    <div v-if="allSources.length === 0" class="text-gray-500 text-sm">
      暂无代理源
    </div>

    <div
      v-for="source in allSources"
      :key="source.id"
      role="button"
      tabindex="0"
      class="flex items-center gap-3 p-2 rounded cursor-pointer hover:bg-gray-50 transition-colors focus:outline-none focus:ring-2 focus:ring-blue-500"
      :class="{ 'bg-blue-50 ring-1 ring-blue-200': source.id === appState?.active_source_id }"
      :aria-label="`选择代理源 ${source.name}`"
      @click="handleSelect(source.id)"
      @keydown.enter="handleSelect(source.id)"
      @keydown.space.prevent="handleSelect(source.id)"
    >
      <input
        type="radio"
        :checked="source.id === appState?.active_source_id"
        :disabled="isLoading"
        :aria-label="`激活 ${source.name}`"
        class="w-4 h-4 text-blue-600 focus:ring-blue-500"
        @click.stop
        @change="handleSelect(source.id)"
      />

      <div class="flex-1 min-w-0">
        <div class="flex items-center gap-2">
          <span class="font-medium text-gray-900">{{ source.name }}</span>
          <span v-if="source.is_builtin" class="text-xs px-1.5 py-0.5 bg-blue-100 text-blue-700 rounded">
            内置
          </span>
        </div>
        <div class="text-sm text-gray-500">
          {{ getProxyUrl(source) }}
        </div>
      </div>

      <!-- Process running status -->
      <div class="flex items-center gap-1.5 text-xs">
        <span
          v-if="source.process_name"
          class="flex items-center gap-1"
          :class="{
            'text-green-600': getRunningStatus(source.id) === 'running',
            'text-gray-400': getRunningStatus(source.id) === 'not_running',
            'text-gray-300': getRunningStatus(source.id) === 'unknown'
          }"
        >
          <span
            class="w-2 h-2 rounded-full"
            :class="{
              'bg-green-500': getRunningStatus(source.id) === 'running',
              'bg-gray-400': getRunningStatus(source.id) === 'not_running',
              'bg-gray-300': getRunningStatus(source.id) === 'unknown'
            }"
          ></span>
          <span v-if="getRunningStatus(source.id) === 'running'">运行中</span>
          <span v-else-if="getRunningStatus(source.id) === 'not_running'">未运行</span>
          <span v-else>-</span>
        </span>
        <span v-else class="text-gray-400">-</span>
      </div>
    </div>
  </div>
</template>