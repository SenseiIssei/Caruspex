<!-- en: 8d2e8137 -->
# Řídicí jednotky

V autě je mnoho malých počítačů. Jednoduchá čtečka se ptá jen motoru. Stránka **Všechny řídicí jednotky** (režim
Profesionál) se zeptá každé, ke které se dostane: ABS, airbagu, přístrojového štítu, klimatizace a dalších.

<img src="../screenshot-ecus.png" alt="Seznam řídicích jednotek se závadami" width="800">

## Sken

1. Připojte se se zapnutým zapalováním a otevřete **Všechny řídicí jednotky**.
2. Spusťte sken. Jen čte.
3. U každé jednotky se zobrazí název, číslo dílu, verze softwaru a závady s druhem poruchy, například zkrat.

Caruspex použije seznam adres rozpoznané značky. Můžete také prohledat všechny obvyklé adresy, to trvá déle. Každý
úplný sken se ukládá v [garáži](Garage-and-backup.md) a porovnává s předchozím.

## Dobré vědět

- **Jednotka, která neodpovídá**, možná prostě není v autě namontovaná, nebo spí. Některé jednotky po dotazu na všechny jednotky
  zhruba pět sekund mlčí. Pokud nějaká, která by tam měla být, chybí, Caruspex počká a zeptá se jí ještě jednou.
- **Doba odpovědi a mlčení**: když jednotka odpověděla až na opakovaný dotaz, mohou její podrobnosti ukazovat, jak dlouho mlčela a
  jak rychle odpovídá, včetně času, který potřebuje adaptér. Toto mlčení není závada.
- **Jednotka, která odmítne**, se zobrazí jako "nelze přečíst", nikdy jako "žádné závady". Výsledek vyjmenuje jednotky, které se nepodařilo přečíst.
- **Když se během skenu přeruší spojení**, jednotky po tomto místě se zobrazí jako "nedotázáno", ne jako "nenamontováno".
- **Auta bez CAN** často dovolí adaptéru ELM327 dosáhnout jen k motoru. Závady motoru, živé hodnoty a připravenost tam fungují i tak.
- **Alarm**: několik aut může spustit alarm, když se zeptáte určité jednotky. Caruspex tuto jednotku vynechá a řekne
  to. Zeptá se jí jen tehdy, když stisknete **Přesto se dotázat**.
- **Další sítě**: s odpovídajícím adaptérem OBDLink se lze dotázat i karosářských jednotek Fordu (MS-CAN) a General
  Motors (SW-CAN).
- **Mazání** funguje po jednotkách a jen u těch, které našel poslední sken. Caruspex se nejdřív zeptá.

## Která cesta kam dosáhne

| Auto | Cesta |
|---|---|
| většina aut přibližně od roku 2008 | ELM327 nebo OBDLink přes CAN (UDS) |
| VW, Audi, Seat, Škoda, přibližně 2004 až 2012 | VW TP 2.0 přes adaptér nebo CAN rozhraní |
| VW, Audi, Seat, Škoda, přibližně 1990 až 2004 | OBDLink, kabel KKL, viz [Starší vozy VW a BMW](Older-VW-and-BMW-cars.md) |
| BMW a Mini od řady F | kabel ENET nebo ELM327 |
| auta s DoIP, přibližně od roku 2016 | síťový kabel; seznamy adres jsou zatím krátké |
| nákladní vozy a autobusy | SAE J1939 |

Podle názvu a adresy je známo {{units}} řídicích jednotek v {{unit-families}} rodinách značek. Některá novější auta
nepustí přes svou bránu (gateway) nikoho kromě nástrojů výrobce. Caruspex se to nesnaží obcházet.
