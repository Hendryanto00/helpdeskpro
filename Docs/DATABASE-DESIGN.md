# Database Design
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026  
**DBMS:** MariaDB (driver Laravel Rust `database-mysql`; server lokal 10.4.28 menggunakan URL `mysql://` untuk kompatibilitas tanpa `INSERT ... RETURNING`)

## 1. Prinsip Desain
- Gunakan primary key internal (misalnya BIGINT) dan unique business key untuk nomor tiket/kode aset.
- Gunakan foreign key untuk menjaga integritas relasi.
- Gunakan `created_at` dan `updated_at` pada tabel transaksional.
- Gunakan soft delete atau status arsip untuk data master/transaksi yang perlu dipertahankan.
- Simpan histori sebagai record terpisah, bukan hanya menimpa nilai terakhir.
- Tipe dan panjang kolom final disesuaikan dengan versi MySQL dan kebutuhan implementasi.

## 2. Entitas dan Kolom Utama

### users
| Kolom | Tipe konseptual | Aturan |
|---|---|---|
| id | BIGINT | PK |
| name | VARCHAR(150) | NOT NULL |
| email | VARCHAR(190) | UNIQUE, NOT NULL |
| password | VARCHAR | Hash |
| is_active | BOOLEAN | Default true |
| created_at, updated_at | TIMESTAMP |  |

### roles dan role_user

Implementasi tahap 2 menggunakan `roles`: `id` BIGINT PK, `slug` VARCHAR(50) UNIQUE, dan `name` VARCHAR(100). Lima slug awal: `administrator`, `requester`, `it_support`, `supervisor`, dan `asset_manager`.

Tabel `role_user` memiliki `role_id` FK roles dan `user_id` FK users, unique gabungan `(role_id, user_id)`, serta indeks `user_id`. Satu akun dapat memiliki beberapa role. Role lama dari JSON `users.roles` dipindahkan ke pivot sebelum kolom JSON dihapus. Role tidak dikenal menghentikan migrasi agar akses lama tidak hilang diam-diam.

Otorisasi saat ini menggunakan policy aplikasi, tanpa tabel permissions terpisah. Pengelolaan akun hanya untuk Administrator aktif; admin tidak boleh menonaktifkan atau melepas role Administrator dari akun sendiri.

### ticket_categories
`id` PK, `name` VARCHAR(100) UNIQUE, `description` TEXT nullable, `is_active` BOOLEAN, timestamps.

Implementasi tahap 3: `is_active` default true; nama wajib dan maksimal 100 karakter, deskripsi opsional maksimal 2.000 karakter pada validasi server. Kategori dinonaktifkan melalui form edit tanpa penghapusan record. Pembuatan dan perubahan dicatat pada `activity_logs` dengan `subject_type=ticket_category`, nilai sebelum/sesudah, serta aktor dalam transaksi yang sama.

### tickets
| Kolom | Tipe konseptual | Aturan |
|---|---|---|
| id | BIGINT | PK |
| ticket_number | VARCHAR(30) | UNIQUE, NOT NULL |
| requester_id | BIGINT | FK users |
| assignee_id | BIGINT | FK users, nullable |
| category_id | BIGINT | FK ticket_categories |
| asset_id | BIGINT | FK assets, nullable |
| subject | VARCHAR(200) | NOT NULL |
| description | TEXT | NOT NULL |
| priority | VARCHAR/ENUM | Low/Medium/High/Urgent |
| status | VARCHAR/ENUM | Open/Assigned/In Progress/Pending/Resolved/Closed/Reopened |
| resolved_at | DATETIME | Nullable |
| closed_at | DATETIME | Nullable |
| created_at, updated_at | TIMESTAMP |  |

Implementasi tahap 4 menggunakan `ticket_number=HD-<ULID>` sepanjang 29 karakter dengan unique constraint; nomor ini bukan urutan tahunan. Prioritas dan status disimpan sebagai teks snake_case melalui enum Rust. `requester_id`, nomor, dan status awal `open` ditetapkan server. Relasi user dan kategori menggunakan foreign key dengan pembatasan penghapusan. `asset_id` belum ditambahkan karena tabel aset mengikuti tahap terpisah; kolom di atas merupakan rancangan MVP lengkap. `assignee_id`, `resolved_at`, dan `closed_at` sudah nullable untuk alur penanganan berikutnya.

