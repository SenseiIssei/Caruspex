# Caruspex

Caruspex, otomobiller ve motosikletler için ücretsiz bir arıza teşhis programıdır. Windows, Linux ve macOS üzerinde çalışır, 18 dil konuşur ve insanların gerçekten sahip olduğu adaptörlerle çalışır: ucuz ELM327 soketi, bir OBDLink, eski Volkswagen grubu araçlar için bir KKL kablosu, BMW için bir ENET kablosu ve profesyonel CAN arayüzleri.

![Canlı göstergelerle genel bakış](screenshot-overview.png)

{{start}}

## Neler yapar

- Arıza kodlarını okur ve siler, bunları sade bir dille açıklar ve yola devam edip edemeyeceğinizi söyler.
- Canlı değerleri gösterir: sıcaklıklar, hız, karışım, turbo basıncı, akü voltajı ve çok daha fazlası, hem sayı hem grafik olarak.
- Aracın yalnızca motorunu değil, araç ve adaptör izin verdiği ölçüde her kontrol ünitesini sorgular.
- İkinci el bir aracı satın almadan önce kontrol eder: VIN tutuyor mu, kilometreler birbirini tutuyor mu, kısa süre önce arızalar silinmiş mi?
- Aracı, arızaların ve değerlerin ait oldukları yerde yandığı cam bir model olarak gösterir.
- Sonra ne yapmanız gerektiğini söyler: hemen durun, yakında servise gidin ya da bekleyebilir.

## Nereden başlamalı

1. Bilgisayarınıza [Caruspex'i kurun](install.md).
2. [İlk adımları](first-steps.md) izleyin: önce demo aracı deneyin, sonra kendi aracınızı bağlayın.
3. Adaptörünüzü [adaptörler ve arayüzler](interfaces.md) bölümünde bulun.
4. Caruspex'in neyi kaydettiğini ve gönderdiğini [gizlilik](privacy.md) bölümünde okuyun. Kısacası: siz kendiniz paylaşmadıkça bilgisayarınızdan hiçbir şey çıkmaz.

> Caruspex çoğunlukla okur. Yalnızca size sorduktan sonra yazar: arıza kodlarını silme ve VAG KKL kablosuyla aktüatör testi ile kelebek gövdesi temel ayarı (yalnızca KWP1281 ile). Kontrol ünitelerini asla kodlamaz, kilometreyi asla değiştirmez ve immobilizere asla dokunmaz.

## Kurulum olmadan

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=tr), USB veya Bluetooth LE üzerinden bağlanan bir ELM327 adaptörüyle arıza kodlarını doğrudan tarayıcıda okur ve siler. Chrome ve Edge'de çalışır. Bir prototiptir ve şimdiye kadar yalnızca Caruspex emülatörüyle denendi.
- [Arıza kodu veritabanı](https://senseiissei.github.io/Caruspex/tr/dtc/index.html), 3.400'den fazla genel kodu her biri kendi sayfasında açıklar: anlamı, aciliyeti, sık görülen nedenleri ve kendi başınıza neleri kontrol edebileceğiniz.

## Dürüst durum

Caruspex, şartnamelere göre geliştirilmiş ve simüle edilmiş kontrol ünitelerine, sahte ağ geçitlerine ve sahte sürücülere karşı test edilmiştir. Gerçek donanımda şimdiye kadar kontrol edilenler: araç olmadan STN2232 çipli bir OBDLink ve bir Audi A6 C5'te (2001) bir KKL kablosu; motor, ABS ve hava yastığı yanıt verdi. Caruspex'i aracınızda denerseniz lütfen bir [test raporu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) gönderin: her rapor test edilmiş araçlar listesini uzatır.
