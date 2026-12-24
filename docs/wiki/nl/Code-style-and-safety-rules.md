<!-- en: e91fa862 -->
# Codestijl en veiligheid

## Veiligheidsregels

Ze gelden voor alles wat met een auto praat en staan in een pull request niet ter discussie.

- **Lezen is de standaard.** Verbinden, scannen en uitlezen veranderen nooit iets in de auto.
- **Wat de auto iets laat doen, vraagt eerst**, in gewone taal, en start nooit vanzelf.
- **Overleg eerst met mij** over coderen en het schrijven van adaptatiewaarden. Zonder dat geen pull request daarvoor.
- **Nooit** flashen, in het geheugen schrijven of remmen of besturing coderen.
- **Nooit** iets rond de startonderbreker, sleutels, kilometerstand, airbag- en ongevalsgegevens, tachografen of het
  uitschakelen van de emissieregeling, ook niet verborgen of om te testen.
- **Nooit** beveiligde toegang omzeilen, of toegangscodes verzamelen of raden.
- **Houd de timing aan.** De pauzes die echte regeleenheden nodig hebben, blijven.
- **Privégegevens blijven privé.** Geen VIN, plaats of naam verlaat het apparaat zonder dat de gebruiker daar iets voor doet.

## Huisregels

- Kleine pull requests: één reparatie of één functie.
- Commentaar legt uit *waarom*, niet wat de volgende regel doet.
- Gewone woorden in de interface. Die richten zich tot een auto-eigenaar, niet tot een technicus.
- Zeg eerlijk wat getest is en wat niet.
- Geen lange streepjes (U+2014 en U+2013) in code, commentaar en teksten.
- Geen code uit GPL-projecten of zonder duidelijke licentie.
- Een nieuwe afhankelijkheid heeft een permissieve licentie nodig. Draai daarna `python tools/gen_notices.py`.

## Rust en TypeScript

- `cargo fmt`, en geen waarschuwingen van `clippy`.
- Fouten zijn `Result<T, String>` met een melding die de gebruiker kan lezen.
- `unsafe` alleen waar het besturingssysteem het vereist, in de modules die het al hebben.
- Een parser mag nooit crashen (panic), wat de auto ook antwoordt.
- Actions in workflows zijn vastgezet op een commit, met de versie in een commentaar.

Meer in [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) en [crates/README.md](../../crates/README.md).