Tahap 12 menambahkan `tickets.asset_id` sebagai foreign key nullable ke aset. Saat membuat tiket, Requester hanya dapat mengaitkan aset nonarsip yang aktif ditugaskan kepadanya; staf internal yang berwenang dapat memilih aset nonarsip mana pun. Aset arsip tetap terlihat pada tiket lama, tetapi tidak dapat dipilih untuk tiket baru.

Pembuatan tiket, histori awal, dan audit bersifat atomik. Kategori dipilih dari kategori aktif dan diperiksa kembali di dalam transaksi menggunakan shared lock. Data pengguna lain tidak masuk query daftar Tiket Saya, dan policy detail menolak akses lintas pemilik dengan 404.

### ticket_comments
`id` PK, `ticket_id` FK, `user_id` FK, `body` TEXT, `visibility` VARCHAR/ENUM (`public`, `internal`), timestamps.

Implementasi tahap 8 menggunakan enum `public`/`internal`, body wajib maksimal 10.000 karakter, dan foreign key dengan pembatasan penghapusan. Aktor dan tiket ditetapkan server. Pesan serta audit `ticket.comment_created` disimpan dalam satu transaksi setelah tiket dikunci dan izin diperiksa ulang. Audit menyimpan ID pesan dan visibility tanpa menyalin isi pesan. Query percakapan disaring berdasarkan izin sebelum pagination 20 pesan, diurutkan ID terbaru terlebih dahulu. Props hanya memuat ID, isi, visibility, nama pengirim, dan waktu. Pelapor pemilik tiket tidak menerima catatan internal, termasuk jika memiliki role internal tambahan.

### ticket_attachments
`id` PK, `ticket_id` FK, `comment_id` FK nullable, `uploaded_by` FK users, `original_name`, `storage_path`, `mime_type`, `size_bytes`, timestamps.

Implementasi tahap 9 menerima maksimal 3 lampiran per form pembuatan tiket atau balasan, masing-masing maksimal 5 MiB (5.120 KiB). Tipe yang diterima PNG/JPEG/PDF berdasarkan isi file, dengan allowlist ekstensi png/jpg/jpeg/pdf. File disimpan bernama acak pada disk privat `ticket_attachments`, tanpa HTTP mount. Nama asli dibersihkan dari komponen direktori dan karakter kontrol, dibatasi 180 karakter, serta hanya dipakai sebagai label unduhan. Lokasi penyimpanan tidak masuk props.

`comment_id=null` berarti lampiran awal tiket; lampiran balasan mengikuti visibility catatannya. Otorisasi unduhan selalu memeriksa tiket dan, untuk catatan internal, izin internal; metadata juga hanya muncul bersama pesan yang dapat dibaca. Unduhan memakai Content-Disposition attachment, MIME hasil deteksi, Cache-Control private/no-store, dan nosniff. Penyimpanan metadata berjalan dalam transaksi tiket/balasan; file yang sudah tersimpan dibersihkan bila transaksi gagal. Isi lampiran tidak masuk audit log. File tidak dihapus otomatis ketika tiket ditutup.

### ticket_status_histories
`id` PK, `ticket_id` FK, `changed_by` FK users nullable, `old_status`, `new_status`, `note` TEXT nullable, `created_at`.

Histori pertama pada tahap 4 memiliki `old_status=null`, `new_status=open`, dan `changed_by` dari pengguna yang membuat tiket. Tabel tidak memakai `updated_at` karena histori merupakan catatan peristiwa.

### ticket_assignment_histories
`id` PK, `ticket_id` FK, `assignee_id` FK users, `assigned_by_id` FK users, `created_at`. Setiap perubahan penugasan disimpan terpisah dari histori status agar petugas tujuan, aktor, dan waktu selalu dapat ditelusuri. Penugasan dan transisi `Open → Assigned` beserta histori keduanya disimpan atomik.

