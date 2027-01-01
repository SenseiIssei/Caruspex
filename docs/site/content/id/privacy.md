# Privasi

Caruspex bekerja di komputermu. Tidak ada akun, tidak ada cloud, dan tidak ada pelacakan.

## Yang disimpan

Semuanya tetap di komputermu:

| Apa | Kapan | Di mana |
|---|---|---|
| Pengaturan | selalu | folder pengaturan sistemmu (tombol **Buka lokasi penyimpanan** di pengaturan menunjukkannya) |
| Garasi: VIN, mobil, pemeriksaan, catatan odometer, sepuluh pemindaian terakhir semua unit kontrol (nomor suku cadang, versi perangkat lunak, kode kerusakan), dua puluh hasil terakhir uji komponen (mode 06), koneksi terakhir yang berhasil, hal yang membedakan mobil tanpa VIN (nomor seri dan perangkat lunak unit kontrol), adaptor yang ditetapkan ke sebuah mobil | setelah menyambungkan mobil | di sebelah pengaturan, di folder data Caruspex |
| Yang ditulis Caruspex ke mobil (untuk saat ini hanya mobil demo): waktu, VIN, nomor suku cadang unit kontrol, nilai lama dan baru, kode kerusakan sebelum dan sesudah | hanya saat Anda menjalankan penulisan | folder `writes` di samping garasi |
| Rekaman dan file CSV | hanya kalau kamu memulainya | tempat kamu menyimpannya |
| Menit-menit terakhir nilai langsung, paling banyak sepuluh | selama kamu mengukur nilai langsung | hanya di memori, sampai mobil berikutnya tersambung atau Caruspex ditutup |
| File kalender dengan tanggal servis: nama mobil, servis beserta catatannya, tanpa VIN | hanya kalau kamu menyimpannya | tempat kamu menyimpannya |
| File log | hanya kalau kamu menyalakannya di pengaturan | jalur yang kamu pilih |
| Laporan crash | hanya kalau Caruspex crash | folder `crash-reports` di sebelah garasi |
| Laporan masalah | hanya kalau laporan harus menunggu internet, dan nomor laporan yang sudah dikirim | folder `problem-reports` di sebelah garasi |
| Nilai langsung milik sendiri | hanya kalau Anda mengimpor daftar | `custom_pids.csv`, `kept_values.json`, di sebelah pengaturan |
| Laporan uji KKL pertama | hanya saat Anda menyimpannya | folder `test-reports` di folder pengaturan; VIN dan nomor imobilizer dipendekkan kecuali Anda mencentang kotaknya |
| Data kalibrasi sebuah sensor | hanya jika Anda menambahkan kurva di garasi | folder `calibration` di samping `garage.json`, tanpa tanggal, posisi, atau VIN |

Kamu bisa menghapus file-file ini kapan saja. Di ponsel, cadangan sistem (Google, iCloud) bisa berisi salinannya.

## Yang dikirim

Pada setiap pemasangan, termasuk setelah memperbarui dari versi lama, Caruspex bertanya satu kali apakah perlu mencari pembaruan. Hanya setelah dijawab ya, Caruspex bertanya ke GitHub apakah ada versi yang lebih baru, saat mulai dan setiap enam jam selama berjalan. Tidak ada apa pun tentang kamu atau mobilmu yang ikut terkirim. Tanpa jawaban ya, tidak ada permintaan yang dikirim ke GitHub. Ini bisa kamu ubah kapan saja di pengaturan, di bagian **Jendela dan bahasa**. Selain itu Caruspex hanya terhubung ke internet saat kamu mengirim laporan masalah atau berkas pemeriksaan lengkap (lihat di bawah). Komunikasi dengan adaptor Wi-Fi, kabel ENET, atau mobil DoIP tetap berada di jaringan lokalmu.

Mulai versi 0.42 ada satu permintaan lagi, dan hanya jika kamu memilih negara untuk harga bahan bakar di komputer perjalanan. Caruspex lalu memuat, paling banyak sekali sehari, sebuah berkas kecil berisi harga rata-rata semua negara dari situs webnya yang berjalan di GitHub. Negara yang dipilih tidak dikirim. GitHub melihat alamat IP dan versi Caruspex.

Hanya build rilis yang diterbitkan di GitHub yang mencari pembaruan; salinan yang Anda bangun sendiri tidak pernah melakukannya. Saat Caruspex mencari atau mengunduh pembaruan, GitHub melihat, seperti pada setiap unduhan, alamat IP komputer dan versi Caruspex; Caruspex sendiri tidak mengirim atau menyimpan hal lain, dan tidak ada pihak lain, termasuk proyek ini, yang melihatnya. Untuk itu berlaku pernyataan privasi GitHub. Pembaruan hanya diunduh dari rilis repositori Caruspex. Tombol seperti **Laporkan di GitHub** hanya membuka peramban Anda; apa yang Anda kirim di sana adalah keputusan Anda. Jika dipasang dari F-Droid, Caruspex tidak bertanya dan tidak pernah mencari pembaruan: F-Droid yang membawanya.

