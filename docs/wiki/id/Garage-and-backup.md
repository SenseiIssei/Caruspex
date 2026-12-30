<!-- en: b21ffc04 -->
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
| Kalibrasi | kurva kendaraan ini dan data pengukuran yang dikumpulkan untuknya |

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

## Kalibrasi

Beberapa sensor mengukur sesuatu yang berhubungan dengan nilai yang ingin kamu lihat, dan sebuah kurva mengubah yang satu menjadi yang lain: posisi pelampung sensor bahan bakar menjadi bahan bakar di tangki, tegangan aki menjadi muatan yang tersisa, atau tegangan sensor suhu menjadi suhu. `INTERP(expr:'name')` dalam sebuah persamaan membaca kurva seperti itu dari tabel bernama milik kendaraan, yang titik-titiknya jika tidak harus diketik manual ke `garage.json`.

Tab **Kalibrasi** sebuah kendaraan mengumpulkan data pengukuran yang darinya kurva seperti itu dapat ditentukan. Setiap kendaraan dapat memiliki beberapa kurva, disimpan di `calibration/<car>/<curve>/` di samping `garage.json`.

- **Kurva.** Tambahkan kurva dari prasetel (level bahan bakar, muatan aki, suhu atau tekanan, sensor sendiri) dan ubah pengaturannya: nama tabel, sensor sumbu x beserta permintaan, paket, dan header-nya, satuan keluaran, apakah kurva menaik atau menurun, rentang tepercaya opsional untuk sensor dengan zona mati, sensor aliran opsional yang nilainya dijumlahkan terhadap waktu (laju bahan bakar atau arus aki), kapasitas opsional seperti kapasitas tangki, dan mode perekaman yang digunakan kurva. Prasetel level bahan bakar mengambil sumber level bahan bakar dan kapasitas tangki kendaraan. Mengubah sensor kurva yang sudah memiliki data pengukuran ditolak, agar data dari sensor yang berbeda tidak tercampur; buat kurva lain sebagai gantinya.
- **Pengumpulan data.** Pengumpulan saat berkendara dan penyimpanan nilai mentah mati sampai kamu menyalakannya untuk sebuah kurva. Baris status memberi tahu apakah data sedang dikumpulkan, dan tab menunjukkan berapa banyak dari penyimpanan 8 MiB kendaraan yang terpakai. Saat penyimpanan penuh, pengumpulan dijeda dan tab menawarkan untuk menghapus data pengukuran salah satu kurva.
- **Perekaman manual.** Langkah terukur terpandu: mulai sesi, tunggu sampai nilai stabil, ambil nilai awal, tambahkan jumlah yang diukur seperti liter di pompa, dan rekam nilai stabil berikutnya, sebanyak yang diperlukan. Titik referensi: tunggu sampai nilai stabil dan masukkan nilai sebenarnya yang diketahui. Keduanya berfungsi saat pengumpulan saat berkendara mati. Keduanya memerlukan kendaraan yang dipilih dalam keadaan terhubung.
- **Data yang dikumpulkan.** Data pengukuran dicantumkan menurut jenisnya: perjalanan, berhenti yang stabil, langkah terukur, dan titik referensi. Masing-masing dapat dikecualikan, disertakan lagi, atau dihapus. Data satu kurva dapat diekspor sebagai JSON atau JSONL, yang cukup untuk menentukan kurva sendiri dan memasukkannya sebagai tabel.
- **Menghitung kurva.** Kartu **Hitung dan gunakan kurva** menampilkan tabel yang digunakan dan usulan yang dihitung sebagai gambar kurva, dan untuk kurva yang masukan dan keluarannya bersatuan sama juga gambar penyimpangan (nilai koreksi dikurangi nilai sensor). Sumbu y-nya dari -35 % sampai +10 %, dan nilai di bawah 0 berarti jarum menunjukkan lebih tinggi dari nilai koreksi. Bagian rentang yang tidak punya data digambar putus-putus. Kartu menampilkan keandalan usulan sebagai angka dari 100 (baik, sedang, atau sementara), seberapa banyak rentang yang punya data, dan kapasitas perkiraan jika ada. Pilih metode perhitungan dari metode yang didukung data yang dikumpulkan, atau biarkan otomatis, lalu tekan **Hitung sekarang**. **Hitung kurva di akhir setiap perjalanan** mati sampai kamu menyalakannya; setelah itu akhir setiap perjalanan menghitung usulan baru di latar belakang. Usulan tidak pernah mengubah tabel yang digunakan dengan sendirinya.
- **Menggunakan kurva.** **Gunakan kurva ini** bertanya sekali, memberi tahu bahwa fitur ini eksperimental, dan menulis usulan ke tabel kurva di Garasi. Tabel yang ada sebelumnya, misalnya yang dimasukkan dengan tangan, disimpan sebagai salinan. **Buang** membuang usulan dan membiarkan tabel yang digunakan seperti semula. **Kembali ke tabel sebelumnya** mengembalikan salinan yang disimpan, atau **Kembali ke nilai sensor mentah** menghapus tabel jika sebelumnya tidak ada. Jika tabel diedit dengan tangan setelah kurva diterapkan, konfirmasi diminta sebelum menggunakan usulan lain, kembali ke tabel sebelumnya, atau menghapus kurva; jika Anda melanjutkan, tabel yang diedit disimpan di Garasi dengan nama seperti `fuel_level_saved_1`. Menghapus kurva yang sedang digunakan mengembalikan tabel sebelum kurva diterapkan. Jika penyimpanan gagal, tidak ada yang berubah.
- **Level bahan bakar 012F.** Selama kurva bahan bakar digunakan, level bahan bakar 012F dibaca dari sensor kurva itu dan dilewatkan melalui tabel yang digunakan, sehingga 012F menunjukkan bagian dari tangki penuh. Sensornya adalah yang disimpan di kurva, misalnya nilai pabrikan, atau 012F itu sendiri. Nilai yang disimpan untuk mobil tidak diubah. **Gunakan kurva ini** ditolak, dan tidak ada yang ditulis, jika suatu nilai digunakan sebagai nilai standar untuk level bahan bakar dan membaca nilai yang berbeda dari sensor kurva; pesan menyebutkan nilai itu. Jika nilai seperti itu diatur kemudian, saat kurva digunakan, 012F menunjukkan nilai itu alih-alih kurva, dan kartu **Hitung dan gunakan kurva** mengatakan bahwa kurva bahan bakar yang digunakan tidak dipakai untuk 012F dan mengapa. Kartu juga mengatakan itu jika sensor kurva tidak dapat dibaca sebagai sumber 012F, dimatikan untuk mobil ini atau tidak dibaca, jika tabel kurva tidak ada lagi di Garasi, atau jika kurva bahan bakar lain yang digunakan adalah yang diikuti 012F. **Kembali ke tabel sebelumnya** (atau **Kembali ke nilai sensor mentah**) mengembalikan salinan yang disimpan, atau menghapus tabel jika sebelumnya tidak ada, dan berhenti menggunakan kurva untuk 012F. 012F kemudian dibaca lagi seperti sebelumnya: dari nilai yang digunakan sebagai nilai standarnya, dari sumber level bahan bakar yang ditemukan untuk mobil, atau dari 012F mobil itu sendiri. Kurva yang bukan kurva bahan bakar, seperti kurva baterai, tidak mengubah 012F.
- **Perhitungan tanpa aplikasi.** Alat baris perintah dapat mencocokkan kurva dari berkas yang diekspor tanpa aplikasi: `caruspex_cli calibrate export.json`. Alat ini menampilkan tabel hasil dan skor kualitas dari 100. `--method` memilih metode, `--trusted-min` dan `--trusted-max` mengganti rentang tepercaya, `--json` menampilkan hasil sebagai JSON, `--chart file.svg` menulis gambar kurva dan penyimpangan, dan `--animate file.html` menulis animasi perubahan kurva saat data pengukuran bertambah. `--reference curve.json` menampilkan kurva yang diketahui di atas gambar, hanya pada bingkai terakhir animasi kecuali `--reference-all-frames` diberikan.

