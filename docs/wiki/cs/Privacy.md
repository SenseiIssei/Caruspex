<!-- en: 1b4bbed6 -->
# Soukromí

Caruspex pracuje ve vašem zařízení. Žádný účet, žádný cloud a žádné sledování.

## Co se ukládá ve vašem zařízení

| Co | Kdy |
|---|---|
| Nastavení | vždy |
| Garáž: VIN, kontroly, stav tachometru, skeny, jízdy, vaše poznámky | po připojení auta |
| Kalibrační data: údaje snímačů, které jste vybrali, bez data, místa a VIN | jen pokud to pro auto zapnete |
| Záznamy, soubory CSV, zprávy | jen když je uložíte |
| Soubor protokolu | jen když ho zapnete |
| Zprávy o pádu a problému | jen po pádu nebo když je sami vytvoříte |

**Otevřít umístění úložiště** v nastavení ukáže složku, **Smazat všechna data** ji vyprázdní.

## Co jde přes internet

- **Kontrola aktualizací**, jen po vašem souhlasu. Ptá se GitHubu na nejnovější verzi. Jako každý web i GitHub vidí
  vaši IP adresu. O vás ani o autě se nic neposílá.
- Od verze 0.42 existuje ještě jeden požadavek, a to jen když si v palubním počítači vyberete zemi pro cenu paliva. Caruspex pak nejvýše jednou denně stáhne malý soubor s průměrnými cenami všech zemí ze svého webu, který běží na GitHubu. Vybraná země se neodesílá. GitHub vidí vaši IP adresu a verzi Caruspexu.
- **Hlášení o problému nebo soubor z celé kontroly**, jen když stisknete **Odeslat anonymně** nebo **Odeslat soubor**. Jde na můj server v Německu a tam se smaže nejpozději po 30 dnech, kopie pro opravu chyby nejpozději po 180 dnech. Server vidí vaši IP adresu a neukládá ji.
- **Nic dalšího samo od sebe.** Tlačítka jako *Nahlásit na GitHubu* jen otevřou váš prohlížeč.
- **Co to nakonec bylo?** zůstává ve vašem zařízení. Když stisknete **Sdílet**, nejdřív uvidíte text. Pak ho anonymně pošlete na můj server, nebo otevřete GitHub či svůj poštovní program; tyto dvě cesty anonymní nejsou. VIN v něm není.
- **[Programy s AI](AI-programs.md)**, jen pokud si nějaký nastavíte: Caruspex předá své odpovědi tomuto programu a většina
  programů je posílá dál výrobci AI. VIN je v nich zkrácený.
- Adaptéry s Wi-Fi a síťové kabely zůstávají ve vaší místní síti.
- Od verze 0.42 se i verze pro iPhone z TestFlight nejdřív zeptá, než začne hledat aktualizace. Pro TestFlight platí pravidla Applu.

## Než něco pošlete dál

| Soubor | Obsahuje |
|---|---|
| Zpráva o testu | žádný VIN a žádnou registrační značku |
| Hlášení problému | VIN bez posledních sedmi znaků, žádná sériová čísla, žádné adresy, navíc použité stránky a tlačítka |
| Sdílený záznam | VIN bez posledních číslic, bez denního času |
| Diagnostická zpráva, záloha garáže, soubor protokolu | **celý VIN** |

Úplná stránka o soukromí je na [webu](https://senseiissei.github.io/Caruspex/en/privacy.html).
