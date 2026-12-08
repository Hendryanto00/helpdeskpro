# Test Case
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026

## 1. Tujuan
Memastikan fitur MVP berjalan sesuai PRD, SRS, business flow, serta aturan akses dan integritas data.

## 2. Kriteria Eksekusi
Status hasil: Not Run, Pass, Fail, Blocked. Pengujian dilakukan pada lingkungan non-produksi menggunakan data uji. Catat build, browser, tanggal, tester, dan bukti untuk setiap eksekusi.

## 3. Test Case — Autentikasi dan Hak Akses

| ID | Skenario | Langkah ringkas | Hasil yang diharapkan |
|---|---|---|---|
| TC-AUTH-01 | Login valid | Masukkan kredensial aktif yang benar | Pengguna masuk ke dashboard sesuai role |
| TC-AUTH-02 | Password salah | Masukkan email benar dan password salah | Login ditolak dengan pesan aman |
| TC-AUTH-03 | Akun nonaktif | Login memakai akun nonaktif | Login ditolak |
| TC-AUTH-04 | Logout | Klik logout | Sesi berakhir dan halaman terlindungi tidak dapat diakses |
| TC-AUTH-05 | Akses lintas role | Requester membuka URL admin | Akses ditolak |
| TC-AUTH-06 | Akses tiket pengguna lain | Requester mengakses tiket milik user lain | Data tidak ditampilkan dan akses ditolak |
| TC-USR-01 | Buat pengguna | Admin mengisi nama, email unik, password minimal 12 karakter, dan role | Akun serta pivot role tersimpan dan audit dibuat |
| TC-USR-02 | Edit email sendiri | Admin mengubah email dari menu Pengguna | Email diperbarui; password sama dan role tetap |
| TC-USR-03 | Beberapa role | Admin memilih Requester dan Asset Manager | Kedua role terhubung melalui role_user |
| TC-USR-04 | Nonaktifkan akun | Admin menonaktifkan pengguna lain | Login ditolak dan sesi lama kehilangan akses |
| TC-USR-05 | Proteksi akun sendiri | Admin mencoba nonaktifkan atau melepas role Administrator sendiri | Ditolak dan data akun tidak berubah |
| TC-USR-06 | Pembatasan pengelolaan | Pengguna bukan admin membuka URL/form Pengguna | Server menolak baca maupun tulis |
| TC-USR-07 | Data invalid | Kirim email duplikat, role kosong/tidak ada, atau password terlalu pendek | Validasi gagal tanpa perubahan parsial |
| TC-USR-08 | Pencarian dan pagination | Cari nama/email dan lanjut halaman | Hasil sesuai pencarian dan filter bertahan pada tautan halaman |

Implementasi tahap 2 menambahkan sumber tes `tests/users.rs` dan menyesuaikan `tests/admin_command.rs`. Tes belum dieksekusi sesuai permintaan untuk tidak menjalankan `cargo test`; status skenario tetap **Not Run**. Kompilasi/lint tes tidak mengeksekusi pengujiannya.

### Kategori Tiket (Tahap 3)

| ID | Skenario | Langkah ringkas | Hasil yang diharapkan |
|---|---|---|---|
| TC-CAT-01 | Akses pengelolaan | Guest/non-admin mengakses daftar, form, atau mengirim perubahan | Guest diarahkan login; non-admin ditolak server |
| TC-CAT-02 | Tambah kategori | Admin mengisi nama unik, deskripsi opsional, dan status | Kategori tersimpan bersama audit pembuatan |
| TC-CAT-03 | Data tidak valid | Kirim nama kosong/duplikat/>100 karakter atau deskripsi >2.000 karakter | Validasi gagal tanpa data atau audit parsial |
| TC-CAT-04 | Edit kategori | Admin mengubah nama/deskripsi atau menyimpan nama lama | Perubahan tersimpan; nama sendiri tidak dianggap duplikat |
| TC-CAT-05 | Status kategori | Nonaktifkan lalu aktifkan lagi melalui form edit | Record tetap ada; status serta audit diperbarui |
| TC-CAT-06 | Cari/filter/pagination | Cari nama, pilih status, lalu lanjut halaman | Hasil cocok; filter bertahan; halaman maksimum 15 baris |
| TC-CAT-07 | Hasil kosong | Cari nama yang tidak ada | Empty state dan tindakan reset tersedia |

