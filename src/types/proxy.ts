/**
 * Represents a single proxy source configuration
 */
export interface ProxySource {
  id: string;
  name: string;
  http_port: number;
  https_port: number;
  socks_port?: number;
  process_name?: string;
  is_builtin: boolean;
}

/**
 * Contains all proxy sources (presets + customs)
 */
export interface ProxySourcesConfig {
  presets: ProxySource[];
  customs: ProxySource[];
}

/**
 * Windows system proxy status from registry
 */
export interface SystemProxyStatus {
  proxy_enable: boolean;
  proxy_server?: string;
}

/**
 * Environment variables proxy status
 */
export interface EnvProxyStatus {
  http_proxy?: string;
  https_proxy?: string;
  all_proxy?: string;
}

/**
 * Application runtime state
 */
export interface AppState {
  active_source_id?: string;
  last_active_source_id?: string;
  proxy_enabled: boolean;
  last_update_time: string;
}

/**
 * Comprehensive proxy status for UI display
 */
export interface AllStatus {
  system_proxy: SystemProxyStatus;
  env_proxy: EnvProxyStatus;
  active_source_id?: string;
  proxy_enabled: boolean;
}