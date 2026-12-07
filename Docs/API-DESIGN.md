# API Design
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026

## 1. Pendekatan
MVP menggunakan halaman React dan form Inertia melalui route web sebagai jalur utama. Dokumen ini menetapkan kontrak endpoint JSON untuk kebutuhan integrasi di masa depan. Endpoint JSON tidak harus dibuat seluruhnya pada rilis pertama.

## 2. Konvensi
- Prefix versi: `/api/v1`.
- Format request/response: JSON untuk endpoint API.
- Autentikasi: gunakan mekanisme sesi web untuk aplikasi Inertia; token API hanya bila ada kebutuhan integrasi yang jelas.
- Otorisasi wajib dilakukan di server.
- Gunakan status HTTP secara konsisten.
- Tanggal/waktu disimpan dalam standar waktu yang disepakati dan ditampilkan sesuai zona waktu organisasi.
- Pagination menggunakan `page` dan `per_page`.
- Filter menggunakan query parameter yang terdokumentasi.

## 3. Format Respons
### Sukses
```json
{
  "data": {
    "id": 123,
    "ticket_number": "HD-2026-000123"
  },
  "meta": {}
}
```

### Validasi gagal
```json
{
  "message": "The given data was invalid.",
  "errors": {
    "subject": ["The subject field is required."]
  }
}
```

### Tidak berwenang
```json
{
  "message": "You are not authorized to perform this action."
}
```

## 4. Endpoint yang Direncanakan

### Authentication / User
| Method | Endpoint | Fungsi |
|---|---|---|
| GET | `/api/v1/me` | Profil pengguna terautentikasi |
| GET | `/api/v1/users` | Daftar pengguna (admin) |
| POST | `/api/v1/users` | Membuat pengguna (admin) |
| GET | `/api/v1/users/{id}` | Detail pengguna |
| PATCH | `/api/v1/users/{id}` | Memperbarui pengguna |
| PATCH | `/api/v1/users/{id}/deactivate` | Menonaktifkan pengguna |

### Tickets
| Method | Endpoint | Fungsi |
|---|---|---|
| GET | `/api/v1/tickets` | Daftar tiket sesuai izin |
| POST | `/api/v1/tickets` | Membuat tiket |
| GET | `/api/v1/tickets/{id}` | Detail tiket |
| PATCH | `/api/v1/tickets/{id}` | Memperbarui field yang diizinkan |
| POST | `/api/v1/tickets/{id}/assign` | Menetapkan petugas |
| POST | `/api/v1/tickets/{id}/status` | Mengubah status |
| POST | `/api/v1/tickets/{id}/comments` | Menambah balasan/catatan |
| POST | `/api/v1/tickets/{id}/attachments` | Mengunggah lampiran |
| GET | `/api/v1/tickets/{id}/histories` | Riwayat tiket |

Parameter daftar tiket: `status`, `priority`, `category_id`, `assignee_id`, `requester_id`, `from`, `to`, `search`, `page`, `per_page`. Server harus membatasi hasil berdasarkan role dan kepemilikan.

### Assets
| Method | Endpoint | Fungsi |
|---|---|---|
| GET | `/api/v1/assets` | Daftar aset |
| POST | `/api/v1/assets` | Membuat aset |
| GET | `/api/v1/assets/{id}` | Detail aset |
| PATCH | `/api/v1/assets/{id}` | Memperbarui aset |
| POST | `/api/v1/assets/{id}/assignments` | Menetapkan aset ke pengguna |
| POST | `/api/v1/assets/{id}/returns` | Mencatat pengembalian |
| GET | `/api/v1/assets/{id}/histories` | Histori aset |

Parameter daftar aset: `category_id`, `status`, `condition`, `location_id`, `assigned_to`, `search`, `page`, `per_page`.

### Dashboard / Notifications
| Method | Endpoint | Fungsi |
|---|---|---|
| GET | `/api/v1/dashboard/summary` | Ringkasan sesuai role |
| GET | `/api/v1/notifications` | Daftar notifikasi |
| POST | `/api/v1/notifications/{id}/read` | Tandai dibaca |

## 5. Validasi dan Otorisasi
- Validasi format, panjang, keberadaan relasi, dan nilai enum pada server.
- Requester hanya dapat mengakses tiket miliknya.
- Petugas hanya dapat menjalankan tindakan sesuai penugasan/izin.
- Catatan internal hanya dapat diakses role internal.
- Endpoint assignment/status harus memvalidasi transisi dan izin aktor.
- Pengunggahan file memvalidasi ukuran, MIME type, ekstensi, dan lokasi penyimpanan.

## 6. Status HTTP
| Kode | Penggunaan |
|---|---|
| 200 | Berhasil |
| 201 | Resource dibuat |
| 204 | Berhasil tanpa body |
| 401 | Belum terautentikasi |
| 403 | Tidak memiliki izin |
| 404 | Resource tidak ditemukan/tidak dapat diakses |
| 409 | Konflik status atau duplikasi |
| 422 | Validasi gagal |
| 429 | Terlalu banyak request |
| 500 | Kesalahan server |

## 7. Keamanan API
- Jangan mempercayai ID requester atau user dari payload; ambil identitas dari sesi/token.
- Terapkan rate limiting pada login dan endpoint sensitif.
- Hindari mass assignment; gunakan field allowlist.
- Jangan mengirim password, token, catatan internal, atau data sensitif yang tidak diperlukan.
- Gunakan transaksi untuk perubahan status dan assignment.
- Catat tindakan penting ke audit log.

## 8. Catatan Laravel Rust
Karena Laravel Rust masih beta pada tanggal dokumen ini, pemetaan route, middleware, validasi, ORM, autentikasi, dan serialization harus diverifikasi terhadap dokumentasi versi yang benar-benar digunakan. Kontrak di atas bersifat desain API netral, bukan klaim bahwa seluruh helper Laravel PHP tersedia identik di Laravel Rust.
