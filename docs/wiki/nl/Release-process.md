<!-- en: 7be16d1a -->
# Releaseproces

Alleen ik, de beheerder, maak releases. Deze pagina laat zien hoe, zodat je weet waar de pakketten vandaan komen.

1. `bash tools/release.sh <version>` bereidt een branch voor: versie, wijzigingenlijst in het Duits en Engels, alle controles,
   pakketten, een rooktest en nieuwe schermafbeeldingen. Het publiceert niets.
2. De branch wordt een pull request zoals elk ander.
3. Na de merge push ik de tag `v<version>`. Alleen een tag start de release.
4. De CI bouwt de pakketten op Windows, Linux en macOS, installeert elk en start het.
5. De releasetaak wacht op de audit van de afhankelijkheden en op de sanitizers. Ze controleert de versie, ondertekent de
   updatepakketten en publiceert alles met checksums, herkomstbewijs van de build en materiaallijsten.
6. De Android-app wordt in een aparte taak ondertekend. De iPhone-app gaat naar TestFlight.

Pull requests en forks krijgen nooit een ondertekeningssleutel te zien.

## Wat gebruikers eraan hebben

- De updater accepteert alleen pakketten die ondertekend zijn met een van de twee sleutels die in de app zijn ingebouwd.
- Iedereen kan een bestand controleren, zie [Updates en downloads controleren](Updates-and-verifying-downloads.md).

De wijzigingenlijsten van alle versies staan in [changelog](../../changelog), de checklist staat in
[docs/cra/release-checklist.md](../cra/release-checklist.md).