## iPhone dan iPad

Caruspex meminta izin Bluetooth untuk menjangkau adaptor Bluetooth LE dan izin jaringan lokal untuk menjangkau adaptor Wi-Fi. Caruspex tidak pernah meminta lokasi Anda. Mulai versi 0.42, versi dari TestFlight bertanya satu kali apakah boleh mencari versi baru di GitHub, seperti dijelaskan di atas. Selain itu, aplikasi hanya terhubung ke internet saat Anda mengirim laporan masalah atau berkas pemeriksaan lengkap; versi baru datang melalui Apple. Jika Anda memasang versi uji lewat TestFlight, Apple meneruskan laporan crash, data penggunaan, dan masukan yang Anda kirim kepada proyek. Untuk itu berlaku kebijakan privasi Apple.

## Android

Hingga Android 11, sistem hanya membiarkan aplikasi menemukan adaptor Bluetooth LE dengan izin lokasi. Caruspex memintanya hanya karena alasan itu dan tidak pernah membaca lokasi Anda. Mulai Android 12, Caruspex meminta izin Bluetooth sebagai gantinya, yang dinyatakan tidak pernah dipakai untuk lokasi. Jika adaptor Bluetooth klasik menolak koneksi, Caruspex melihat apakah aplikasi Torque terpasang, karena aplikasi itu mungkin sedang memakai adaptor. Ini hanya untuk petunjuk di layar.

## Laporan masalah hanya kalau kamu mau

Kalau ada yang tidak berfungsi atau Caruspex crash, **Laporkan masalah** membuat laporan di komputermu: versi, sistem, bahasa, halaman yang terbuka, kesalahan, jenis adaptor dan apakah terhubung, berapa unit kontrol dan kode yang ditemukan, protokol, merek, model, dan tahun mobil, serta permintaan terakhir ke mobil beserta jawabannya. Laporan juga menyebutkan, dengan waktunya, halaman yang kamu buka, tombol yang kamu tekan, dan apa yang sedang dikerjakan program, tetapi tidak pernah apa yang kamu ketik. Tujuh karakter terakhir VIN, nomor seri, nomor imobiliser, alamat, nama adaptor, catatan garasimu, dan folder rumahmu dibuang. **Apa yang dikirim?** menunjukkan persis teks itu. Kamu bisa menyalinnya, menyimpannya, atau melaporkannya di GitHub, tempat laporan itu bersifat publik. Di Android, iPhone, dan Mac, laporan juga menyebutkan apakah Caruspex boleh memakai Bluetooth. Untuk perangkat Bluetooth LE, laporan juga memuat nomor teknis layanannya, tanpa nama dan alamatnya. Kamu juga bisa mengirimnya lewat email; proyek lalu melihat alamat emailmu. Di GitHub, nama akunmu terlihat di samping laporan.

**Periksa seluruh mobil** membaca semuanya satu kali dan mencatat setiap permintaan ke adaptor dan mobil dengan jawaban dan waktunya, juga saat log dimatikan. Dari situ Caruspex membuat satu berkas: log ini dan laporan seperti di atas, dengan kode kesalahan. Data yang sama dihapus darinya. Jendela menampilkan isinya, dan berkas tidak pergi ke mana pun kecuali kamu menekan **Kirim berkas** atau menyimpannya dan meneruskannya sendiri. Log yang belum dibersihkan dihapus begitu berkas selesai, dan berkasnya saat jendela ditutup. Di perangkatmu hanya yang kamu simpan yang tetap ada.

**Kirim secara anonim** dan **Kirim berkas** mengirim laporan atau berkas ke server proyek, dan hanya saat kamu menekannya. Server dikelola oleh pengembang Caruspex (SenseiIssei, dev@senseiissei.dev) dan berada di IONOS SE di Jerman. Laporan dan berkas disimpan di sana paling lama 30 hari, lalu dihapus. Untuk memperbaiki kesalahan, salinannya bisa dipindahkan ke komputer proyek; salinan itu juga dihapus paling lambat setelah 180 hari. Pengirimannya terenkripsi. Saat itu server melihat alamat IP-mu, menyimpannya beberapa menit di memori sebagai perlindungan dari banjir permintaan, dan tidak mencatatnya di mana pun. Jika pengiriman sedang tidak berhasil, laporan menunggu di perangkatmu paling lama 30 hari dan terkirim begitu bisa; sampai saat itu kamu bisa menghapusnya di pengaturan, di bagian **Laporan saya**. Berkas tidak menunggu. Alamat emailmu hanya ada di laporan jika kamu sendiri mengisinya karena ingin jawaban; laporan itu lalu tidak lagi anonim.

