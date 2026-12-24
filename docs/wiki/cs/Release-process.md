<!-- en: 7be16d1a -->
# Postup vydání

Vydání dělám jen já, správce projektu. Tato stránka ukazuje jak, abyste věděli, odkud balíčky pocházejí.

1. `bash tools/release.sh <version>` připraví větev: verzi, seznam změn v němčině a angličtině, všechny kontroly,
   balíčky, zkušební spuštění a nové snímky obrazovky. Nic nezveřejňuje.
2. Z větve se stane pull request jako každý jiný.
3. Po sloučení odešlu tag `v<version>`. Vydání spustí jen tag.
4. CI sestaví balíčky na Windows, Linuxu a macOS, každý nainstaluje a spustí.
5. Úloha vydání počká na audit závislostí a sanitizery. Zkontroluje verzi, podepíše aktualizační balíčky a všechno
   zveřejní s kontrolními součty, záznamem o původu sestavení a soupisy součástí.
6. Aplikace pro Android se podepisuje ve vlastní úloze. Aplikace pro iPhone jde do TestFlight.

Pull requesty ani forky nikdy nevidí podpisový klíč.

## Co z toho mají uživatelé

- Aktualizace přijímá jen balíčky podepsané jedním ze dvou klíčů zabudovaných v aplikaci.
- Soubor si může ověřit každý, viz [Aktualizace a ověření stažených souborů](Updates-and-verifying-downloads.md).

Seznamy změn všech verzí jsou v [changelog](../../changelog), kontrolní seznam je v
[docs/cra/release-checklist.md](../cra/release-checklist.md).
