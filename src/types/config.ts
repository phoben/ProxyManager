/**
 * Application startup and behavior settings
 */
export interface StartupSettings {
  auto_start: boolean;
  check_connectivity_on_switch: boolean;
  refresh_interval_seconds: number;
}

/**
 * Detected installed software for proxy target configuration
 */
export interface InstalledSoftware {
  jetbrains: string[];
  visual_studio: string[];
  vscode: boolean;
  cursor: boolean;
}

/**
 * Main application configuration
 */
export interface AppConfig {
  enabled_targets: string[];
  startup_settings: StartupSettings;
  installed_software: InstalledSoftware;
}