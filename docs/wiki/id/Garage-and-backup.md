<!-- en: 3c0b36cc -->
# Garasi dan cadangan

Setiap mobil yang pernah dilihat Caruspex mendapat entri di **Garasi**, biasanya dikenali dari VIN-nya. Semuanya tetap ada di perangkatmu.

## Apa yang dimiliki sebuah mobil

| Tab | Isinya |
|---|---|
| Riwayat | setiap pemeriksaan beserta skor, kesalahan, dan odometer; peringatan kalau odometer turun |
| Servis | apa yang jatuh tempo kapan, menurut jarak atau waktu; **Untuk kalender** menyimpan tanggalnya sebagai berkas untuk ponsel atau komputermu |
| Perjalanan | perjalanan dari komputer perjalanan |
| Catatan bahan bakar | pengisian bahan bakar; dua pengisian penuh memberi konsumsi yang sebenarnya |
| Pemindaian | pemindaian terakhir semua unit kontrol dan apa yang berubah di antaranya |
| Uji komponen | seberapa dekat tes milik mobil dengan batasnya dari waktu ke waktu |
| Catatan | apa pun yang ingin kamu ingat, ukuran tangki bahan bakar, serta bahan bakar dan kapasitas mesin yang dipakai komputer perjalanan |

## Mobil tanpa VIN

Banyak mobil lama tidak melaporkan VIN. Caruspex mengenalinya dari hal lain, misalnya nomor seri unit kontrol mesin. Kalau tidak yakin, ia bertanya.

- **Tambah mobil tanpa VIN** membuat mobil seperti itu secara manual.
- **Adaptor ini tetap terpasang di kendaraan ini** mengikat adaptor pada satu mobil. Ini membantu kalau mobil sama sekali tidak melaporkan apa pun.
- Kalau mobilnya salah, **Bukan kendaraan ini: simpan sebagai mobil baru** membetulkannya.
- Pilih model di halaman awal. Teks kerusakan dan nilai tambahan lalu mengikuti model itu, juga di lain waktu.

## Cadangan

1. **Cadangkan garasi** menyimpan semuanya ke dalam satu berkas JSON.
2. **Muat cadangan** menambahkan mobil dari berkas seperti itu. Ia tidak menghapus apa pun, dan mobil yang ada di keduanya digabungkan. Untuk mobil yang sudah ada di garasi, ukuran tangki bahan bakar dan sumbernya, bahan bakar, serta kapasitas mesin dipulihkan dari cadangan. Jika ada yang berbeda, Caruspex menampilkan perubahan dan bertanya sebelum menggantinya. Membatalkan tidak memuat apa pun. Jika cadangan tidak memiliki nilai yang valid untuk salah satunya, mobil mempertahankan nilai saat ini dan Caruspex memberi tahu Anda.

Ini juga cara memindahkan garasimu ke komputer lain. Berkasnya memuat VIN lengkap dan catatanmu, jadi jangan mempostingnya
secara publik.

**Hapus** menghapus satu mobil beserta riwayatnya. Itu tidak bisa dibatalkan.

## Di mana berkasnya

**Buka lokasi penyimpanan** di pengaturan membuka foldernya. Garasi adalah satu berkas, `garage.json`. Kalau tidak bisa dibuka,
misalnya karena program cadangan sedang memakainya, Caruspex memberitahukannya dan mencoba lagi. Kalau rusak, berkas itu tidak ditimpa, dan tiga salinan terakhir disimpan.
