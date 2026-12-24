<!-- en: 03184d66 -->
# První připojení

Potřebujete auto, [adaptér](Choosing-an-adapter.md) a asi pět minut. Nemáte po ruce auto? Vezměte si
[demo auto](Demo-car.md).

## Krok za krokem

1. **Najděte zásuvku.** Je na dosah řidiče, obvykle pod palubní deskou poblíž sloupku řízení. Průvodce nastavením
   ukáže obrázek; u {{sockets}} modelových generací zná přesné místo.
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
| Bluetooth LE | Vyhledejte ho a vyberte. Bez párování, kromě OBDLink CX: ten přijme nové zařízení jen v prvních pěti minutách po zasunutí. |
| Klasický Bluetooth | Na počítači ho nejdřív spárujte v nastavení systému, PIN bývá `1234` nebo `0000`. |
| Wi-Fi | Nejdřív se připojte k síti adaptéru. Většina používá adresu `192.168.0.10` a port `35000`, obojí je přednastavené. |
| ENET nebo DoIP | Zapojte kabel, počkejte až minutu na automatickou adresu, zvolte **Síťový kabel** a pole nechte prázdné. |
| CAN rozhraní | Zvolte **CAN rozhraní**, vyberte zařízení a 500 kbit/s. |
| Kabel KKL | Má vlastní stránky v režimu Profesionál, viz [Starší vozy VW a BMW](Older-VW-and-BMW-cars.md). |

## Co se stane po připojení

Caruspex přečte VIN a řekne vám, o jaké auto jde. Pokud odpovídá víc modelů, zeptá se. Auto dostane svůj záznam
v [garáži](Garage-and-backup.md) a Caruspex si zapamatuje adaptér, port a protokol, takže příště to jde rychleji.

Potom na úvodní stránce stiskněte **Načíst vše**. Postupně přečte auto, jeho závady a každou řídicí jednotku. Jen
čte a nic nemění. Na konci můžete vytvořit zprávu o testu, která neobsahuje VIN ani registrační značku.

## Dobré další kroky

- [Závady a co dělat](Faults-and-what-to-do.md)
- [Kontrola zdraví](Health-check.md)
- [Jak se vyznat](Finding-your-way-around.md)

## Když se nepřipojí

Caruspex ukáže krátký kontrolní seznam s tím, co už zjistil. Nejčastější příčiny jsou vypnuté zapalování, chybějící
ovladač USB a jiný program, který adaptér drží. Víc na stránce [Řešení potíží](Troubleshooting.md).
