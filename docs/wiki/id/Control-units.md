<!-- en: 8d2e8137 -->
# Unit kontrol

Sebuah mobil punya banyak komputer kecil. Pembaca sederhana hanya bertanya ke mesin. Halaman **Semua unit kontrol** (mode profesional) bertanya ke setiap
unit yang bisa dijangkau: ABS, airbag, panel instrumen, AC, dan lainnya.

<img src="../screenshot-ecus.png" alt="Daftar unit kontrol beserta kesalahannya" width="800">

## Pemindaian

1. Sambungkan dengan kontak menyala dan buka **Semua unit kontrol**.
2. Mulai pemindaian. Ia hanya membaca.
3. Tiap unit menampilkan nama, nomor komponen, versi perangkat lunak, dan kesalahannya beserta jenis kegagalannya, misalnya korsleting.

Caruspex mengambil daftar alamat dari merek yang terdeteksi. Kamu juga bisa mencari di semua alamat yang lazim, yang butuh waktu lebih lama. Setiap
pemindaian lengkap disimpan di [garasi](Garage-and-backup.md) dan dibandingkan dengan yang sebelumnya.

## Perlu diketahui

- **Unit yang tidak menjawab** mungkin memang tidak terpasang, atau sedang tidur. Beberapa unit diam sekitar lima detik setelah
  ada pertanyaan ke semua unit. Kalau ada unit yang seharusnya ada tetapi tidak muncul, Caruspex menunggu lalu bertanya sekali lagi kepadanya.
- **Waktu jawab dan diam**: jika sebuah unit baru menjawab setelah ditanya lagi, rinciannya dapat menunjukkan berapa lama unit itu
  diam dan seberapa cepat ia menjawab, termasuk waktu yang dibutuhkan adaptor. Diam seperti ini bukan kesalahan.
- **Unit yang menolak** ditampilkan sebagai "tidak bisa dibaca", tidak pernah sebagai "tidak ada kesalahan". Hasilnya menyebutkan unit mana saja yang tidak bisa dibaca.
- **Kalau sambungan terputus** saat pemindaian, unit-unit setelahnya ditampilkan sebagai "tidak ditanya", bukan "tidak terpasang".
- **Pada mobil tanpa CAN**, ELM327 sering kali hanya bisa mencapai mesin. Kesalahan mesin, nilai langsung, dan status kesiapan tetap berfungsi di sana.
- **Alarm**: beberapa mobil bisa membunyikan alarmnya saat unit tertentu ditanya. Caruspex melewati unit itu dan memberitahukannya.
  Unit itu hanya ditanya saat kamu menekan **Tetap tanyakan**.
- **Jaringan tambahan**: dengan adaptor OBDLink yang sesuai, unit bodi Ford (MS-CAN) dan General Motors (SW-CAN) juga bisa
  ditanya.
- **Penghapusan** berlaku per unit dan hanya untuk unit yang ditemukan pemindaian terakhir. Caruspex bertanya dulu.

## Cara mana menjangkau apa

| Mobil | Cara |
|---|---|
| kebanyakan mobil mulai sekitar 2008 | ELM327 atau OBDLink lewat CAN (UDS) |
| VW, Audi, Seat, Skoda, sekitar 2004 sampai 2012 | VW TP 2.0 lewat adaptor atau antarmuka CAN |
| VW, Audi, Seat, Skoda, sekitar 1990 sampai 2004 | OBDLink, kabel KKL, lihat [Mobil VW dan BMW lama](Older-VW-and-BMW-cars.md) |
| BMW dan Mini mulai seri F | kabel ENET atau ELM327 |
| mobil dengan DoIP, mulai sekitar 2016 | kabel jaringan; daftar alamatnya masih pendek |
| truk dan bus | SAE J1939 |

{{units}} unit kontrol dalam {{unit-families}} keluarga merek dikenal berdasarkan nama dan alamat. Sebagian mobil yang lebih baru tidak membiarkan siapa pun selain
alat milik pabrikan melewati gateway-nya. Caruspex tidak mencoba mengakalinya.
