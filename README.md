<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## HelpDeskPro — autentikasi

Frontend menggunakan Inertia v3, React, TypeScript, dan Tailwind. Database lokal MariaDB 10.4.28 memakai `DB_CONNECTION=mysql` dan URL `mysql://` agar tidak menggunakan `INSERT ... RETURNING` yang belum didukung server tersebut. Untuk pengembangan lokal, gunakan `SESSION_DRIVER=file` dan `CACHE_STORE=memory` karena SQL upsert sesi/cache dari dialek MySQL framework belum kompatibel dengan MariaDB 10.4. Cache memori dan penghitung percobaan login reset saat server dimulai ulang serta tidak dibagikan antarproses. Produksi perlu penyimpanan sesi/cache bersama yang kompatibel, misalnya Redis, atau database versi yang didukung dan sudah diuji.

Setelah menyiapkan `.env`, jalankan:

```sh
cargo run -- migrate
cargo run -- admin:create
npm run build
```

Perintah `admin:create` meminta nama, email, dan password minimal 12 karakter melalui prompt tersembunyi. Akun duplikat ditolak; tidak ada password admin bawaan. Buka `/login` untuk masuk. Akun nonaktif ditolak saat login dan akses sesi yang sudah ada dihentikan.

Administrator dapat membuka menu **Pengguna** (`/users`) untuk mencari akun, membuat akun, mengubah nama/email, mengatur beberapa role, dan mengaktifkan atau menonaktifkan akun. Role disimpan di tabel `roles` melalui pivot `role_user`; migrasi memindahkan role JSON lama sebelum menghapus kolomnya. Lima role awal: Administrator, Requester, IT Support, Supervisor, dan Asset Manager. Role ini tetap; pembuatan role kustom belum tersedia.

Pemeriksaan izin dilakukan pada server. Administrator tidak dapat menonaktifkan atau menghapus role Administrator dari akunnya sendiri. Perubahan akun dan assignment role disimpan dalam transaksi bersama audit `activity_logs`; password tidak dicatat dalam audit. Mengubah email tidak mengubah password.

Pengembangan lokal dapat dijalankan dengan `laravel dev`. Tes tidak dijalankan otomatis oleh perintah ini. `cargo clippy --all-targets` hanya mengompilasi sumber tes; `cargo test` mengeksekusi tes dan membuat database bernomor untuk isolasi.

Administrator juga dapat membuka **Kategori Tiket** (`/ticket-categories`) untuk menambah kategori, mengubah nama/deskripsi, mencari berdasarkan nama, memfilter status, dan mengaktifkan atau menonaktifkan kategori. Nama kategori unik, maksimal 100 karakter; deskripsi opsional, maksimal 2.000 karakter. Daftar menggunakan pagination 15 baris dan mempertahankan filter saat berpindah halaman. Kategori tidak dihapus; perubahan disimpan bersama audit dalam transaksi. Tabel kategori dimulai kosong agar administrator menentukan kategori yang sesuai organisasi. Penggunaan kategori aktif pada formulir tiket akan dihubungkan pada tahap tiket.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
