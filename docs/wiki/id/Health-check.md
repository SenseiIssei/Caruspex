<!-- en: e7c0706c -->
# Pemeriksaan kesehatan

Satu tombol, pengukuran singkat, dan skor dari 0 sampai 100. Setiap poin yang hilang dijelaskan.

<img src="../screenshot-health.png" alt="Hasil pemeriksaan kesehatan" width="800">

## Caranya

1. Sambungkan dan hidupkan mesin. Mesin yang sudah panas memberikan hasil terbaik.
2. Buka **Pemeriksaan kesehatan**, pilih 15, 30, atau 90 detik, lalu mulai.
3. Baca temuannya dari atas ke bawah: yang paling parah muncul dulu.

## Apa yang diperiksa

Kode kesalahan dan lampu mesin, kesiapan, campuran bahan bakar, sensor oksigen, misfire, pendinginan dan suhu lainnya, suplai
12 V, uji komponen milik mobil (mode 06), dan seberapa jauh mobil sudah berjalan sejak memorinya dihapus atau dengan
lampu menyala. Truk punya pemeriksaan sendiri.

Apa yang tidak dijawab mobil didaftar terpisah. Hasilnya tidak pernah mengaku tahu lebih banyak daripada yang disampaikan mobil.

## Cara skor dihitung

Skor mulai dari 100. Setiap pemberitahuan mengurangi 3 poin, setiap peringatan 12, setiap temuan serius 30. Kalau ada peringatan, skor tidak pernah
di atas 84, kalau ada temuan serius tidak pernah di atas 49, sehingga satu masalah besar tidak bisa bersembunyi di balik banyak hasil bagus. Kalau mobil
tidak menjawab satu pun pemeriksaan, tidak ada skor.

## Pemeriksaan satu per satu

Dua halaman dalam mode profesional menampilkan rinciannya:

- **Pemeriksaan dan emisi**: monitor kesiapan sejak penghapusan dan pada perjalanan ini, cara menyelesaikan yang masih terbuka, dan
  freeze frame. Uji kelayakan jalan mengharuskan monitornya lengkap.
- **Pemantauan komponen**: hasil tes milik mobil sendiri beserta nilai terukur dan batasnya, bukan hanya lulus atau
  gagal. Hasilnya disimpan di [garasi](Garage-and-backup.md), dan mulai hasil ketiga Caruspex menunjukkan apakah suatu nilai
  menuju batasnya.

**Pemeriksaan dan emisi** juga punya kolom untuk perintah adaptor yang diketik, seperti `ATI` atau `0100`. Hanya perintah yang membaca atau menyiapkan
adaptor yang diizinkan.
