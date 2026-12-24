# Vehicles and coverage

## The short answer

- **Engine data and faults** work on every car with OBD-II or EOBD: in the US from 1996, in Europe petrol from 2001 and
  diesel from 2004.
- **All control units** depend on the make and the year, see [Control units](Control-units.md#which-way-reaches-what).
- **Older cars** of the VW group from about 1990 work with a KKL cable.
- **Motorcycles** from Euro 5 work with an adapter cable for their plug, **trucks and buses** over SAE J1939.
- Cars without a diagnostic socket are in the catalog too, and Caruspex says that there is nothing to connect.

The page **Vehicles** in Pro mode tells you for each model which socket it has, where it is and which way works. It also
checks a VIN.

<img src="../screenshot-vehicles.png" alt="Vehicle catalog" width="800">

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

[docs/coverage.md](../coverage.md) is a German list for maintainers that `tools/coverage.py` writes by itself. It shows for
which share of the generations something is there: model from the VIN, dimensions, engine codes, maker values, control
units, maker codes and socket. The *weighted* columns count each generation as often as it is on the road, so a common
car matters more than a rare one. Below that is a list of gaps, most useful first.

## Something is missing or wrong?

Tell me with a [report](Reporting-a-problem.md), or add it yourself:
[Adding data and adapters](Adding-data-and-adapters.md).
