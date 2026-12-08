# Business Flow
## HelpDeskPro

**Status:** Draft 1.0 | **Tanggal:** 7 Desember 2026

## 1. Alur Utama Helpdesk

```mermaid
flowchart TD
    A[Requester login] --> B[Buat tiket]
    B --> C[Validasi data]
    C -->|Tidak valid| B
    C -->|Valid| D[Tiket dibuat: Open]
    D --> E[IT melihat antrean]
    E --> F[Petugas ditugaskan]
    F --> G[Assigned]
    G --> H[Petugas mulai menangani]
    H --> I[In Progress]
    I --> J{Butuh informasi?}
    J -->|Ya| K[Pending]
    K --> L[Requester memberi informasi]
    L --> I
    J -->|Tidak| M[Petugas mencatat solusi]
    M --> N[Resolved]
    N --> O{Konfirmasi requester / kebijakan}
    O -->|Selesai| P[Closed]
    O -->|Belum selesai| Q[Reopened]
    Q --> H
```

## 2. Detail Alur Pembuatan Tiket
1. Requester login.
2. Membuka menu Buat Tiket.
3. Mengisi judul, deskripsi, kategori, prioritas, dan aset terkait bila ada.
4. Mengunggah lampiran opsional.
5. Sistem memvalidasi data dan hak akses aset.
6. Sistem menyimpan tiket, membuat nomor unik, dan mencatat status awal Open.
7. Sistem menampilkan detail tiket dan notifikasi keberhasilan.

## 3. Alur Penugasan dan Penanganan
1. IT Support dan Supervisor membuka antrean tiket berstatus Open.
2. Supervisor memeriksa deskripsi, kategori, prioritas, dan lampiran, lalu menetapkan petugas IT Support aktif; atau IT Support mengambil tiket untuk dirinya sendiri.
3. Sistem mengunci tiket dan memastikan status masih Open sebelum menyimpan penugasan.
4. Sistem mencatat petugas, aktor, dan waktu pada histori penugasan serta mengubah status menjadi Assigned dalam satu transaksi.
5. Petugas melihat tiket pada daftar Tiket Ditugaskan, lalu memulai pekerjaan dan mengubah status menjadi In Progress.
6. Jika memerlukan informasi requester, petugas mengubah status menjadi Pending dan wajib mencatat alasan yang dapat dibaca pelapor pada riwayat status.
7. Setelah informasi diterima, tiket dilanjutkan ke In Progress.
8. Petugas mencatat tindakan dan solusi, kemudian mengubah status menjadi Resolved.

Implementasi tahap 6: Supervisor dapat memulai Assigned → In Progress; petugas IT Support aktif yang ditugaskan dapat memulai, menunda, melanjutkan, dan menyelesaikan tiket. Alasan Pending dan solusi Resolved wajib diisi (maksimal 10.000 karakter); catatan mulai/lanjut opsional. Setiap perubahan mengunci tiket, memeriksa status asal dari form, lalu menyimpan status, histori, dan audit dalam satu transaksi. Resolved mengisi `resolved_at`. Daftar Tiket Ditugaskan mencakup Assigned, In Progress, Pending, dan Resolved dengan cakupan petugas tetap berlaku. Close dan Reopen belum termasuk tahap ini.

## 4. Alur Penutupan dan Pembukaan Kembali
- Requester meninjau solusi.
- Jika masalah selesai, tiket ditutup sesuai kebijakan organisasi.
- Jika masalah belum selesai, requester dapat meminta pembukaan kembali atau petugas berwenang melakukan Reopen.
- Sistem mencatat aktor, waktu, status sebelumnya, dan status baru.

Implementasi tahap 7:
- Pelapor pemilik tiket, IT Support aktif yang ditugaskan, dan Supervisor aktif dapat menutup tiket Resolved atau membuka kembali tiket Resolved/Closed.
- Reopen wajib disertai alasan maksimal 10.000 karakter yang terlihat pada riwayat status. Catatan penutupan opsional.
- Close mengisi `closed_at` dan mempertahankan `resolved_at`. Reopen mengosongkan kedua timestamp tersebut; histori penyelesaian/penutupan sebelumnya tetap tersimpan dan petugas tidak berubah.
- Tiket Reopened tampil kembali pada daftar penugasan sesuai cakupan akses. Petugas yang ditugaskan atau Supervisor dapat memulai kembali Reopened → In Progress, lalu alur penanganan biasa berlaku.
- Semua perubahan memeriksa status form dan izin setelah mengunci tiket; status, timestamp, histori, serta audit disimpan dalam satu transaksi. Tidak ada batas waktu reopen atau auto-close pada implementasi ini.

## 5. Alur Catatan Tiket
- Balasan publik dapat dilihat oleh requester dan tim internal yang berwenang.
- Catatan internal hanya dapat dilihat oleh role internal.
- Sistem harus membedakan kedua jenis pesan secara jelas pada UI dan query akses.

Implementasi tahap 8: balasan publik dapat dikirim pengguna aktif yang boleh melihat tiket. Catatan internal dapat ditulis/dibaca Supervisor atau IT Support yang berwenang melihat tiket, selama bukan pelapor tiket tersebut. Form publik dan internal dibedakan dengan label serta penjelasan pembacanya. Percakapan menampilkan nama pengirim, waktu WIB, jenis pesan, dan pagination; catatan internal disaring di server sebelum menghitung jumlah pesan. Penambahan pesan tidak otomatis mengubah status tiket.

