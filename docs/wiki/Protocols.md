# Protocols

You do not need this page to use Caruspex: it finds the protocol by itself. It is for the curious and for hard cases.

| Protocol | Used by | How Caruspex speaks it |
|---|---|---|
| OBD-II over CAN (ISO 15765-4) | almost all cars from 2008 | any adapter |
| ISO 9141-2, ISO 14230-4 (K-line) | many European and Asian cars before 2008 | ELM327, OBDLink |
| SAE J1850 PWM and VPW | older Ford and GM cars | ELM327, OBDLink |
| UDS (ISO 14229) | control units of modern cars | any CAN way, ENET, DoIP |
| KWP1281 | VW group, about 1990 to 2004 | KKL cable |
| KWP2000 (ISO 14230) | VW group and others, about 2000 to 2008 | KKL cable |
| VW TP 2.0 | VW group over CAN, about 2004 to 2012 | ELM327, OBDLink, CAN interface |
| DS2, BMW-FAST | BMW E series | K+DCAN cable in K-line position |
| HSFZ | BMW and Mini from the F series | ENET cable |
| DoIP (ISO 13400) | many cars from about 2016 | network cable |
| SAE J1939 | trucks and buses | ELM327 with this protocol, CAN interface |

## Why some are slow

The K-line sends about 10,000 bits per second, CAN 500,000. KWP1281 even waits for an answer to every single byte. That is
the car, not the adapter.

## A car that must not be asked over CAN

For a Toyota 4Runner of 2003 or 2004 even an attempt over CAN can upset the stability control. In the app, choose the car on
the **Connect** page first, then Caruspex leaves CAN out. On the command line always use `--no-can` for it.

How the protocols are built in the code is on [Architecture](Architecture.md).
