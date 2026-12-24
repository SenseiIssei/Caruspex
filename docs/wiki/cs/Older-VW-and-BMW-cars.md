<!-- en: 9d8f9f58 -->
# Starší vozy VW a BMW

Tyto stránky jsou pro auta starší než diagnostika přes CAN. Najdete je v režimu Profesionál pod **Starší auta
(K-Line)** a místo ELM327 používají kabel se sériovým čipem. Fungují na počítači, ne na telefonu.

## VW, Audi, Seat a Škoda s kabelem KKL

Kabel KKL (VAG 409.1) dosáhne na každou řídicí jednotku aut přibližně z let 1990 až 2004. Caruspex mluví KWP1281 i
KWP2000 a sám zjistí, který z nich jednotka používá.

| Stránka | Co dělá |
|---|---|
| První test na autě | krok za krokem zkontroluje kabel i auto, jen čte, nejlepší místo, kde začít |
| Řídicí jednotky přes KKL | sken, závady, měřicí bloky |
| Škrticí klapka | základní nastavení škrticí klapky |
| Adaptace a testy akčních členů | čte adaptační kanály, spouští test akčních členů |

### Nastavení kabelu

1. Pokud můžete, vezměte kabel s originálním čipem FTDI. Nejlevnější klony ztrácejí bajty.
2. Ve Windows nastavte **latency timer** portu na 1 ms: Správce zařízení, Porty, váš kabel, Nastavení portu, Upřesnit.
3. Zapojte ho přímo do počítače, bez USB rozbočovače, a zavřete ostatní diagnostické programy.
4. Vyzkoušejte ho bez auta: `caruspex_cli kklcheck --port COM3`

### Co je omezené a proč

- **Základní nastavení** škrticí klapky: jen přes KWP1281, jen pro motor, jen bloky 060 a 098. Přes KWP2000 a
  TP 2.0 je zavřené, protože není doložený žádný bezpečný postup. Ve verzích před 0.32 ho prosím přes tyto protokoly
  nepoužívejte.
- **Test akčních členů**: jen pro motor (01), klimatizaci (08) a centrální elektriku (09). Hýbe skutečnými díly,
  takže pro airbag, brzdy, řízení a všechno ostatní zůstává zavřený.
- **Adaptační kanály** se jen čtou. Špatná hodnota ve špatném kanálu může auto vyřadit z provozu.

Všechno, co hýbe nějakým dílem, se nejdřív zeptá. Auto zaparkujte, motor vypněte a ruce nedávejte do motorového prostoru.

## BMW řady E přes K-linku

S **kabelem K+DCAN** v poloze K-linka se stránka **BMW přes K-Line** dotazuje řídicích jednotek E36 až E90 přibližně
do března 2007 přes DS2, KWP2000 a BMW-FAST. Sken trvá asi půl minuty.

- Zobrazí se jednotky se svou identifikací a závadami. BMW k těmto kódům žádné texty nezveřejňuje, takže většina jsou
  holá čísla.
- Mazání je možné po dotazu. Kódování, adaptace a testy akčních členů tu nejsou.
- Poloha D-CAN na kabelu není podporovaná.

> Tato část byla zatím testována jen proti simulovaným autům, ne na skutečném BMW. [Zpráva](Reporting-a-problem.md) pomůže.

Pro BMW a Mini od řady F použijte kabel ENET nebo ELM327, viz [Řídicí jednotky](Control-units.md).

Více o kabelech: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
