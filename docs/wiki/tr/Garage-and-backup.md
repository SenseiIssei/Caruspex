<!-- en: ad612b92 -->
# Garaj ve yedekleme

Caruspex'in gördüğü her araç, VIN'inden tanınarak **Garaj** içinde bir kayıt alır. Her şey cihazınızda kalır.

## Bir araçta neler bulunur

| Sekme | İçinde ne var |
|---|---|
| Geçmiş | puan, arızalar ve kilometre ile her kontrol; kilometre geriye gitmişse uyarı |
| Servis | mesafeye veya zamana göre neyin ne zaman yapılacağı |
| Yolculuklar | yolculuk bilgisayarının yolculukları |
| Yakıt kaydı | yakıt alımları; iki tam depo gerçek tüketimi verir |
| Taramalar | tüm kontrol ünitelerinin son taramaları ve aralarında neyin değiştiği |
| Parça testleri | aracın kendi testlerinin zaman içinde sınırlarına ne kadar yaklaştığı |
| Not | hatırlamak istediğiniz her şey |

Kontrol ünitesinde VIN bulunmayan eski araçlar yeniden tanınamaz.

## Yedekleme

1. **Garajı yedekle** her şeyi tek bir JSON dosyasına kaydeder.
2. **Yedeği yükle** böyle bir dosyadaki araçları ekler. Hiçbir şeyi silmez.

Garajınızı başka bir bilgisayara taşımanın yolu da budur. Dosyada tam VIN'ler ve notlarınız vardır, bu yüzden herkese açık
bir yerde paylaşmayın.

**Kaldır**, bir aracı geçmişiyle birlikte siler. Bu geri alınamaz.

## Dosyalar nerede

Ayarlardaki **Depolama konumunu aç** klasörü açar. Garaj tek bir dosyadır: `garage.json`. Örneğin bir yedekleme programı
tuttuğu için açılamıyorsa Caruspex bunu söyler ve yeniden dener. Dosya bozulmuşsa eskisi saklanır.
