<!-- en: 842b7778 -->
# Caruspex

**Caruspex, aracınızın kaydettiklerini okur ve sade bir dille açıklar.** Otomobil, motosiklet ve kamyonlar için ücretsiz bir
teşhis programıdır: adaptörü teşhis soketine takın, bağlanın; arızaları, ne anlama geldiklerini, ne kadar acil olduklarını
ve sırada ne yapmanız gerektiğini görün. Windows, Linux, macOS ve Android'de çalışır, 18 dil konuşur; hesap, reklam ve
internet gerektirmez. iPhone uygulaması test aşamasındadır.

Bu wiki **{{version}}** sürümünü anlatır.

<img src="../screenshot-overview.png" alt="Demo araçla Caruspex'in ana sayfası" width="800">

## Kimler için

- Servise gitmeden önce bir uyarı lambasının ne demek olduğunu bilmek isteyen **araç sahipleri**.
- **İkinci el araç alan** ve yeni silinmiş bir arıza belleğinin arkasına bakmak isteyenler.
- Canlı değerlere, tüm kontrol ünitelerine ve eski Volkswagen grubu araçların ölçüm bloklarına ihtiyaç duyan
  **hobi tamircileri**.
- Rust ile yazılmış açık bir teşhis çekirdeği, bir komut satırı aracı veya araçlarla ilgili özgür veri isteyen
  **geliştiriciler**.

## Nereden başlamalı

| Yapmak istediğim ... | Sayfa |
|---|---|
| programı kurmak | [Kurulum](Installation.md) |
| hangi adaptörü alacağımı öğrenmek | [Adaptör seçimi](Choosing-an-adapter.md) |
| aracıma ilk kez bağlanmak | [İlk bağlantı](First-connection.md) |
| araç olmadan etrafa bakmak | [Demo araç](Demo-car.md) |
| bir arıza kodunu anlamak | [Arızalar ve yapılacaklar](Faults-and-what-to-do.md) |
| aracımın desteklenip desteklenmediğini öğrenmek | [Araçlar ve kapsam](Vehicles-and-coverage.md) |
| çalışmayan bir bağlantıyı düzeltmek | [Sorun giderme](Troubleshooting.md) |
| programı bir betikte kullanmak | [Komut satırı](Command-line.md) |
| programı derlemek veya değiştirmek | [Derleme ve test](Building-and-testing.md) |

## Bu wikideki her şey

{{map}}

## Lütfen önce bunu okuyun

- **Şimdiye kadar yalnızca birkaç gerçek araç denendi.** Caruspex'in büyük kısmı simüle edilmiş kontrol ünitelerine karşı
  test edilir. Dürüst liste [Test edilen araçlar](Tested-cars.md) sayfasındadır ve aracınızdan gelecek bir rapor çok işe
  yarar.
- **Caruspex çoğunlukla okur.** Araçta neyi değiştirebildiği ve neyi asla yapmadığı
  [Güvenlik ve sınırlar](Safety-and-limits.md) sayfasındadır.
- **Sürüş sırasında asla kullanmayın.** Araç park halindeyken hazırlayın.

## Diğer yerler

- [En yeni sürümü indirin](https://github.com/SenseiIssei/Caruspex/releases/latest)
- 18 dilde [dokümantasyon web sitesi](https://senseiissei.github.io/Caruspex/en/index.html)
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), Chrome ve Edge için kurulum gerektirmeyen bir prototip
- [Arıza kodu veritabanı](https://senseiissei.github.io/Caruspex/en/dtc/index.html), her genel kod için bir sayfa
- Sorular: [tartışmalarda sorun](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) veya [dev@senseiissei.dev](mailto:dev@senseiissei.dev) adresine yazın
