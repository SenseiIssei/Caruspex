<!-- en: 13f59ccb -->
# Araçlar ve kapsam

## Kısa cevap

- **Motor verileri ve arızalar** OBD-II veya EOBD'li her araçta çalışır: ABD'de 1996'dan, Avrupa'da benzinlilerde
  2001'den, dizellerde 2004'ten itibaren.
- **Tüm kontrol üniteleri** markaya ve yıla bağlıdır, bkz. [Kontrol üniteleri](Control-units.md#which-way-reaches-what).
- VW grubunun yaklaşık 1990'dan itibaren **eski araçları** KKL kablosuyla çalışır.
- Euro 5'ten itibaren **motosikletler** kendi fişlerine uygun bir adaptör kablosuyla, **kamyonlar ve otobüsler** SAE J1939
  üzerinden çalışır.
- Teşhis soketi olmayan araçlar da katalogdadır ve Caruspex bağlanacak bir şey olmadığını söyler.

Profesyonel moddaki **Araçlar** sayfası, her model için hangi soketin olduğunu, nerede durduğunu ve hangi yolun
çalıştığını söyler. Ayrıca VIN kontrolü yapar.

<img src="../screenshot-vehicles.png" alt="Araç kataloğu" width="800">

## Sayılarla

| Ne | Kaç tane |
|---|---:|
| Markalar | {{brands}} |
| Model nesilleri | {{generations}} |
| Soketin tam yeri bilinen nesiller | {{sockets}} |
| Adıyla bilinen kontrol üniteleri | {{units}} |
| Bu kontrol ünitelerinin marka aileleri | {{unit-families}} |

Sayılar güncel kaynak koddan sayılır, bu yüzden en yeni sürümün biraz ilerisinde olabilirler.

## Katalogda olmak, test edilmiş olmak demek değildir

| Düzey | Ne demek |
|---|---|
| Katalogda | Caruspex modeli, soketini ve protokolünü biliyor. |
| Veri var | Özgür kaynaklardan kontrol ünitesi adresleri, üretici kodları veya üretici değerleri var. |
| Test edildi | Biri Caruspex'i bu araçta denedi ve bildirdi, bkz. [Test edilen araçlar](Tested-cars.md). |

Verilerin büyük kısmı ABD'den gelir. Bir üretici, başka bir pazara yönelik araçta bir kodu farklı kullanabilir.

## Kapsam listesini okuma

[docs/coverage.md](../coverage.md), `tools/coverage.py` betiğinin kendiliğinden yazdığı, bakımı yapanlar için Almanca bir
listedir. Nesillerin ne kadarında bir şeyin bulunduğunu gösterir: VIN'den model, ölçüler, motor kodları, üretici
değerleri, kontrol üniteleri, üretici kodları ve soket. *Ağırlıklı* sütunlar her nesli yollardaki yaygınlığı kadar sayar;
böylece yaygın bir araç, nadir olandan daha çok önem taşır. Altında, en yararlısından başlayan bir eksikler listesi vardır.

## Eksik veya yanlış bir şey mi var?

Bir [raporla](Reporting-a-problem.md) bana bildirin ya da kendiniz ekleyin:
[Veri ve adaptör ekleme](Adding-data-and-adapters.md).