Sumber tes tahap 3: `tests/ticket_categories.rs`. Hasil verifikasi regresi terakhir: **Pass** — 5 tes lulus.

## 4. Test Case — Tiket

| ID | Skenario | Langkah ringkas | Hasil yang diharapkan |
|---|---|---|---|
| TC-TKT-01 | Buat tiket valid | Isi seluruh field wajib lalu simpan | Tiket tercipta dengan nomor unik dan status Open |
| TC-TKT-02 | Field wajib kosong | Kirim form tanpa judul/deskripsi | Validasi gagal; data tidak tersimpan |
| TC-TKT-03 | Nomor tiket unik | Buat beberapa tiket | Tidak ada nomor tiket duplikat |
| TC-TKT-04 | Filter tiket | Filter berdasarkan status/prioritas | Hanya tiket yang sesuai ditampilkan |
| TC-TKT-05 | Assign petugas | Supervisor menetapkan petugas | Assignee tersimpan dan histori tercatat |
| TC-TKT-06 | Mulai penanganan | Petugas mengubah Assigned ke In Progress | Status berubah dan histori tercatat |
| TC-TKT-07 | Pending | Petugas mengubah In Progress ke Pending | Status berubah; alasan/komunikasi tercatat |
| TC-TKT-08 | Lanjut dari Pending | Petugas melanjutkan tiket | Status menjadi In Progress |
| TC-TKT-09 | Resolve | Petugas mengisi solusi lalu Resolve | Status Resolved dan resolved_at terisi |
| TC-TKT-10 | Close | Aktor berwenang menutup tiket | Status Closed dan closed_at terisi |
| TC-TKT-11 | Transisi ilegal | Coba mengubah Open langsung ke Closed tanpa izin | Ditolak |
| TC-TKT-12 | Reopen | Aktor berwenang membuka kembali tiket | Status Reopened dan histori tercatat |
| TC-TKT-13 | Balasan publik | Tambahkan komentar publik | Requester dan internal berizin dapat melihat |
| TC-TKT-14 | Catatan internal | Petugas menambahkan catatan internal | Requester tidak dapat melihat catatan |
| TC-TKT-15 | Lampiran valid | Unggah file sesuai batas | File tersimpan dan dapat diakses sesuai izin |
| TC-TKT-16 | Lampiran tidak valid | Unggah tipe/ukuran terlarang | Ditolak dan pesan validasi tampil |

### Implementasi Tiket Dasar (Tahap 4)

Sumber tes: `tests/tickets.rs`. Hasil verifikasi regresi terakhir: **Pass** — 6 tes lulus.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-TKT-BASE-01 | Guest membuka daftar/form/detail atau mengirim tiket | Login diwajibkan |
| TC-TKT-BASE-02 | Buat tiket valid dengan payload requester/status/nomor palsu | Pelapor dari sesi, status Open, nomor HD-ULID unik, assignee kosong |
| TC-TKT-BASE-03 | Dua tiket dibuat | Nomor berbeda; masing-masing memiliki histori awal serta audit |
| TC-TKT-BASE-04 | Kategori nonaktif/tidak ada, field kosong, prioritas invalid, batas panjang terlampaui | Input ditolak tanpa tiket/histori/audit parsial |
| TC-TKT-BASE-05 | Pengguna lain termasuk admin membuka tiket dan memalsukan filter requester | Detail 404; daftar hanya tiket milik sesi |
| TC-TKT-BASE-06 | Cari dan filter, urutkan terbaru/terlama, lanjut halaman | Data terurut stabil, 15 baris per halaman, filter bertahan |
| TC-TKT-BASE-07 | Kategori dinonaktifkan setelah tiket dibuat | Tiket lama tetap terbaca, tiket baru pada kategori itu ditolak |
| TC-TKT-BASE-08 | Tidak ada kategori aktif atau tidak ada tiket | Empty state menjelaskan langkah berikutnya |

### Antrean dan Penugasan (Tahap 5)

