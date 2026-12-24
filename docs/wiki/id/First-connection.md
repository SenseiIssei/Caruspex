<!-- en: 03184d66 -->
# Koneksi pertama

Kamu memerlukan mobil, sebuah [adaptor](Choosing-an-adapter.md), dan sekitar lima menit. Tidak ada mobil? Pakai
[mobil demo](Demo-car.md).

## Langkah demi langkah

1. **Temukan soketnya.** Letaknya dalam jangkauan pengemudi, biasanya di bawah dasbor dekat kolom setir. Asisten
   penyiapan menampilkan gambar; untuk {{sockets}} generasi model ia tahu letak persisnya.
2. **Colokkan adaptornya.**
3. **Nyalakan kontak.** Mesin boleh hidup, tapi tidak harus.
4. Di Caruspex buka **Hubungkan** dan tekan **Cari adaptor**. Caruspex mendaftar apa yang ditemukannya di USB dan Bluetooth.
5. **Klik adaptormu.** Caruspex mencoba protokol mobil satu per satu.

<img src="../screenshot-connect.png" alt="Halaman Hubungkan" width="700">

Saat pertama kali dijalankan, sebuah asisten memandu kamu melalui langkah yang sama. Setiap langkah bisa dilewati, dan asisten bisa
dibuka lagi dari pengaturan dan dari halaman Hubungkan.

## Menurut jenis adaptor

| Adaptor | Yang perlu dilakukan |
|---|---|
| USB | Colokkan ke komputer; biarkan port pada otomatis. |
| Bluetooth LE | Cari dan pilih. Tanpa pairing, kecuali OBDLink CX: ia hanya menerima perangkat baru dalam lima menit pertama setelah dicolokkan. |
| Bluetooth klasik | Di komputer, pasangkan dulu di pengaturan sistem, PIN biasanya `1234` atau `0000`. |
| Wi-Fi | Sambungkan dulu ke jaringan adaptor. Kebanyakan memakai alamat `192.168.0.10` dan port `35000`, yang sudah terisi. |
| ENET atau DoIP | Pasang kabelnya, tunggu sampai satu menit untuk alamat otomatis, pilih **Kabel jaringan** dan biarkan kolomnya kosong. |
| Antarmuka CAN | Pilih **Antarmuka CAN**, pilih perangkatnya dan 500 kbit/s. |
| Kabel KKL | Punya halaman sendiri dalam mode profesional, lihat [Mobil VW dan BMW lama](Older-VW-and-BMW-cars.md). |

## Apa yang terjadi setelah tersambung

Caruspex membaca VIN dan memberi tahu mobil apa itu. Kalau beberapa model cocok, ia bertanya. Mobilnya mendapat entri di
[garasi](Garage-and-backup.md), dan Caruspex mengingat adaptor, port, dan protokolnya, sehingga lain kali lebih cepat.

Lalu tekan **Baca semua** di halaman awal. Ia membaca mobil, kesalahannya, dan setiap unit kontrol secara berurutan. Ia hanya
membaca dan tidak mengubah apa pun. Di akhir kamu bisa membuat laporan uji, yang tidak menyertakan VIN dan nomor polisi.

## Langkah berikutnya yang bagus

- [Kesalahan dan apa yang harus dilakukan](Faults-and-what-to-do.md)
- [Pemeriksaan kesehatan](Health-check.md)
- [Mengenal aplikasinya](Finding-your-way-around.md)

## Kalau tidak bisa tersambung

Caruspex menampilkan daftar periksa singkat berisi apa yang sudah diketahuinya. Penyebab paling umum adalah kontak yang mati,
driver USB yang belum terpasang, dan program lain yang sedang memakai adaptor. Selengkapnya di [Pemecahan masalah](Troubleshooting.md).
