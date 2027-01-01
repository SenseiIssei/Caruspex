<!-- en: cfdd6d38 -->
# Baris perintah

`caruspex_cli` melakukan tanpa jendela apa yang dilakukan aplikasi dengan jendela: untuk skrip, server, dan orang yang suka terminal. Ia
disertakan dalam penginstal Windows dan sebagai arsip tersendiri untuk Windows, Linux, dan macOS.

## Contoh pertama

```bash
# Tanpa mobil
caruspex_cli read --demo

# Cari portnya, lalu baca kesalahan dan kesiapan
caruspex_cli ports
caruspex_cli read --port COM5

# Adaptor Wi-Fi, dan BMW dengan kabel jaringan
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Laporan sebagai PDF, dalam bahasa Jerman
caruspex_cli report --port COM5 --lang de report.pdf
```

Di Linux sebuah port bernama `/dev/ttyUSB0`, di macOS `/dev/cu.usbserial-...`.

## Contoh lain

```bash
# Nilai langsung sebagai CSV: putaran mesin, kecepatan, dan cairan pendingin, dua kali per detik selama semenit
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Untuk program lain
caruspex_cli read --port COM5 --json

# Uji kabel KKL tanpa mobil, lalu pindai Volkswagen lama
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Nilai pabrikan untuk sebuah model
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Rekam sebuah sesi dan putar lagi nanti
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Jadikan rekaman sebuah mobil untuk demo
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Laporan masalah, atau teks issue yang memuatnya
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Truk
caruspex_cli j1939 --port COM5
```

## Semua perintah dan opsi

Ini keluaran dari `caruspex_cli help`:

```text
{{cli-usage}}
```

## Perlu diketahui

- `clear`, dan `j1939 --clear`, menghapus memori kesalahan hanya setelah kamu menjawab `y`. `--yes` melewati pertanyaan itu, untuk skrip. Baca dulu
  [apa akibat penghapusan](Faults-and-what-to-do.md#clearing-faults). Semua perintah lain hanya membaca; dengan `mcp`, penghapusan harus diizinkan dulu.
- `caruspex_cli mcp` ditujukan untuk [program AI](AI-programs.md). Di terminal ia hanya menunggu.
- `ecus --json` memberikan `null` beserta alasannya untuk `status` dan `misfires` ketika keduanya tidak bisa dibaca.
- `-v` menyembunyikan VIN, nomor seri, dan alamat, jadi baris-barisnya bisa kamu unggah. Dengan `--include-vin` semuanya ditampilkan.
- `log` tidak pernah menimpa berkas yang sudah ada.
- Dengan `--json` atau CSV di keluaran standar, baris dari `-v` dikirim ke keluaran error.
- `--did` memerlukan `--ids`, dan `--groups` memerlukan `--address`.

## Kode keluar

| Kode | Arti |
|---|---|
| 0 | semuanya berhasil |
| 1 | perintah atau opsi salah, atau berkas untuk `log` sudah ada |
| 2 | port atau koneksi tidak bisa dibuka |
| 3 | adaptor atau unit kontrol tidak menjawab, atau pemindaian tidak bisa menanyai semua unit |
| 4 | mobil tidak menjawab pertanyaan ini |
| 5 | `log` berakhir karena koneksi terputus, atau laporan tidak bisa ditulis |

## Opsi aplikasi

Aplikasinya sendiri juga punya opsi. `caruspex --help` mendaftarnya.

| Opsi | Fungsinya |
|---|---|
| `--demo` | sambung ke mobil demo |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | sambung saat mulai |
| `--replay <file.jsonl>` | putar ulang sebuah rekaman |
| `--report <file>` | tulis laporan setelah tersambung, lalu keluar |
| `--page <name>` | buka halaman ini, misalnya `faults` atau `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | hanya untuk kali ini |
| `--shot <file.png>`, `--size <WxH>` | simpan gambar jendela, lalu keluar |
