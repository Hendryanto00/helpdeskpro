# Software Requirements Specification (SRS)
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026

## 1. Pendahuluan
Dokumen ini menjabarkan kebutuhan fungsional dan nonfungsional HelpDeskPro. Persyaratan diberi ID agar dapat ditelusuri ke desain dan test case.

## 2. Gambaran Sistem
HelpDeskPro merupakan aplikasi web internal menggunakan Inertia v3, React, TypeScript, dan Tailwind CSS. Backend Laravel Rust menjalankan logika bisnis, mengakses MariaDB, dan menyediakan props halaman melalui route web. Navigasi dan form menggunakan Inertia; endpoint JSON terpisah dibuat bila diperlukan.

## 3. Kelas Pengguna
- Requester: membuat dan memantau tiket miliknya.
- IT Support: menangani tiket yang ditugaskan atau berada dalam antrean.
- Supervisor: memantau dan mengatur pekerjaan tim.
- Administrator: mengelola konfigurasi dan akun.
- Asset Manager: mengelola inventaris aset.

## 4. Kebutuhan Fungsional

### 4.1 Autentikasi dan Pengguna
- **FR-AUTH-01:** Sistem harus menyediakan login dan logout.
- **FR-AUTH-02:** Sistem harus membatasi halaman dan tindakan berdasarkan izin pengguna.
- **FR-AUTH-03:** Administrator dapat membuat, mengubah, menonaktifkan, dan melihat akun pengguna.
- **FR-AUTH-04:** Sistem harus mencegah pengguna nonaktif melakukan autentikasi.
- **FR-AUTH-05:** Sistem harus menyediakan mekanisme pemulihan password yang aman apabila kanal email dikonfigurasi.

### 4.2 Tiket
- **FR-TKT-01:** Requester dapat membuat tiket dengan judul, deskripsi, kategori, prioritas, dan aset terkait (opsional).
- **FR-TKT-02:** Sistem menghasilkan nomor tiket yang unik.
- **FR-TKT-03:** Requester hanya dapat melihat tiket yang menjadi hak aksesnya.
- **FR-TKT-04:** Petugas berwenang dapat melihat antrean tiket.
- **FR-TKT-05:** Petugas berwenang dapat menetapkan petugas penanggung jawab.
- **FR-TKT-06:** Petugas dapat memperbarui status sesuai transisi yang diizinkan.
- **FR-TKT-07:** Pengguna yang berwenang dapat menambahkan balasan pada percakapan tiket.
- **FR-TKT-08:** Petugas dapat menambahkan catatan internal yang tidak terlihat oleh requester.
- **FR-TKT-09:** Sistem menyimpan riwayat perubahan status dan penugasan.
- **FR-TKT-10:** Tiket Resolved dapat ditutup atau dibuka kembali sesuai kebijakan.
- **FR-TKT-11:** Sistem mendukung lampiran dengan validasi format dan ukuran.
- **FR-TKT-12:** Daftar tiket menyediakan pencarian, filter, pengurutan, dan pagination.

### 4.3 Aset
- **FR-AST-01:** Pengguna berizin dapat membuat, melihat, mengubah, dan mengarsipkan data aset.
- **FR-AST-02:** Kode aset harus unik.
- **FR-AST-03:** Sistem menyimpan kategori, identitas perangkat, kondisi, status, lokasi, dan penanggung jawab.
- **FR-AST-04:** Sistem menyimpan riwayat perubahan penanggung jawab, lokasi, dan kondisi.
- **FR-AST-05:** Tiket dapat dihubungkan ke aset.
- **FR-AST-06:** Daftar aset menyediakan pencarian, filter, pengurutan, dan pagination.

### 4.4 Dashboard dan Laporan
- **FR-RPT-01:** Dashboard menampilkan ringkasan tiket berdasarkan status dan prioritas.
- **FR-RPT-02:** Dashboard menampilkan ringkasan aset berdasarkan kondisi/status.
- **FR-RPT-03:** Pengguna hanya melihat data sesuai kewenangannya.
- **FR-RPT-04:** Laporan dapat difilter berdasarkan rentang tanggal.

### 4.5 Audit dan Notifikasi
- **FR-AUD-01:** Sistem mencatat aktivitas penting seperti pembuatan tiket, perubahan status, penugasan, dan perubahan data aset.
- **FR-NOT-01:** Sistem menampilkan notifikasi untuk peristiwa tiket yang relevan.
- **FR-NOT-02:** Notifikasi tidak boleh membocorkan catatan internal kepada requester.

## 5. Aturan Bisnis
- **BR-01:** Setiap tiket memiliki satu nomor tiket unik.
- **BR-02:** Prioritas awal: Low, Medium, High, Urgent.
- **BR-03:** Status tiket hanya dapat berubah melalui transisi yang valid.
- **BR-04:** Closed tidak dapat diubah kecuali melalui proses reopen oleh role berwenang.
- **BR-05:** Catatan internal hanya dapat diakses role internal yang berwenang.
- **BR-06:** Kode aset harus unik.
- **BR-07:** Aset yang diarsipkan tidak dapat dipilih sebagai aset aktif pada tiket baru.
- **BR-08:** Penghapusan data transaksi sebaiknya menggunakan soft delete/arsip untuk menjaga histori.

## 6. Kebutuhan Antarmuka
- **UI-01:** Layout konsisten dengan navigasi sesuai role.
- **UI-02:** Form menampilkan label, validasi, dan pesan kesalahan yang jelas.
- **UI-03:** Status dan prioritas ditampilkan secara konsisten.
- **UI-04:** Halaman daftar menyediakan empty state, loading state bila diperlukan, dan pagination.
- **UI-05:** Semua fungsi utama dapat digunakan melalui keyboard dan memiliki kontras yang memadai.

## 7. Kebutuhan Data
Entitas inti: users, roles/permissions (atau mekanisme otorisasi setara), tickets, ticket_categories, ticket_comments, ticket_attachments, ticket_status_histories, assets, asset_categories, locations, asset_assignments, asset_histories, notifications, dan activity_logs.

Skema final ditetapkan pada DATABASE-DESIGN.md.

## 8. Kebutuhan Keamanan
- Otorisasi diperiksa di server pada setiap operasi.
- Validasi dilakukan di server.
- Proteksi CSRF diterapkan pada form berbasis sesi.
- Output teks pengguna di-escape untuk mencegah XSS.
- Query menggunakan mekanisme parameterisasi/ORM yang aman.
- File upload tidak dieksekusi sebagai kode dan tidak disimpan pada lokasi publik tanpa kontrol.
- Rahasia aplikasi disimpan di environment/configuration yang tidak masuk version control.
- Aksi sensitif dicatat dalam audit log.

## 9. Kebutuhan Kinerja dan Keandalan
- Gunakan pagination dan indeks pada kolom pencarian/filter utama.
- Hindari N+1 query melalui strategi pemuatan relasi yang sesuai.
- Sediakan backup dan prosedur pemulihan.
- Target kinerja harus divalidasi melalui pengujian pada data dan infrastruktur representatif.

## 10. Kriteria Penerimaan
Sistem diterima untuk MVP apabila seluruh FR prioritas MVP lulus pengujian, akses antar-role sesuai matriks izin, alur tiket berjalan dari pembuatan sampai penutupan, data aset dapat dikelola dan ditelusuri, serta tidak ditemukan defect kritis/tinggi yang belum ditangani.
