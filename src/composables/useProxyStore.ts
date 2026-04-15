import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { ProxySourcesConfig, ProxySource, AllStatus, AppState } from '../types';

// Reactive state
const proxySources = ref<ProxySourcesConfig>({ presets: [], customs: [] });
const appState = ref<AppState | null>(null);
const allStatus = ref<AllStatus | null>(null);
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
  }

  return {
    proxySources,
    appState,
    allStatus,
    isLoading,
    error,
    allSources,
    activeSource,
    loadProxySources,
    loadAppState,
    switchProxy,
    disableProxy,
    restoreProxy,
    initialize,
  };
}