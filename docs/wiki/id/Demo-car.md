<!-- en: 78ec6ef8 -->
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
