<!-- en: cf380211 -->
# Mobil demo

Mobil demo sudah ada di dalam Caruspex. Ia adalah adaptor simulasi dengan mobil simulasi di belakangnya, jadi setiap halaman bisa dicoba
tanpa mobil, adaptor, atau internet.

## Memulainya

- Di aplikasi: **Hubungkan**, lalu **Mobil demo**.
- Dari terminal: `caruspex --demo`, atau dengan alat baris perintah `caruspex_cli read --demo`.

## Apa yang disimulasikan

- Mobil bensin modern dengan CAN yang distarter, memanas saat stasioner, lalu mengulang perjalanan: akselerasi, melaju, mengerem, berhenti.
- Unit kontrol mesin dan girboks dengan kesalahan tersimpan dan tertunda, freeze frame, kesiapan, dan uji komponen.
- ABS, airbag, panel instrumen, dan AC, yang hanya menjawab lewat UDS, seperti di mobil asli.
- Penghapusan: kesalahan hilang dan monitor kesiapan mulai dari nol, persis seperti kenyataannya.
- Truk dengan lima unit kontrol pada SAE J1939.
- Untuk halaman KKL dan BMW ada mobil simulasi di daftar port: Audi A2, BMW E46, dan BMW E60.

Mobil ini rekaan. Kesalahan dan nilainya tidak menunjukkan apa pun tentang model nyata mana pun.

## Untuk pengembang

| Sakelar | Fungsinya |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` atau `obdlink-ex` | adaptor demo menjawab seperti OBDLink dengan jaringan tambahannya |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | mencabut kabel setelah waktu itu, untuk melihat seperti apa koneksi yang terputus |

Sesi nyata bisa diputar ulang dengan cara yang sama, lihat [rekaman](Reports-and-recordings.md#recordings).

## Jam mobil demo

Jika dimulai dengan `--demo-clock`, aplikasi menjalankan mobil demo atau sebuah rekaman pada satu jam yang dapat Anda kendalikan. Tanpa opsi itu aplikasi bekerja seperti sebelumnya. Instans yang dimulai seperti ini tidak menawarkan adaptor sungguhan maupun koneksi jaringan.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Kendaraan atau rekaman dipilih dengan `--demo-vehicle`, `--demo`, `--demo-pack` atau `--replay`, atau dalam berkas konfigurasi awal yang diberikan dengan `--demo-config`. Hanya satu itu yang ditawarkan di halaman **Hubungkan**. Ia tetap di memori saat Anda memutuskan koneksi, sehingga menghubungkan lagi melanjutkan proses yang sama pada waktu saat ini.

Bilah judul menampilkan waktu berjalan. Bilah itu membuka panel kendali waktu, yang menjeda jam selama panel terbuka. Panel menampilkan prasetel dan pengaturan waktu serta menawarkan:

- laju: kolom angka, tombol 0.25, 0.5, 1, 2 dan 10, serta **Secepat mungkin**;
- **Jeda** dan **Lanjutkan**;
- maju cepat sejumlah detik atau sampai suatu waktu berjalan, yang menjalankan setiap peristiwa di sepanjang jalan;
- lompat sejumlah detik, yang maju tanpa menjalankan peristiwa di antaranya dan mengubah hasil simulasi.

| Opsi | Fungsinya |
|---|---|
| `--demo-rate <r>` atau `--demo-rate max` | laju awal, atau secepat mungkin |
| `--demo-preset <name>` | salah satu dari `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | cara simulator memberi stempel waktu pada jawabannya |
| `--demo-app-processing real\|encoded\|zero` | waktu terukur, tetap, atau tanpa waktu untuk pemrosesan di aplikasi |
| `--demo-idle paced\|skip` | menunggu waktu menganggur, atau langsung ke peristiwa berikutnya |
| `--demo-start-date <date>` | tanggal kalender untuk waktu berjalan 0 |
| `--demo-script <file>` | menjalankan perintah harness uji pada waktu berjalan tertentu |
| `--demo-record-costs <file>` | menulis waktu pemrosesan yang diukur ke file, dengan pemrosesan nyata |
| `--demo-log-scheduling` | menulis log penjadwalan simulator |
| `--demo-debug-clock-events` | hanya untuk men-debug jam aplikasi: kirim setiap peristiwa jam. Sangat banyak pesan dan menghasilkan banyak data; nonaktif secara default |
| `--replay-pacing realtime\|fast` | pemutaran awal sebuah rekaman |

Alat baris perintah menjalankan skrip harness uji yang sama dengan `caruspex_cli log --demo-clock --demo-script <file>` dan merekam biaya dengan `--demo-record-costs <file>`. Alat ini tidak memiliki jendela dan menolak perintah skrip yang mengendalikan panel kontrol waktu. Jika perintah skrip gagal, alat baris perintah berhenti dengan kesalahan.

