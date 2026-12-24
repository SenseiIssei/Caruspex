# Security

## Reporting a security hole

Please **not** in a public issue. Use the [private form](https://github.com/SenseiIssei/Caruspex/security/advisories/new) on
GitHub. Only I see it. German and English are fine. What to write and what happens next is in the
[security policy](../../SECURITY.md).

Weaknesses of cars or adapters are for their makers.

## What protects you

- Updates are installed only with a valid signature of one of two keys.
- The program opens no port to the network and runs no code from files or from the internet.
- Requests of your own and typed commands pass a list that only lets reading through.
- Every release can be [checked](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Dependencies are checked against public lists of known holes whenever they change and every week.

## What you can do

- Download only from the [releases page](https://github.com/SenseiIssei/Caruspex/releases).
- Open recordings, value lists and 3D models only from people you trust.
- Unplug the adapter when you are done. Many are open to everybody nearby.
- Keep Caruspex up to date. Only the newest version gets fixes.

## The Cyber Resilience Act

Caruspex is free software, not monetised, and made by a private person. In my reading of this EU law it is therefore not a
product placed on the market, and its duties do not apply. I follow many of them anyway. There is no CE marking and no promise
of support. This is not legal advice.

| Document | What is in it |
|---|---|
| [Scope](../cra/scope.md) | why the law does not apply today |
| [Risk assessment](../cra/risk-assessment.md) | what could go wrong and what is done about it |
| [Requirements](../cra/requirements.md) | every requirement and where it is in the code |
| [Support](../cra/support.md) | what to expect, and what not |
| [User information](../cra/user-information.md) | the information that the law asks for |
| [Emergency plan](../cra/incident.md) | the steps when something happens |