Setelah perbaikan, Caruspex bertanya apa penyebabnya. Jawabannya tetap di perangkatmu. Jika kamu menekan **Bagikan**, jendela menampilkan teksnya sebelum ada yang dikirim: kode kerusakan, jenis mobil, komponen, dan kalimat yang kamu tulis. Kamu bisa mengirimnya secara anonim ke server yang disebut di atas, atau membuka GitHub di browser atau sebuah email; tidak ada yang terkirim dengan sendirinya.

## Penanggung jawab dan hakmu

Penanggung jawab atas data yang sampai ke proyek adalah:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex adalah proyek hobi milik perorangan, bukan perusahaan.

**Dasar hukum:** Aku memproses laporan dan berkas dengan persetujuanmu (Pasal 6 ayat 1 huruf a GDPR), yang kamu berikan dengan menekan tombol. Bahwa server menyimpan alamat IP sebentar di memori didasarkan pada kepentingan sah untuk melindunginya dari banjir permintaan (Pasal 6 ayat 1 huruf f GDPR). Kamu tidak harus mengirim apa pun; Caruspex juga berfungsi tanpa itu.

**Hakmu:** Kamu bisa meminta akses ke datamu, meminta agar data itu diperbaiki, dihapus, atau dibatasi pemrosesannya, menerimanya dalam format yang umum, dan menolak pemrosesannya. Kamu bisa menarik persetujuanmu kapan saja untuk selanjutnya. Untuk itu, tulislah ke alamat di atas dan sebutkan nomor laporanmu. Tanpa nomor itu, laporan anonim tidak bisa dikaitkan dengan siapa pun.

**Keluhan:** Kamu bisa mengajukan keluhan kepada otoritas pengawas perlindungan data, misalnya yang ada di tempat tinggalmu.

## Program AI (server MCP)

Mulai versi 0.33, alat baris perintah `caruspex_cli` bisa menjadi server MCP untuk program AI seperti Claude Desktop. Server ini hanya berjalan kalau kamu sendiri yang memasukkannya di sana. Caruspex tetap tidak mengirim apa pun ke internet, tetapi menyerahkan jawabannya ke program AI, dan kebanyakan program itu meneruskannya ke penyedia AI.

Jawaban itu berisi kode kerusakan, nilai langsung, merek, model, dan tahun mobil, nomor suku cadang, dan VIN yang dipersingkat. VIN lengkap dan nomor seri hanya ada di dalamnya kalau kamu menjalankan server dengan `--full-ids`. Garasi tidak pernah dibaca. Apa yang dilakukan penyedia AI dengan jawaban itu tertulis di kebijakan privasinya sendiri.

Aplikasi bisa meminjamkan koneksinya ke server ini, tetapi hanya kalau kamu menyalakan **AI ikut membaca** di pengaturan, dan hanya sampai kamu menutup Caruspex. Jawaban yang sama lalu dikirim ke AI, selalu dengan VIN yang dipersingkat, juga dengan `--full-ids`. Sebuah tanda di bilah judul menunjukkan bahwa ini menyala dan apa yang sedang dibaca. 20 permintaan terakhir hanya disimpan di memori.

## Membagikan rekaman tanpa data pribadi

Rekaman dari mobil sungguhan membantu membuat Caruspex lebih baik untuk lebih banyak mobil. **Bagikan rekaman** menyiapkan salinan dan menunjukkan dengan tepat apa yang tetap dan apa yang dibuang:

- **Dibuang**: digit terakhir VIN (di seluruh file), nama port dan alamat Bluetooth atau jaringan adaptor, serta jam perekaman, nomor seri dan kode bengkel, serta nomor imobiliser dan adaptor.
- **Tidak pernah ada di rekaman**: lokasimu dan data pengguna.
- **Tetap**: permintaan dan jawaban, jenis adaptor, protokol, dan tanggal. Jika pabrikan menyimpan nomor seri di tempatnya sendiri, nomor itu masih bisa ada di jawaban.

File tetap di komputermu sampai kamu sendiri menyimpannya dan melampirkannya ke issue GitHub. Tidak ada yang diunggah otomatis.

## Program pengujian

[Formulir laporan uji](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) menanyakan mobil, tahun, mesin, dan adaptor. Formulir ini hanya meminta VIN yang dipersingkat; jangan pernah mengunggah VIN lengkap, pelat nomor, atau namamu.

## Caruspex Web

Caruspex Web berjalan sepenuhnya di peramban. Halaman hanya memuat berkasnya sendiri dari GitHub Pages; seperti di situs web mana pun, GitHub melihat alamat IP. Adaptor hanya berbicara dengan tab yang terbuka, kode kerusakan tidak dikirim ke mana pun, dan tidak ada yang disimpan setelah kunjungan: tanpa akun, tanpa cookie, tanpa penghitungan. Kebijakan keamanan halaman memblokir koneksi ke alamat lain mana pun. Kode kerusakan hanya dihapus setelah Anda mengonfirmasi.
