<p align="center">
  <img src="assets/logo.svg" width="96" alt="Stream Overlay logo">
</p>

# Stream Overlay

Overlay desktop transparan dan click-through untuk streamer di Linux. Widget chat, notifikasi follow, donasi, dan lainnya tampil di atas game tanpa menghalangi klik.

## Fitur

- Hotkey `Ctrl+Alt+E` untuk mode atur posisi saat game aktif
- Overlay transparan, klik tembus ke aplikasi di bawahnya
- Hingga 10 widget aktif dari satu config
- Geser dan ubah ukuran widget langsung di layar (mode Atur posisi)
- Skala isi widget dengan tombol `+` dan `-`
- Dashboard pengaturan dari tray: widget, pengaturan, tutorial, dan tentang
- Bahasa Indonesia dan English
- Mode kurangi animasi
- Ringan: dibangun dengan Tauri, bukan Electron

## Preview

<p align="center">
  <img src="docs/screenshots/beranda.png" width="48%" alt="Beranda">
  <img src="docs/screenshots/widget.png" width="48%" alt="Daftar widget">
</p>

## Persyaratan

- Linux dengan sesi X11, atau Wayland dengan XWayland
- Rust (lewat rustup)
- Node.js 18 atau lebih baru
- Paket sistem untuk WebKitGTK 4.1

Di Arch Linux, pasang paket sistem dengan:

```bash
sudo pacman -S webkit2gtk-4.1 base-devel curl wget file openssl librsvg libayatana-appindicator
```

Di Wayland, overlay di atas game bergantung pada compositor. Jalankan dengan `GDK_BACKEND=x11` agar transparansi dan klik tembus bekerja.

## Instalasi

```bash
git clone https://github.com/Dzikryalafghani/stream-overlay.git
cd stream-overlay/src-tauri-app
npm install
```

## Menjalankan

Mode pengembangan (config dibaca langsung dari `src/`):

```bash
cd src-tauri-app
env GDK_BACKEND=x11 npm run tauri dev
```

Build release:

```bash
cd src-tauri-app
env GDK_BACKEND=x11 npm run tauri build
env GDK_BACKEND=x11 ./src-tauri/target/release/src-tauri-app
```

Tray icon muncul di panel. Dari menunya, pilih **Pengaturan** untuk membuka dashboard, **Atur posisi** untuk mode edit, atau **Keluar**.

Di KDE, ikon tray mungkin perlu diaktifkan dulu di pengaturan panel (klik kanan area tray, lalu **Configure System Tray**, dan atur entri ke **Always shown**). Di GNOME, pasang extension AppIndicator.

## Cara Pakai

1. Buka **Pengaturan** dari tray, lalu pilih halaman **Widget**.
2. Klik **Tambah**, isi URL widget dari platform streaming kamu.
3. Nyalakan **Aktif**, lalu klik **Simpan**. Overlay langsung memuat ulang widget.
4. Klik **Atur posisi** untuk menggeser dan mengubah ukuran widget di layar.
5. Klik kotak widget, lalu tekan `+` atau `-` untuk mengubah skalanya.
6. Klik **Simpan dan kunci** di banner atas. Overlay kembali tembus klik.

Config disimpan di `~/.config/stream-overlay-tauri/widgets-config.json`.

## Struktur Proyek

```
stream-overlay/
├── assets/
│   └── icon.png
├── docs/
│   └── screenshots/
├── src-tauri-app/
│   ├── src/
│   │   ├── index.html         # Overlay transparan dan mode atur posisi
│   │   ├── settings.html      # Dashboard: widget, pengaturan, tutorial, tentang
│   │   ├── styles.css
│   │   └── widgets-config.json  # Config contoh (dibaca saat build)
│   ├── src-tauri/
│   │   ├── src/lib.rs         # Tray, jendela, klik tembus, dan penyimpanan config
│   │   ├── tauri.conf.json
│   │   └── capabilities/
│   └── package.json
├── DESIGN.md                  # Arah visual proyek
└── README.md
```

## Konfigurasi

| Pengaturan | Lokasi | Keterangan |
|---|---|---|
| Widget dan posisi | `~/.config/stream-overlay-tauri/widgets-config.json` | Dikelola dari dashboard dan mode atur posisi |
| Default widget baru | localStorage dashboard | Skala, lebar, tinggi |
| Bahasa dan animasi | localStorage dashboard | Disimpan per perangkat |
| Link donasi, Discord, GitHub | `LINKS` di `src-tauri-app/src/settings.html` | Ganti dengan link milikmu |

## Pengembangan

Tampilan dashboard ada di `src-tauri-app/src/settings.html`. Warna diatur di bagian `:root`, dan teks di objek `T`. Overlay ada di `src-tauri-app/src/index.html`. Logika tray, jendela, dan penyimpanan ada di `src-tauri-app/src-tauri/src/lib.rs`.

Karena folder `src/` di-embed ke binary saat build, perubahan di sana perlu build ulang, kecuali kalau memakai mode `tauri dev`.

Versi Electron sebelumnya disimpan di branch `archive/electron`.

## Lisensi

MIT
