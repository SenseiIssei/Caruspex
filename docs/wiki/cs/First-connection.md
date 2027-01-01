<!-- en: 3b5147e8 -->
# První připojení

Potřebujete auto, [adaptér](Choosing-an-adapter.md) a asi pět minut. Nemáte po ruce auto? Vezměte si
[demo auto](Demo-car.md).

## Krok za krokem

1. **Najděte zásuvku.** Je na dosah řidiče, obvykle pod palubní deskou poblíž sloupku řízení. Průvodce nastavením
   ukáže obrázek; u {{sockets}} modelových generací zná přesné místo. Obrázek vždy ukazuje auto s volantem vlevo. Pokud ho máte
   vpravo, hledejte na té straně.
2. **Zasuňte adaptér.**
3. **Zapněte zapalování.** Motor může běžet, ale nemusí.
4. V Caruspexu otevřete **Připojit** a stiskněte **Hledat adaptéry**. Caruspex vypíše, co našel na USB a Bluetooth.
5. **Klikněte na svůj adaptér.** Caruspex zkouší protokoly auta jeden po druhém.

<img src="../screenshot-connect.png" alt="Stránka Připojit" width="700">

Při úplně prvním spuštění vás stejnými kroky provede průvodce. Každý krok lze přeskočit a průvodce můžete znovu
otevřít v nastavení a na stránce Připojit.

## Podle druhu adaptéru

| Adaptér | Co dělat |
|---|---|
| USB | Zapojte ho do počítače; port nechte na automatickém výběru. |
| Bluetooth LE | Vyhledejte ho a vyberte. Bez párování, se dvěma výjimkami: OBDLink CX přijme nové zařízení jen v prvních pěti minutách po zasunutí a [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) se ptá na šest číslic. |
| Klasický Bluetooth | Na počítači ho nejdřív spárujte v nastavení systému, PIN bývá `1234` nebo `0000`. Na iPhonu to funguje jen s OBDLink MX+, viz [Telefony a tablety](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Nejdřív se připojte k síti adaptéru. Většina používá adresu `192.168.0.10` a port `35000`, obojí je přednastavené. Nechte to tak, jak to je, a Caruspex zkusí i další známé adresy v této síti. |
| ENET nebo DoIP | Zapojte kabel, počkejte až minutu na automatickou adresu, zvolte **Síťový kabel** a pole nechte prázdné. |
| ENET s vlastní Wi-Fi | Připojte se k jeho síti. V telefonu zvolte **ENET přes Wi-Fi**, na počítači **Síťový kabel**. Na iPhonu zadejte adresu auta. |
| Rozhraní CAN | Zvolte **Rozhraní CAN**, vyberte zařízení a 500 kbit/s. [Některé adaptéry](Adapters-and-systems.md#can-sticks-listen-first) nejdřív poslouchají a převezmou přenosovou rychlost auta. |
| Rozhraní CAN s Wi-Fi | Připojte se k jeho síti, zvolte **Rozhraní CAN přes Wi-Fi** a zkontrolujte adresu. Většina používá `192.168.4.1:23`. |
| Kabel KKL | Má vlastní stránky v režimu Profesionál, viz [Starší vozy VW a BMW](Older-VW-and-BMW-cars.md). |

Když Caruspex nezná název zařízení Bluetooth, zeptá se, jestli je to váš adaptér OBD. Potvrďte to jen tehdy, je-li to ten v
zásuvce. V seznamu mohou být i lampy a tiskárny z okolí.

## Co se stane po připojení

Caruspex přečte VIN a řekne vám, o jaké auto jde. Pokud odpovídá víc modelů, zeptá se. Auto dostane svůj záznam
v [garáži](Garage-and-backup.md), i [bez VIN](Garage-and-backup.md#cars-without-a-vin), a Caruspex si zapamatuje adaptér, port
a protokol, takže příště to jde rychleji.

Potom na úvodní stránce stiskněte **Načíst vše**. Postupně přečte auto, jeho závady a každou řídicí jednotku. Jen
čte a nic nemění. Když některý krok nedostane odpověď, po chvíli pokračuje dalším. Na konci můžete vytvořit zprávu o testu, která neobsahuje VIN ani registrační značku.

## Dobré další kroky

- [Závady a co dělat](Faults-and-what-to-do.md)
- [Kontrola zdraví](Health-check.md)
- [Jak se vyznat](Finding-your-way-around.md)

## Když se nepřipojí

Caruspex ukáže krátký kontrolní seznam s tím, co už zjistil. Nejčastější příčiny jsou vypnuté zapalování, chybějící
ovladač USB a jiný program, který adaptér drží. Víc na stránce [Řešení potíží](Troubleshooting.md).