Biasanya aplikasi tidak mengirim peristiwa `demo_clock`. Antarmuka membaca keadaan jam saat ini lima kali per detik. Gunakan `--demo-debug-clock-events`, atau `"debug_clock_events": true` dalam file konfigurasi awal `--demo-config`, hanya untuk mencari tahu mengapa jam tidak berfungsi dengan benar. Mode debug ini menghasilkan sangat banyak pesan dan banyak data. Mode ini nonaktif secara default. Alat baris perintah menerima kolom konfigurasi yang sama, tetapi tidak menulis peristiwa jam.

Selama pemutaran rekaman, panel yang sama menampilkan nomor putaran. Pemutaran waktu nyata berjalan pada laju 1, pemutaran cepat secepat mungkin, dan laju lain apa pun dapat dipilih. Rekaman tidak mengatur jam: jawabannya dijadwalkan pada waktu berjalan, dan ketika satu putaran berakhir, putaran berikutnya dimulai.

## Paket kendaraan

Sebagai ganti mobil bawaan, demo bisa memuat paket kendaraan. Itu adalah berkas JSON yang menggambarkan sebuah mobil: protokol, unit kontrol, nilai, VIN, dan kesalahan. Paket ini untuk orang yang menguji Caruspex atau membangun sesuatu di atasnya.

Di halaman **Hubungkan** pilih mobil demo, lalu pilih paketnya di daftar di bawahnya. Kolom **Benih** menerima angka atau `random`. Benih yang sama mengulang jalannya demo yang sama.

| Paket bawaan | Isinya |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, tanpa VIN, level bahan bakar hanya lewat permintaan khusus pabrikan |
| `j1850-vpw` | J1850 VPW dengan VIN dan level bahan bakar |
| `iso9141-no-vin` | ISO 9141-2, tanpa VIN, hanya beberapa nilai |
| `can29-two-units` | CAN 29 bit, dua unit menjawab permintaan yang sama |
| `kwp-fast` | KWP2000 dengan inisialisasi cepat |
| `multi-ecu-legacy` | J1850 VPW, jawaban dua unit bertabrakan |
| `refuel-and-disconnect` | tangki diisi dan sambungan terputus, pada waktu yang tetap |
| `intermittent-faults` | kesalahan dan diam tanpa jawaban yang muncul secara acak |
| `wrong-fuel-sender` | CAN, sensor bahan bakar yang menunjukkan 75 % saat isi sebenarnya 50 %, dengan guncangan, dan laju bahan bakar di 015E |

### Menjalankan paket tanpa halaman

| Baris perintah | Aplikasi | Fungsinya |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | memuat paket bawaan atau sebuah berkas |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | menetapkan benih |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | memperbaiki kesalahan kecil dalam paket dan mendaftarnya |

### Paket dari rekamanmu sendiri

`caruspex_cli pack-from-recording <recording> -o <pack.json>` mengubah sebuah [rekaman](Reports-and-recordings.md#recordings) menjadi paket yang menjawab seperti mobil yang direkam.

- VIN, nomor seri, kode bengkel, dan alamat diganti dengan nilai karangan. Dengan `--include-vin` semuanya tetap.
- Ringkasan menampilkan setiap nilai yang diganti di samping aslinya. Simpan untuk dirimu sendiri.
- Berkas yang sudah ada hanya ditimpa dengan `--force`. Rekamannya tidak pernah diubah.

### Menulis paket

- **Nilai** bisa tetap, mengikuti perjalanan bawaan, atau berupa ramp, kurva, anak tangga, urutan, atau noise. Sebuah `sequence` maju satu langkah setiap kali dibaca; dengan `repeat` false ia bertahan di nilai terakhirnya.
- **Peristiwa** terjadi pada waktu tetap (`at_s`), setelah sejumlah permintaan (`at_request`), atau secara acak (`chance_per_request`, `rate_per_minute`, dibatasi oleh `cooldown_s`, `max_times`, `after_s`, dan `before_s`). Peristiwa bisa memutus sambungan, membuat sebuah unit diam, atau mengubah kesalahannya.
- **Tabrakan**: `collision` membuat sebuah jawaban tiba sebagai `data_error`, `garbled`, atau `duplicate`.
- **Setelah terputus** akibat sebuah peristiwa, menyambungkan lagi melanjutkan jalannya demo yang sama. Kalau kamu memutuskan sendiri atau memilih paket atau benih lain, semuanya mulai dari awal.
- **Mengulang jalannya demo**: peristiwa yang mengikuti waktu bisa mengenai permintaan lain di komputer yang lebih lambat.
- **Batas**: satu berkas maksimal 1 MB. Kolom yang tidak dikenal, nilai yang saling merujuk secara melingkar, dan rantai lebih dari 16 nilai ditolak. Setiap kesalahan disebut beserta tempatnya, misalnya `signals.fuel.then[1].clamp`.
