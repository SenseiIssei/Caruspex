<!-- en: 54cb7eb3 -->
# Protokol

Kamu tidak perlu halaman ini untuk memakai Caruspex: ia menemukan protokolnya sendiri. Ini untuk yang penasaran dan untuk kasus sulit.

| Protokol | Dipakai oleh | Cara Caruspex berkomunikasi dengannya |
|---|---|---|
| OBD-II lewat CAN (ISO 15765-4) | hampir semua mobil mulai 2008 | adaptor apa pun |
| ISO 9141-2, ISO 14230-4 (K-line) | banyak mobil Eropa dan Asia sebelum 2008 | ELM327, OBDLink |
| SAE J1850 PWM dan VPW | mobil Ford dan GM lama | ELM327, OBDLink |
| UDS (ISO 14229) | unit kontrol mobil modern | jalur CAN apa pun, ENET, DoIP |
| KWP1281 | grup VW, sekitar 1990 sampai 2004 | kabel KKL |
| KWP2000 (ISO 14230) | grup VW dan lainnya, sekitar 2000 sampai 2008 | kabel KKL |
| VW TP 2.0 | grup VW lewat CAN, sekitar 2004 sampai 2012 | ELM327, OBDLink, antarmuka CAN |
| DS2, BMW-FAST | BMW seri E | kabel K+DCAN pada posisi K-line |
| HSFZ | BMW dan Mini mulai seri F | kabel ENET |
| DoIP (ISO 13400) | banyak mobil mulai sekitar 2016 | kabel jaringan |
| SAE J1939 | truk dan bus | ELM327 dengan protokol ini, antarmuka CAN |

## Mengapa sebagian lambat

K-line mengirim sekitar 10.000 bit per detik, CAN 500.000. KWP1281 bahkan menunggu jawaban untuk setiap byte. Itu
dari mobilnya, bukan adaptornya.

## Mobil yang tidak boleh ditanya lewat CAN

Pada Toyota 4Runner tahun 2003 atau 2004, bahkan upaya lewat CAN bisa mengganggu kontrol stabilitas. Di aplikasi, pilih mobilnya di
halaman **Hubungkan** dulu, maka Caruspex melewati CAN. Di baris perintah selalu pakai `--no-can` untuk mobil itu.

Cara protokol-protokol ini dibangun dalam kode ada di [Arsitektur](Architecture.md).