Sumber tes: `tests/ticket_assignments.rs`.
Hasil verifikasi terakhir: **Pass** — 3 tes lulus; regresi kategori dan tiket tahap 4 juga lulus.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-TKT-QUEUE-01 | IT Support dan Supervisor membuka antrean | Keduanya melihat tiket Open; requester tidak memiliki akses |
| TC-TKT-QUEUE-02 | Buka daftar Tiket Ditugaskan | IT Support hanya melihat tugasnya; Supervisor melihat semua tiket Assigned |
| TC-TKT-QUEUE-03 | Supervisor menetapkan IT Support aktif | Assignee tersimpan; status berubah Open → Assigned; histori status dan assignment mencatat aktor, petugas, serta waktu |
| TC-TKT-QUEUE-04 | Supervisor memilih pengguna bukan IT Support | Validasi gagal dan tiket tetap Open tanpa histori assignment |
| TC-TKT-QUEUE-05 | IT Support mengambil tiket Open | Petugas menjadi assignee; status Assigned dan histori menyimpan petugas serta aktor yang sama |
| TC-TKT-QUEUE-06 | Supervisor mencoba mengambil tiket langsung | Ditolak; tindakan claim hanya untuk IT Support |
| TC-TKT-QUEUE-07 | IT Support membuka tiket Assigned milik petugas lain | Akses ditolak dengan 404 |

### Penanganan Tiket (Tahap 6)

Sumber tes: `tests/ticket_statuses.rs`.
Hasil verifikasi 8 Desember 2026: **Pass** — 4 tes tahap 6 dan seluruh 31 tes aplikasi lulus. Pemeriksaan TypeScript, lint/format frontend, build produksi, Clippy, dan format Rust lulus. Pemeriksaan visual browser belum dilakukan.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-TKT-WORK-01 | Petugas menjalankan Assigned → In Progress → Pending → In Progress → Resolved | Status, aktor, catatan, dan audit tersimpan; resolved_at terisi; solusi terlihat oleh pelapor |
| TC-TKT-WORK-02 | Supervisor memulai Assigned | Diizinkan; menunda/menyelesaikan tiket petugas lain ditolak |
| TC-TKT-WORK-03 | Guest, pelapor, admin, petugas lain, atau akun nonaktif mengirim perubahan | Akses ditolak tanpa perubahan data |
| TC-TKT-WORK-04 | Transisi ilegal atau status form kedaluwarsa | Validasi status gagal; tidak ada histori/audit parsial |
| TC-TKT-WORK-05 | Alasan Pending/solusi kosong atau catatan melebihi batas | Validasi note gagal; status dan timestamp tidak berubah |
| TC-TKT-WORK-06 | Tiket selesai ditangani | Tetap terlihat di daftar penugasan sesuai cakupan petugas |

### Penutupan dan Pembukaan Kembali (Tahap 7)

Sumber tes: `tests/ticket_statuses.rs` (4 tes baru; 8 tes status keseluruhan).
Hasil verifikasi 8 Desember 2026: **Pass** — seluruh 35 tes aplikasi lulus dengan eksekusi serial. TypeScript, lint/format frontend, build produksi, Clippy, dan format Rust lulus. Salinan database tes dibersihkan setelah verifikasi. Pemeriksaan visual browser belum dilakukan.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-TKT-CLOSE-01 | Pelapor, petugas yang ditugaskan, atau Supervisor menutup tiket Resolved | Closed, closed_at terisi, resolved_at tetap, aktor dan audit tercatat |
| TC-TKT-CLOSE-02 | Aktor berwenang membuka kembali Resolved/Closed | Alasan wajib tersimpan; Reopened, resolved_at/closed_at kosong, petugas tetap |
| TC-TKT-CLOSE-03 | Tiket Closed lalu Reopened | Closed hilang dari daftar penugasan; Reopened muncul kembali sesuai cakupan petugas |
| TC-TKT-CLOSE-04 | Petugas/Supervisor memulai Reopened lalu petugas menyelesaikan | In Progress → Resolved; timestamp penyelesaian baru terisi |
| TC-TKT-CLOSE-05 | Pengguna lain atau pelapor mencoba memulai penanganan | Pengguna lain 404; pelapor tidak dapat memulai pekerjaan |
| TC-TKT-CLOSE-06 | Alasan kosong/terlalu panjang, form kedaluwarsa, atau transisi ilegal | Ditolak tanpa mengubah timestamp, status, histori, atau audit |

