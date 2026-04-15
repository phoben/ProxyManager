import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { ProxySourcesConfig, AllStatus, AppState, ProcessStatus } from '../types';

// Reactive state
const proxySources = ref<ProxySourcesConfig>({ presets: [], customs: [] });
const appState = ref<AppState | null>(null);
const allStatus = ref<AllStatus | null>(null);
const processStatuses = ref<ProcessStatus[]>([]);
const isLoading = ref(false);
const error = ref<string | null>(null);

export function useProxyStore() {
  // Computed
  const allSources = computed(() =>
    [...proxySources.value.presets, ...proxySources.value.customs]
  );

  const activeSource = computed(() =>
    allSources.value.find(s => s.id === appState.value?.active_source_id)
  );

  // Get process running status for a source
  const getProcessStatus = (sourceId: string) => {
    return processStatuses.value.find(p => p.source_id === sourceId);
  };

  // Actions
  async function loadProxySources() {
    isLoading.value = true;
    error.value = null;
    try {
      proxySources.value = await invoke<ProxySourcesConfig>('get_proxy_sources');
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function loadAppState() {
    try {
      const status = await invoke<AllStatus>('get_all_status');
      allStatus.value = status;
      appState.value = {
        active_source_id: status.active_source_id,
        last_active_source_id: undefined,
        proxy_enabled: status.proxy_enabled,
        last_update_time: new Date().toISOString(),
      };
    } catch (e) {
      error.value = String(e);
    }
  }

  async function loadProcessStatus() {
    try {
      processStatuses.value = await invoke<ProcessStatus[]>('get_process_status');
    } catch (e) {
      // Process status is optional, don't show error
      console.warn('Failed to load process status:', e);
    }
  }

  async function switchProxy(sourceId: string) {
    isLoading.value = true;
    error.value = null;
    try {
      await invoke('switch_proxy_source', { sourceId });
      await loadAppState();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function disableProxy() {
    isLoading.value = true;
    error.value = null;
    try {
      await invoke('disable_proxy');
      await loadAppState();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function restoreProxy() {
    isLoading.value = true;
    error.value = null;
    try {
      await invoke('restore_proxy');
      await loadAppState();
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function initialize() {
    await loadProxySources();
    await loadAppState();
    await loadProcessStatus();
  }

  return {
    proxySources,
    appState,
    allStatus,
    processStatuses,
    isLoading,
    error,
    allSources,
    activeSource,
    getProcessStatus,
    loadProxySources,
    loadAppState,
    loadProcessStatus,
    switchProxy,
    disableProxy,
    restoreProxy,
    initialize,
  };
}