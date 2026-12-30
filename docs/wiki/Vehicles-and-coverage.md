# Vehicles and coverage

## The short answer

- **Engine data and faults** work on every car with OBD-II or EOBD: in the US from 1996, in Europe petrol from 2001 and
  diesel from 2004. For other countries see [Japan, China and Korea](#japan-china-and-korea).
- **All control units** depend on the make and the year, see [Control units](Control-units.md#which-way-reaches-what).
- **Older cars** of the VW group from about 1990 work with a KKL cable.
- **Motorcycles** from Euro 5 work with an adapter cable for their plug, **trucks and buses** over SAE J1939.
- Cars without a diagnostic socket are in the catalog too, and Caruspex says that there is nothing to connect.

The page **Vehicles** in Pro mode tells you for each model which socket it has, where it is and which way works. It also
checks a VIN.

<img src="../screenshot-vehicles.png" alt="Vehicle catalog" width="800">

## Japan, China and Korea

| Built for | Standard diagnosis for engine data and faults |
|---|---|
| Japan | New models since October 2008, older models still in production and imports since September 2010. It is called J-OBD II there and uses the same socket and the same protocols. |
| China | Mandatory since 2008, for all petrol cars sold since the middle of 2009. |
| Korea | Petrol cars step by step from 2005 and all of them from 2007, as the environment ministry planned it in 2004. |

- **Older cars** may have the same socket and still not answer. Trying costs nothing: reading changes nothing in the car.
- **Cars built for Japan** have a frame number such as `NHP10-1234567` instead of a VIN with 17 characters. The VIN check on
  the page **Vehicles** knows many of them and names brand and model. The model year is not in the number.
- **Electric cars** do not have to give standard values. What works with them is on
  [Battery and electric cars](Battery-and-electric-cars.md).
- **The official inspection** uses its own devices, in Japan since October 2024 also over this socket. Caruspex does not replace
  it. The [health check](Health-check.md) shows beforehand whether faults are stored. Unplug your adapter before the inspection.
- So far nobody has reported a test with a car built for one of these countries. Your
  [test report](Tested-cars.md#add-your-car) would be the first.

## In numbers

| What | How many |
|---|---:|
| Brands | {{brands}} |
| Model generations | {{generations}} |
| Generations with the exact spot of the socket | {{sockets}} |
| Control units known by name | {{units}} |
| Brand families of these control units | {{unit-families}} |

The numbers are counted from the current source code, so they can be a little ahead of the newest release.

## Being in the catalog is not the same as being tested

| Level | What it means |
|---|---|
| In the catalog | Caruspex knows the model, its socket and its protocol. |
| Data available | There are control unit addresses, maker codes or maker values for it, from free sources. |
| Tested | Somebody tried Caruspex on this car and reported it, see [Tested cars](Tested-cars.md). |

Much of the data comes from the United States. A maker may use a code differently on a car for another market.

## Reading the coverage list

[docs/coverage.md](../coverage.md) is a list for maintainers that `tools/coverage.py` writes by itself. It shows for
which share of the generations something is there: model from the VIN, dimensions, engine codes, maker values, control
units, maker codes and socket. The *weighted* columns count each generation as often as it is on the road, so a common
car matters more than a rare one. Below that is a list of gaps, most useful first.

## Something is missing or wrong?

Tell me with a [report](Reporting-a-problem.md), or add it yourself:
[Adding data and adapters](Adding-data-and-adapters.md).
