/* ===== api-bridge.js — API 适配层 ===== */
function isTauriEnv() {
  return !!(window.__TAURI__);
}

function tauriInvoke(cmd, args) {
  return window.__TAURI__.core.invoke(cmd, args);
}

function tauriListen(event, handler) {
  return window.__TAURI__.event.listen(event, handler);
}

var bridge = {
  get_maps: function(ghostType) {
    if (isTauriEnv()) {
      return tauriInvoke('get_maps', { ghostType: ghostType })
        .then(function(arr) { return JSON.stringify(arr); });
    }
    return pywebview.api.get_maps(ghostType);
  },
  calculate_range: function(mapId, x, y, ghostType) {
    if (isTauriEnv()) {
      return tauriInvoke('calculate_range', { mapId: mapId, x: x, y: y, ghostType: ghostType })
        .then(function(obj) { return JSON.stringify(obj); });
    }
    return pywebview.api.calculate_range(mapId, x, y, ghostType);
  },
  ocr_from_clipboard: function() {
    if (isTauriEnv()) {
      return tauriInvoke('ocr_from_clipboard')
        .then(function(obj) { return JSON.stringify(obj); });
    }
    return pywebview.api.ocr_from_clipboard();
  },
  ocr_from_base64: function(b64Data) {
    if (isTauriEnv()) {
      return tauriInvoke('ocr_from_base64', { b64Data: b64Data })
        .then(function(obj) { return JSON.stringify(obj); });
    }
    return pywebview.api.ocr_from_base64(b64Data);
  },
  take_screenshot: function() {
    if (isTauriEnv()) {
      return tauriInvoke('take_screenshot')
        .then(function(obj) { return JSON.stringify(obj); });
    }
    return pywebview.api.take_screenshot();
  },
  debug_screenshot: function() {
    if (isTauriEnv()) {
      return tauriInvoke('debug_screenshot');
    }
    return pywebview.api.debug_screenshot();
  },
  get_map_image: function(mapId) {
    if (isTauriEnv()) {
      return tauriInvoke('get_map_image', { mapId: mapId });
    }
    return pywebview.api.get_map_image(mapId);
  },
  set_always_on_top: function(top) {
    if (isTauriEnv()) {
      return tauriInvoke('set_always_on_top', { top: top });
    }
    return pywebview.api.set_always_on_top(top);
  },
  set_theme: function(theme) {
    if (isTauriEnv()) {
      return tauriInvoke('set_theme', { theme: theme });
    }
    return pywebview.api.set_theme(theme);
  },
  save_theme: function(theme) {
    if (isTauriEnv()) {
      return tauriInvoke('set_theme', { theme: theme });
    }
    return pywebview.api.save_theme(theme);
  },
  get_theme: function() {
    if (isTauriEnv()) {
      return tauriInvoke('get_theme');
    }
    return pywebview.api.get_theme();
  },
  close_window: function() {
    if (isTauriEnv()) {
      return tauriInvoke('close_window');
    }
    return pywebview.api.close_window();
  },
  minimize_to_tray: function() {
    if (isTauriEnv()) {
      return tauriInvoke('minimize_to_tray');
    }
    return pywebview.api.minimize_to_tray();
  }
};

/* Tauri 事件监听 -延迟设置，等 Tauri 准备好 */
if (isTauriEnv()) {
  tauriListen('hotkey-f8', function(event) {
    if (typeof toggleTimer === 'function') {
      toggleTimer();
    }
  });
}
