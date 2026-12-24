<!-- en: 9d8f9f58 -->
# Eski VW ve BMW araçlar

Bu sayfalar CAN teşhisinden eski araçlar içindir. Profesyonel modda **Eski araçlar (K-Line)** altındadırlar ve ELM327
yerine seri çipli bir kablo kullanırlar. Bilgisayarda çalışırlar, telefonda değil.

## KKL kablosuyla VW, Audi, Seat ve Skoda

Bir KKL kablosu (VAG 409.1), yaklaşık 1990 ile 2004 arası araçların tüm kontrol ünitelerine ulaşır. Caruspex KWP1281 ve
KWP2000 konuşur ve ünitenin hangisini kullandığını kendisi bulur.

| Sayfa | Ne yapar |
|---|---|
| Araçta ilk test | kabloyu ve aracı adım adım kontrol eder, yalnızca okur, başlamak için en iyi yer |
| KKL ile kontrol üniteleri | tarama, arızalar, ölçüm blokları |
| Gaz kelebeği gövdesi | gaz kelebeğinin temel ayarı |
| Adaptasyon ve çıkış testleri | adaptasyon kanallarını okur, çıkış testini çalıştırır |

### Kabloyu hazırlama

1. Mümkünse orijinal FTDI çipli bir kablo alın. En ucuz klonlar bayt kaybeder.
2. Windows'ta portun **gecikme zamanlayıcısını (latency timer)** 1 ms yapın: Aygıt Yöneticisi, Bağlantı Noktaları,
   kablonuz, Bağlantı Noktası Ayarları, Gelişmiş.
3. Kabloyu USB hub kullanmadan doğrudan bilgisayara takın ve diğer teşhis programlarını kapatın.
4. Araç olmadan test edin: `caruspex_cli kklcheck --port COM3`

### Neler sınırlı ve neden

- Gaz kelebeğinin **temel ayarı**: yalnızca KWP1281 ile, yalnızca motor için, yalnızca 060 ve 098 blokları. KWP2000 ve
  TP 2.0 üzerinde kapalıdır, çünkü belgelenmiş güvenli bir yol yoktur. Lütfen 0.32'den önceki sürümlerde bu protokoller
  üzerinden kullanmayın.
- **Çıkış testi**: yalnızca motor (01), klima (08) ve merkezi elektrik (09) için. Gerçek parçaları hareket ettirdiği için
  hava yastığı, fren, direksiyon ve geri kalan her şey için kapalıdır.
- **Adaptasyon kanalları** yalnızca okunur. Yanlış kanaldaki yanlış bir değer aracı kullanılmaz hale getirebilir.

Bir parçayı hareket ettiren her şey önce sorar. Aracı park edin, motoru kapatın, ellerinizi motor bölmesinden uzak tutun.

## K-hattı üzerinden BMW E serisi

K-hattı konumundaki bir **K+DCAN kablosuyla**, **K-Line ile BMW** sayfası E36'dan E90'a, yaklaşık Mart 2007'ye kadar olan
araçların kontrol ünitelerine DS2, KWP2000 ve BMW-FAST üzerinden sorar. Bir tarama yaklaşık yarım dakika sürer.

- Üniteler tanıtım bilgileri ve arızalarıyla gösterilir. BMW bu kodlar için metin yayımlamaz, bu yüzden çoğu düz sayıdır.
- Bir sorudan sonra silme mümkündür. Kodlama, adaptasyon ve çıkış testleri burada yoktur.
- Kablonun D-CAN konumu desteklenmez.

> Bu bölüm şimdiye kadar yalnızca simüle araçlara karşı test edildi, gerçek bir BMW'de değil. Bir
> [rapor](Reporting-a-problem.md) yardımcı olur.

F serisinden itibaren BMW ve Mini için ENET kablosu veya ELM327 kullanın, bkz. [Kontrol üniteleri](Control-units.md).

Kablolar hakkında daha fazlası: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