### Percakapan Tiket (Tahap 8)

Sumber tes: `tests/ticket_comments.rs`.
Hasil verifikasi 8 Desember 2026: **Pass** — 5 tes percakapan dan seluruh 40 tes aplikasi lulus secara serial. TypeScript, lint/format frontend, build produksi, Clippy, dan format Rust lulus. Pemeriksaan visual browser belum dilakukan.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-TKT-MSG-01 | Pelapor/petugas/Supervisor mengirim balasan publik | Isi, aktor dari sesi, tiket dari route, waktu, dan audit tersimpan; status tetap |
| TC-TKT-MSG-02 | Petugas/Supervisor mengirim catatan internal | Tersimpan dan hanya terlihat bagi tim internal berwenang |
| TC-TKT-MSG-03 | Pelapor memalsukan visibility atau memiliki role Supervisor | Penulisan internal ditolak; query dan jumlah pesan tetap hanya publik |
| TC-TKT-MSG-04 | Guest, pengguna lain, admin tanpa izin tiket, petugas lain, atau akun nonaktif mengirim pesan | Akses ditolak tanpa pesan/audit parsial |
| TC-TKT-MSG-05 | Isi kosong/>10.000 karakter atau visibility invalid | Validasi gagal tanpa perubahan data |
| TC-TKT-MSG-06 | Lebih dari 20 pesan, termasuk internal | Pagination stabil terbaru dahulu; filter privasi berlaku sebelum count dan pagination |

### Lampiran Tiket (Tahap 9)

Sumber tes: `tests/ticket_attachments.rs`.
Hasil verifikasi 8 Desember 2026: **Pass** — 6 tes lampiran dan seluruh 46 tes aplikasi lulus secara serial. TypeScript, lint/format frontend, build produksi, Clippy tanpa warning, dan format Rust lulus. Pemeriksaan visual browser belum dilakukan.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-TKT-FILE-01 | Buat tiket dengan PNG/PDF valid | File bernama acak tersimpan privat; tiket/pengunggah dari server; metadata tampil tanpa storage_path |
| TC-TKT-FILE-02 | Lampiran balasan publik dan internal | Lampiran mengikuti visibility pesan; pelapor tidak menerima metadata atau unduhan internal, termasuk jika multi-role |
| TC-TKT-FILE-03 | Nama/MIME palsu, SVG, ekstensi terlarang, atau ukuran >5 MB | Pengiriman seluruh form ditolak; tidak ada tiket/pesan/file/histori/audit parsial |
| TC-TKT-FILE-04 | Lebih dari 3 file | Validasi jumlah gagal tanpa file atau metadata parsial |
| TC-TKT-FILE-05 | Guest atau pengguna lain mengunduh; file fisik hilang | Login diwajibkan atau 404; tidak ada akses publik langsung |
| TC-TKT-FILE-06 | Disk gagal menyimpan lampiran | Transaksi pesan dibatalkan tanpa metadata/audit parsial |

## 5. Test Case — Aset

### Master Kategori Aset dan Lokasi (Tahap 10)

