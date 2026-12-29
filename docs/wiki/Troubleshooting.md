# Troubleshooting

Try the [demo car](Demo-car.md) first. If it works, Caruspex is fine and the problem is between the computer and the car.

## The quick checklist

1. Is the ignition **on**? Most control units sleep otherwise.
2. Is the adapter pushed in all the way? Does its light come on?
3. Is another diagnostic program or a phone app using the adapter? Close it.
4. Unplug the adapter, wait ten seconds, plug it back in.
5. Try the other order of protocols in the [settings](Settings.md#connection-and-measuring).

## The adapter is not found

### No port appears

- Some cables only charge. Try another one.
- Windows: open the Device Manager. Under **Ports (COM and LPT)** the adapter should appear. If it is under *Other devices*,
  the driver is missing. FTDI and CH340 usually come by themselves; for CP210x and PL2303 get it from the maker of the chip.
- Linux: your user has to be in the group `dialout`, see [Installation](Installation.md#linux).

### Bluetooth

- Bluetooth LE adapters are not paired in the system, only searched for in Caruspex. The OBDLink CX and the
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) ask for pairing when you connect.
- The adapter connects but does not answer: close other OBD apps. On Android remove the pairing, plug the adapter in again and
  pair it once more.
- Classic adapters are paired in the system first, the PIN is usually `1234` or `0000`.
- An adapter only talks to one device. Switch off Bluetooth on the phone that used it before.
- iPhone: pair the OBDLink MX+ in the iPhone settings first, it needs the version from TestFlight. Other adapters with classic Bluetooth, like the OBDLink LX, cannot work, see
  [Phones and tablets](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Join the network of the adapter first. "No internet" is normal there.
- Most use `192.168.0.10:35000`. If you leave that as it is, Caruspex also tries other known addresses, but only in the
  network your device is in. If yours has a different one, type it in.
- iPhone: allow access to the local network. Android: stay in the network although it has no internet.

## The adapter answers, the car does not

- Ignition on? Then start the engine once: some cars only answer then.
- Is it a car with OBD-II at all? See [Vehicles and coverage](Vehicles-and-coverage.md).
- A clone may lack the protocol of your car. The **Adapter** page in Pro mode tests it.
- VW, Audi, Seat and Skoda before about 2004 often need a [KKL cable](Older-VW-and-BMW-cars.md).
- Is the fuse of the diagnostic socket or the cigarette lighter blown? Then the adapter has no light either.

## A CAN stick says that the bus is silent

- Is the ignition on? A sleeping car sends nothing.
- Many newer cars say nothing at the socket until they are asked. Press **Connect at 500 kbit/s**.
- If you picked a bit rate and the car runs at the other one, Caruspex sends nothing and names the right one.

## The connection breaks off

- Over Bluetooth and Wi-Fi Caruspex tries to connect again by itself, every minute after the first four tries. A button ends
  it.
- USB: no hub, another cable. Bluetooth and Wi-Fi: move the computer closer.
- Raise **Patience with the adapter** in the settings for a slow clone.
- When the ignition goes off, many cars end the conversation. That is normal. Caruspex then asks less and less often and stops
  after 15 minutes.

## A network cable finds nothing

- After plugging in, wait up to a minute until the computer has an address that starts with `169.254`.
- A firewall may block the search. Type in the address of the car, or allow Caruspex in the local network.

## Live values are slow or missing

- Tick fewer values. Cars on the K-line manage only a few per second.
- The car decides which values it gives. What is not in the list, it does not offer.

## The start is refused by the system

Windows and macOS warn because the packages have no paid certificate. What to click is on
[Installation](Installation.md#windows).

## Nothing helps

Make a recording and [report the problem](Reporting-a-problem.md).
