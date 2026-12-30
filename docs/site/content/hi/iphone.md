# iPhone और iPad पर Caruspex

ऐप मुफ़्त है और Apple के TestFlight से जाँचा जा रहा है। यह अभी App Store में नहीं है।

[TestFlight पर शामिल हों](https://testflight.apple.com/join/R3R5avF2)

## इसे कैसे पाएँ

1. Apple का मुफ़्त ऐप [TestFlight](https://apps.apple.com/app/testflight/id899247664) इंस्टॉल करें। Caruspex को iOS 15 या नया चाहिए।
2. उसी डिवाइस पर [निमंत्रण](https://testflight.apple.com/join/R3R5avF2) खोलें और वहीं से Caruspex इंस्टॉल करें।
3. Caruspex शुरू करें। अंदर मौजूद डेमो कार बिना अडैप्टर के चलती है।

नए वर्शन TestFlight से आते हैं। हर टेस्ट वर्शन 90 दिन चलता है।

## कौन से अडैप्टर चलते हैं

| चलता है | नहीं चलता |
|---|---|
| Bluetooth LE, जैसे Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | क्लासिक Bluetooth: PIN वाले सस्ते प्लग, OBDLink LX |
| Wi-Fi अडैप्टर | USB, KKL और नेटवर्क केबल |
| OBDLink MX+, असली के साथ अभी आज़माया नहीं गया, नीचे देखें | |

iOS एक बार Bluetooth और एक बार लोकल नेटवर्क की अनुमति माँगता है। अडैप्टर के अनुसार Caruspex को इनमें से एक चाहिए।

अडैप्टर को iOS की सेटिंग में पेयर न करें, Caruspex उसे खुद ढूँढ लेता है। केवल OBDLink CX और WiCAN पेयरिंग माँगते हैं।

अपवाद है **OBDLink MX+**: पहले इसे iPhone की सेटिंग्स में Bluetooth के अंतर्गत पेयर करें, फिर Caruspex में खोजें। TestFlight वाला संस्करण इसे इस्तेमाल कर सकता है, पर असली MX+ के साथ इसे अभी किसी ने आज़माया नहीं है। फ़ोर्क और खुद बनाए गए संस्करण इसे इस्तेमाल नहीं कर सकते, उसके लिए आपको खुद OBDLink से पूछना होगा।

अब तक ऐप iPhone पर Bluetooth LE के ज़रिए एक असली कार से कनेक्ट हुआ है। एक [टेस्ट रिपोर्ट](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) सबकी मदद करती है, तब भी जब कुछ न चले।