Implementasi tahap 5 menampilkan antrean Open untuk IT Support dan Supervisor. Supervisor hanya dapat menetapkan pengguna aktif ber-role `it_support`; IT Support hanya dapat mengambil tiket Open untuk dirinya sendiri. Daftar Tiket Ditugaskan membatasi IT Support ke tiket miliknya, sedangkan Supervisor dapat melihat seluruh tiket Assigned. Transisi dan histori assignment juga menulis aksi `ticket.assigned` ke `activity_logs` dalam transaksi yang sama.

### asset_categories
`id` PK, `name` UNIQUE, `description` nullable, `is_active`, timestamps.

Implementasi tahap 10: nama wajib dan unik maksimal 100 karakter; deskripsi opsional maksimal 2.000 karakter; `is_active` default true. Administrator dan Asset Manager aktif dapat menambah, mengubah, menonaktifkan, serta mengaktifkan kembali kategori. Tidak ada penghapusan fisik. Daftar mendukung pencarian nama, filter status, dan pagination 15 baris dengan urutan nama lalu ID.

### locations
`id` PK, `name`, `parent_id` FK locations nullable, `description` nullable, `is_active` default true, timestamps. Struktur parent memungkinkan lokasi bertingkat.

Implementasi tahap 10: nama wajib maksimal 100 karakter (tidak unik global agar nama ruangan dapat berulang pada gedung berbeda), deskripsi opsional maksimal 2.000 karakter, dan foreign key induk membatasi penghapusan. Administrator dan Asset Manager aktif memiliki hak kelola. Parent kosong berarti lokasi utama. Perubahan hierarki dikunci dalam urutan ID di dalam transaksi agar perpindahan bersamaan tidak menghasilkan siklus. Induk tidak boleh dirinya sendiri atau turunannya; lokasi aktif harus memiliki induk aktif; lokasi dengan anak aktif tidak dapat dinonaktifkan. Form edit mengecualikan lokasi sendiri dan seluruh turunannya dari pilihan induk. Daftar mendukung pencarian nama, filter status/induk, dan pagination 15 baris; `parent_id=0` pada filter berarti tanpa induk.

Pembuatan/perubahan kedua master menyimpan audit aktor, waktu, nilai sebelum/sesudah, dan aksi `asset_category.created`/`asset_category.updated` atau `location.created`/`location.updated` dalam transaksi yang sama. Status nonaktif mempertahankan record sebagai acuan histori aset pada tahap berikutnya.

### assets
| Kolom | Tipe konseptual | Aturan |
|---|---|---|
| id | BIGINT | PK |
| asset_code | VARCHAR(50) | UNIQUE, NOT NULL |
| asset_category_id | BIGINT | FK asset_categories |
| name | VARCHAR(150) | NOT NULL |
| brand | VARCHAR(100) | Nullable |
| model | VARCHAR(100) | Nullable |
| serial_number | VARCHAR(150) | Nullable; indeks sesuai kebutuhan |
| purchase_date | DATE | Nullable |
| warranty_until | DATE | Nullable |
| condition | VARCHAR/ENUM | Good/Fair/Damaged/Retired (proposed) |
| status | VARCHAR/ENUM | Available/Assigned/Maintenance/Archived |
| location_id | BIGINT | FK locations nullable |
| notes | TEXT | Nullable |
| created_at, updated_at | TIMESTAMP |  |

### asset_assignments
`id` PK, `asset_id` FK, `user_id` FK, `assigned_by` FK users, `assigned_at` DATETIME, `returned_at` DATETIME nullable, `notes` TEXT nullable. Batasi satu assignment aktif per aset melalui validasi transaksi/aplikasi atau strategi constraint yang sesuai versi MySQL.

