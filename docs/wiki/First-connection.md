# First connection

You need the car, an [adapter](Choosing-an-adapter.md) and about five minutes. No car at hand? Take the
[demo car](Demo-car.md).

## Step by step

1. **Find the socket.** It is within reach of the driver, usually under the dashboard near the steering column. The setup
   assistant shows a drawing; for {{sockets}} model generations it knows the exact spot. The drawing always shows a car with the
   steering wheel on the left. If yours is on the right, look on that side.
2. **Plug in the adapter.**
3. **Switch the ignition on.** The engine may run but does not have to.
4. In Caruspex open **Connect** and press **Find adapters**. Caruspex lists what it found on USB and Bluetooth.
5. **Click your adapter.** Caruspex tries the protocols of the car one after the other.

<img src="../screenshot-connect.png" alt="The Connect page" width="700">

On the very first start an assistant leads you through the same steps. Every step can be skipped, and the assistant can be
opened again from the settings and from the Connect page.

## By kind of adapter

| Adapter | What to do |
|---|---|
| USB | Plug it into the computer; leave the port on automatic. |
| Bluetooth LE | Search and pick it. No pairing, with two exceptions: the OBDLink CX only accepts a new device in the first five minutes after it was plugged in, and the [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) asks for six digits. |
| Classic Bluetooth | On a computer pair it in the system settings first, the PIN is usually `1234` or `0000`. On an iPhone this works only with the OBDLink MX+, see [Phones and tablets](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Join the network of the adapter first. Most use the address `192.168.0.10` and port `35000`, which is preset. Leave it as it is, then Caruspex also tries other known addresses in this network. |
| ENET or DoIP | Connect the cable, wait up to a minute for an automatic address, choose **Network cable** and leave the field empty. |
| ENET with its own Wi-Fi | Join its network. On a phone choose **ENET over Wi-Fi**, on a computer **Network cable**. On the iPhone type in the address of the car. |
| CAN interface | Choose **CAN interface**, pick the device and 500 kbit/s. [Some sticks](Adapters-and-systems.md#can-sticks-listen-first) listen first and take the bit rate of the car. |
| CAN interface with Wi-Fi | Join its network, choose **CAN interface over Wi-Fi** and check the address. Most use `192.168.4.1:23`. |
| KKL cable | Has its own pages in Pro mode, see [Older VW and BMW cars](Older-VW-and-BMW-cars.md). |

If Caruspex does not know the name of a Bluetooth device, it asks whether this is your OBD adapter. Say yes only if it is the one in
the socket. Lamps and printers from nearby can stand in the list too.

## What happens after connecting

Caruspex reads the VIN and tells you which car it is. When several models fit, it asks. The car gets its entry in the
[garage](Garage-and-backup.md), also [without a VIN](Garage-and-backup.md#cars-without-a-vin), and Caruspex remembers adapter, port and protocol, so the next time is faster.

Then press **Read everything** on the start page. It reads the car, its faults and every control unit in turn. It only
reads and changes nothing. If a step gets no answer, it goes on with the next one after a while. At the end you can make a test report, which leaves out the VIN and the number plate.

## Good next steps

- [Faults and what to do](Faults-and-what-to-do.md)
- [Health check](Health-check.md)
- [Finding your way around](Finding-your-way-around.md)

## If it does not connect

Caruspex shows a short checklist with what it has found out already. The most common reasons are an ignition that is off, a
missing USB driver and another program that holds the adapter. More on [Troubleshooting](Troubleshooting.md).
