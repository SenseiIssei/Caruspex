# Safety and limits

Caruspex is a free hobby project without any warranty, as the [MIT licence](../../LICENSE) says. You use it at your own risk.

## Rules for you

- **Never operate it while driving.** Set it up while parked. A passenger can watch the values.
- Do anything that makes the car do something only with the car parked and secured, and only on cars you may work on.
- Caruspex does not replace a workshop. Brakes, airbags and steering belong in trained hands.
- Leave the high-voltage system of electric cars alone.

## What Caruspex can change in a car

Everything else only reads.

| What | Where | Limits |
|---|---|---|
| Clear fault codes | Fault memory, control units, K-line pages | asks first; a single control unit only if the last scan found it |
| Output test | KKL cable | asks first; only engine, air conditioning and central electrics; moves real parts |
| Basic setting of the throttle | KKL cable | asks first; only the engine over KWP1281, only blocks 060 and 098 |

The command line tool can only clear, and does so without a question, because the command is the decision.

Commands typed by hand and lists of your own values can only read. Some values need the extended diagnostic session, which
Caruspex opens only to read them, see [Live values](Live-values.md#values-of-the-maker).

## What this version does not do

It does not code control units and writes no adaptation values.

## What it never does

- flashing control units or writing into their memory
- mileage, immobiliser, keys, airbag and crash data, tachographs
- coding brakes or steering
- switching off emission control
- getting around the protected access of a control unit, collecting or guessing access codes

This will not change, and pull requests that add it are closed. Much of it is illegal in many countries.

## Limits of the result

- A fault code names a symptom, not always the cause.
- Meanings can come from a single source, and then the app says so.
- Most cars and adapters are not confirmed on a real car yet, see [Tested cars](Tested-cars.md).
- Clearing is not a repair and can make an emissions test fail for a while.
