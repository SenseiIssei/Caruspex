# Langkah pertama

## 1. Coba mobil demo

Kamu tidak perlu mobil untuk melihat-lihat. Di halaman **Sambungkan** pilih **Mobil demo**: mobil ini berjalan, memanas, punya beberapa kesalahan tersimpan, dan menjawab seperti ELM327 sungguhan. Semua halaman bisa dipakai dengannya.

## 2. Pilih bahasa dan mode

Caruspex mengikuti bahasa sistemmu. Di **Pengaturan** kamu bisa memilih salah satu dari 18 bahasa serta tampilan terang atau gelap; keduanya berubah saat dijalankan berikutnya.

**Mode pemula** menampilkan halaman sehari-hari. **Mode profesional** menambahkan alat bengkel: halaman KKL, adaptasi, perintah mentah adaptor, dan alamat unit kontrol.

## 3. Sambungkan mobilmu

1. Temukan soket diagnosis: [asisten koneksi](connect.md) menunjukkan letaknya di mobilmu.
2. Colokkan adaptor dan nyalakan kontak. Mesin boleh hidup, tapi tidak harus.
3. Di halaman **Sambungkan** pilih jenis koneksi, atau biarkan Caruspex mencari semua port sendiri.

Saat pertama kali dijalankan, asisten koneksi terbuka sendiri. Setiap langkah bisa dilewati, dan asisten bisa dibuka lagi dari pengaturan dan halaman Sambungkan.

![Halaman Sambungkan](screenshot-connect.png)

## 4. Lihat mobilnya dulu

Setelah tersambung, Caruspex membaca VIN dan memberi tahu mobil apa itu. Tempat yang bagus untuk memulai:

- **Pemeriksaan kesehatan**: satu tombol, setengah menit, skor dari 0 sampai 100 dengan penjelasan untuk setiap poin yang hilang.
- **Apa yang harus saya lakukan sekarang?**: semua yang ditemukan, dipilah ke dalam tiga tingkat.
- [Memori kesalahan](faults.md) dan [nilai langsung](live.md).

![Pemeriksaan kesehatan](screenshot-health.png)

## 5. Garasi dan laporan

Setiap mobil dikenali dari VIN-nya dan mendapat entri sendiri di garasi, dengan riwayat pemeriksaan dan catatan odometernya. Laporan inspeksi bisa disimpan sebagai PDF untuk bengkel.

Garasi juga menyimpan pemindaian semua unit kontrol dan menunjukkan apa yang berubah di antara dua pemindaian: kode kerusakan baru dan yang hilang, perangkat lunak lain, unit lain. Berguna sebelum dan sesudah ke bengkel.

Garasi juga menyimpan hasil uji komponen (mode 06), yaitu uji mandiri katalis, sensor oksigen, dan lainnya. Mulai hasil ketiga terlihat apakah suatu nilai menuju batasnya, jauh sebelum lampu peringatan menyala.
