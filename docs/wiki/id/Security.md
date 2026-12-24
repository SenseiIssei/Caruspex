<!-- en: 1dedbbbb -->
# Keamanan

## Melaporkan celah keamanan

Tolong **jangan** di issue publik. Pakai [formulir privat](https://github.com/SenseiIssei/Caruspex/security/advisories/new) di
GitHub. Hanya saya yang melihatnya. Bahasa Jerman dan Inggris boleh. Apa yang perlu ditulis dan apa yang terjadi selanjutnya ada di
[kebijakan keamanan](../../SECURITY.md).

Kelemahan pada mobil atau adaptor adalah urusan pembuatnya.

## Apa yang melindungimu

- Pembaruan hanya dipasang dengan tanda tangan yang sah dari salah satu dari dua kunci.
- Program ini tidak membuka port ke jaringan dan tidak menjalankan kode dari berkas atau dari internet.
- Permintaan buatanmu sendiri dan perintah yang diketik melewati daftar yang hanya meloloskan pembacaan.
- Setiap rilis bisa [diperiksa](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Dependensi diperiksa terhadap daftar publik celah yang diketahui setiap kali berubah dan setiap minggu.

## Apa yang bisa kamu lakukan

- Unduh hanya dari [halaman rilis](https://github.com/SenseiIssei/Caruspex/releases).
- Buka rekaman, daftar nilai, dan model 3D hanya dari orang yang kamu percaya.
- Cabut adaptor kalau sudah selesai. Banyak yang terbuka untuk siapa saja di sekitar.
- Selalu perbarui Caruspex. Hanya versi terbaru yang mendapat perbaikan.

## Cyber Resilience Act

Caruspex adalah perangkat lunak bebas, tidak dikomersialkan, dan dibuat oleh perorangan. Menurut pemahaman saya atas undang-undang Uni Eropa ini, karena itu ia bukan
produk yang diedarkan di pasar, dan kewajiban di dalamnya tidak berlaku. Meski begitu saya mengikuti banyak di antaranya. Tidak ada tanda CE dan tidak ada janji
dukungan. Ini bukan nasihat hukum.

| Dokumen | Isinya |
|---|---|
| [Ruang lingkup](../cra/scope.md) | mengapa undang-undang itu tidak berlaku saat ini |
| [Penilaian risiko](../cra/risk-assessment.md) | apa yang bisa salah dan apa yang dilakukan soal itu |
| [Persyaratan](../cra/requirements.md) | setiap persyaratan dan letaknya di dalam kode |
| [Dukungan](../cra/support.md) | apa yang bisa diharapkan, dan apa yang tidak |
| [Informasi pengguna](../cra/user-information.md) | informasi yang diminta undang-undang |
| [Rencana darurat](../cra/incident.md) | langkah-langkah saat terjadi sesuatu |