Implementasi tahap 9: pengguna dapat memilih hingga 3 lampiran PNG/JPG/PDF (maksimal 5 MB per file) saat membuat tiket atau mengirim balasan/catatan internal. Semua file divalidasi server sebelum penyimpanan; file terlarang atau terlalu besar membatalkan seluruh pengiriman. Lampiran awal tampil pada deskripsi tiket, sedangkan lampiran pesan tampil bersama pesannya. Unduhan melalui route terautentikasi `/ticket-attachments/{ticket_attachment}`; lampiran internal tidak dapat diunduh oleh pelapor meskipun ID-nya diketahui. Lampiran tidak mengubah status tiket secara otomatis.

## 6. Alur Manajemen Aset

```mermaid
flowchart TD
    A[Asset Manager login] --> B[Tambah / pilih aset]
    B --> C[Isi identitas dan kategori]
    C --> D[Validasi kode aset]
    D -->|Duplikat| C
    D -->|Valid| E[Simpan aset]
    E --> F[Atur lokasi dan penanggung jawab]
    F --> G[Catat histori penempatan]
    G --> H[Pemeliharaan / perubahan kondisi]
    H --> I[Perbarui kondisi dan histori]
    I --> J[Arsipkan jika tidak digunakan]
```

### 6.1 Master Kategori dan Lokasi (Tahap 10)

Sebelum mengelola inventaris, Administrator atau Asset Manager aktif menyiapkan kategori aset dan lokasi melalui menu masing-masing. Kategori memiliki nama unik serta status aktif. Lokasi dapat disusun sebagai Gedung → Lantai → Ruangan; lokasi induk ditampilkan dengan jalur lengkap agar nama yang sama pada gedung berbeda dapat dibedakan. Perpindahan lokasi tidak boleh membentuk siklus. Untuk menonaktifkan induk, pengguna harus menonaktifkan atau memindahkan anak aktif terlebih dahulu. Data master tidak dihapus fisik; perubahan serta audit tersimpan dalam satu transaksi. Role lain tidak mendapat akses halaman maupun perubahan master ini.

## 7. Alur Perubahan Penanggung Jawab Aset

1. Asset Manager membuka detail aset.
2. Memilih tindakan Ubah Penanggung Jawab.
3. Memilih pengguna dan tanggal efektif.
4. Sistem menutup penugasan aktif sebelumnya (jika ada).
5. Sistem membuat catatan penugasan baru.
6. Histori perubahan tersimpan dan tampil di detail aset.

Implementasi menyimpan tanggal efektif sebagai awal hari UTC, membatasi tanggal efektif hingga hari ini, dan mencatat waktu pengembalian berdasarkan waktu aktual.

## 8. Alur Dashboard dan Laporan
1. Pengguna membuka dashboard.
2. Sistem memeriksa role dan cakupan data.
3. Sistem menghitung ringkasan tiket dan aset.
4. Pengguna menerapkan filter periode/kategori/status.
5. Sistem menampilkan data agregat sesuai izin.

### 8.1 Notifikasi dan Audit (Tahap 14)

Peristiwa pembuatan, penugasan, status, dan percakapan tiket menyimpan notifikasi dalam transaksi yang sama. Aktor tidak menerima notifikasi untuk tindakannya sendiri. Tiket baru memberi tahu staf antrean; perkembangan tiket memberi tahu pelapor, petugas yang berwenang, serta Supervisor. Catatan internal mengecualikan pelapor meskipun memiliki role internal, dan hanya memberi tahu staf internal berwenang tanpa menyalin isi pesan.

Pengguna membuka menu Notifikasi, menyaring belum dibaca, membuka tiket, atau menandai notifikasi sudah dibaca. Badge dan daftar memeriksa ulang izin terbaru, sehingga perubahan role/penugasan tidak meninggalkan notifikasi yang membocorkan tiket. Menandai ulang tidak mengubah waktu baca pertama.

Administrator aktif dapat membuka Audit Aktivitas untuk menelusuri aksi, aktor, jenis/ID objek, waktu WIB, dan rincian perubahan. Daftar dapat difilter dan dipaginasi. Halaman tidak menyediakan perubahan/penghapusan log.

## 9. Status Tiket dan Transisi
| Status asal | Status tujuan | Aktor yang diizinkan | Catatan |
|---|---|---|---|
| Open | Assigned | Supervisor menetapkan IT Support / IT Support mengambil tiket | Petugas, aktor, dan waktu dicatat pada histori penugasan |
| Open | In Progress | IT Support berwenang | Jika penugasan implisit diperbolehkan |
| Assigned | In Progress | Petugas yang ditugaskan / Supervisor | Penanganan dimulai |
| In Progress | Pending | Petugas | Menunggu informasi/aksi eksternal |
| Pending | In Progress | Petugas | Pekerjaan dilanjutkan |
| In Progress | Resolved | Petugas | Solusi dicatat |
| Resolved | Closed | Pelapor pemilik tiket / IT Support yang ditugaskan / Supervisor | Konfirmasi manual; closed_at terisi |
| Resolved / Closed | Reopened | Pelapor pemilik tiket / IT Support yang ditugaskan / Supervisor | Alasan wajib; batas waktu belum diterapkan |
| Reopened | In Progress | IT Support yang ditugaskan / Supervisor | Penanganan dimulai kembali |

## 10. Pengecualian
- Validasi gagal: data tidak disimpan dan pesan kesalahan ditampilkan.
- Pengguna tidak berizin: operasi ditolak.
- Aset tidak aktif: tidak dapat dipilih pada tiket baru.
- Lampiran tidak sesuai: unggahan ditolak dengan alasan yang jelas.
- Konflik perubahan status: sistem memuat status terkini dan meminta pengguna mengulangi tindakan bila diperlukan.

## 11. Keputusan yang Masih Terbuka
Batas waktu reopen, aturan auto-close, SLA, jam operasional, dan eskalasi belum ditetapkan. Jangan mengimplementasikan aturan tersebut sebagai kebijakan final sebelum disepakati.
