import {
  invoke,
  addPluginListener,
  type PluginListener,
} from "@tauri-apps/api/core";

export interface PushNotification {
  title?: string;
  body?: string;
  data: Record<string, any>;
  badge?: number;
  sound?: string;
  channelId?: string; // Android
  category?: string; // iOS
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

export interface NotificationClickPayload {
  notification?: PushNotification;
  data?: Record<string, any>;
}

export interface BufferedEvent {
  type: string;
  timestamp: number;
  delivered?: boolean;
  payload: any;
}

export async function drainEvents(): Promise<BufferedEvent[]> {
  const res = await invoke<{ events: BufferedEvent[] }>(
    "plugin:ultranotification|drain_events",
  );
  return res.events ?? [];
}

// Core Functions
export async function getToken(): Promise<TokenResult> {
  return await invoke<TokenResult>("plugin:ultranotification|get_token");
}

export async function requestPermissions(): Promise<PermissionResult> {
  return await invoke<PermissionResult>(
    "plugin:ultranotification|request_permissions",
  );
}

export async function checkPermission(): Promise<PermissionResult> {
  return await invoke<PermissionResult>(
    "plugin:ultranotification|check_permission",
  );
}

export async function setShowNotificationsInForeground(
  show: boolean,
): Promise<void> {
  return await invoke(
    "plugin:ultranotification|set_show_notifications_in_foreground",
    { show },
  );
}

export async function getShowNotificationsInForeground(): Promise<ForegroundSettings> {
  return await invoke<ForegroundSettings>(
    "plugin:ultranotification|get_show_notifications_in_foreground",
  );
}

// Event Listeners
export async function onNotificationReceived(
  handler: (notification: PushNotification) => void,
): Promise<PluginListener> {
  return addPluginListener(
    "ultranotification",
    "notification-received",
    handler,
  );
}

export async function onTokenReceived(
  handler: (data: TokenResult) => void,
): Promise<PluginListener> {
  return addPluginListener("ultranotification", "token-received", handler);
}

export async function onPermissionStateChange(
  handler: (data: PermissionResult) => void,
): Promise<PluginListener> {
  return addPluginListener(
    "ultranotification",
    "permissionStateChange",
    handler,
  );
}

export async function onNotificationClick(
  handler: (payload: NotificationClickPayload) => void,
): Promise<PluginListener> {
  return addPluginListener("ultranotification", "notification-click", handler);
}
