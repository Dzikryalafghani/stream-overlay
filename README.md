<p align="center">
  <img src="assets/logo.svg" width="96" alt="Stream Overlay logo">
</p>

# Stream Overlay

Overlay desktop transparan dan click-through untuk streamer. Widget chat, notifikasi follow, donasi, dan lainnya tampil di atas game tanpa menghalangi klik.

[![Release](https://img.shields.io/github/v/release/Dzikryalafghani/stream-overlay)](https://github.com/Dzikryalafghani/stream-overlay/releases/latest)
![Linux](https://img.shields.io/badge/Linux-diuji-brightgreen)
![Windows](https://img.shields.io/badge/Windows-beta-orange)
![macOS](https://img.shields.io/badge/macOS-beta-orange)
![License](https://img.shields.io/badge/license-MIT-blue)

## Fitur

- Hotkey `Ctrl+Alt+E` untuk mode atur posisi saat game aktif
- Overlay transparan, klik tembus ke aplikasi di bawahnya
- Hingga 10 widget aktif dari satu config
- Geser dan ubah ukuran widget langsung di layar (mode Atur posisi)
- Skala isi widget dengan tombol `+` dan `-`
- Dashboard pengaturan dari tray: widget, pengaturan, tutorial, dan tentang
- Peringatan untuk widget yang URL-nya belum diisi
- Bahasa Indonesia dan English
- Mode kurangi animasi
- Ringan: dibangun dengan Tauri, bukan Electron

## Preview

<p align="center">
  <img src="docs/screenshots/beranda.png" width="48%" alt="Beranda dashboard">
  <img src="docs/screenshots/widget.png" width="48%" alt="Daftar widget">
</p>

## Unduh

Ambil file dari [halaman rilis terbaru](https://github.com/Dzikryalafghani/stream-overlay/releases/latest).

| Platform | File | Status |
|---|---|---|
| Linux | `.AppImage`, `.deb`, `.rpm`, atau `.tar.gz` | Diuji di X11 |
| Windows | `.exe` (installer) atau `.msi` | Beta, belum diuji di perangkat sebenarnya |
| macOS | `.dmg` (Apple Silicon) | Beta, belum diuji di perangkat sebenarnya |
| macOS Intel | belum tersedia | - |

Transparansi, klik-tembus, dan hotkey di Windows dan macOS bisa berbeda dari Linux. Kalau menemukan masalah, buka [issue](https://github.com/Dzikryalafghani/stream-overlay/issues).

## Persyaratan

### Linux

- Sesi X11, atau Wayland dengan XWayland. Jalankan dengan `GDK_BACKEND=x11` agar transparansi dan klik-tembus bekerja.
- Untuk alert yang punya suara, pasang plugin GStreamer: `sudo pacman -S gst-plugins-good gst-plugins-bad` (Arch), atau paket `gstreamer1.0-plugins-good` dan `gstreamer1.0-plugins-bad` di distro lain.
- Di KDE, ikon tray mungkin perlu diaktifkan dulu: klik kanan area tray, **Configure System Tray**, lalu atur entri ke **Always shown**.
- Di GNOME, pasang extension AppIndicator.

Di Arch Linux, paket sistem untuk build dari source:

```bash
sudo pacman -S webkit2gtk-4.1 base-devel curl wget file openssl librsvg libayatana-appindicator
```

### Windows dan macOS

Belum diuji di perangkat sebenarnya. Kalau mau mencoba build dari source, pasang Rust (lewat rustup) dan Node.js 18 atau lebih baru, lalu ikuti bagian Menjalankan dengan `npm run tauri dev`.

## Instalasi dari source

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

Di Windows dan macOS, hapus `env GDK_BACKEND=x11`.

Tray icon muncul di panel. Dari menunya, pilih **Pengaturan** untuk membuka dashboard, **Atur posisi** untuk mode edit, atau **Keluar**.

## Cara pakai

1. Buka **Pengaturan** dari tray, lalu pilih halaman **Widget**.
2. Klik **Tambah**, isi URL widget dari platform streaming kamu.
3. Nyalakan **Aktif**, lalu klik **Simpan**. Overlay langsung memuat ulang widget.
4. Klik **Atur posisi** untuk menggeser dan mengubah ukuran widget di layar, atau tekan `Ctrl+Alt+E`.
5. Klik kotak widget, lalu tekan `+` atau `-` untuk mengubah skalanya.
6. Klik **Simpan dan kunci** di banner atas. Overlay kembali tembus klik.

Config disimpan di:

| Platform | Lokasi |
|---|---|
| Linux | `~/.config/stream-overlay-tauri/widgets-config.json` |
| Windows | `%APPDATA%\stream-overlay-tauri\widgets-config.json` |
| macOS | `~/Library/Application Support/stream-overlay-tauri/widgets-config.json` |

## Struktur proyek

```
stream-overlay/
├── assets/
│   └── logo.svg
├── docs/
│   └── screenshots/
├── src-tauri-app/
│   ├── src/
│   │   ├── index.html           # Overlay transparan dan mode atur posisi
│   │   ├── settings.html        # Dashboard: widget, pengaturan, tutorial, tentang
│   │   └── widgets-config.json  # Config contoh (dibaca saat build)
│   ├── src-tauri/
│   │   ├── src/lib.rs           # Tray, hotkey, jendela, dan penyimpanan config
│   │   ├── tauri.conf.json
│   │   └── capabilities/
│   └── package.json
├── .github/workflows/release.yml
├── CHANGELOG.md
├── DESIGN.md                    # Arah visual proyek
└── README.md
```

## Konfigurasi

| Pengaturan | Lokasi | Keterangan |
|---|---|---|
| Widget dan posisi | `widgets-config.json` (lihat lokasi di atas) | Dikelola dari dashboard dan mode atur posisi |
| Default widget baru, bahasa, animasi | localStorage dashboard | Disimpan per perangkat |
| Link donasi | `LINKS.donate` di `src-tauri-app/src/settings.html` | Saat ini `tipzy.id/dzikrycodes` |
| Link Discord | `LINKS.discord` di `src-tauri-app/src/settings.html` | Saat ini `discord.gg/YPHjmF7uYH` |
| Link GitHub | `LINKS.github` di `src-tauri-app/src/settings.html` | Saat ini repo ini |

Kalau memakai fork, ganti ketiga link itu ke milikmu sebelum build, karena link tersebut tampil di dashboard.

## Pengembangan

Tampilan dashboard ada di `src-tauri-app/src/settings.html`, dengan warna di `:root` dan teks di objek `T`. Overlay ada di `src-tauri-app/src/index.html`. Logika tray, hotkey, jendela, dan penyimpanan ada di `src-tauri-app/src-tauri/src/lib.rs`.

Folder `src/` di-embed ke binary saat build, jadi perubahan di sana perlu build ulang, kecuali memakai `tauri dev`.

Rilis dibuat otomatis lewat GitHub Actions saat tag `v*` didorong. Versi Electron sebelumnya ada di branch `archive/electron`.

## Dukung proyek ini

Stream Overlay gratis dan open source. Kalau bermanfaat:

- Donasi: [tipzy.id/dzikrycodes](https://tipzy.id/dzikrycodes)
- Discord: [discord.gg/YPHjmF7uYH](https://discord.gg/YPHjmF7uYH)
- Beri bintang di [GitHub](https://github.com/Dzikryalafghani/stream-overlay)

## Kontribusi

Issue dan pull request dipersilakan. Untuk perubahan besar, buka issue dulu supaya arahnya bisa didiskusikan.

## Lisensi

MIT
