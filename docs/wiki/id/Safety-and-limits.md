<!-- en: b4c6cc36 -->
# Keselamatan dan batasan

Caruspex adalah proyek hobi gratis tanpa jaminan apa pun, seperti tertulis di [lisensi MIT](../../LICENSE). Kamu memakainya atas risiko sendiri.

## Aturan untukmu

- **Jangan pernah mengoperasikannya sambil menyetir.** Siapkan saat parkir. Penumpang boleh melihat nilainya.
- Lakukan apa pun yang membuat mobil melakukan sesuatu hanya saat mobil terparkir dan aman, dan hanya pada mobil yang boleh kamu kerjakan.
- Caruspex tidak menggantikan bengkel. Rem, airbag, dan kemudi harus ditangani orang yang terlatih.
- Jangan sentuh sistem tegangan tinggi mobil listrik.

## Apa yang bisa diubah Caruspex di mobil

Selain itu semuanya hanya membaca.

| Apa | Lokasi | Batas |
|---|---|---|
| Menghapus kode kesalahan | Memori kesalahan, unit kontrol, halaman K-line | bertanya dulu; satu unit kontrol hanya kalau pemindaian terakhir menemukannya |
| Tes output | Kabel KKL | bertanya dulu; hanya mesin, AC, dan sistem kelistrikan pusat; menggerakkan komponen nyata |
| Setelan dasar throttle | Kabel KKL | bertanya dulu; hanya mesin lewat KWP1281, hanya blok 060 dan 098 |

Alat baris perintah hanya bisa menghapus, dan melakukannya tanpa bertanya, karena perintah itu sendiri sudah merupakan keputusannya.

Perintah yang diketik manual dan daftar nilaimu sendiri hanya bisa membaca. Sebagian nilai memerlukan sesi diagnostik diperluas, yang
dibuka Caruspex hanya untuk membacanya, lihat [Nilai langsung](Live-values.md#values-of-the-maker).

## Apa yang tidak dilakukan versi ini

Versi ini tidak melakukan coding unit kontrol dan tidak menulis nilai adaptasi.

## Apa yang tidak pernah dilakukannya

- flashing unit kontrol atau menulis ke memorinya
- jarak tempuh, immobiliser, kunci, data airbag dan data kecelakaan, tachograph
- coding rem atau kemudi
- mematikan kontrol emisi
- mengakali akses terlindungi sebuah unit kontrol, mengumpulkan atau menebak kode akses

Ini tidak akan berubah, dan pull request yang menambahkannya akan ditutup. Sebagian besar di antaranya ilegal di banyak negara.

## Batasan hasilnya

- Kode kesalahan menyebut gejala, tidak selalu penyebabnya.
- Arti sebuah kode bisa berasal dari satu sumber saja, dan aplikasi akan menyatakannya.
- Sebagian besar mobil dan adaptor belum dipastikan di mobil asli, lihat [Mobil yang sudah diuji](Tested-cars.md).
- Menghapus bukan memperbaiki dan bisa membuat uji emisi gagal untuk sementara.
