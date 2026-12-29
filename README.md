<p align="center">
  <img src="assets/logo.svg" width="96" alt="Stream Overlay logo">
</p>

# Stream Overlay

Overlay desktop transparan dan click-through untuk streamer di Linux (Wayland & X11). Widget chat, notifikasi follow, donasi, dan lainnya tampil di atas game tanpa menghalangi klik.

## Fitur

- Overlay transparan, klik tembus ke aplikasi di bawahnya
- Hingga 10 widget aktif dari satu config
- Geser dan ubah ukuran widget langsung di layar (mode Atur Posisi)
- Pengaturan default untuk widget baru (skala, lebar, tinggi)
- Bahasa Indonesia dan English
- Mode kurangi animasi
- Tray icon dengan menu cepat

## Preview

<p align="center">
  <img src="docs/screenshots/beranda.png" width="48%" alt="Beranda">
  <img src="docs/screenshots/widget.png" width="48%" alt="Daftar widget">
</p>

## Persyaratan

- Linux dengan Wayland atau X11
- Node.js 18 atau lebih baru
- Electron (dipasang lewat npm atau dari paket sistem)

Di Wayland, overlay di atas game bergantung pada compositor. Kalau overlay tidak tampil di atas game, jalankan lewat XWayland atau sesi X11.

## Instalasi

```bash
git clone https://github.com/Dzikryalafghani/stream-overlay.git
cd stream-overlay
npm install
```


Kalau binary Electron gagal diunduh, pakai paket sistem (contoh Arch Linux):

```bash
sudo pacman -S electron
```

Lalu jalankan dengan `electron .` langsung.

## Menjalankan

```bash
npm start
```

Atau dengan flag yang dipakai skrip `start`:

```bash
electron . --enable-transparent-visuals --disable-gpu-compositing --mute-audio
```

Saat pertama dijalankan, jendela **Pengaturan** akan terbuka dan overlay berjalan di belakangnya.

## Cara Pakai

1. Buka menu **Widget**, lalu klik **Tambah**.
2. Isi URL widget dari platform streaming kamu.
3. Nyalakan **Aktif**, lalu klik **Simpan**.
4. Klik **Atur Posisi** untuk menggeser dan mengubah ukuran widget di layar.
5. Klik **Simpan & Kunci** di banner atas untuk mengunci posisi. Overlay kembali tembus klik.

Config disimpan di folder data aplikasi (`~/.config/stream-overlay/widgets-config.json` di Linux).

## Struktur Proyek

```
stream-overlay/
├── assets/
│   └── icon.png
├── src/
│   ├── main.js        # Proses utama: jendela, tray, IPC, config
│   ├── preload.js     # Jembatan IPC ke renderer (window.overlayAPI)
│   ├── overlay.html   # Layer overlay transparan dan mode edit
│   └── settings.html  # Control center: widget, pengaturan, tutorial, tentang
├── package.json
└── .gitignore
```

## Konfigurasi

| Pengaturan | Lokasi | Keterangan |
|---|---|---|
| Widget dan posisi | `widgets-config.json` | Dikelola dari menu Widget |
| Default widget baru | localStorage jendela Pengaturan | Skala, lebar, tinggi |
| Bahasa dan animasi | localStorage jendela Pengaturan | Disimpan per perangkat |
| Link donasi, Discord, GitHub | `LINKS` di `src/settings.html` | Tombol tidak tampil jika kosong |

## Pengembangan

Ubah tampilan di `src/settings.html` pada bagian `:root` untuk warna, dan `I18N` untuk teks. Logika IPC ada di `src/main.js` dan `src/preload.js`. Jangan mengubah nama fungsi di `preload.js` tanpa menyesuaikan `main.js`.

## Lisensi

MIT
