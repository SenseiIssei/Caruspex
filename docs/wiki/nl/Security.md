<!-- en: 1dedbbbb -->
# Beveiliging

## Een beveiligingslek melden

Alsjeblieft **niet** in een openbaar issue. Gebruik het [vertrouwelijke formulier](https://github.com/SenseiIssei/Caruspex/security/advisories/new)
op GitHub. Alleen ik zie het. Duits en Engels zijn prima. Wat je moet schrijven en wat er daarna gebeurt, staat in het
[beveiligingsbeleid](../../SECURITY.md).

Zwakke plekken in auto's of adapters zijn voor hun fabrikanten.

## Wat jou beschermt

- Updates worden alleen geïnstalleerd met een geldige handtekening van een van twee sleutels.
- Het programma opent geen poort naar het netwerk en voert geen code uit uit bestanden of van internet.
- Eigen verzoeken en getypte commando's gaan langs een lijst die alleen lezen doorlaat.
- Elke release kan [gecontroleerd](Updates-and-verifying-downloads.md#checking-a-download-by-hand) worden.
- Afhankelijkheden worden tegen openbare lijsten met bekende lekken gecontroleerd, telkens als ze veranderen en elke week.

## Wat jij kunt doen

- Download alleen van de [releasepagina](https://github.com/SenseiIssei/Caruspex/releases).
- Open opnames, waardenlijsten en 3D-modellen alleen van mensen die je vertrouwt.
- Trek de adapter eruit als je klaar bent. Veel adapters staan open voor iedereen in de buurt.
- Houd Caruspex bij. Alleen de nieuwste versie krijgt reparaties.

## De Cyber Resilience Act

Caruspex is vrije software, er wordt geen geld mee verdiend en het is gemaakt door een privépersoon. Zoals ik deze EU-wet lees,
is het daarom geen product dat in de handel wordt gebracht, en gelden de verplichtingen ervan niet. Veel ervan volg ik toch.
Er is geen CE-markering en geen belofte van ondersteuning. Dit is geen juridisch advies.

| Document | Wat erin staat |
|---|---|
| [Reikwijdte](../cra/scope.md) | waarom de wet vandaag niet geldt |
| [Risicobeoordeling](../cra/risk-assessment.md) | wat er mis kan gaan en wat eraan gedaan wordt |
| [Eisen](../cra/requirements.md) | elke eis en waar die in de code zit |
| [Ondersteuning](../cra/support.md) | wat je kunt verwachten, en wat niet |
| [Gebruikersinformatie](../cra/user-information.md) | de informatie die de wet vraagt |
| [Noodplan](../cra/incident.md) | de stappen als er iets gebeurt |