Implementasi tahap 12 mengunci baris aset dalam transaksi ketika menetapkan, mengganti, atau mengembalikan penugasan. Maksimal satu assignment aktif dijaga melalui kombinasi lock dan pemeriksaan status. `assigned_at` menyimpan tanggal efektif sebagai pukul 00:00 UTC; tanggal wajib diisi dan tidak boleh lebih dari hari ini. `returned_at` mencatat waktu pengembalian aktual. Setiap perubahan assignment memperbarui `assets.status`, `asset_histories`, dan `activity_logs` secara atomik.

### asset_histories
`id` PK, `asset_id` FK, `changed_by` FK users nullable, `event_type`, `old_value` JSON nullable, `new_value` JSON nullable, `notes` TEXT nullable, `created_at`.

### notifications
`id` PK, `user_id` FK, `type`, `title`, `body`, `read_at` DATETIME nullable, `data` JSON nullable, timestamps.

Implementasi tahap 14 menggunakan tabel aplikasi `notifications`: `id`, `user_id` dan `ticket_id` FK dengan cascade delete, `kind` maksimal 50 karakter, `title` maksimal 200, `body` maksimal 500, `is_internal` default false, `read_at` nullable, dan `created_at`. Indeks gabungan `(user_id, read_at, created_at)`. `kind` menggantikan nama konseptual `type`; data tautan memakai `ticket_id` terstruktur, tanpa JSON atau updated_at yang tidak diperlukan. Isi notifikasi generik, tidak menyimpan isi pesan/catatan internal. Izin tiket diperiksa ulang ketika dibaca/ditampilkan. Penyimpanan ini dikelola aplikasi karena framework versi terpasang belum menyediakan kanal database bawaan; tidak memerlukan queue/email.

### activity_logs
`id` PK, `user_id` FK nullable, `action`, `subject_type`, `subject_id`, `properties` JSON nullable, `ip_address` nullable, `user_agent` nullable, `created_at`.

Implementasi tahap 14 menyediakan penelusuran `activity_logs` hanya bagi Administrator aktif melalui `/activity-logs`. Halaman baca saja dengan filter aksi/jenis objek/ID objek/ID aktor dan pagination stabil. Model `ActivityLog` memakai tabel audit yang sudah ada; tidak mengubah atau menghapus histori lama.

## 3. Relasi
- User memiliki banyak tiket sebagai requester.
- User dapat memiliki banyak tiket sebagai assignee.
- Kategori memiliki banyak tiket.
- Aset dapat direlasikan ke banyak tiket.
- Tiket memiliki banyak komentar, lampiran, dan histori status.
- Kategori aset memiliki banyak aset.
- Lokasi dapat memiliki banyak aset dan sublokasi.
- Aset memiliki banyak histori penugasan dan histori perubahan.
- User memiliki banyak notifikasi dan aktivitas.

## 4. Indeks yang Disarankan
- `tickets.ticket_number` UNIQUE.
- `tickets(requester_id, created_at)`.
- `tickets(status, priority, created_at)`.
- `tickets(assignee_id, status)`.
- `tickets(category_id, status)`.
- `assets.asset_code` UNIQUE.
- `assets(serial_number)` bila pencarian serial number sering digunakan.
- `assets(asset_category_id, status)`.
- `asset_assignments(asset_id, returned_at)`.
- `notifications(user_id, read_at, created_at)`.

## 5. Aturan Integritas
- Jangan menghapus user yang masih direferensikan transaksi; nonaktifkan akun.
- Jangan menghapus kategori yang sudah digunakan; nonaktifkan.
- Jangan menghapus aset yang memiliki histori; arsipkan.
- Setiap perubahan status tiket harus membuat histori dalam transaksi database yang sama.
- Perubahan assignment aset harus menutup assignment aktif lama dan membuat record baru secara atomik.
- Nomor tiket dan kode aset harus dijamin unik oleh database, bukan hanya pemeriksaan UI.

## 6. Catatan Implementasi
Skema ini merupakan rancangan konseptual/logis, bukan migration siap produksi. Pastikan tipe FK identik, aturan ON DELETE ditentukan eksplisit, panjang indeks sesuai batas MySQL, dan strategi soft delete konsisten. Laravel Rust beta: validasi dukungan ORM/migration dan fitur database yang digunakan sebelum menetapkan implementasi final.
