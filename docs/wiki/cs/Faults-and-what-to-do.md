<!-- en: 018936df -->
# Závady a co dělat

## Paměť závad

Stránka **Paměť závad** přečte, co mají řídicí jednotky uložené, a vysvětlí to srozumitelně.

<img src="../screenshot-faults.png" alt="Paměť závad s vysvětlením" width="800">

U každého kódu vidíte:

- jestli je **uložený**, **předběžný** nebo **trvalý** a která řídicí jednotka ho nahlásila,
- jak je to naléhavé, na každé stránce stejně. Nejnaléhavější závada je nahoře a už rozbalená,
- běžné příčiny, co si můžete zkontrolovat sami, a přibližné rozmezí ceny,
- kde v autě se díl nachází.

| Druh | Význam |
|---|---|
| Předběžná | Zaznamenaná jednou, zatím nepotvrzená. Kontrolka ještě nesvítí. |
| Uloženo | Potvrzená. Kontrolka motoru obvykle svítí. |
| Trvalá | Nelze ji smazat ručně. Auto ji odstraní samo, až si ověří, že závada zmizela. |

Některá auta, například od Fordu, vypisují i každý kód, jehož test jen ještě neproběhl. To nejsou závady, takže je Caruspex
vynechává.

U brzd, řízení, airbagu a ABS vám Caruspex neslibuje, že můžete jet dál. To chybový kód vědět nemůže.

Kódy výrobců, například P1xxx, znamenají u každé značky něco jiného. Caruspex používá význam pro značku, kterou
rozpoznal. Pokud význam uvádí jen jeden zdroj, řekne to.

## Co dělat?

Tato stránka roztřídí všechno, co Caruspex našel, do tří kroků:

| Krok | Význam |
|---|---|
| **Hned zastavit** | Nejezděte dál, vypněte motor, přivolejte pomoc. |
| **Brzy do servisu** | Jet dál můžete, ale v příštích týdnech to nechte prohlédnout. |
| **Počká** | Do příští prohlídky, nebo se to vyřeší samo. |

U každého bodu je napsáno proč, co to může stát a co říct v servisu. Z diagnostické zásuvky nelze poznat, jestli
kontrolka motoru *bliká* nebo jestli svítí červená výstražná kontrolka, proto se vás na to ptají dvě políčka.

<img src="../screenshot-todo.png" alt="Co dělat, roztříděné do tří kroků" width="800">

> Chybový kód pojmenovává příznak, ne vždy vadný díl. Brzdy, airbagy a řízení patří do rukou odborníků.

## Mazání závad

Caruspex se před mazáním zeptá a potom paměť znovu přečte.

- **Smazání není oprava.** Závada, jejíž příčina trvá, se vrátí.
- Zároveň se vynulují **testy připravenosti**. Dokud auto neabsolvuje několik jízd, může u emisního testu neprojít.
- Freeze frame, který ukazuje okamžik vzniku závady, se ztratí. Nejdřív si uložte [zprávu](Reports-and-recordings.md).
- **Smazat důsledně** to zkouší několikrát. Počet pokusů je v nastavení.

Jednu řídicí jednotku lze smazat jen tehdy, když ji našel poslední sken, viz [Řídicí jednotky](Control-units.md).

### Drží oprava?

Po smazání si garáž kódy pamatuje. Po každém čtení stránka závad řekne, co se s nimi stalo: vrátily se, zatím neotestované
nebo se zatím nevrátily. Také se zeptá **Co to nakonec bylo?** Vyberete díl a odpověď zůstane u auta. Když se kód vrátí,
uvidíte, co to bylo minule. Pokud chcete, odpověď sdílíte: odejde jen kód, typ auta, díl a vaše věta. Až to poví dost lidí,
Caruspex ukáže, co daný kód většinou byl.

## Nákladní vozy

U nákladních vozů a autobusů Caruspex čte aktivní i dřívější závady přes SAE J1939 včetně kontrolek, které k nim patří.

## Lexikon

**Lexikon chybových kódů** v režimu Profesionál vysvětluje kódy i bez auta. Hledejte podle kódu nebo slova, například
`P0301` nebo "oxygen sensor", a filtrujte podle značky. Obecné kódy jsou také na
[webu](https://senseiissei.github.io/Caruspex/en/dtc/index.html), každý na vlastní stránce.

## Uložení seznamu

Seznam lze uložit jako CSV a všechno dohromady jako [zprávu](Reports-and-recordings.md).