Sumber tes: `tests/asset_categories.rs` (4 tes) dan `tests/locations.rs` (6 tes).
Hasil verifikasi 8 Desember 2026: **Pass** — 10 tes tahap 10 dan seluruh 56 tes aplikasi lulus secara serial. TypeScript, lint/format frontend, build produksi, Clippy tanpa warning, dan format Rust lulus. Pemeriksaan visual browser belum dilakukan.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-AST-MASTER-01 | Administrator/Asset Manager aktif membuka daftar/form dan mengirim perubahan | Diizinkan; menu master tampil sesuai izin |
| TC-AST-MASTER-02 | Guest, role lain, atau akun nonaktif mengakses master | Login diwajibkan atau akses ditolak; data/audit tidak berubah |
| TC-AST-CAT-01 | Tambah/edit kategori, nonaktifkan lalu aktifkan lagi | Nama/status/deskripsi dan audit aktor/sebelum/sesudah tersimpan; record tetap ada |
| TC-AST-CAT-02 | Nama kosong/duplikat/terlalu panjang atau deskripsi >2.000 karakter | Validasi gagal tanpa audit/data parsial |
| TC-AST-CAT-03 | Cari kategori, filter aktif, dan lanjut halaman | Hasil terurut stabil, maksimal 15 baris, filter bertahan pada tautan |
| TC-AST-LOC-01 | Tambah gedung lalu lokasi anak | Parent dan audit tersimpan; pilihan induk menampilkan jalur lengkap |
| TC-AST-LOC-02 | Parent tidak ada, menunjuk diri sendiri, atau menunjuk turunan | Ditolak tanpa perubahan hierarki atau audit |
| TC-AST-LOC-03 | Nonaktifkan induk dengan anak aktif atau aktifkan anak di bawah induk nonaktif | Ditolak; setelah anak dipindahkan/dinonaktifkan, penonaktifan induk diperbolehkan |
| TC-AST-LOC-04 | Edit lokasi dan pindahkan ke gedung lain | Diri sendiri/turunan tidak menjadi pilihan; perubahan serta nilai sebelum/sesudah tercatat |
| TC-AST-LOC-05 | Cari/filter status/induk, tanpa induk, dan pagination | Cakupan benar, nama boleh berulang lintas gedung, filter bertahan, hasil kosong tersedia |

| ID | Skenario | Langkah ringkas | Hasil yang diharapkan |
|---|---|---|---|
| TC-AST-01 | Buat aset valid | Isi kode dan data wajib | Aset tersimpan |
| TC-AST-02 | Kode duplikat | Buat aset dengan kode yang sudah ada | Ditolak oleh validasi/database |
| TC-AST-03 | Cari aset | Cari berdasarkan kode/nama/serial | Hasil sesuai kata kunci |
| TC-AST-04 | Ubah data aset | Ubah lokasi/kondisi | Data terbaru tersimpan dan histori dibuat |
| TC-AST-05 | Assign aset | Tetapkan aset ke pengguna | Assignment aktif tercatat |
| TC-AST-06 | Reassign aset | Ganti penanggung jawab | Assignment lama ditutup dan assignment baru dibuat |
| TC-AST-07 | Arsip aset | Arsipkan aset | Aset tidak tersedia untuk transaksi baru |
| TC-AST-08 | Aset pada tiket | Pilih aset aktif saat membuat tiket | Relasi tiket-aset tersimpan |
| TC-AST-09 | Aset arsip pada tiket | Coba pilih aset arsip | Pilihan ditolak |

Implementasi pengujian pengelolaan aset tersedia di `tests/assets.rs`; cakupan meliputi pembuatan/perubahan dan histori, pencarian/filter/pagination, arsip dengan alasan, serta otorisasi dan larangan mengarsipkan aset yang masih ditugaskan.

### Penanggung Jawab dan Aset pada Tiket (Tahap 12)

Sumber tes: `tests/asset_assignments.rs` dan `tests/tickets.rs`.
Hasil verifikasi 8 Desember 2026: **Pass** — 2 tes assignment, 8 tes tiket, dan seluruh 64 tes aplikasi lulus secara serial. `cargo fmt --check`, Clippy tanpa warning, pemeriksaan format/lint frontend, typecheck, dan build produksi lulus.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-AST-ASSIGN-01 | Asset Manager menetapkan atau mengganti penanggung jawab | Penugasan aktif baru tersimpan pada tanggal efektif yang dipilih; penugasan lama ditutup, status aset dan histori/audit diperbarui atomik |
| TC-AST-ASSIGN-02 | Tanggal efektif kosong atau lebih dari hari ini | Validasi gagal tanpa assignment, histori, atau audit parsial |
| TC-AST-ASSIGN-03 | Pengguna penerima nonaktif atau penanggung jawab yang sama dipilih | Ditolak tanpa perubahan assignment |
| TC-AST-ASSIGN-04 | Pengembalian aset | Assignment ditutup dengan waktu aktual, status kembali tersedia, dan histori/audit tercatat |
| TC-AST-ASSIGN-05 | Guest, Requester, atau role tanpa izin mengubah assignment | Login diwajibkan atau akses ditolak; data tidak berubah |
| TC-TKT-ASSET-01 | Requester membuat tiket dengan aset miliknya yang nonarsip | `asset_id` tersimpan dan detail tiket menampilkan identitas aset |
| TC-TKT-ASSET-02 | Requester memilih aset pengguna lain, aset tanpa penanggung jawab, atau aset arsip | Validasi gagal; tiket tidak tersimpan |
| TC-TKT-ASSET-03 | Staf internal membuat tiket dengan aset nonarsip | Aset dapat dipilih dan ditautkan; aset arsip tetap ditolak |

