---
version: alpha
name: Stream Overlay
description: "Antarmuka pengaturan minimalis dan netral untuk overlay streaming."

colors:
  background: "#0a0a0c"
  text: "#ededf0"
  text-secondary: "#bdbdc6"
  text-muted: "#7d7d88"
  line: "rgba(255, 255, 255, 0.07)"
  line-strong: "rgba(255, 255, 255, 0.14)"
  surface: "rgba(255, 255, 255, 0.03)"
  surface-hover: "rgba(255, 255, 255, 0.05)"
  accent: "#a9a4e8"
  danger: "#e07a7a"

typography:
  display:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 32px
    fontWeight: 600
    lineHeight: 1.15
    letterSpacing: -0.03em
  heading:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 1.25
  body:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "JetBrains Mono, monospace"
    fontSize: 10px
    fontWeight: 400
    letterSpacing: 0.08em
    textTransform: uppercase

radius:
  input: 8px
  card: 12px
  panel: 16px
  pill: 999px

motion:
  duration-fast: 150ms
  duration-base: 200ms
  easing: "ease"
---

## Arah

Minimalis, netral, dan tenang. Tampilannya seperti alat kerja, bukan landing page. Kontras tinggi dengan aksen yang dipakai hemat. Setiap elemen harus punya fungsi.

## Warna

- Latar hitam arang, teks putih lembut. Tidak ada latar terang.
- Aksen lavender redup hanya untuk indikator kecil: status aktif dan ikon menu yang sedang dipilih.
- Merah lembut hanya untuk aksi hapus dan status penuh (10 widget aktif).
- Tidak ada gradasi, glow, blob warna, atau bayangan neon.
- Latar beranda memakai jaringan titik dan garis (canvas) berwarna aksen, dengan intensitas rendah.
- Satu efek highlight (Rough Notation) boleh dipakai untuk satu kata penting di judul.
- Tidak ada glow neon, gradasi warna, atau efek kilau di elemen lain.

## Tipografi

- Inter untuk seluruh teks.
- JetBrains Mono untuk label kecil, koordinat, dan angka.
- Judul halaman 32px, judul panel 20px, teks 14px.

## Jarak dan bentuk

- Kelipatan 4px. Jarak utama antar elemen 8px, 12px, 16px, atau 24px.
- Panel besar memakai radius 16px, kartu 12px, input 8px, tombol berbentuk pill.
- Garis pemisah selalu 1px dengan warna `line`.

## Komponen

- **Tombol utama:** putih solid dengan teks gelap.
- **Tombol sekunder:** garis tipis, tanpa isi. Isi tipis hanya saat hover.
- **Toggle:** abu-abu saat mati, putih saat aktif.
- **Input:** kotak tipis dengan border `line`. Fokus memakai border `accent`.
- **Ikon:** garis, stroke 1.5, warna mengikuti teks.
- **Sidebar:** lebar 220px. Item aktif memakai `surface-hover` dan border `line`.

## Gerak

- Transisi 150ms untuk hover dan toggle. Tidak ada animasi mengambang.
- Animasi masuk hanya saat panel pertama kali muncul.
- Wajib menghormati pengaturan "Kurangi animasi": semua transisi dimatikan.

## Teks dan konten

- Tanpa emoji di UI.
- Tanpa angka palsu, klaim berlebihan, atau kata seperti "revolusioner", "next-gen", dan "powerful".
- Kalimat pendek dan konkret. Bahasa Indonesia atau English sesuai pengaturan.

## Yang dihindari

- Judul besar dengan gradasi atau efek kilau.
- Kaca tebal di setiap kartu. Blur hanya untuk panel besar.
- Ikon emoji atau ikon berwarna penuh.
- Animasi yang tidak punya fungsi.
- Latar beranda memakai jaringan titik dan garis (canvas) berwarna aksen, dengan intensitas rendah.
- Satu efek highlight (Rough Notation) boleh dipakai untuk satu kata penting di judul.
- Tidak ada glow neon, gradasi warna, atau efek kilau di elemen lain.
