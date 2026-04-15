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
 * Git proxy status from .gitconfig
 */
export interface GitProxyStatus {
  http_proxy?: string;
  https_proxy?: string;
  config_path: string;
  exists: boolean;
}

/**
 * npm proxy status from .npmrc
 */
export interface NpmProxyStatus {
  proxy?: string;
  https_proxy?: string;
  config_path: string;
  exists: boolean;
}

/**
 * Docker proxy status from config.json
 */
export interface DockerProxyStatus {
  http_proxy?: string;
  https_proxy?: string;
  config_path: string;
  exists: boolean;
}

/**
 * pip proxy status from pip.ini
 */
export interface PipProxyStatus {
  proxy?: string;
  config_path: string;
  exists: boolean;
}

/**
 * VS Code / Cursor proxy status from settings.json
 */
export interface VsCodeProxyStatus {
  http_proxy?: string;
  config_path: string;
  exists: boolean;
  is_cursor: boolean;
}

/**
 * JetBrains proxy status from idea.properties
 */
export interface JetBrainsProxyStatus {
  proxy_host?: string;
  proxy_port?: number;
  configured_ides: string[];
  jetbrains_dir: string;
  dir_exists: boolean;
}

/**
 * Process running status
 */
export interface ProcessStatus {
  source_id: string;
  process_name: string;
  is_running: boolean;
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
  git_proxy?: GitProxyStatus;
  npm_proxy?: NpmProxyStatus;
  docker_proxy?: DockerProxyStatus;
  pip_proxy?: PipProxyStatus;
  vscode_proxy?: VsCodeProxyStatus;
  cursor_proxy?: VsCodeProxyStatus;
  jetbrains_proxy?: JetBrainsProxyStatus;
  active_source_id?: string;
  proxy_enabled: boolean;
}