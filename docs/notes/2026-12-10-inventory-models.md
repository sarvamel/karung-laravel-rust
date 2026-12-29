# Catatan diskusi: model inventory (2026-12-10)

Status: catatan kerja, bukan spesifikasi dan bukan keputusan final.

> **Superseded 2026-12-11.** Keputusan scope berubah: `karung` menjadi kernel
> ledger minimal (balance, movement, claim) dan tidak memiliki item master, lot,
> serial, command, config, atau schedule. Catatan lot-aware yang sempat
> dirancang tidak diadopsi. Lihat `docs/notes/2026-12-11-kernel-reduction.md`.
> Bagian "Keputusan scope" dan "Implikasi ke karung" di bawah adalah catatan
> 2026-12-10, bukan keputusan yang berlaku.

## Konteks

`karung-laravel` 0.1.0 sudah terbit sebagai engine stok berbasis jumlah
(bulk): item master, level per lokasi, movement append-only, dan hold
berbatas waktu. Diskusi ini memetakan batas model tersebut sebelum
merencanakan perubahan API.

## Keputusan scope

`karung` adalah engine bulk: mencatat jumlah barang fungible per lokasi,
tanpa identitas individu, tanpa lot, dan tanpa hierarki lokasi.

Konsekuensi yang diterima:

- Tidak ada model unit/serialized dan lot/batch di package ini.
- `location` tetap kunci opaque berupa string.
- Container (rak, drum, room) dan hierarkinya tidak menjadi bagian `karung`.
- Costing, booking, dan procurement tetap di luar cakupan.

Perubahan berikutnya hanya untuk merapikan kontrak API bulk, bukan menambah
model domain baru.

## Kesimpulan utama

1. "Inventory" bukan satu model. Ada tiga model dengan pertanyaan berbeda:
   bulk, lot/batch, dan serialized per unit.
2. `karung` 0.1.0 hanya jujur untuk bulk: barang fungible, tanpa identitas
   individu, tanpa kedaluwarsa.
3. Menambal model lain ke `karung_levels` (kolom `serial_number`,
   `expires_at`) akan gagal pada penerimaan kedua, lot kedua, atau unit
   kedua. Itu bukan solusi.
4. Model lot adalah perluasan alami dari bulk: quantity tetap ada, tetapi
   kuncinya menjadi `(item, lot, lokasi)`.
5. Model serialized mengubah sumber kebenaran dari jumlah menjadi daftar
   unit dengan status masing-masing.

## Tiga model

### Bulk

- Kunci stok: `(item, lokasi)`.
- Satu angka `quantity` dan `reserved`.
- Cocok: baut, kardus, label, ATK, bahan baku curah.
- Ini model `karung` sekarang.

### Lot / batch

- Kunci stok: `(item, lot, lokasi)`.
- Setiap batch punya quantity, tanggal terima, dan tanggal kedaluwarsa.
- Alokasi keluar memakai FEFO (paling cepat kedaluwarsa keluar dulu).
- Satu order bisa memotong beberapa lot, sehingga butuh tabel alokasi
  (`reservation_lots`) dan `commit`/`release` yang menyentuh semua baris.
- Cocok: kopi renceng, makanan kemasan, obat, bahan dengan umur simpan.

### Serialized / per unit

- Satu baris per unit fisik dengan ID unik (serial/asset tag), status,
  lokasi, dan kondisi.
- Quantity menjadi turunan: jumlah unit berstatus tersedia.
- Reserve memilih unit tertentu; movement tercatat per unit.
- Cocok: mesin cuci, kamera, alat sewa, elektronik bernilai tinggi.

## Dua jam yang berbeda

1. TTL hold: reservasi kedaluwarsa dalam hitungan menit.
2. Umur produk: lot kedaluwarsa dalam hitungan bulan.

Keduanya independen. Perlu aturan eksplisit:

- Bolehkah lot hampir kedaluwarsa di-reserve untuk pengiriman jauh ke depan?
- Siapa yang membatalkan hold ketika lot kedaluwarsa saat masih di-hold?
- Apakah lot kedaluwarsa otomatis keluar dari `available` dan dicatat
  sebagai write-off, atau tetap tampil dengan flag?

## Implikasi ke karung

- `karung` tetap bulk; serialized dan lot dinyatakan non-goal untuk 0.1.x.
- Kalau nanti dibutuhkan, lot/serial menjadi lapisan terpisah yang memakai
  item master, bukan kolom tambahan di `karung_levels`.
- Jangan pernah menyimpan dua sumber kebenaran untuk item yang sama.
- Keputusan model utama harus mendahului rencana rilis.

## Temuan review API 0.1.0

1. `adjust` menolak delta 0 dengan pesan "must be positive"; aturan yang
   benar adalah "must be non-zero".
2. Field audit tidak seragam: `receive`/`issue`/`transfer` punya
   `reference` tanpa `reason`; `adjust` punya `reason` tanpa `reference`.
3. `commit`/`release` tidak idempoten; panggilan kedua menghasilkan 409.
4. `Owner.id` hanya `i64`; aplikasi dengan UUID tidak bisa memakainya.
5. `expire()` mengembalikan `usize`, bukan daftar reservasi; pemanggil tidak
   tahu hold mana yang kedaluwarsa. Selain itu satu transaksi per reservasi.
6. `movements(limit)` clamp diam-diam 1-100 tanpa cursor; `reservations`
   tanpa filter status dan tanpa limit.
7. `movements` diurutkan hanya `created_at desc`, tanpa tiebreaker `id`.
8. `Inventory::new` menerima TTL 0 atau negatif; hold langsung kedaluwarsa.
9. Item tidak punya status arsip; item dengan riwayat tidak bisa dihapus.
10. `low_stock_threshold` hanya dipakai CLI, bukan API atau event.
11. `reference`/`reason` tanpa batas panjang; dapat menjadi error database
    500, bukan 422.
12. `available` mengembalikan 0 untuk level yang belum ada, sedangkan
    `level` mengembalikan 404. Perlu didokumentasikan.

## Provider dan integrasi laravel-rust

- Framework tidak menyediakan `app.register(Provider)` seperti Laravel PHP.
- Provider hanya bisa didaftarkan lewat `with_providers` di composition root.
- Package lain dapat memuat dependency-nya lewat `Registrar::discover`,
  `Config::discover`, dan `Migrations::add`.
- `discover` idempotent untuk service/command/listener; `migrations().add`
  dan `schedule().command(...)` tidak idempotent.
- Rencana `karung_laravel::install(app)` dan `configure(config, env)` belum
  diimplementasikan.
- Atomisitas lintas package belum diuji. `Transaction::scope` adalah
  kandidat yang perlu dibuktikan di SQLite/PostgreSQL/MySQL.

## Keputusan yang masih terbuka

1. Model utama package: bulk, lot, atau serialized.
2. Idempotensi `commit`/`release`.
3. Tipe identitas `Owner`: `i64` atau string.
4. Keseragaman field audit movement.
5. Validasi TTL di konstruktor.
6. Nilai balik `expire`.
7. Strategi paginasi movement dan reservation.

## Langkah berikutnya

1. Tentukan domain dan model dominan sebelum menyentuh API.
2. Kalau tetap bulk, kunci kontrak 0.2.0 dan dokumentasikan batasnya.
3. Kalau lot/serial dibutuhkan, rancang sebagai lapisan terpisah dengan
   aturan satu sumber kebenaran per item.
4. Uji `Transaction::scope` sebelum menjanjikan integrasi atomik.
