<!-- en: 9d8f9f58 -->
# Mobil VW dan BMW lama

Halaman-halaman ini untuk mobil yang lebih tua dari diagnosis CAN. Letaknya dalam mode profesional di bawah **Mobil lama (K-Line)** dan memakai
kabel dengan chip serial, bukan ELM327. Jalan di komputer, tidak di ponsel.

## VW, Audi, Seat, dan Skoda dengan kabel KKL

Kabel KKL (VAG 409.1) menjangkau semua unit kontrol mobil dari sekitar 1990 sampai 2004. Caruspex memakai KWP1281 dan KWP2000 dan
mencari tahu sendiri mana yang dipakai unit tersebut.

| Halaman | Fungsinya |
|---|---|
| Tes pertama di mobil | memeriksa kabel dan mobil langkah demi langkah, hanya membaca, tempat terbaik untuk mulai |
| Unit kontrol lewat KKL | pemindaian, kesalahan, blok pengukuran |
| Throttle body | setelan dasar throttle |
| Adaptasi dan tes output | membaca kanal adaptasi, menjalankan tes output |

### Menyiapkan kabel

1. Kalau bisa, pakai kabel dengan chip FTDI asli. Tiruan termurah kehilangan byte.
2. Di Windows, atur **latency timer** port ke 1 ms: Pengelola Perangkat, Port, kabelmu, Pengaturan Port, Tingkat Lanjut.
3. Colokkan langsung ke komputer, tanpa hub USB, dan tutup program diagnosis lain.
4. Uji tanpa mobil: `caruspex_cli kklcheck --port COM3`

### Apa yang dibatasi, dan mengapa

- **Setelan dasar** throttle: hanya lewat KWP1281, hanya untuk mesin, hanya blok 060 dan 098. Lewat KWP2000 dan
  TP 2.0 ditutup, karena tidak ada cara aman yang terdokumentasi. Tolong jangan memakainya lewat protokol itu pada versi sebelum 0.32.
- **Tes output**: hanya untuk mesin (01), AC (08), dan sistem kelistrikan pusat (09). Ia menggerakkan komponen nyata, jadi
  tetap ditutup untuk airbag, rem, kemudi, dan yang lainnya.
- **Kanal adaptasi** hanya dibaca. Nilai yang salah di kanal yang salah bisa melumpuhkan sebuah mobil.

Apa pun yang menggerakkan komponen bertanya dulu. Parkir mobilnya, mesin mati, jauhkan tangan dari ruang mesin.

## BMW seri E lewat K-line

Dengan **kabel K+DCAN** pada posisi K-line, halaman **BMW lewat K-Line** bertanya ke unit kontrol E36 sampai E90 hingga sekitar
Maret 2007 lewat DS2, KWP2000, dan BMW-FAST. Satu pemindaian memakan waktu sekitar setengah menit.

- Yang ditampilkan adalah unit beserta identifikasi dan kesalahannya. BMW tidak menerbitkan teks untuk kode-kode ini, jadi kebanyakan berupa angka saja.
- Penghapusan bisa dilakukan setelah ditanya dulu. Coding, adaptasi, dan tes output tidak ada di sini.
- Posisi D-CAN pada kabel tidak didukung.

> Bagian ini sejauh ini hanya diuji dengan mobil simulasi, belum dengan BMW asli. Sebuah [laporan](Reporting-a-problem.md) akan membantu.

Untuk BMW dan Mini mulai seri F, pakai kabel ENET atau ELM327, lihat [Unit kontrol](Control-units.md).

Selengkapnya tentang kabel: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
