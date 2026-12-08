# UI/UX Guideline
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026

## 1. Prinsip Desain
- Jelas: pengguna memahami status tiket dan tindakan berikutnya.
- Konsisten: pola tombol, form, tabel, badge, dan navigasi seragam.
- Efisien: tugas rutin dapat diselesaikan dengan langkah minimal.
- Responsif: dapat digunakan pada desktop, tablet, dan ponsel.
- Aksesibel: kontras, fokus keyboard, label form, dan pesan error mudah dipahami.

## 2. Struktur Navigasi
### Requester
- Dashboard
- Buat Tiket
- Tiket Saya
- Aset yang Digunakan (opsional sesuai kebijakan)
- Profil

### IT Support
- Dashboard
- Antrean Tiket
- Tiket Ditugaskan
- Aset
- Notifikasi
- Profil

### Supervisor
- Dashboard Tim
- Semua Tiket
- Aset
- Laporan
- Profil

### Administrator / Asset Manager
- Dashboard
- Pengguna & Role
- Kategori Tiket
- Data Aset
- Kategori Aset
- Lokasi
- Laporan
- Pengaturan

Menu harus ditampilkan berdasarkan izin, bukan hanya disembunyikan di frontend.

## 3. Layout dan Komponen
- Sidebar pada desktop; navigasi ringkas pada layar kecil.
- Header memuat judul halaman, breadcrumb bila relevan, dan notifikasi.
- Gunakan `public/HelpDeskPro.ico` sebagai favicon tab browser dan `public/Logo-HelpdeskPro.png` untuk identitas di header aplikasi.
- Konten utama menggunakan lebar yang nyaman dibaca.
- Gunakan card untuk ringkasan, tabel untuk data terstruktur, dan form dengan kelompok field yang jelas.
- Sediakan konfirmasi untuk tindakan destruktif/berdampak besar.

## 4. Status dan Prioritas
Gunakan label teks bersama indikator visual; jangan mengandalkan warna saja.

| Status | Label UI yang disarankan |
|---|---|
| Open | Open |
| Assigned | Assigned |
| In Progress | In Progress |
| Pending | Pending |
| Resolved | Resolved |
| Closed | Closed |
| Reopened | Reopened |

| Prioritas | Label |
|---|---|
| Low | Low |
| Medium | Medium |
| High | High |
| Urgent | Urgent |

Warna final ditentukan dalam design token dan harus memenuhi kontras WCAG yang relevan.

## 5. Form Tiket
Urutan field yang disarankan:
1. Judul masalah
2. Kategori
3. Prioritas
4. Aset terkait (opsional)
5. Deskripsi masalah
6. Lampiran (opsional)

Tampilkan batas format/ukuran lampiran sebelum pengguna memilih file. Pertahankan nilai input ketika validasi gagal.

## 6. Detail Tiket
- Bagian ringkasan: nomor tiket, status, prioritas, kategori, requester, assignee.
- Area percakapan dengan pemisahan balasan publik dan catatan internal.
- Riwayat aktivitas/status.
- Aksi yang tersedia menyesuaikan role dan status saat ini.
- Catatan internal diberi penanda visual yang kuat dan tidak boleh tampil pada tampilan requester.

## 7. Daftar dan Tabel
- Sediakan pencarian, filter, sorting, dan pagination.
- Kolom utama: nomor/kode, ringkasan, status, prioritas/kondisi, penanggung jawab, tanggal.
- Gunakan empty state yang menjelaskan cara memulai.
- Hindari tabel melebar; pada mobile gunakan tampilan ringkas atau kartu.

## 8. Form Aset dan Detail Aset
- Kelompok identitas: kode aset, nama, kategori, merek, model, serial number.
- Kelompok pembelian: tanggal pembelian dan garansi.
- Kelompok operasional: kondisi, status, lokasi, penanggung jawab.
- Detail aset menampilkan histori penugasan dan perubahan kondisi/lokasi.

## 9. Validasi dan Feedback
- Validasi inline untuk kesalahan field.
- Pesan sukses/gagal harus spesifik dan tidak membocorkan detail teknis.
- Tombol submit menunjukkan kondisi proses dan mencegah submit ganda.
- Konfirmasi sebelum mengarsipkan aset atau menutup/membuka kembali tiket.

## 10. Design Tokens (awal)
Tetapkan token terpusat untuk:
- Warna brand, surface, border, teks, success, warning, danger, dan info.
- Font family, ukuran teks, line-height, dan bobot.
- Spacing, radius, shadow, breakpoint, dan lebar konten.
- Focus ring dan disabled state.

Nilai warna/font final belum ditentukan; hindari menyebarkan nilai hard-coded ke banyak komponen.

## 11. Teknologi UI
- Halaman menggunakan Inertia v3 + React + TypeScript.
- Tailwind CSS untuk styling.
- React untuk interaksi seperti modal, dropdown, filter dinamis, dan konfirmasi; navigasi dan pengiriman form menggunakan Inertia.
- Vite untuk proses build asset.
- Template server digunakan untuk root HTML Inertia dan kebutuhan seperti email.

## 12. Aksesibilitas
- Semua input memiliki label.
- Komponen interaktif dapat dioperasikan dengan keyboard.
- Fokus terlihat jelas.
- Ikon dekoratif tidak menggantikan label tindakan.
- Pesan status/error dapat dikenali pembaca layar.
