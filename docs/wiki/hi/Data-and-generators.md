<!-- en: bbd42c89 -->
# डेटा और जनरेटर

Caruspex का ज्ञान टेक्स्ट फ़ाइलों में रहता है। Python स्क्रिप्ट उन्हें Rust टेबल में बदलती हैं, जो प्रोग्राम में शामिल होती हैं।
**`generated` फ़ोल्डर की कोई फ़ाइल कभी न बदलें**: उसका स्रोत बदलें और जनरेटर चलाएँ। CI दोनों को मिलाता है।

| डेटा | स्रोत | जनरेटर |
|---|---|---|
| फ़ॉल्ट कोड, वजहें, जाँचें | `tools/dtc/` | `tools/gen_dtc.py` |
| वाहन, सॉकेट की जगहें | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| कंट्रोल यूनिट के पते | `data/ecus/` | `tools/gen_ecus.py` |
| निर्माता के मानों के पैक | `data/pids/` | `tools/gen_pids.py` |
| OBDb और opendbc के मान | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| इंजन कोड | `data/engines/` | `tools/gen_engines.py` |
| VIN के निर्माता कोड | `data/wmi/` | `tools/gen_wmi.py` |
| माप (आकार) | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| कारों के चीनी, जापानी और कोरियाई नाम | `data/names/` | `tools/gen_names.py` |
| 3D व्यू के लिए बॉडी के आकार | `data/shapes/` | `tools/gen_shapes.py` |
| रिकॉल | सरकारी एजेंसियाँ | `tools/gen_recalls.py` |
| टेस्ट की गई गाड़ियाँ | `data/tested.json` | `tools/readme_languages.py` |

हर फ़ाइल के कॉलम उसके जनरेटर के ऊपर समझाए गए हैं।

## डेटा के नियम

- **हर पंक्ति को स्रोत चाहिए**, और स्रोत मुफ़्त होना चाहिए: public domain, CC0, CC BY, CC BY-SA या कोई उदार (permissive) लाइसेंस।
- निर्माता के सॉफ़्टवेयर, पेड डेटाबेस, पेड मानकों, फ़ोरम, लीक हुए दस्तावेज़ों या GPL प्रोजेक्ट से कुछ नहीं।
- तथ्य लें, शब्द नहीं। टेक्स्ट Caruspex के अपने हैं।
- CC BY-SA वाला डेटा अपने लाइसेंस के साथ अलग फ़ोल्डर में रहता है।
- ग़लत फ़ॉर्मूला न होने से भी बुरा है। स्रोत पक्का न हो, तो मान छोड़ दें।

देखे गए सारे स्रोत, बेकार वाले भी, [docs/code-sources.md](../code-sources.md) में हैं।

## नेटवर्क

जनरेटर ऑफ़लाइन चलते हैं। सिर्फ़ `--fetch` वाले अपने स्रोत से `.cache` फ़ोल्डर में डाउनलोड करते हैं। महीने में एक बार एक
workflow स्रोतों पर नई बातें देखता है और एक issue खोलता है।
