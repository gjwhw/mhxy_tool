/* ===== api-bridge.js — API 适配层 ===== */
function isTauriEnv() {
  return !!(window.__TAURI__);
}

/* 全局环境标志：app.js / ghost.js 等多处直接引用裸变量 isTauri，
   这里统一提供，与 isTauriEnv() 保持一致。必须在 app.js 之前加载。 */
var isTauri = isTauriEnv();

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
  },
  get_ocr_config: function() {
    if (isTauriEnv()) {
      return tauriInvoke('get_ocr_config')
        .then(function(obj) { return JSON.stringify(obj); });
    }
    return pywebview.api.get_ocr_config();
  },
  set_ocr_config: function(baiduApiKey, baiduSecretKey, tencentSecretId, tencentSecretKey) {
    if (isTauriEnv()) {
      return tauriInvoke('set_ocr_config', {
        baiduApiKey: baiduApiKey,
        baiduSecretKey: baiduSecretKey,
        tencentSecretId: tencentSecretId,
        tencentSecretKey: tencentSecretKey
      });
    }
    return pywebview.api.set_ocr_config(baiduApiKey, baiduSecretKey, tencentSecretId, tencentSecretKey);
  }
};

/* Tauri 事件监听 -延迟设置，等 Tauri 准备好 */
if (isTauriEnv()) {
  tauriListen('hotkey-f8', function(event) {
    if (typeof toggleTimer === 'function') {
      toggleTimer();
    }
  });

  /* 全局截图快捷键（反引号 `）：低级键盘钩子按下时会连续触发多次 keydown，
     这里做 800ms 防抖，避免一次按下触发多次截图。 */
  var _screenshotLastFire = 0;
  tauriListen('hotkey-screenshot', function(event) {
    var now = Date.now();
    if (now - _screenshotLastFire < 800) return;
    _screenshotLastFire = now;
    if (typeof takeScreenshot === 'function') {
      takeScreenshot();
    }
  });
}
