<!-- en: 1dedbbbb -->
# Zabezpečení

## Nahlášení bezpečnostní díry

Prosím **ne** do veřejného issue. Použijte [soukromý formulář](https://github.com/SenseiIssei/Caruspex/security/advisories/new)
na GitHubu. Vidím ho jen já. Němčina i angličtina jsou v pořádku. Co napsat a co bude dál, popisují
[bezpečnostní zásady](../../SECURITY.md).

Slabiny aut nebo adaptérů patří jejich výrobcům.

## Co vás chrání

- Aktualizace se instalují jen s platným podpisem jedním ze dvou klíčů.
- Program neotevírá žádný port do sítě a nespouští žádný kód ze souborů ani z internetu.
- Vlastní dotazy a psané příkazy procházejí seznamem, který propustí jen čtení.
- Každé vydání lze [zkontrolovat](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Závislosti se porovnávají s veřejnými seznamy známých děr při každé změně a každý týden.

## Co můžete udělat vy

- Stahujte jen ze [stránky vydání](https://github.com/SenseiIssei/Caruspex/releases).
- Záznamy, seznamy hodnot a 3D modely otevírejte jen od lidí, kterým věříte.
- Po skončení adaptér vytáhněte. Mnoho z nich je otevřených komukoli v okolí.
- Udržujte Caruspex aktuální. Opravy dostává jen nejnovější verze.

## Akt o kybernetické odolnosti

Caruspex je svobodný software, který nevydělává peníze a tvoří ho soukromá osoba. Podle mého výkladu tohoto zákona EU
proto nejde o výrobek uvedený na trh a jeho povinnosti se na něj nevztahují. Mnoho z nich přesto dodržuji. Neexistuje
žádné označení CE ani slib podpory. Tohle není právní rada.

| Dokument | Co v něm je |
|---|---|
| [Rozsah](../cra/scope.md) | proč se zákon dnes nepoužije |
| [Posouzení rizik](../cra/risk-assessment.md) | co by se mohlo pokazit a co se s tím dělá |
| [Požadavky](../cra/requirements.md) | každý požadavek a kde je v kódu |
| [Podpora](../cra/support.md) | co čekat a co ne |
| [Informace pro uživatele](../cra/user-information.md) | informace, které zákon vyžaduje |
| [Havarijní plán](../cra/incident.md) | kroky, když se něco stane |
