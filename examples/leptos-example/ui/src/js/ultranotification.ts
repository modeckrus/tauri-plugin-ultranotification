/**
 * UltraNotification frontend bridge (Variant C)
 *
 * This file exposes a light wrapper around the plugin commands and
 * registers them on a global namespace window.__ULTRA__ so that
 * wasm-bindgen (Rust Leptos code) can access them via extern bindings.
 *
 * NOTE:
 * - We rely on @tauri-apps/api/core only for invoke (keeps bundle minimal).
 * - We DO NOT use addPluginListener here because the plugin does not
 *   implement register_listener/remove_listener commands yet.
 * - Events emitted by the Rust plugin (app.emit) should be subscribed
 *   to via the global event API from Rust side if needed (or you can
 *   extend this bridge later).
 */

import { invoke } from "@tauri-apps/api/core";

// -------------------- Types --------------------

export interface PushNotification {
  title?: string;
  body?: string;
  data?: Record<string, any>;
  badge?: number;
  sound?: string;
  channelId?: string;
  category?: string;
}

export interface TokenResult {
  token: string;
}

export interface PermissionResult {
  permissionState: string;
}

export interface ForegroundSettings {
  show: boolean;
}

export interface ShowNotificationOptions {
  title?: string;
  body?: string;
  data?: Record<string, any>;
}

// -------------------- Core Commands --------------------

async function getToken(): Promise<TokenResult> {
  return invoke<TokenResult>("plugin:ultranotification|get_token");
}

async function requestPermissions(): Promise<PermissionResult> {
  return invoke<PermissionResult>(
    "plugin:ultranotification|request_permissions",
  );
}

async function checkPermission(): Promise<PermissionResult> {
  return invoke<PermissionResult>("plugin:ultranotification|check_permission");
}

async function setShowNotificationsInForeground(
  show: boolean,
): Promise<ForegroundSettings> {
  await invoke(
    "plugin:ultranotification|set_show_notifications_in_foreground",
    { show },
  );
  // We assume backend echoes the final state via returned ForegroundSettings
  return { show };
}

async function getShowNotificationsInForeground(): Promise<ForegroundSettings> {
  return invoke<ForegroundSettings>(
    "plugin:ultranotification|get_show_notifications_in_foreground",
  );
}

async function showNotification(
  options?: ShowNotificationOptions,
): Promise<void> {
  // Backend command currently accepts optional payload; if supplied serialize shape
  const payload = options
    ? {
        notification: {
          title: options.title,
          body: options.body,
          data: options.data ?? {},
        },
      }
    : undefined;

  // If you later change Rust command signature, adjust here.
  await invoke("plugin:ultranotification|show_notification", payload);
}

// -------------------- Global Export --------------------

declare global {
  interface Window {
    __ULTRA__?: {
      getToken: typeof getToken;
      requestPermissions: typeof requestPermissions;
      checkPermission: typeof checkPermission;
      setShowNotificationsInForeground: typeof setShowNotificationsInForeground;
      getShowNotificationsInForeground: typeof getShowNotificationsInForeground;
      showNotification: typeof showNotification;
    };
  }
}

window.__ULTRA__ = {
  getToken,
  requestPermissions,
  checkPermission,
  setShowNotificationsInForeground,
  getShowNotificationsInForeground,
  showNotification,
};

// (Optional) Allow module consumers to import directly.
export const Ultra = window.__ULTRA__;