### Dashboard dan Laporan (Tahap 13)

Sumber tes: `tests/dashboard.rs` (6 tes fitur).

Hasil verifikasi 8 Desember 2026: **Pass** — 6 tes dashboard dan seluruh 70 tes aplikasi lulus secara serial. `cargo fmt --check`, Clippy tanpa warning, typecheck, lint/format frontend, dan build produksi lulus. Pemeriksaan visual langsung di browser belum dilakukan.

Dashboard dan laporan tersedia pada `/dashboard`, dengan agregasi di database dan daftar maksimal 5 tiket terbaru serta 5 tiket High/Urgent yang belum Resolved/Closed. Ringkasan tiket dikelompokkan menurut status/prioritas; aset menurut status/kondisi/kategori, termasuk aset arsip. Requester, Administrator, dan Asset Manager hanya melihat tiket sendiri; Supervisor melihat seluruh tiket; IT Support melihat gabungan tiket sendiri, tiket Open, dan tiket yang ditugaskan kepadanya. Ringkasan aset hanya dikirim kepada pengguna yang lolos `AssetPolicy::view_any`. Akun dengan beberapa role mengikuti gabungan kewenangan yang berlaku.

Filter `start_date` dan `end_date` menggunakan tanggal pembuatan tiket/pencatatan aset (`created_at`) dalam Asia/Jakarta; tanggal akhir inklusif. Batas dapat diisi salah satu atau dikosongkan keduanya. Agregat dan daftar memakai cakupan izin/periode yang sama. Status/kondisi adalah nilai saat ini, bukan rekonstruksi historis pada akhir periode. Tanggal tidak valid atau rentang terbalik ditolak dengan pesan validasi. Ekspor laporan di luar tahap ini.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-RPT-01 | Requester membuka dashboard | Agregat dan daftar hanya memuat tiket sendiri; tidak menerima data aset atau isi/deskripsi privat tiket |
| TC-RPT-02 | IT Support/Supervisor membuka dashboard | Cakupan sesuai izin detail tiket; total dan distribusi akurat; tiket selesai tidak masuk daftar perhatian |
| TC-RPT-03 | Filter periode dan batas hari WIB | Tanggal akhir inklusif; kedua batas, satu batas, seluruh periode, dan periode kosong konsisten untuk tiket/aset |
| TC-RPT-04 | Administrator/Asset Manager/staf internal melihat aset | Total dan pengelompokan status/kondisi/kategori akurat, termasuk arsip; akses aset tidak memperluas izin tiket |
| TC-RPT-05 | Lebih dari lima tiket pada waktu yang sama | Daftar dibatasi lima; pengurutan created_at lalu ID menurun stabil |
| TC-RPT-06 | Tanggal rusak, tanggal mustahil, atau rentang terbalik | Validasi gagal pada field terkait; filter salah tidak diabaikan diam-diam |

## 6. Test Case — Dashboard, Notifikasi, dan Audit

| ID | Skenario | Langkah ringkas | Hasil yang diharapkan |
|---|---|---|---|
| TC-RPT-01 | Dashboard requester | Login sebagai requester | Hanya ringkasan tiket yang boleh dilihat |
| TC-RPT-02 | Dashboard internal | Login sebagai petugas/supervisor | Ringkasan sesuai izin tampil |
| TC-RPT-03 | Filter periode | Terapkan rentang tanggal | Agregat mengikuti periode |
| TC-NOT-01 | Notifikasi tiket | Buat/assign/perbarui tiket | Notifikasi relevan dibuat |
| TC-NOT-02 | Notifikasi privat | Periksa notifikasi requester | Catatan internal tidak bocor |
| TC-AUD-01 | Audit perubahan status | Ubah status tiket | Log aktor, waktu, dan perubahan tersimpan |

