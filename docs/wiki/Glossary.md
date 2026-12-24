# Glossary

The app has a glossary too, under **Knowledge**.

## Faults

| Word | Meaning |
|---|---|
| DTC | *Diagnostic trouble code*: a fault code such as P0301. The first letter is the area: P drivetrain, C chassis, B body, U network. |
| Pending fault | Seen once and not confirmed yet. The lamp is still off. |
| Permanent fault | Cannot be cleared by hand. The car removes it when its own test has passed again. |
| MIL | *Malfunction indicator lamp*: the engine light. |
| Freeze frame | The values at the moment a fault appeared. |
| Readiness monitors | Self-tests of the emission parts. After clearing they start again and need some driving. |
| Drive cycle | A drive in which the car can complete its self-tests. |
| Mode 06 | The results of the car's own component tests, with limits. |
| Misfire | The mixture in a cylinder did not burn. A flashing engine light warns of it, because it can destroy the catalytic converter. |

## Values

| Word | Meaning |
|---|---|
| PID | *Parameter ID*: the number of a live value, for example 0C for engine speed. |
| STFT, LTFT | Short and long term *fuel trim*: how much the engine corrects the mixture, in percent. |
| Lambda | The ratio of air to fuel. 1 is ideal for a petrol engine. |
| SOC | *State of charge* of a battery. |
| SOH | *State of health*: what is left of the battery's original capacity, as the car estimates it. |

## Car and network

| Word | Meaning |
|---|---|
| ECU | *Electronic control unit*: one of the many small computers in a car. |
| VIN | *Vehicle identification number*, 17 characters. |
| OBD-II, EOBD | The diagnostic standard that every newer car has to follow, and its European version. |
| CAN | The network that connects the control units. |
| CAN FD | A faster CAN with longer messages. |
| K-line | A slow single wire for diagnosis in older cars. |
| Gateway | The control unit between the diagnostic socket and the other networks. |
| UDS | *Unified Diagnostic Services*: the language of modern control units. |
| KWP1281, KWP2000 | Older diagnostic languages, mostly of the VW group. |
| J1939 | The network standard of trucks and buses. |
| DoIP | Diagnosis over a network cable. |

## Adapters

| Word | Meaning |
|---|---|
| ELM327 | The chip, or its many copies, in most cheap adapters. |
| STN | The chip in OBDLink adapters, which understands more than an ELM327. |
| KKL cable | A USB cable with a direct line to the K-line, also called VAG 409.1. |
| ENET cable | A network cable for BMW and Mini. |
| J2534, PassThru | A standard for the drivers of professional interfaces on Windows. |
| Bluetooth LE | *Low Energy*: the newer Bluetooth without pairing, and the only one that an iPhone opens to every app. |

## Workshop

| Word | Meaning |
|---|---|
| Basic setting | The control unit learns the end stops of a part, for example of the throttle. |
| Adaptation | A stored correction value in a control unit. This version of Caruspex only reads it. |
| Output test | The control unit moves its parts one after another, so that you can hear or see them. |
| Coding, flashing | Changing the setup or the program of a control unit. This version cannot code, and Caruspex never flashes. |
