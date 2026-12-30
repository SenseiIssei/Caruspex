# Live values

## The page

**Live values** (Pro mode) shows what the sensors measure right now. Caruspex asks the car which values it has, so you only
see what your car offers.

<img src="../screenshot-live.png" alt="Live values with a chart" width="800">

- Tick values to draw them in one chart, search or filter the rest.
- Every value has its minimum, average and maximum.
- **Your own warning limits**: when a value crosses one, a message appears on every page, with a tone if you like.
- **Save the last minutes** keeps up to ten minutes afterwards, even when no recording was running.
- **Save recording** saves the values, **Save value list** saves which values the car offers.
- Fewer values at once means faster values. Cars on the K-line are slow by design.

## All values

**All values** shows everything your car delivers, with name, number and unit, in full screen. The button is on the start page,
in beginner mode too. You do not have to pick anything first.

- Only the values on the screen are asked for. When you scroll, it moves on with you.
- A value the car does not give three times in a row disappears. The last line says how many are hidden, and **Ask again**
  brings them back.

Some older cars say that they have no values and still send a few. Caruspex then asks for the usual ones itself. This way has
not been tried on a real car yet.

## Values of the maker

Besides the standard values there are packs for single makes and models, for example oil temperature, tyre pressure or
battery cells. Most come from the free project OBDb and are offered by themselves when your car is recognised.

Some engines give a few values only in their *extended diagnostic session*. In Pro mode Caruspex opens it just to read them,
marks these values with **Session 03** and goes back afterwards. It can be switched off in the settings.

You can also load a list in the CSV format of the app Torque. Caruspex only sends lines from it that **read**, and only to
the usual diagnostic addresses. It leaves out other lines and says why.

Such a list can bring formulas with conditions, texts, totals and means, see [Equations](../equations.md). A table of
points straightens a sender that reads unevenly, for example the one in the fuel tank. For a value that
adds up or smooths over time you choose whether it goes on from there at the next measurement of this car.

The button beside such a value sets it up for this car: switch it off for good, read it along with every measurement, or use
it as a standard value. If your car does not give the fuel level the standard way, your own value then fills the tile, the
boards and the trip computer. A value worked out from others reads those by itself.

A formula can also use what the garage knows about the car, for example `car{TankCapacity}` for the size of the tank. All names
are in [Equations](../equations.md).

## When a sensor reads wrong

The fuel gauge of some cars says half full when the tank is not. If you know which reading belongs to which amount, a table of
points puts it right. Caruspex can collect such points while you drive and refuel. That is off until you switch it on for the
car, under [Calibration](Garage-and-backup.md#calibration) in the garage.

## Boards

Your own instruments, up to six boards per car. Each value can be a number, a round gauge, a bar or a line of its history.
Only what is on the screen is asked from the car.

## Driving mode

Large values for a glance. It can watch for new faults every 30 seconds and read warnings aloud with the voice of the
device. The windscreen display mirrors the picture, for a phone lying on the dashboard at night.

> Set it up while parked. A passenger can operate it, the driver never.

## More measuring pages

| Page | What it does |
|---|---|
| Trip computer | distance, consumption, cost and driving style; the trip is kept in the garage. Fuel and engine size are stored for each car |
| Power | times for 0 to 100 km/h, 80 to 120 km/h, 0 to 60 mph, the quarter mile and braking, on closed roads only |
| Compare drives | shows a saved drive with its lowest and highest values, or lays two over each other, for example before and after a repair. In a single drive you can give a moment a name with **Mark point**, jump back to it and save the values around it as a file |
| Statistics | minimum, average and maximum of the running measurement |

Consumption that the car does not report itself is calculated from the air mass and is only an estimate.
