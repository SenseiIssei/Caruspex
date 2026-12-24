<!-- en: dc3e4280 -->
# Veri ve adaptör ekleme

En sık yapılan değişikliklerin kısa anlatımı. Uzun anlatım
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step) dosyasındadır. Henüz kod yazamıyor musunuz? Kaynaklı
bir [rapor](Reporting-a-problem.md) da işe yarar.

## Araç

1. `data/vehicles/` içindeki uygun dosyaya, model nesli başına bir satır ekleyin ve kaynağını son sütuna yazın. Yeni bir
   marka önce `brands.csv` dosyasına girer.
2. Soketin tam yerini biliyorsanız `data/obd_sockets.csv` dosyasına ekleyin.
3. Üreteçleri ve testleri çalıştırın:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Arıza kodu

1. Genel kodlar `tools/dtc/generic.py` ve `extended.csv` içinde, üretici kodları `brand_codes.csv` ve `brands.py`
   içindedir.
2. Kaynağı belirtin. Bir kod iki bağımsız kaynakla *doğrulanmış*, aksi halde *tek kaynaklı* sayılır ve uygulama bunu
   söyler.
3. `python tools/gen_dtc.py` çalıştırın. Yeni metinler tüm dilleri gerektirir, bkz. [Çeviriler](Translations.md).

## Kontrol ünitesi

`data/ecus/` içindeki markanın dosyasına adres, Almanca ve İngilizce adlar ve kaynakla bir satır ekleyin.
`python tools/gen_ecus.py` çalıştırın. Üniteye sorulması aracın alarmını çaldırabiliyorsa `alarm` sütununda işaretleyin.

## Üretici değerleri

`data/pids/` içinde, Torque uygulamasının biçiminde ve birkaç ek sütunlu bir CSV. Her değer kaynağını belirtir.
`python tools/gen_pids.py` çalıştırın, sonra paketi bir kayıt üzerinde deneyin:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

`data/obdb/` ve `data/opendbc/` içindeki değerler başka projelerden gelir. Düzeltmeleri orada yapın.

## Adaptör

1. Bir ELM327'ye giden yeni bir yol, `caruspex-link` içinde `Transport` uygular. K-hattı kablosu `ByteStream` uygular. Ağ
   veya CAN arayüzü `caruspex-net` içine girer ve sonunda ELM327 gibi yanıt veren bir şeye dönüşür.
2. Cihazın bir taklidine karşı test edin.
3. İşçiye bir iş, bir komut ve Bağlan sayfasındaki seçeneği ekleyin.
4. Web sitesinde ve bu wikide belgeleyin ve test raporu formuna ekleyin.

## Test edilen araç

`data/tested.json` içine, herkese açık raporun numarasıyla bir kayıt ekleyin. Sonra `python tools/readme_languages.py`
çalıştırın.
