# Changelog

## [1.3.1] - 2027-01-02

### Diperbaiki
- App tidak crash lagi saat hotkey `Ctrl+Alt+E` sudah dipakai aplikasi lain. Pesan peringatan muncul di terminal, dan tombol Atur posisi di tray tetap berfungsi.


## [1.3.0] - 2027-01-02

### Ditambahkan
- Widget aktif tanpa URL ditolak, dengan peringatan di kartunya.

### Berubah
- README menjelaskan paket GStreamer untuk alert bersuara di Linux.


## [1.2.1] - 2027-01-02

### Diperbaiki
- Mode atur posisi sekarang aktif saat dibuka dari dashboard atau hotkey, termasuk bar dan garis putus-putus.
- Izin event Tauri ditambahkan, dan alert tidak hilang saat config disimpan.
- Nama file rilis sekarang `stream-overlay`, bukan `src-tauri-app`.
- README diperbarui untuk versi Tauri dengan daftar unduhan per platform.

## [1.2.0] - 2027-01-01

### Ditambahkan
- Hotkey global `Ctrl+Alt+E` untuk membuka dan mengunci mode atur posisi saat game aktif.
- Dashboard terpisah dari tray: Beranda, Widget, Pengaturan, Tutorial, dan Tentang.
- Skala isi widget per widget (`+` dan `-` di mode atur posisi).
- Config disimpan di `~/.config/stream-overlay-tauri/widgets-config.json`.

### Berubah
- Dipindah dari Electron ke Tauri (WebKitGTK dan Rust). Paket `.deb` sekitar 2.6 MiB.
- Tutorial dan halaman beranda dirapikan dengan bento grid dan kartu bertumpuk.

### Diperbaiki
- Kartu widget baru tidak muncul di dashboard setelah klik Tambah.
- Bar dan garis atur posisi tidak muncul saat mode edit aktif.
- Dropdown bahasa tidak terlihat di WebKit.

## [1.0.0] - 2026-12-29

- Rilis pertama berbasis Electron. Kodenya ada di branch `archive/electron`.

> Windows dan macOS (Apple Silicon) dibuild otomatis, tetapi belum diuji di perangkat sebenarnya. Mac Intel belum tersedia. Transparansi, klik-tembus, dan hotkey bisa berbeda dari Linux.