### Notifikasi dan Audit Aktivitas (Tahap 14)

Sumber tes: `tests/notifications.rs` (7 tes), `tests/activity_logs.rs` (3 tes), serta pemeriksaan kegagalan penyimpanan lampiran pada `tests/ticket_attachments.rs`.

Hasil verifikasi 8 Desember 2026: **Pass** — 10 tes tahap 14 dan seluruh 80 tes aplikasi lulus secara serial. Format Rust, Clippy tanpa warning, typecheck, lint/format frontend, dan build produksi lulus. Migrasi `2026_12_08_000009_create_notifications_table` sudah diterapkan pada database lokal; seluruh migrasi berstatus ran. Pemeriksaan visual langsung di browser belum dilakukan.

Notifikasi tersimpan dalam transaksi tiket pada pembuatan, penugasan, perubahan status, balasan publik, dan catatan internal. Pengguna nonaktif dan aktor tindakan tidak menjadi penerima. Pembuatan tiket memberi tahu staf antrean aktif; perubahan selanjutnya memberi tahu pelapor, petugas penanggung jawab yang masih berwenang, dan Supervisor. Penerima dengan beberapa role tidak diduplikasi. Catatan internal hanya memberi tahu Supervisor/petugas berwenang dan selalu mengecualikan pelapor meskipun pelapor juga memiliki role internal. Isi pesan dan lampiran tidak disalin ke notifikasi.

`GET /notifications` menyediakan pagination 20 baris dan filter `unread=true`; `PUT /notifications/{notification}` menandai satu notifikasi milik sendiri sebagai dibaca secara idempoten. Daftar, total, badge belum dibaca, dan endpoint tandai dibaca memeriksa ulang izin tiket/internal saat ini. Notifikasi yang izinnya dicabut disembunyikan sebelum count/pagination; akses langsung ditolak 404. Navigasi menampilkan jumlah belum dibaca yang diperbarui pada respons Inertia berikutnya.

`GET /activity-logs` hanya dapat diakses Administrator aktif. Halaman bersifat baca saja, menampilkan aktor/waktu WIB/objek/rincian perubahan dengan pagination 20 baris serta filter aksi, jenis objek, ID objek, dan ID aktor. Akun aktor tidak diserialisasi penuh; props hanya memuat nama dan ID. Audit tiket berisi metadata peristiwa, bukan isi catatan internal. Tidak ada endpoint untuk mengubah atau menghapus audit.

| ID | Skenario | Hasil yang diharapkan |
|---|---|---|
| TC-NOT-01 | Buat tiket dengan staf aktif/nonaktif dan multi-role | Staf antrean aktif mendapat tepat satu notifikasi; aktor, akun nonaktif, dan pengguna tidak terkait tidak menerima |
| TC-NOT-02 | Penugasan dan perubahan status | Pelapor/petugas/Supervisor yang relevan diberi tahu; aktor dikecualikan |
| TC-NOT-03 | Balasan publik dan catatan internal | Penerima sesuai izin; pelapor multi-role tidak mendapat notifikasi internal; body pesan tidak tersalin |
| TC-NOT-04 | Role atau penugasan dicabut | Daftar, pagination, total, badge, dan tandai dibaca mematuhi izin terbaru |
| TC-NOT-05 | Pengguna lain atau guest menandai notifikasi | Guest dialihkan ke login; pengguna lain mendapat 404; pemilik dapat menandai ulang tanpa mengubah read_at |
| TC-NOT-06 | Lebih dari 20 notifikasi pada waktu sama | Pagination stabil menurut waktu/ID menurun; filter belum dibaca tetap berlaku |
| TC-NOT-07 | Validasi/transisi tiket atau penyimpanan lampiran gagal | Tidak ada notifikasi dari perubahan yang gagal |
| TC-AUD-02 | Role non-Administrator atau akun nonaktif mengakses audit | Server menolak akses dan menu tidak diberikan kepada role non-Administrator |
| TC-AUD-03 | Filter gabungan aksi/jenis objek/ID objek/aktor | Hanya log cocok yang tampil beserta rincian perubahan; password/email aktor tidak ada pada props |
| TC-AUD-04 | Pagination, aktor sistem, dan percobaan perubahan log | Urutan stabil; aktor null ditampilkan aman; log tidak dapat dihapus/ditambah melalui halaman audit |

