<!-- en: cfdd6d38 -->
# कमांड लाइन

ऐप जो काम विंडो के साथ करता है, `caruspex_cli` वह बिना विंडो के करता है: स्क्रिप्ट, सर्वर और टर्मिनल पसंद करने वालों के लिए।
यह Windows इंस्टॉलर के साथ आता है और Windows, Linux और macOS के लिए अलग आर्काइव के रूप में भी।

## पहले उदाहरण

```bash
# बिना गाड़ी के
caruspex_cli read --demo

# पोर्ट ढूँढें, फिर फ़ॉल्ट और रेडीनेस पढ़ें
caruspex_cli ports
caruspex_cli read --port COM5

# वाई-फ़ाई एडैप्टर, और नेटवर्क केबल वाली BMW
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# PDF रिपोर्ट, जर्मन में
caruspex_cli report --port COM5 --lang de report.pdf
```

Linux पर पोर्ट का नाम `/dev/ttyUSB0` होता है, macOS पर `/dev/cu.usbserial-...`।

## और उदाहरण

```bash
# CSV में लाइव मान: इंजन स्पीड, गाड़ी की स्पीड और कूलेंट, एक मिनट तक हर सेकंड दो बार
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# दूसरे प्रोग्राम के लिए
caruspex_cli read --port COM5 --json

# बिना गाड़ी के KKL केबल जाँचें, फिर पुरानी Volkswagen स्कैन करें
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# किसी मॉडल के लिए निर्माता के मान
caruspex_cli custom --pack "obdb:toyota prius 2018"

# सत्र रिकॉर्ड करें और बाद में दोबारा चलाएँ
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# किसी रिकॉर्डिंग से डेमो के लिए गाड़ी बनाएँ
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# समस्या रिपोर्ट, या ऐसे issue का टेक्स्ट जिसमें वह हो
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# ट्रक
caruspex_cli j1939 --port COM5
```

## हर कमांड और विकल्प

यह `caruspex_cli help` का आउटपुट है:

```text
{{cli-usage}}
```

## जानने लायक बातें

- `clear`, और `j1939 --clear`, फ़ॉल्ट मेमोरी तभी मिटाते हैं जब आप `y` जवाब दें। स्क्रिप्ट के लिए `--yes` यह सवाल छोड़ देता है। पहले पढ़ें कि
  [मिटाने से क्या होता है](Faults-and-what-to-do.md#clearing-faults)। बाक़ी सारी कमांड सिर्फ़ पढ़ती हैं;
  `mcp` के साथ मिटाने की पहले अनुमति देनी होती है।
- `caruspex_cli mcp` [AI प्रोग्रामों](AI-programs.md) के लिए है। टर्मिनल में यह बस इंतज़ार करती है।
- जब `status` और `misfires` पढ़े न जा सकें, तो `ecus --json` उनके लिए कारण के साथ `null` देती है।
- `-v` VIN, सीरियल नंबर और पते छिपा देता है, इसलिए आप उसकी पंक्तियाँ पोस्ट कर सकते हैं। `--include-vin` के साथ वह सब कुछ दिखाता है।
- `log` किसी मौजूदा फ़ाइल को कभी ओवरराइट नहीं करता।
- standard output पर `--json` या CSV हो, तो `-v` की लाइनें error output पर जाती हैं।
- `--did` के साथ `--ids` चाहिए, और `--groups` के साथ `--address`।

## Exit कोड

| कोड | मतलब |
|---|---|
| 0 | सब कुछ हो गया |
| 1 | ग़लत कमांड या विकल्प, या `log` की फ़ाइल पहले से है |
| 2 | पोर्ट या कनेक्शन नहीं खुल सका |
| 3 | एडैप्टर या कंट्रोल यूनिट जवाब नहीं देती, या स्कैन में हर यूनिट से पूछा नहीं जा सका |
| 4 | गाड़ी ने इस सवाल का कोई जवाब नहीं दिया |
| 5 | कनेक्शन टूटने से `log` ख़त्म हुआ, या रिपोर्ट नहीं लिखी जा सकी |

## ऐप के विकल्प

ऐप के अपने विकल्प भी हैं। `caruspex --help` उनकी सूची दिखाता है।

| विकल्प | यह क्या करता है |
|---|---|
| `--demo` | डेमो गाड़ी से जुड़ें |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | शुरू होते ही जुड़ें |
| `--replay <file.jsonl>` | रिकॉर्डिंग चलाएँ |
| `--report <file>` | जुड़ने के बाद रिपोर्ट लिखें, फिर बंद हो जाएँ |
| `--page <name>` | यह पेज खोलें, जैसे `faults` या `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | सिर्फ़ इस बार के लिए |
| `--shot <file.png>`, `--size <WxH>` | विंडो की तस्वीर सेव करें, फिर बंद हो जाएँ |
