<!-- en: 46830762 -->
# المحوّلات والأنظمة

## ما يعمل وأين

| المحوّل | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 أو OBDLink عبر USB | نعم | نعم | نعم | نعم، بكابل OTG | لا |
| Bluetooth LE | نعم | نعم | نعم | نعم | نعم |
| البلوتوث الكلاسيكي | نعم | نعم | فقط إذا وفّر macOS منفذاً تسلسلياً | نعم | لا |
| واي فاي | نعم | نعم | نعم | نعم | نعم |
| كابل KKL وK+DCAN ‏(خط K) | نعم | نعم | نعم | لا | لا |
| كابل ENET ‏(BMW وMini)، وDoIP | نعم | نعم | نعم | لا | لا |
| وصلات SLCAN | نعم | نعم | نعم | لا | لا |
| SocketCAN | لا | نعم | لا | لا | لا |
| J2534 PassThru | نعم | لا | لا | لا | لا |
| PEAK PCAN وKvaser بتعريف الشركة المصنّعة | نعم | كـ SocketCAN | لا | لا | لا |

"نعم" تعني أن Caruspex يدعمه. أما ما جُرّب فعلاً على سيارة فهو في [السيارات المجرَّبة](Tested-cars.md).

## ما يستطيعه كل واحد

| المحوّل | المحرك (OBD-II) | كل وحدات التحكم | سيارات مجموعة VW القديمة | السرعة |
|---|---|---|---|---|
| ELM327 | نعم | معظم السيارات من نحو 2008 | لا | مقبولة |
| OBDLink ‏(شريحة STN) | نعم | نعم، وبعضها يصل أيضاً إلى شبكات الهيكل في Ford وGM | لا | جيدة |
| كابل KKL | لا | مجموعة VW من نحو 1990 إلى 2004 | نعم | بطيئة، مثل السيارة |
| ENET وDoIP | نعم | نعم | لا | جيدة جداً |
| واجهة CAN | نعم | نعم، وأيضاً VW TP 2.0 | عبر J2534 فقط | جيدة جداً |

## إعداد كل نوع

في الموقع صفحة لكل نوع، مع التعريفات والنصائح والمشكلات المعتادة:

- [ELM327 عبر USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html)، [عبر البلوتوث](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html)، [عبر واي فاي](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink وشرائح STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [كابل KKL](https://senseiissei.github.io/Caruspex/en/kkl.html)، [كابل K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html)، [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html)، [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html)، [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html)، [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html)، [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## حدود معروفة

- **OBDLink MX+ وLX على iPhone**: غير ممكن. يستخدمان البلوتوث الكلاسيكي الذي لا تفتحه Apple إلا للشركات المعتمدة.
- **K+DCAN**: وضع K-Line فقط، لا D-CAN.
- **CAN FD**: عبر SocketCAN وJ2534 فقط.
- **J2534**: اختُبر على تعريف محاكى، وليس بعد على جهاز حقيقي.
- **OBDLink**: اجتاز واحد منها اختبار المحوّل. الطلبات المجمّعة والشبكات الإضافية لم تتأكد على سيارة بعد.
- **عدة برامج في وقت واحد**: المحوّل يخدم برنامجاً واحداً فقط. أغلق برامج التشخيص وتطبيقات الهاتف الأخرى.
