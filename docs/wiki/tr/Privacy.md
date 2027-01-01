<!-- en: 1b4bbed6 -->
# Gizlilik

Caruspex cihazınızda çalışır. Hesap, bulut ve izleme yoktur.

## Cihazınızda ne saklanır

| Ne | Ne zaman |
|---|---|
| Ayarlar | her zaman |
| Garaj: VIN, kontroller, kilometre, taramalar, yolculuklar, notlarınız | bir araç bağlandıktan sonra |
| Kalibrasyon verileri: seçtiğiniz sensörlerin okumaları; tarih, yer ve VIN olmadan | yalnızca bir araç için açarsanız |
| Kayıtlar, CSV dosyaları, raporlar | yalnızca siz kaydettiğinizde |
| Günlük (log) dosyası | yalnızca açarsanız |
| Çökme ve sorun raporları | yalnızca bir çökmeden sonra veya siz oluşturduğunuzda |

Ayarlardaki **Depolama konumunu aç** klasörü gösterir, **Tüm verileri sil** onu boşaltır.

## İnternet üzerinden ne gider

- **Güncelleme kontrolü**, yalnızca siz evet dedikten sonra. GitHub'a en yeni sürümü sorar. Her web sitesinde olduğu gibi
  GitHub IP adresinizi görür. Sizin veya aracınız hakkında hiçbir şey gönderilmez.
- 0.42 sürümünden itibaren bir istek daha var, o da yalnızca yol bilgisayarında yakıt fiyatı için bir ülke seçerseniz. Caruspex o zaman günde en fazla bir kez, GitHub'da barındırılan kendi web sitesinden tüm ülkelerin ortalama fiyatlarını içeren küçük bir dosya indirir. Seçtiğiniz ülke gönderilmez. GitHub IP adresinizi ve Caruspex sürümünü görür.
- **Bir sorun raporu veya tam kontrolün dosyası**, yalnızca **Anonim gönder** ya da **Dosyayı gönder** düğmesine bastığınızda. Almanya'daki sunucuma gider ve orada en geç 30 gün sonra, hatayı gidermek için alınan kopya en geç 180 gün sonra silinir. Sunucu IP adresinizi görür ve kaydetmez.
- **Bunun dışında kendiliğinden hiçbir şey.** *GitHub'da bildir* gibi düğmeler yalnızca tarayıcınızı açar.
- **Sonunda neydi?** cihazınızda kalır. **Paylaş** düğmesine basarsanız önce metni görürsünüz. Sonra onu anonim olarak sunucuma gönderir ya da GitHub'ı veya e-posta programınızı açarsınız; bu iki yol anonim değildir. İçinde VIN yoktur.
- **[Yapay zekâ programları](AI-programs.md)**, yalnızca birini kurarsanız: Caruspex cevaplarını o programa verir ve çoğu
  program bunları yapay zekânın üreticisine gönderir. İçlerindeki VIN kısaltılmıştır.
- Wi-Fi'li adaptörler ve ağ kabloları yerel ağınızda kalır.
- 0.42 sürümünden itibaren TestFlight'taki iPhone sürümü de güncelleme aramadan önce sorar. TestFlight için Apple'ın kuralları geçerlidir.

## Bir şeyi başkasına vermeden önce

| Dosya | İçerdiği |
|---|---|
| Test raporu | VIN ve plaka yok |
| Sorun raporu | son yedi hanesi olmadan VIN; seri numarası yok, adres yok; kullandığınız sayfalar ve düğmeler var |
| Paylaşılan kayıt | son haneleri olmadan VIN, günün saati yok |
| Teşhis raporu, garaj yedeği, günlük dosyası | **tam VIN** |

Gizlilik sayfasının tamamı [web sitesinde](https://senseiissei.github.io/Caruspex/en/privacy.html).
