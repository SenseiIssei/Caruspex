# Faults and what to do

## The fault memory

The page **Fault memory** reads what the control units have stored and explains it in plain words.

<img src="../screenshot-faults.png" alt="Fault memory with explanations" width="800">

For each code you see:

- whether it is **stored**, **pending** or **permanent**, and which control unit reported it,
- how urgent it is, the same on every page. The most urgent fault is on top and already open,
- common causes, what you can check yourself and a rough cost range,
- where the part sits in the car.

| Kind | Meaning |
|---|---|
| Pending | Seen once, not yet confirmed. The warning lamp is still off. |
| Stored | Confirmed. The engine light is usually on. |
| Permanent | Cannot be cleared by hand. The car removes it after it has seen for itself that the fault is gone. |

Some cars, for example from Ford, also list every code whose test has only not run yet. Those are no faults, so Caruspex leaves
them out.

For brakes, steering, airbag and ABS Caruspex does not promise that you can keep driving. A fault code cannot know that.

Manufacturer codes such as P1xxx mean something different for each brand. Caruspex uses the meaning for the brand it
detected. Where only one source gives a meaning, it says so.

## What to do?

This page sorts everything Caruspex found into three steps:

| Step | Meaning |
|---|---|
| **Stop now** | Do not drive on, engine off, get help. |
| **Workshop soon** | You can keep driving, but have it looked at in the next few weeks. |
| **Can wait** | Until the next service, or it sorts itself out. |

Each point says why, what it may cost and what to tell the workshop. The diagnostic socket cannot tell whether the engine
light *flashes* or a red warning light is on, so two boxes ask you.

<img src="../screenshot-todo.png" alt="What to do, sorted into three steps" width="800">

> A fault code names a symptom, not always the broken part. Brakes, airbags and steering belong in trained hands.

## Clearing faults

Caruspex asks before it clears and reads the memory again afterwards.

- **Clearing is not a repair.** A fault whose cause is still there comes back.
- It also resets the **readiness monitors**. Until the car has completed several drives, an emissions test can fail.
- The freeze frame, which shows the moment the fault appeared, is lost. Save a [report](Reports-and-recordings.md) first.
- **Persistent clear** tries several times. The number of attempts is in the settings.

A single control unit can only be cleared when the last scan found it, see [Control units](Control-units.md).

### Does the repair hold?

After clearing, the garage remembers the codes. After every read the fault page says what became of them: back, not tested yet
or not back so far. It also asks **What was it in the end?** You pick the part, and the answer stays with the car. If the code comes back, you see what it was the last time. If you like, you share the answer: only the
code, the kind of car, the part and your own sentence go out. Once enough people have told, Caruspex shows what a code
mostly was.

## Trucks

On trucks and buses Caruspex reads the active and the previous faults over SAE J1939, with the lamps that go with them.

## The lexicon

The **Trouble code lexicon** in Pro mode explains codes without a car. Search by code or by word, for example `P0301` or
"oxygen sensor", and filter by brand. The generic codes are also on the
[website](https://senseiissei.github.io/Caruspex/en/dtc/index.html), one page each.

## Saving the list

The list can be saved as CSV, and everything together as a [report](Reports-and-recordings.md).
