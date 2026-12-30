<!-- en: 3b5147e8 -->
# Koneksi pertama

Kamu memerlukan mobil, sebuah [adaptor](Choosing-an-adapter.md), dan sekitar lima menit. Tidak ada mobil? Pakai
[mobil demo](Demo-car.md).

## Langkah demi langkah

1. **Temukan soketnya.** Letaknya dalam jangkauan pengemudi, biasanya di bawah dasbor dekat kolom setir. Asisten
   penyiapan menampilkan gambar; untuk {{sockets}} generasi model ia tahu letak persisnya. Gambarnya selalu menampilkan mobil dengan setir di
   kiri. Kalau setir mobilmu di kanan, cari di sisi itu.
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
| Bluetooth LE | Cari dan pilih. Tanpa pairing, dengan dua pengecualian: OBDLink CX hanya menerima perangkat baru dalam lima menit pertama setelah dicolokkan, dan [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) meminta enam angka. |
| Bluetooth klasik | Di komputer, pasangkan dulu di pengaturan sistem, PIN biasanya `1234` atau `0000`. Di iPhone ini hanya bisa dengan OBDLink MX+, lihat [Ponsel dan tablet](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Sambungkan dulu ke jaringan adaptor. Kebanyakan memakai alamat `192.168.0.10` dan port `35000`, yang sudah terisi. Biarkan seperti itu, maka Caruspex juga mencoba alamat lain yang dikenal di jaringan ini. |
| ENET atau DoIP | Pasang kabelnya, tunggu sampai satu menit untuk alamat otomatis, pilih **Kabel jaringan** dan biarkan kolomnya kosong. |
| ENET dengan Wi-Fi sendiri | Sambungkan ke jaringannya. Di ponsel pilih **ENET lewat Wi-Fi**, di komputer **Kabel jaringan**. Di iPhone ketik alamat mobilnya. |
| Antarmuka CAN | Pilih **Antarmuka CAN**, pilih perangkatnya dan 500 kbit/s. [Beberapa stik](Adapters-and-systems.md#can-sticks-listen-first) mendengarkan dulu dan memakai bit rate mobil. |
| Antarmuka CAN dengan Wi-Fi | Sambungkan ke jaringannya, pilih **Antarmuka CAN lewat Wi-Fi**, dan periksa alamatnya. Kebanyakan memakai `192.168.4.1:23`. |
| Kabel KKL | Punya halaman sendiri dalam mode profesional, lihat [Mobil VW dan BMW lama](Older-VW-and-BMW-cars.md). |

Kalau Caruspex tidak mengenali nama sebuah perangkat Bluetooth, ia bertanya apakah ini adaptor OBD-mu. Jawab ya hanya kalau itu memang yang terpasang di soket. Lampu dan printer di sekitar juga bisa muncul di daftar.

## Apa yang terjadi setelah tersambung

Caruspex membaca VIN dan memberi tahu mobil apa itu. Kalau beberapa model cocok, ia bertanya. Mobilnya mendapat entri di
[garasi](Garage-and-backup.md), juga [tanpa VIN](Garage-and-backup.md#cars-without-a-vin), dan Caruspex mengingat adaptor, port, dan protokolnya, sehingga lain kali lebih cepat.

Lalu tekan **Baca semua** di halaman awal. Ia membaca mobil, kesalahannya, dan setiap unit kontrol secara berurutan. Ia hanya membaca dan tidak mengubah apa pun. Kalau sebuah langkah tidak mendapat jawaban, setelah beberapa saat ia lanjut ke langkah berikutnya. Di akhir kamu bisa membuat laporan uji, yang tidak menyertakan VIN dan nomor polisi.

## Langkah berikutnya yang bagus

- [Kesalahan dan apa yang harus dilakukan](Faults-and-what-to-do.md)
- [Pemeriksaan kesehatan](Health-check.md)
- [Mengenal aplikasinya](Finding-your-way-around.md)

## Kalau tidak bisa tersambung

Caruspex menampilkan daftar periksa singkat berisi apa yang sudah diketahuinya. Penyebab paling umum adalah kontak yang mati,
driver USB yang belum terpasang, dan program lain yang sedang memakai adaptor. Selengkapnya di [Pemecahan masalah](Troubleshooting.md).
