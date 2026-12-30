<!-- en: 0da638ac -->
# Çeviriler

Caruspex 20 dil konuşur: Arapça, İbranice, Çince (basitleştirilmiş ve geleneksel), Çekçe, Felemenkçe, İngilizce, Fransızca, Almanca, Hintçe, Endonezce, İtalyanca,
Japonca, Korece, Lehçe, Portekizce, Rusça, İspanyolca, Türkçe ve Ukraynaca. Dilinizde kulağa yanlış gelen bir metin varsa
lütfen bana söyleyin. Geliştirici olmanız gerekmez.

## Bir metni düzeltme

1. Metni `translations/<code>/` içinde bulun. Aynı kimlikli İngilizce aslı `translations/source/` içindedir.
2. Arayüzün yeni metinleri `app/src/i18n/new-texts/` içindedir; bir metnin tüm dilleri bir aradadır.
3. Kimliği değil yalnızca metni değiştirin ve bir pull request açın. Ya da eski ve daha iyi metinle
   [bir konu açın](Reporting-a-problem.md).

Geleneksel Çincenin klasörü yoktur: derleme sırasında basitleştirilmiş metinlerden, `translations/zh-Hant.txt` içindeki kelime
çiftleriyle oluşturulur. Bir kelime yanlışsa çifti orada düzeltin.

## Kurallar

- `%1` ve `%n` gibi yer tutucuları, satır sonlarını, arıza kodlarını ve OBD, ELM327 veya UDS gibi adları koruyun.
- Ülkenizdeki bir tamircinin kullanacağı kelimeleri kullanın, sade ve samimi.
- Uzun tire yok. Virgül, iki nokta veya düz tire kullanın.

Rehberin tamamı [TRANSLATING.md](../../translations/TRANSLATING.md) dosyasıdır.

## Geliştiriciler için

Almanca ve İngilizce kodun içinde yazılıdır, Rust'ta `l("German", "English")` şeklinde. İngilizce metin anahtardır, bu
yüzden onu değiştirmek çevirilerini düşürür.

```bash
python tools/i18n_rust.py              # hangi metinler eksik
python tools/i18n_rust.py --strict     # bir dilde eksik varken başarısız olur
```

## Web sitesi ve wiki

Web sitesi `docs/site/content/<code>/`, bu wiki ise `docs/wiki/<code>/` içindedir, bkz.
[Bu wikiyi düzenleme](Editing-this-wiki.md). Yeni bir dil birçok yere dokunur, bu yüzden lütfen önce bir konu (issue) açın.
