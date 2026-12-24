<!-- en: dc3e4280 -->
# डेटा और एडैप्टर जोड़ना

सबसे आम बदलावों का छोटा रूप। लंबा रूप
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step) में है। कोड नहीं लिखा? स्रोत के साथ एक
[रिपोर्ट](Reporting-a-problem.md) भी मदद करती है।

## कोई वाहन

1. `data/vehicles/` की मेल खाती फ़ाइल में हर मॉडल जनरेशन के लिए एक पंक्ति जोड़ें, आख़िरी कॉलम में उसका स्रोत। नया ब्रांड
   पहले `brands.csv` में जाता है।
2. सॉकेट की सही जगह पता हो, तो उसे `data/obd_sockets.csv` में जोड़ें।
3. जनरेटर और टेस्ट चलाएँ:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## कोई फ़ॉल्ट कोड

1. जेनेरिक कोड `tools/dtc/generic.py` और `extended.csv` में हैं, निर्माता के कोड `brand_codes.csv` और `brands.py` में।
2. स्रोत बताएँ। दो स्वतंत्र स्रोत हों तो कोड *confirmed* (पक्का) गिना जाता है, वरना *single* (एक स्रोत), और ऐप यह बताता है।
3. `python tools/gen_dtc.py` चलाएँ। नए टेक्स्ट को सारी भाषाएँ चाहिए, देखें [अनुवाद](Translations.md)।

## कोई कंट्रोल यूनिट

`data/ecus/` में ब्रांड की फ़ाइल में पता, जर्मन और अंग्रेज़ी में नाम और स्रोत के साथ एक पंक्ति जोड़ें। `python tools/gen_ecus.py`
चलाएँ। अगर यूनिट से पूछने पर गाड़ी का अलार्म बज सकता है, तो `alarm` कॉलम में निशान लगाएँ।

## निर्माता के मान

`data/pids/` में Torque ऐप के फ़ॉर्मैट वाली CSV, कुछ अतिरिक्त कॉलम के साथ। हर मान अपना स्रोत बताता है।
`python tools/gen_pids.py` चलाएँ, फिर पैक को किसी रिकॉर्डिंग पर आज़माएँ:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

`data/obdb/` और `data/opendbc/` के मान दूसरे प्रोजेक्ट से आते हैं। उन्हें वहीं सुधारें।

## कोई एडैप्टर

1. ELM327 तक पहुँचने का नया रास्ता `caruspex-link` में `Transport` लागू करता है। K-लाइन केबल `ByteStream` लागू करती है। नेटवर्क
   या CAN इंटरफ़ेस `caruspex-net` में जाता है और आख़िर में ऐसी चीज़ बनता है जो ELM327 की तरह जवाब दे।
2. उसे डिवाइस की नक़ल पर टेस्ट करें।
3. worker में एक job, एक command और कनेक्ट पेज पर विकल्प जोड़ें।
4. उसे वेबसाइट और इस विकी में लिखें, और टेस्ट रिपोर्ट फ़ॉर्म में जोड़ें।

## कोई टेस्ट की गई गाड़ी

`data/tested.json` में सार्वजनिक रिपोर्ट के नंबर के साथ एक एंट्री। फिर `python tools/readme_languages.py` चलाएँ।
