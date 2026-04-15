import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { AppConfig } from '../types';

const appConfig = ref<AppConfig>({
  enabled_targets: [],
  startup_settings: {
    auto_start: true,
    check_connectivity_on_switch: true,
    refresh_interval_seconds: 30,
  },
  installed_software: {
    jetbrains: [],
    visual_studio: [],
    vscode: true,
    cursor: false,
  },
});

const isLoading = ref(false);
const error = ref<string | null>(null);

export function useConfigStore() {
  async function loadConfig() {
    isLoading.value = true;
    error.value = null;
    try {
      appConfig.value = await invoke<AppConfig>('get_app_config');
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function saveConfig() {
    isLoading.value = true;
    error.value = null;
    try {
      await invoke('update_app_config', { config: appConfig.value });
    } catch (e) {
      error.value = String(e);
    } finally {
      isLoading.value = false;
    }
  }

  async function toggleTarget(targetId: string) {
    const targets = appConfig.value.enabled_targets;
    const index = targets.indexOf(targetId);

    if (index === -1) {
      targets.push(targetId);
    } else {
      targets.splice(index, 1);
    }

    await saveConfig();
  }

  function isTargetEnabled(targetId: string): boolean {
    return appConfig.value.enabled_targets.includes(targetId);
  }

  async function initialize() {
    await loadConfig();
  }

  return {
    appConfig,
    isLoading,
    error,
    loadConfig,
    saveConfig,
    toggleTarget,
    isTargetEnabled,
    initialize,
  };
}