Saat berkendara, pengumpul mencatat nilai sensor sebelum kurva apa pun diterapkan, menyimpan segmen pendek berkendara saat bergerak dan, secara terpisah, berhenti saat nilai sudah stabil. Data pengukuran yang disimpan tidak memuat tanggal, posisi, atau VIN. Koneksi demo dan pemutaran ulang tidak pernah membaca atau menulis data kalibrasi sebuah kendaraan. **Hapus semua data** juga menghapus data kalibrasi.

Pengumpulan berjalan di latar belakang aplikasi setiap kali mobil terhubung, terlepas dari halaman mana yang dibuka. Di Android, Caruspex juga menjalankan layanan latar depan dengan notifikasi senyap yang terus tampil saat pengumpulan aktif, sehingga pengumpulan tetap berlanjut saat Anda berpindah aplikasi atau mematikan layar; layanan berhenti saat koneksi diputus atau pengumpulan dimatikan. Android 13 dan yang lebih baru meminta izin notifikasi sekali agar notifikasi tersebut dapat ditampilkan. Komputer perjalanan yang dimulai menjaga layanan tetap berjalan dengan cara yang sama, dan layanan tetap berjalan selama pengumpulan atau komputer perjalanan membutuhkannya. Pengaturan **Tetap berjalan di latar belakang** mengendalikan layanan dan aktif secara bawaan.
