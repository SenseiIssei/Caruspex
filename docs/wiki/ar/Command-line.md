<!-- en: cfdd6d38 -->
# سطر الأوامر

تفعل `caruspex_cli` دون نافذة ما يفعله التطبيق بنافذة: للسكربتات والخوادم ولمن يحبون الطرفية. تأتي مع برنامج تثبيت
Windows وكأرشيف مستقل لأنظمة Windows وLinux وmacOS.

## أمثلة أولى

```bash
# دون سيارة
caruspex_cli read --demo

# ابحث عن المنفذ، ثم اقرأ الأعطال والجاهزية
caruspex_cli ports
caruspex_cli read --port COM5

# محوّل واي فاي، وسيارة BMW بكابل شبكة
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# تقرير بصيغة PDF، بالألمانية
caruspex_cli report --port COM5 --lang de report.pdf
```

في Linux يسمى المنفذ `/dev/ttyUSB0`، وفي macOS ‏`/dev/cu.usbserial-...`.

## أمثلة أخرى

```bash
# القيم الحية بصيغة CSV: سرعة المحرك وسرعة السيارة وسائل التبريد، مرتين في الثانية لمدة دقيقة
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# لبرامج أخرى
caruspex_cli read --port COM5 --json

# اختبر كابل KKL دون السيارة، ثم امسح سيارة Volkswagen أقدم
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# قيم الشركة المصنّعة لطراز
caruspex_cli custom --pack "obdb:toyota prius 2018"

# سجّل جلسة وأعد تشغيلها لاحقاً
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# حوّل تسجيلاً إلى سيارة للعرض التجريبي
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# بلاغ عن مشكلة، أو نص Issue يحتوي على بلاغ
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# شاحنة
caruspex_cli j1939 --port COM5
```

## كل الأوامر والخيارات

هذا ناتج الأمر `caruspex_cli help`:

```text
{{cli-usage}}
```

## معلومات يحسن معرفتها

- الأمران `clear` و`j1939 --clear` يمسحان ذاكرة الأعطال فقط بعد أن تجيب بـ `y`. ويتخطى `--yes` السؤال، وهو مخصّص للنصوص البرمجية. اقرأ أولاً
  [ماذا يفعل المسح](Faults-and-what-to-do.md#clearing-faults). كل الأوامر الأخرى تقرأ فقط؛ ومع
  `mcp` يجب السماح بالمسح أولاً.
- الأمر `caruspex_cli mcp` مخصّص [لبرامج الذكاء الاصطناعي](AI-programs.md). وفي الطرفية لا يفعل سوى الانتظار.
- يعطي `ecus --json` القيمة `null` مع ذكر السبب لكل من `status` و`misfires` عندما تتعذّر قراءتهما.
- يُخفي `-v` رقم VIN والأرقام التسلسلية والعناوين، لذلك يمكنك نشر أسطره. ومع `--include-vin` يُظهر كل شيء.
- الأمر `log` لا يكتب فوق ملف موجود أبداً.
- مع `--json` أو CSV على الخرج القياسي تذهب أسطر `-v` إلى خرج الأخطاء.
- الخيار `--did` يحتاج إلى `--ids`، والخيار `--groups` يحتاج إلى `--address`.

## رموز الخروج

| الرمز | المعنى |
|---|---|
| 0 | نجح كل شيء |
| 1 | أمر أو خيار خاطئ، أو أن ملف `log` موجود بالفعل |
| 2 | تعذّر فتح المنفذ أو الاتصال |
| 3 | المحوّل أو وحدة التحكم لا يجيب، أو تعذّر في المسح سؤال كل الوحدات |
| 4 | لم تعطِ السيارة جواباً عن هذا السؤال |
| 5 | انتهى `log` لأن الاتصال انقطع، أو تعذّرت كتابة التقرير |

## خيارات التطبيق

للتطبيق نفسه خيارات أيضاً. يعرضها `caruspex --help`.

| الخيار | ماذا يفعل |
|---|---|
| `--demo` | الاتصال بالسيارة التجريبية |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | الاتصال عند التشغيل |
| `--replay <file.jsonl>` | إعادة تشغيل تسجيل |
| `--report <file>` | كتابة تقرير بعد الاتصال ثم الخروج |
| `--page <name>` | فتح هذه الصفحة، مثلاً `faults` أو `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | لهذا التشغيل فقط |
| `--shot <file.png>`, `--size <WxH>` | حفظ صورة للنافذة ثم الخروج |
