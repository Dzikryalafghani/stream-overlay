const { contextBridge, ipcRenderer } = require("electron");

contextBridge.exposeInMainWorld("overlayAPI", {
  getConfig: () => ipcRenderer.invoke("get-config"),
  saveConfig: (widgets) => ipcRenderer.invoke("save-config", widgets),
  toggleEditMode: (enabled) => ipcRenderer.send("toggle-edit-mode", enabled),
  onConfigUpdated: (callback) => ipcRenderer.on("config-updated", (_, data) => callback(data)),
  onEditModeChanged: (callback) => ipcRenderer.on("edit-mode-changed", (_, enabled) => callback(enabled))
});
