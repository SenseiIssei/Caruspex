<!-- en: 1b4bbed6 -->
# Privasi

Caruspex bekerja di perangkatmu. Tidak ada akun, tidak ada cloud, dan tidak ada pelacakan.

## Apa yang disimpan di perangkatmu

| Apa | Kapan |
|---|---|
| Pengaturan | selalu |
| Garasi: VIN, pemeriksaan, odometer, pemindaian, perjalanan, catatanmu | setelah menyambungkan mobil |
| Data kalibrasi: pembacaan sensor yang kamu pilih, tanpa tanggal, tempat, dan VIN | hanya jika kamu menyalakannya untuk sebuah mobil |
| Rekaman, berkas CSV, laporan | hanya saat kamu menyimpannya |
| Berkas log | hanya kalau kamu menyalakannya |
| Laporan crash dan laporan masalah | hanya setelah crash atau saat kamu membuatnya |

**Buka lokasi penyimpanan** di pengaturan menampilkan foldernya, **Hapus semua data** mengosongkannya.

## Apa yang dikirim lewat internet

- **Pemeriksaan pembaruan**, hanya setelah kamu menjawab ya. Ia menanyakan versi terbaru ke GitHub. Seperti pada situs web mana pun, GitHub melihat
  alamat IP-mu. Tidak ada apa pun tentang dirimu atau mobilmu yang dikirim.
- Mulai versi 0.42 ada satu permintaan lagi, dan hanya jika kamu memilih negara untuk harga bahan bakar di komputer perjalanan. Caruspex lalu memuat, paling banyak sekali sehari, sebuah berkas kecil berisi harga rata-rata semua negara dari situs webnya yang berjalan di GitHub. Negara yang dipilih tidak dikirim. GitHub melihat alamat IP dan versi Caruspex.
- **Laporan masalah atau berkas pemeriksaan lengkap**, hanya saat kamu menekan **Kirim secara anonim** atau **Kirim berkas**. Isinya masuk ke serverku di Jerman dan dihapus di sana paling lambat setelah 30 hari, salinan untuk memperbaiki kesalahan paling lambat setelah 180 hari. Server melihat alamat IP-mu dan tidak menyimpannya.
- **Tidak ada yang lain dengan sendirinya.** Tombol seperti *Laporkan di GitHub* hanya membuka perambanmu.
- **Akhirnya apa penyebabnya?** tetap ada di perangkatmu. Kalau kamu menekan **Bagikan**, kamu melihat teksnya dulu. Lalu kamu mengirimnya secara anonim ke serverku, atau membuka GitHub atau program email; kedua cara itu tidak anonim. Tidak ada VIN di dalamnya.
- **[Program AI](AI-programs.md)**, hanya kalau kamu menyiapkannya: Caruspex menyerahkan jawabannya ke program itu, dan kebanyakan program meneruskannya ke pembuat AI. VIN di dalamnya dipersingkat.
- Adaptor dengan Wi-Fi dan kabel jaringan tetap berada di jaringan lokalmu.
- Mulai versi 0.42, versi iPhone dari TestFlight juga bertanya sebelum mencari pembaruan. Untuk TestFlight berlaku aturan Apple.

## Sebelum meneruskan sesuatu

| Berkas | Isinya |
|---|---|
| Laporan uji | tanpa VIN dan tanpa nomor polisi |
| Laporan masalah | VIN tanpa tujuh karakter terakhir, tanpa nomor seri, tanpa alamat, ditambah halaman dan tombol yang kamu pakai |
| Rekaman yang dibagikan | VIN tanpa digit terakhirnya, tanpa jam |
| Laporan diagnosis, cadangan garasi, berkas log | **VIN lengkap** |

Halaman privasi selengkapnya ada di [situs web](https://senseiissei.github.io/Caruspex/en/privacy.html).
