<!-- en: ad612b92 -->
# Garasi dan cadangan

Setiap mobil yang pernah dilihat Caruspex mendapat entri di **Garasi**, dikenali dari VIN-nya. Semuanya tetap ada di perangkatmu.

## Apa yang dimiliki sebuah mobil

| Tab | Isinya |
|---|---|
| Riwayat | setiap pemeriksaan beserta skor, kesalahan, dan odometer; peringatan kalau odometer turun |
| Servis | apa yang jatuh tempo kapan, menurut jarak atau waktu |
| Perjalanan | perjalanan dari komputer perjalanan |
| Catatan bahan bakar | pengisian bahan bakar; dua pengisian penuh memberi konsumsi yang sebenarnya |
| Pemindaian | pemindaian terakhir semua unit kontrol dan apa yang berubah di antaranya |
| Uji komponen | seberapa dekat tes milik mobil dengan batasnya dari waktu ke waktu |
| Catatan | apa pun yang ingin kamu ingat |

Mobil lama tanpa VIN di unit kontrolnya tidak bisa dikenali lagi.

## Cadangan

1. **Cadangkan garasi** menyimpan semuanya ke dalam satu berkas JSON.
2. **Muat cadangan** menambahkan mobil dari berkas seperti itu. Ia tidak menghapus apa pun.

Ini juga cara memindahkan garasimu ke komputer lain. Berkasnya memuat VIN lengkap dan catatanmu, jadi jangan mempostingnya
secara publik.

**Hapus** menghapus satu mobil beserta riwayatnya. Itu tidak bisa dibatalkan.

## Di mana berkasnya

**Buka lokasi penyimpanan** di pengaturan membuka foldernya. Garasi adalah satu berkas, `garage.json`. Kalau tidak bisa dibuka,
misalnya karena program cadangan sedang memakainya, Caruspex memberitahukannya dan mencoba lagi. Kalau rusak, berkas lamanya tetap disimpan.
