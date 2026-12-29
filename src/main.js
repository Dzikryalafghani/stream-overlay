// src/main.js
const { app, BrowserWindow, Tray, Menu, ipcMain, screen, nativeImage, shell } = require("electron");
const path = require("path");
const fs = require("fs");

app.commandLine.appendSwitch("autoplay-policy", "no-user-gesture-required");

const configDir = app.getPath("userData");
const configPath = path.join(configDir, "widgets-config.json");
const iconPath = path.join(__dirname, "../assets/icon.png");
const preloadPath = path.join(__dirname, "preload.js");

const defaultWidgets = [
  { id: "alert-1", name: "Donation Alert", url: "https://example.com", x: 500, y: 20, width: 800, height: 600, scale: 0.58, enabled: false },
  { id: "chat-1", name: "Live Chat", url: "https://example.com", x: 10, y: 300, width: 500, height: 420, scale: 0.95, enabled: false }
];

let overlayWin = null;
let settingsWin = null;
let tray = null;
let isEditMode = false;

const isAlive = (win) => !!win && !win.isDestroyed();

function getIcon() {
  return fs.existsSync(iconPath) ? nativeImage.createFromPath(iconPath) : nativeImage.createEmpty();
}

function loadConfig() {
  try {
    if (fs.existsSync(configPath)) {
      const data = JSON.parse(fs.readFileSync(configPath, "utf-8"));
      if (Array.isArray(data)) return data;
    }
  } catch (e) {
    console.error("Gagal membaca config:", e);
  }
  return structuredClone(defaultWidgets);
}

function saveConfig(widgets) {
  fs.mkdirSync(configDir, { recursive: true });
  const tmp = configPath + ".tmp";
  fs.writeFileSync(tmp, JSON.stringify(widgets, null, 2));
  fs.renameSync(tmp, configPath);
}

function createOverlayWindow() {
  const { bounds } = screen.getPrimaryDisplay();

  overlayWin = new BrowserWindow({
    title: "stream-overlay",
    x: bounds.x,
    y: bounds.y,
    width: bounds.width,
    height: bounds.height,
    transparent: true,
    frame: false,
    alwaysOnTop: true,
    hasShadow: false,
    skipTaskbar: true,
    focusable: false,
    resizable: false,
    show: false,
    webPreferences: {
      preload: preloadPath,
      webviewTag: true,
      contextIsolation: true,
      nodeIntegration: false
    }
  });

  overlayWin.setAlwaysOnTop(true, "screen-saver");
  overlayWin.setVisibleOnAllWorkspaces(true, { visibleOnFullScreen: true });
  overlayWin.setIgnoreMouseEvents(true, { forward: true });

  overlayWin.once("ready-to-show", () => overlayWin.showInactive());
  overlayWin.on("closed", () => { overlayWin = null; });
  overlayWin.loadFile(path.join(__dirname, "overlay.html"));
}

function openSettingsWindow() {
  if (isAlive(settingsWin)) {
    settingsWin.show();
    settingsWin.focus();
    return;
  }

  settingsWin = new BrowserWindow({
    title: "Stream Overlay - Settings",
    width: 820,
    height: 620,
    resizable: true,
    show: false,
    icon: fs.existsSync(iconPath) ? iconPath : undefined,
    webPreferences: {
      preload: preloadPath,
      contextIsolation: true,
      nodeIntegration: false
    }
  });

  settingsWin.setMenuBarVisibility(false);

  settingsWin.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) shell.openExternal(url);
    return { action: "deny" };
  });

  settingsWin.once("ready-to-show", () => settingsWin.show());
  settingsWin.focus();
  settingsWin.on("closed", () => { settingsWin = null; });
  settingsWin.loadFile(path.join(__dirname, "settings.html"));
}

function setEditMode(enabled) {
  isEditMode = !!enabled;
  if (!isAlive(overlayWin)) return;

  if (isEditMode) {
    overlayWin.setFocusable(true);
    overlayWin.setIgnoreMouseEvents(false);
    overlayWin.focus();
  } else {
    overlayWin.setIgnoreMouseEvents(true, { forward: true });
    overlayWin.setFocusable(false);
  }

  overlayWin.webContents.send("edit-mode-changed", isEditMode);
  updateTrayMenu();
}

function updateTrayMenu() {
  if (!tray) return;

  tray.setContextMenu(Menu.buildFromTemplate([
    { label: "Stream Overlay v1.0", enabled: false },
    { type: "separator" },
    { label: "Pengaturan Widget...", click: openSettingsWindow },
    {
      label: isEditMode ? "Selesai Atur Posisi (Kunci)" : "Atur Posisi & Ukuran (Drag)",
      click: () => setEditMode(!isEditMode)
    },
    {
      label: "Muat Ulang Overlay",
      click: () => { if (isAlive(overlayWin)) overlayWin.reload(); }
    },
    { type: "separator" },
    { label: "Keluar", click: () => app.quit() }
  ]));
}

function registerIpc() {
  ipcMain.handle("get-config", () => loadConfig());

  ipcMain.handle("save-config", (_, widgets) => {
    if (!Array.isArray(widgets)) throw new Error("Config harus berupa array");
    saveConfig(widgets);
    if (isAlive(overlayWin)) overlayWin.webContents.send("config-updated", widgets);
    return true;
  });

  ipcMain.on("toggle-edit-mode", (_, enabled) => setEditMode(enabled));
}

function start() {
  registerIpc();
  createOverlayWindow();

  tray = new Tray(getIcon());
  tray.setToolTip("Stream Overlay");
  updateTrayMenu();

  openSettingsWindow();
}

if (!app.requestSingleInstanceLock()) {
  app.quit();
} else {
  app.on("second-instance", () => openSettingsWindow());
  app.commandLine.appendSwitch("ozone-platform", "x11");
  app.whenReady().then(start);
}

app.on("window-all-closed", (e) => e.preventDefault());
