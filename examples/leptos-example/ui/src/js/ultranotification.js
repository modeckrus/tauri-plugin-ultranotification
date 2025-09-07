/**
 * UltraNotification frontend bridge (self-contained JS)
 *
 * Generated from guest-js/index.ts (inlined) to avoid resolving external
 * "@tauri-apps/api/core" during Trunk asset processing.
 *
 * Provides:
 *  - getToken()
 *  - requestPermissions()
 *  - setShowNotificationsInForeground(show)
 *  - getShowNotificationsInForeground()
 *  - onNotificationReceived(handler)
 *  - onTokenReceived(handler)
 *  - onPermissionStateChange(handler)
 *  - onNotificationClick(handler)
 *
 * Exposed globally as window.__ULTRA__
 */

// -------- Internal minimal wrappers (invoke & addPluginListener) --------
function __ultra__getCore() {
  return (
    (typeof window !== "undefined" &&
      window.__TAURI__ &&
      window.__TAURI__.core) ||
    null
  );
}

function invoke(cmd, args) {
  const core = __ultra__getCore();
  if (!core || typeof core.invoke !== "function") {
    return Promise.reject(
      new Error("[ultranotification] Tauri core.invoke not available"),
    );
  }
  return core.invoke(cmd, args);
}

function addPluginListener(plugin, event, handler) {
  const core = __ultra__getCore();
  if (!core || typeof core.addPluginListener !== "function") {
    return Promise.reject(
      new Error(
        "[ultranotification] Tauri core.addPluginListener not available",
      ),
    );
  }
  return core.addPluginListener(plugin, event, handler);
}

// -------------------- Core Commands --------------------
async function getToken() {
  return invoke("plugin:ultranotification|get_token");
}

async function requestPermissions() {
  return invoke("plugin:ultranotification|request_permissions");
}

async function checkPermission() {
  return invoke("plugin:ultranotification|check_permission");
}

async function setShowNotificationsInForeground(show) {
  await invoke(
    "plugin:ultranotification|set_show_notifications_in_foreground",
    { show },
  );
  return { show };
}

async function getShowNotificationsInForeground() {
  return invoke(
    "plugin:ultranotification|get_show_notifications_in_foreground",
  );
}

// -------------------- Event Listeners --------------------
async function onNotificationReceived(handler) {
  return addPluginListener(
    "ultranotification",
    "notification-received",
    handler,
  );
}

async function onTokenReceived(handler) {
  return addPluginListener("ultranotification", "token-received", handler);
}

async function onPermissionStateChange(handler) {
  return addPluginListener(
    "ultranotification",
    "permissionStateChange",
    handler,
  );
}

async function onNotificationClick(handler) {
  return addPluginListener("ultranotification", "notification-click", handler);
}

// -------------------- Global Export --------------------
const existing = (typeof window !== "undefined" && window.__ULTRA__) || {};

const api = {
  ...existing,
  getToken,
  requestPermissions,
  checkPermission,
  setShowNotificationsInForeground,
  getShowNotificationsInForeground,
  onNotificationReceived,
  onTokenReceived,
  onPermissionStateChange,
  onNotificationClick,
};

if (typeof window !== "undefined") {
  window.__ULTRA__ = api;
}

// Named exports (ESM)
export {
  getToken,
  requestPermissions,
  checkPermission,
  setShowNotificationsInForeground,
  getShowNotificationsInForeground,
  onNotificationReceived,
  onTokenReceived,
  onPermissionStateChange,
  onNotificationClick,
};

// Convenience default-style export
export const Ultra = api;

// CommonJS compatibility (if ever bundled differently)
if (typeof module !== "undefined" && module.exports) {
  module.exports = api;
}