### Pembaruan Landing Page, Sidebar, dan Panduan Role

Hasil verifikasi 8 Desember 2026: **Pass** — seluruh 83 tes aplikasi lulus secara serial. Tes landing page publik menggantikan ekspektasi redirect lama; tes tambahan memverifikasi ringkasan akun hanya berisi ID/nama/role, akses panduan untuk akun aktif termasuk multi-role, serta deskripsi kategori untuk pelapor pada form/daftar/detail tiket. Typecheck, lint/format frontend, Clippy tanpa warning, format Rust, dan build produksi lulus.

Preview browser headless memeriksa landing page pada desktop 1440 px dan ponsel 390 px, serta login pada ponsel 390 px; tidak ditemukan overflow horizontal. Font eksternal yang menunda tampilan teks diganti font sistem. Pemeriksaan interaksi sidebar dan alur lengkap browser setelah login dengan setiap role masih termasuk UAT tahap 15.

## 7. Pengujian Nonfungsional
- **SEC-01:** Uji akses langsung ke resource tanpa izin.
- **SEC-02:** Uji input HTML/script untuk memastikan output di-escape.
- **SEC-03:** Uji CSRF pada form berbasis sesi.
- **SEC-04:** Uji validasi file berbahaya dan file melebihi batas.
- **PERF-01:** Uji daftar tiket/aset dengan dataset representatif dan pagination.
- **RESP-01:** Uji layout pada desktop, tablet, dan ponsel.
- **A11Y-01:** Uji navigasi keyboard, fokus, label, dan kontras.
- **REC-01:** Uji backup dan pemulihan database/file.

## 8. Traceability Ringkas
| Area | Referensi SRS |
|---|---|
| Autentikasi | FR-AUTH-01 s.d. FR-AUTH-05 |
| Tiket | FR-TKT-01 s.d. FR-TKT-12 |
| Aset | FR-AST-01 s.d. FR-AST-06 |
| Dashboard | FR-RPT-01 s.d. FR-RPT-04 |
| Audit | FR-AUD-01 |
| Notifikasi | FR-NOT-01 s.d. FR-NOT-02 |

## 9. Template Hasil Pengujian
| Test Case ID | Build/Versi | Tester | Tanggal | Hasil | Bukti / Catatan |
|---|---|---|---|---|---|
| TC-XXX |  |  |  | Not Run |  |

## 10. Exit Criteria
- Semua test case kritis lulus.
- Tidak ada defect Critical/High yang terbuka.
- Hak akses lintas role telah diuji.
- Alur tiket dan histori aset konsisten.
- Hasil pengujian dan bukti terdokumentasi.

## 11. Rencana Tahap MVP

Pembagian implementasi berikut diturunkan dari PRD/SRS; nomor tahap bukan nomor persyaratan resmi. Tahap 1–14 sudah diimplementasikan; tersisa tahap 15.

| Tahap | Cakupan | Acuan |
|---|---|---|
| 10 (selesai) | Master kategori aset dan lokasi | PRD 5.2; FR-AST-03 |
| 11 (selesai) | Data aset, pencarian/filter, perubahan kondisi, dan arsip | PRD 5.2; FR-AST-01/02/03/06 |
| 12 (selesai) | Penanggung jawab, histori penempatan/kondisi, dan relasi aset–tiket | PRD 5.2; FR-AST-04/05 |
| 13 (selesai) | Dashboard sesuai role, ringkasan tiket/aset, laporan dan filter periode | PRD 5.3; FR-RPT-01 s.d. 04 |
| 14 (selesai) | Notifikasi dalam aplikasi dan penelusuran audit aktivitas | PRD 5.1/7; FR-NOT-01/02; FR-AUD-01 |
| 15 | UAT, pemeriksaan akses/responsif/kinerja, backup/pemulihan, kesiapan rilis, serta pemulihan password jika kanal email dikonfigurasi | PRD 7; SRS 4.1/6/8/9/10 |

Ekspor laporan, integrasi email notifikasi, SLA kompleks, dan fitur di luar MVP tidak dihitung dalam tahap MVP yang tersisa.
