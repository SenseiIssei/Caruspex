<!-- en: bbd42c89 -->
# Veriler ve üreteçler

Caruspex'in bilgisi metin dosyalarında durur. Python betikleri bunları programa gömülen Rust tablolarına dönüştürür.
**`generated` klasöründeki bir dosyayı asla düzenlemeyin**: kaynağını değiştirin ve üreteci çalıştırın. CI ikisini
karşılaştırır.

| Veri | Kaynak | Üreteç |
|---|---|---|
| Arıza kodları, nedenler, kontroller | `tools/dtc/` | `tools/gen_dtc.py` |
| Araçlar, soket yerleri | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Kontrol ünitesi adresleri | `data/ecus/` | `tools/gen_ecus.py` |
| Üretici değeri paketleri | `data/pids/` | `tools/gen_pids.py` |
| OBDb ve opendbc değerleri | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Motor kodları | `data/engines/` | `tools/gen_engines.py` |
| VIN üretici kodları | `data/wmi/` | `tools/gen_wmi.py` |
| Ölçüler | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Araçların Çince, Japonca ve Korece adları | `data/names/` | `tools/gen_names.py` |
| 3B görünüm için gövde biçimleri | `data/shapes/` | `tools/gen_shapes.py` |
| Geri çağırmalar | resmi kurumlar | `tools/gen_recalls.py` |
| Test edilen araçlar | `data/tested.json` | `tools/readme_languages.py` |

Her dosyanın sütunları, üretecinin başında açıklanır.

## Veri kuralları

- **Her satırın bir kaynağı olmalı** ve kaynak özgür olmalı: kamu malı, CC0, CC BY, CC BY-SA veya serbest bir lisans.
- Üretici yazılımlarından, ücretli veritabanlarından, ücretli standartlardan, forumlardan, sızdırılmış belgelerden veya GPL
  projelerinden hiçbir şey alınmaz.
- Bilgiyi alın, ifadeyi değil. Metinler Caruspex'in kendi metinleridir.
- CC BY-SA altındaki veriler lisansıyla birlikte ayrı bir klasörde kalır.
- Yanlış bir formül, hiç olmamasından kötüdür. Kaynak emin değilse değeri dışarıda bırakın.

Bakılan tüm kaynaklar, kullanılamayanlar dahil, [docs/code-sources.md](../code-sources.md) dosyasındadır.

## Ağ

Üreteçler çevrimdışı çalışır. Yalnızca `--fetch` alanlar kaynaklarından `.cache` klasörüne indirir. Ayda bir bir iş akışı
kaynaklarda yenilik olup olmadığına bakar ve bir konu (issue) açar.
