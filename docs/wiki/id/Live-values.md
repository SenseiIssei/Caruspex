<!-- en: e05103cc -->
# Nilai langsung

## Halamannya

**Nilai langsung** (mode profesional) menampilkan apa yang diukur sensor saat ini. Caruspex menanyakan ke mobil nilai apa saja yang dimilikinya, jadi kamu hanya
melihat apa yang disediakan mobilmu.

<img src="../screenshot-live.png" alt="Nilai langsung dengan grafik" width="800">

- Centang nilai untuk menggambarnya dalam satu grafik, cari atau saring sisanya.
- Setiap nilai punya minimum, rata-rata, dan maksimum.
- **Batas peringatanmu sendiri**: saat sebuah nilai melewatinya, sebuah pesan muncul di setiap halaman, dengan bunyi kalau kamu mau.
- **Simpan menit-menit terakhir** menyimpan hingga sepuluh menit setelah kejadian, bahkan ketika tidak ada perekaman yang berjalan.
- **Simpan rekaman** menyimpan nilainya, **Simpan daftar nilai** menyimpan nilai mana saja yang disediakan mobil.
- Lebih sedikit nilai sekaligus berarti nilai lebih cepat. Mobil dengan K-line memang lambat dari sananya.

## Semua nilai

**Semua nilai** menampilkan semua yang diberikan mobilmu, dengan nama, angka, dan satuan, dalam layar penuh. Tombolnya ada di halaman awal, juga di mode pemula. Kamu tidak perlu memilih apa pun dulu.

- Hanya nilai yang ada di layar yang ditanyakan. Saat kamu menggulir, permintaannya ikut berpindah.
- Nilai yang tiga kali berturut-turut tidak diberikan mobil akan menghilang. Baris terakhir menyebutkan berapa yang tersembunyi, dan **Tanyakan lagi** memunculkannya kembali.

Sebagian mobil lama mengatakan tidak punya nilai apa pun, tetapi tetap mengirim beberapa. Caruspex lalu menanyakan sendiri nilai-nilai yang umum. Cara ini belum dicoba di mobil asli.

## Nilai pabrikan

Selain nilai standar, ada paket untuk merek dan model tertentu, misalnya suhu oli, tekanan ban, atau sel
baterai. Sebagian besar berasal dari proyek bebas OBDb dan ditawarkan dengan sendirinya saat mobilmu dikenali.

Sebagian mesin memberikan beberapa nilai hanya dalam *sesi diagnostik diperluas* (extended diagnostic session). Dalam mode profesional Caruspex membukanya hanya untuk membacanya,
menandai nilai itu dengan **Sesi 03**, dan kembali lagi setelahnya. Ini bisa dimatikan di pengaturan.

Kamu juga bisa memuat daftar dalam format CSV aplikasi Torque. Caruspex hanya mengirim baris yang **membaca**, dan hanya ke
alamat diagnostik yang lazim. Baris lain dilewati dan ia menyebutkan alasannya.

Daftar seperti itu bisa memuat rumus dengan syarat, teks, jumlah, dan rata-rata, lihat [Equations](../equations.md)
(bahasa Inggris). Tabel titik meluruskan sensor yang pembacaannya tidak rata, misalnya yang ada di tangki bahan bakar. Untuk nilai yang menjumlahkan atau menghaluskan seiring waktu, kamu memilih apakah nilai itu berlanjut dari
sana pada pengukuran berikutnya untuk mobil ini.

Tombol di samping nilai seperti itu mengaturnya untuk mobil ini: nonaktifkan sepenuhnya, baca di setiap pengukuran, atau
gunakan sebagai nilai standar. Jika mobilmu tidak memberikan level bahan bakar dengan cara biasa, nilaimu sendiri
mengisi ubin, papan, dan komputer perjalanan. Nilai yang dihitung dari nilai lain membaca nilai-nilai itu dengan
sendirinya.

Rumus juga bisa memakai apa yang diketahui garasi tentang mobil, misalnya `car{TankCapacity}` untuk ukuran tangki. Semua nama
ada di [Rumus](../equations.md).

## Kalau sensor membaca salah

Meteran bahan bakar di sebagian mobil menunjukkan setengah penuh padahal tidak. Kalau kamu tahu pembacaan mana yang sesuai dengan jumlah berapa, sebuah tabel
titik bisa membetulkannya. Caruspex bisa mengumpulkan titik-titik seperti itu selagi kamu berkendara dan mengisi bahan bakar. Ini mati sampai kamu menyalakannya untuk
mobil itu, di bawah [Kalibrasi](Garage-and-backup.md#calibration) di garasi.

## Papan

Instrumen buatanmu sendiri, sampai enam papan per mobil. Tiap nilai bisa berupa angka, meter bulat, batang, atau garis riwayatnya.
Hanya apa yang ada di layar yang diminta dari mobil.

## Mode berkendara

Angka besar untuk dilirik sekilas. Ia bisa memantau kesalahan baru setiap 30 detik dan membacakan peringatan dengan suara
perangkat. Tampilan kaca depan mencerminkan gambarnya, untuk ponsel yang diletakkan di dasbor pada malam hari.

> Siapkan saat parkir. Penumpang boleh mengoperasikannya, pengemudi jangan pernah.

## Halaman pengukuran lainnya

| Halaman | Fungsinya |
|---|---|
| Komputer perjalanan | jarak, konsumsi, biaya, dan gaya mengemudi; perjalanannya disimpan di garasi. Bahan bakar dan ukuran mesin disimpan untuk tiap mobil |
| Tenaga | waktu untuk 0 sampai 100 km/h, 80 sampai 120 km/h, 0 sampai 60 mph, seperempat mil, dan pengereman, hanya di jalan tertutup |
| Bandingkan perjalanan | menampilkan satu perjalanan tersimpan dengan nilai terendah dan tertingginya, atau menumpuk dua perjalanan, misalnya sebelum dan sesudah perbaikan. Dalam satu perjalanan kamu bisa memberi nama pada suatu momen dengan **Tandai titik**, melompat kembali ke sana, dan menyimpan nilai di sekitarnya sebagai berkas |
| Statistik | minimum, rata-rata, dan maksimum dari pengukuran yang sedang berjalan |

Konsumsi yang tidak dilaporkan mobil sendiri dihitung dari massa udara dan hanya perkiraan.
