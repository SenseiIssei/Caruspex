<!-- en: db23fa71 -->
# Arsitektur

Caruspex adalah satu workspace Cargo dalam Rust dengan aplikasi Tauri di atasnya. Antarmukanya memakai React dan TypeScript di web view milik
sistem. Peta lengkapnya ada di [docs/ARCHITECTURE.md](../ARCHITECTURE.md), ini gambaran umumnya.

```mermaid
flowchart TD
  page["Halaman<br/>app/src"] -- perintah --> tauri["Perintah Tauri"]
  tauri -- tugas --> worker["Thread pekerja"]
  worker --> protocol["Protokol"]
  protocol --> transport["Lapisan transpor"]
  transport --> adapter["Adaptor"]
  adapter --> car["Mobil"]
  worker -- peristiwa --> page
```

## Gagasan dasarnya

- **Satu thread memegang koneksi.** Worker mengerjakan satu tugas demi satu. Antarmuka tidak pernah menunggu mobil.
- **Semuanya tampak seperti ELM327.** Kabel jaringan, antarmuka CAN, mobil demo, dan rekaman berujung pada sesuatu yang
  menjawab seperti ELM327. Protokol di atasnya tidak peduli apa yang ada di bawah.
- **Tidak perlu mobil.** Mobil demo dan rekaman adalah transport biasa, jadi semua tes berjalan tanpa perangkat keras.

## Crate-crate

| Crate | Isinya |
|---|---|
| `caruspex-link` | jalur menuju adaptor: serial, TCP, Bluetooth, K-line, driver ELM327 |
| `caruspex-net` | ENET, DoIP, dan antarmuka CAN mentah dengan protokol transportnya sendiri |
| `caruspex-j2534` | driver J2534 dan pembantu untuk yang 32-bit |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-line, J1939 |
| `caruspex-data` | kode kesalahan, PID, alamat unit kontrol |
| `caruspex-vehicles` | VIN, katalog kendaraan, soket, dimensi, penarikan kembali (recall) |
| `caruspex-record` | rekaman, pemutaran ulang, paket nilai pabrikan, laporan masalah |
| `caruspex-analysis`, `caruspex-advice` | pemeriksaan kesehatan, cek mobil bekas, tes baterai; apa yang harus dilakukan |
| `caruspex-demo` | mobil dan truk demo |
| `caruspex-tune` | simulator tuning, tanpa jalan apa pun ke mobil |
| `caruspex-pdf` | penulis PDF kecil |
| `caruspex-i18n` | 20 bahasa |
| `caruspex-mcp`, `caruspex-local` | server untuk program AI, dan koneksi antara server itu dengan aplikasi yang sedang terbuka |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | alat baris perintah, pencarian kode, versi peramban |
| `app/src-tauri` | aplikasinya: jendela, worker, pengaturan, garasi, pembaru |

Konvensi kode Rust ada di [crates/README.md](../../crates/README.md).

## Mengikuti satu klik

"Baca memori kesalahan" berjalan dari `FaultsPage.tsx` melalui perintah `read_faults` di `commands.rs` sebagai job ke worker,
dari sana melalui `caruspex_protocols::Obd2` dan driver ELM327 ke adaptor. Jawabannya kembali sebagai event `faults`.
Setiap perintah dan event dideklarasikan di `app/src/api/contract.ts`. Di peramban biasa, backend simulasi menggantikan
Rust.

## Kecil dan cepat

Angka hasil pengukuran, benchmark, dan tes penjaganya ada di [docs/performance.md](../performance.md).
