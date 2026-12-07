# Product Requirements Document (PRD)
## HelpDeskPro — IT Helpdesk & Asset Management System

**Status:** Draft 1.0  
**Tanggal:** 7 Desember 2026

## 1. Ringkasan Produk
HelpDeskPro adalah aplikasi internal untuk mengelola permintaan bantuan TI (*IT helpdesk*) dan inventaris aset TI dalam satu sistem. Aplikasi membantu pengguna membuat dan memantau tiket, tim IT menangani tiket secara terstruktur, serta administrator mengelola aset, pengguna, kategori, dan laporan.

## 2. Latar Belakang dan Masalah
Proses pelaporan kendala TI yang tersebar melalui chat atau komunikasi informal menyulitkan pencatatan, pelacakan status, penentuan prioritas, dan evaluasi waktu penyelesaian. Data perangkat yang tidak terpusat juga menyulitkan pemantauan kepemilikan, lokasi, kondisi, dan riwayat pemeliharaan aset.

## 3. Tujuan
- Memusatkan seluruh permintaan bantuan TI dalam sistem tiket.
- Menyediakan status dan riwayat penanganan yang transparan.
- Membantu tim IT mengatur prioritas, penugasan, dan penyelesaian tiket.
- Menyimpan data aset TI beserta status, lokasi, pengguna, dan riwayatnya.
- Menyediakan laporan operasional untuk evaluasi layanan TI.

## 4. Pengguna dan Peran
| Peran | Tanggung jawab utama |
|---|---|
| Employee / Requester | Membuat tiket, melihat tiket miliknya, memberi tanggapan, mengonfirmasi penyelesaian |
| IT Support / Technician | Melihat antrean, mengambil/menangani tiket, memperbarui status, mencatat solusi |
| IT Manager / Supervisor | Memantau tiket tim, mengatur penugasan/prioritas, melihat laporan |
| Administrator | Mengelola akun, role, kategori, master data, dan konfigurasi |
| Asset Manager | Mengelola inventaris, penempatan, penanggung jawab, dan riwayat aset |

Satu akun dapat memiliki lebih dari satu izin sesuai kebijakan organisasi. Matriks hak akses final ditetapkan pada tahap implementasi.

## 5. Ruang Lingkup MVP
### 5.1 Helpdesk
- Autentikasi dan otorisasi berbasis peran.
- Membuat tiket dengan judul, deskripsi, kategori, prioritas, dan lampiran.
- Nomor tiket unik dan waktu pencatatan otomatis.
- Daftar tiket dengan pencarian dan filter.
- Detail tiket dengan riwayat status dan percakapan.
- Penugasan tiket kepada petugas IT.
- Perubahan status: Open, Assigned, In Progress, Pending, Resolved, Closed, dan Reopened.
- Catatan internal petugas yang tidak terlihat oleh requester.
- Notifikasi dalam aplikasi; kanal email dapat diaktifkan pada fase berikutnya.

### 5.2 Asset Management
- CRUD data aset.
- Kode aset unik, nama, kategori, merek/model, serial number, tanggal pembelian, garansi, kondisi, status, dan lokasi.
- Penetapan pengguna/penanggung jawab aset.
- Riwayat perubahan penempatan dan kondisi.
- Relasi tiket dengan aset terkait.

### 5.3 Dashboard dan Laporan
- Ringkasan tiket berdasarkan status dan prioritas.
- Daftar tiket terbaru dan tiket yang membutuhkan perhatian.
- Ringkasan jumlah aset berdasarkan kategori/kondisi/status.
- Filter periode dan ekspor laporan sebagai pengembangan lanjutan.

## 6. Di Luar Ruang Lingkup MVP
- Remote desktop atau remote troubleshooting.
- Monitoring perangkat secara otomatis/agent.
- Pembelian dan procurement end-to-end.
- Manajemen lisensi software secara mendalam.
- Integrasi SSO/LDAP, WhatsApp, atau aplikasi pihak ketiga.
- SLA kompleks dengan kalender kerja dan eskalasi otomatis.
- Aplikasi mobile native.

## 7. Kebutuhan Nonfungsional
- Antarmuka responsif untuk desktop, tablet, dan ponsel.
- Validasi input di sisi server; validasi klien hanya sebagai pelengkap.
- Password disimpan menggunakan mekanisme hashing yang aman.
- Akses data dibatasi berdasarkan role dan kepemilikan.
- Lampiran divalidasi tipe dan ukurannya, disimpan dengan akses terkontrol.
- Pencatatan aktivitas penting untuk audit.
- Pagination untuk daftar data.
- Waktu respons target awal: mayoritas halaman operasional di bawah 3 detik pada beban normal (perlu diuji pada lingkungan target).
- Backup database dan file dilakukan sesuai kebijakan operasional.

## 8. Indikator Keberhasilan
- Seluruh permintaan bantuan TI tercatat sebagai tiket.
- Petugas dapat mengetahui antrean dan prioritas tiket.
- Riwayat penanganan tiket dapat ditelusuri.
- Data aset dapat dicari berdasarkan kode, nama, serial number, dan penanggung jawab.
- Laporan dasar dapat digunakan untuk memantau beban dan penyelesaian tiket.

## 9. Asumsi dan Keputusan Teknologi
- Backend: Laravel Rust (status beta pada saat penyusunan dokumen; kesiapan fitur dan kompatibilitas wajib divalidasi sebelum produksi).
- Rendering antarmuka: Inertia v3 + React + TypeScript, mengikuti starter aplikasi.
- Styling: Tailwind CSS.
- Interaktivitas: React dengan navigasi dan form Inertia.
- Database: MariaDB melalui driver `database-mysql`. Server lokal 10.4.28 menggunakan URL `mysql://` untuk kompatibilitas karena belum mendukung `INSERT ... RETURNING` yang digunakan dialek MariaDB framework.
- Asset/build pipeline: Vite.
- Desain aplikasi menggunakan pendekatan modular agar domain tiket dan aset dapat dikembangkan terpisah.

## 10. Risiko
- Laravel Rust masih beta sehingga API, fitur, dan praktik produksi dapat berubah.
- Detail kebutuhan organisasi (SLA, struktur departemen, alur persetujuan, dan kebijakan aset) belum dikonfirmasi.
- Integrasi notifikasi dan penyimpanan lampiran bergantung pada konfigurasi infrastruktur.

## 11. Pertanyaan yang Perlu Diputuskan
1. Apakah requester boleh menutup tiket sendiri setelah status Resolved?
2. Apakah tiket memerlukan persetujuan atasan?
3. Apakah SLA dihitung berdasarkan jam kalender atau jam kerja?
4. Apakah satu aset dapat memiliki beberapa pengguna/penanggung jawab?
5. Kanal notifikasi MVP: hanya aplikasi atau termasuk email?
