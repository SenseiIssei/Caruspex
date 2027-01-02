# Equations of own values

A list in the CSV format of Torque gives every value an equation. This page lists what Caruspex understands in them. The
operators and the first groups of functions are the ones of Torque. The words, the texts, `COALESCE`, `HAS`, `RESET`, `HOLD`,
`LATCH` and `TMED` are extensions: a list that uses them works in Caruspex, but not in Torque.

Upper and lower case make no difference, except inside a text and in what a text is compared with.

## Bytes and numbers

| Written | Meaning |
| --- | --- |
| `A` to `Z`, `AA` to `ZZ` | the data bytes of the answer. `A` is the first one after the identifier |
| `12`, `0.5`, `.25` | numbers |
| `+ - * /`, `( )` | as usual |
| `a^b` | a to the power of b. The loosest of the operators in this table: `2*3^2` is 36 |
| `a<n`, `a>n` | shift the whole part of a by n bits. **Not a comparison** |
| `a&b`, `a\|b` | bitwise and, or. **Not a condition** |
| `{a:n}`, `BIT(a:n)` | bit n of a |
| `SIGNED(a)`, `SIGNED16(a)`, `SIGNED24(a)`, `SIGNED32(a)` | a as a signed number |
| `INT16(a:b)`, `INT24(a:b:c)`, `INT32(a:b:c:d)` | bytes joined, the highest first |
| `MIN(a:b)`, `MAX(a:b)`, `ABS(a)`, `INT(a)` | `INT` drops the fraction |
| `LOOKUP(a:default:1=x:5~9=y)` | the entry for a, else the default, else a |
| `INTERP(a:x1=y1:x2=y2:...)` | the value of a between the points, on the straight line between two of them |
| `INTERP(a:'name')` | the same with the table `name` of the car |

## Lookup tables with interpolation

`LOOKUP` gives the entry of one key or range. `INTERP` gives the value between two points of a table:

```text
INTERP(a:0=0:64=40:255=100)
INTERP(a:'fuel_level')
```

- Between two points, the result lies on the straight line between them: `y0 + (a - x0) * (y1 - y0) / (x1 - x0)`.
- Below the lowest `x` and above the highest `x`, the result is the `y` of that end point. This holds for every table, also for one whose points lie on the line `y = x`, such as `INTERP(a:0=0:255=255)`: a reading of 300 gives 255.
- The points may be written in any order of `x`. `y` may rise, fall or stay the same from point to point, so a sensor whose output falls as the measured value rises works as entered, for example `INTERP(A/51:0.5=100:4.5=0)`.
- `x` and `y` may be negative or have fractions.
- The result is in the unit of the `y` values. `INTERP` does not convert units.
- If `a` has no value, the result has none either.
- The named form takes the table from `lookupTables` of the car in the Garage, where each table is a list of points `[x, y]`. A table without points, `[]`, gives `a` unchanged, also outside any range.
- A name that the car has no table for, and a table with one point, with two points of the same `x`, or with a point that is not a finite number, give no valid result (`#`).
- Points written in the equation need at least two points.

## Other values

| Written | Meaning |
| --- | --- |
| `val{Name}` | the value with this name or short name |
| `[22C218]` | the value with this ModeAndPID |
| `[0C]`, `[010C]` | the standard PID, here the engine speed: the end of its chain if it has one, otherwise what the car answers. It need not be in the list. An imported definition whose request is this PID can be switched on as the first stage of its chain, and then both spellings read that definition, through the stages after it |
| `BARO()` | the air pressure in psi, see [Air pressure](#air-pressure) |
| `car{TankCapacity}` | the tank size of the car in the Garage, in litres |
| `car{FuelType}` | the fuel of the engine of the car in the Garage: 1 petrol, 2 diesel |
| `car{Displacement}` | the engine size of the car in the Garage, in litres |
| `car{FuelLogConsumption}` | the consumption from the fuel log of the car, from full tank to full tank, in litres per 100 km |
| `car{TankSizeSource}` | where the tank size comes from: 1 entered by the owner, 2 estimated |
| `car{Name}` | the name of the car in the Garage |
| `car{Description}` | the description of the car |
| `car{Note}` | the note of the car |
| `car{Model}` | the model the owner picked, as brand, model and generation separated by `\|` |
| `car{BodyStyle}` | the body style of the car as a number |
| `car{FuelSource}` | the request of the enabled fuel level source chosen for the car; 012F when the chosen source is the standard one |
| `car{ConnectionProtocol}` | the protocol of the last connection to the car that worked |
| `car{LookupTables}` | the named lookup tables of the car, as JSON text |
| `car{Boards}` | the boards of the car, as JSON text |
| `car{OwnValues}` | the values switched off, read along, kept or standing in for others, as JSON text |
| `car{DedicatedAdapters}` | the adapters dedicated to the car, as JSON text |
| `car{XrayModel}` | the path of the 3D model loaded for the car |

What an equation refers to is read along by itself.

`car{...}` reads what is stored for the connected car in the Garage, and sends no request to the car. The value
changes when the setting of the car changes, and it follows the car when another car is connected. A setting that is
not stored for the car gives no value, not 0, and so does a connection to a car that is not in the Garage. All of these
values are also listed as values of their own, under **Settings of the car**, and can be put on a board.

Several values may have the same ModeAndPID or the same name. Then the first one in your list is meant, no matter what
else is ticked, and a value you imported comes before a built-in one. A full name comes before a short one. If that value
is switched off, the formula says so and no other value takes its place. When the values differ, Live values shows a note
below the formula, and the command line lists it as `unclearReferences`. A name that only one value has is always clear.

Built-in values keep their English names in every language, so use those in a formula you want to share. The translated
name works too, while the app is in that language.

### Air pressure

Not every car reports its air pressure, and the air pressure changes with altitude and weather. A fixed pressure in its place would look like a measured one and make values such as boost wrong.

The standard PID [0133] is the barometric pressure in kPa. `BARO()` asks for it once per polling round and converts it to psi. The last pressure the car answered is kept for the whole connection, so a round without an answer to 0133, or an answer of 0 kPa, uses that pressure. A newer answer replaces it. Ending the connection forgets the pressure, and a new connection starts without it.

Until the car has answered 0133 on the current connection, `BARO()` and the formulas that use it show the invalid marker (`#`), never 0. A car whose list of supported PIDs does not include 0133 is not asked for it.

## Conditions

```text
if <condition> then <value> else <value>
```

| Written | Result |
| --- | --- |
| `a lt b`, `a le b`, `a gt b`, `a ge b` | 1 if a is less, less or equal, greater, greater or equal, else 0 |
| `a eq b`, `a ne b` | 1 if both are equal, not equal. Compared exactly |
| `a and b`, `a or b`, `not a` | 1 or 0 |

- A condition is true when it is not 0.
- From loose to tight: `if`, `or`, `and`, `not`, the comparisons, then the operators above. So
  `if A + 1 lt B and not C gt 0 then 1 else 0` needs no parentheses.
- Only the branch that is taken is worked out. `if A gt 0 then B/A else 0` never divides by zero.
- `else if` works. Without `else`, a condition that is not met gives no data.
- `a lt b lt c` is an error. Write `a lt b and b lt c`.
- `LT`, `GT`, `OR` and `IF` are still byte names where a value is due.

## Texts

A text stands in single quotes: `if val{Oil pressure} lt 0.5 and [0C] gt 500 then 'LOW' else 'OK'`.

| Written | Result |
| --- | --- |
| `STR(x)`, `NUM(s)` | a number as text, a text as number |
| `CONCAT(a:b:...)` | all of them as one text |
| `CONTAINS(s:part)` | 1 if the text s contains the text part, else 0 |
| `LEN(s)`, `LOWER(s)`, `UPPER(s)` | length, lower case, upper case |

- Texts are compared character by character, and `'a'` is not `'A'`.
- A number and a text cannot be compared. Convert one of them.
- A quoted result of `LOOKUP` is a text. Where a number is needed, the looked-up input counts, as in Torque.

## No data and no result

| Shown | Meaning |
| --- | --- |
| `-` | no data: a value the equation needs is not there, or the condition is not met and there is no `else` |
| `#` | no valid result: a division by zero, a text in a calculation, a text on a gauge, a bar or in a recording |

| Written | Result |
| --- | --- |
| `COALESCE(a:b:...)` | the first one that is there |
| `HAS(a)` | 1 if a is there, else 0 |

A comparison or condition with a missing value is missing as well, not false.

## Over time

These go on from reading to reading. A value that nothing reads any more starts again, unless you have it kept (below).

| Written | Result |
| --- | --- |
| `AVG(n:x)` | mean of the last n readings |
| `RAVG(x)` | mean of all readings |
| `TAVG(s:x)` | smoothed with a time constant of s seconds |
| `EWMAF(w:x)` | smoothed, w (0 to 1) is the share of the new reading |
| `TMED(s:x)` | median of the last s seconds, with 0 of all readings (at most 65,536). Ignores single spikes |
| `RDLY(n:x)`, `TDLY(s:x)` | the value n readings or s seconds ago |
| `TOT(s:x)` | seconds in which x was not 0, within the last s seconds, with 0 in total |
| `INTEGRAL(x)` | x added up over the seconds |
| `RATE(x)` | change per second |
| `RMIN(x)`, `RMAX(x)`, `RMIN(s:x)`, `RMAX(s:x)` | lowest and highest value so far, or of the last s seconds |
| `SLEW(r:x)` | follows x, but by at most r per second |
| `HOLD(x:freeze)` | x, and while freeze is not 0 the last value before |
| `LATCH(x:take)` | takes x while take is not 0, and gives that value back afterwards |
| `RESET(x:again)` | while again is not 0, everything over time inside x starts from the current reading |

`HOLD` and `LATCH` have no value as long as there is nothing to give back. If the condition of `LATCH` or `RESET` is missing in a
round, it counts as not met: what was gathered stays.

```text
FuelSmooth = RESET(SLEW(0.05:TMED(30:val{Raw fuel})):val{Ignition on})
AtStop     = LATCH(val{Fuel level}:val{Speed} lt 1)
Steady     = HOLD(val{Fuel level}:val{Sensor fault})
```

### Keeping it for the next time

The button beside such a value on the live values page has the switch **Go on from here next time**. Then the total, the mean or
the held value is saved for this car when the measurement ends, and every two minutes while it runs. The next measurement of the
same car goes on from there, also after the app was closed.

- The time in between does not count: a total, an integral and `SLEW` go on where they were. Readings of a time window
  grow older and drop out.
- With another car or a changed equation it starts again.
- At most 10,000 readings of a time window are kept per function.
- It is a file on your device (`kept_values.json`). Switching it off, or taking the car out of the garage, deletes what was saved.

### Fuel level smoothing with fill detection

On some vehicles, for example a van with an unfiltered tank sender, the fuel level has no filtering and jumps as the
vehicle bounces, turns corners, accelerates or brakes. Smoothing the fuel level helps, but strong smoothing is very slow
to show a fill: at 0.05 percentage points per second, going from 20 % to 80 % takes 20 minutes. The functions over time
can detect a fill and start the smoothing again, so that the value follows the level up and then goes on smoothing from
there.

Add this smoothing formula as a stage in the car's `[012F]` override chain. Inside a chain stage, `INPUT()` is the value
coming into this stage, whether from the vehicle or from another fuel source. `FuelReference` and `FuelFillTime` are
local helpers belonging to this stage, and `FuelSmooth` is the result that the stage passes on.

```text
FuelReference = TMED(120:INPUT())
FuelFillTime  = RESET(TOT(0:1):if HAS(INPUT()) then (if INPUT() - val{FuelReference} gt 25 then 0 else 1) else 1)
FuelSmooth    = RESET(SLEW(0.05:INPUT()):val{FuelFillTime} gt 10)
```

- `FuelSmooth` is the smoothed level. It follows `INPUT()` by at most 0.05 percentage points per second, unless it is
  started again.
- `FuelReference` is the median of `INPUT()` over the last 120 seconds. While the level rises during a fill, the median
  still holds the readings from before, so `INPUT()` gets ahead of it. When the level stays at the new value, the median
  moves to it once more than half of its window has the new value, about a minute later. The stage cannot refer to its own
  output, so the reference is a median of `INPUT()` and not `FuelSmooth`.
- `FuelFillTime` counts the seconds in which `INPUT()` is more than 25 percentage points above `FuelReference`. As soon as
  the difference is 25 or less, or the reading is missing, its `RESET` sets the count back to 0.
- While `FuelFillTime` is above 10 seconds, `FuelSmooth` starts again with every reading and follows `INPUT()` through the
  fill. When `FuelReference` catches up after the fill, `FuelFillTime` goes back to 0, and `FuelSmooth` goes on smoothing
  from the new level.
- A spike of a few seconds, from a bump, a corner or braking, does not last the 10 seconds, so `FuelSmooth` is not
  started again.
- A fill that is slower than about 25 percentage points per minute does not get 25 points ahead of the median, and is
  not detected. A fill of less than 25 percentage points is not detected either. `FuelSmooth` then moves to the new level
  at its usual pace.
- The numbers can be tuned in the smoothing stage for your vehicle: `120` (the window of the median), `25` (the difference),
  `10` (the seconds) and `0.05` (the pace of the smoothing). A longer window finds slower fills, but keeps the old readings
  longer.

Filling up with the ignition off is the usual case, and then nothing is read during the fill. Leave **Go on from here
next time** off for `FuelSmooth`. Then it starts at the level that is there when the measurement starts again. With the
switch on, it starts at the old level, for example 20 %. `FuelReference` starts at the new level as well, because its
readings are not kept, or have dropped out of their window during the stop. The difference is then 0, nothing starts
`FuelSmooth` again, and it would need about 20 minutes to climb from 20 % to 80 %.

### Scope of RESET

`RESET(expr:cond)` starts again only the functions over time that are written inside `expr`. It does not start again a
separate value that `expr` refers to with `val{...}` or `[...]`, and it does not start again functions over time in
`cond`.

- In the example above, the `RESET` in `FuelSmooth` starts again only the `SLEW` written inside its own expression, not
  the separate local helpers `FuelFillTime` or `FuelReference`.
- The `RESET` in `FuelFillTime` starts again only its own `TOT`.
- If the smoothed input is a separate value, as in `FuelMedian = TMED(30:[012F])` and
  `FuelSmooth = RESET(SLEW(0.05:val{FuelMedian}):...)`, starting `FuelSmooth` again starts again only `SLEW`, which then
  follows the median that still holds the old readings. To start the median again as well, write `TMED` inside the same
  `RESET`: `RESET(SLEW(0.05:TMED(30:[012F])):...)`.

`RESET` starts again on every reading, as long as its condition is not 0. If the condition is missing in a round, it
counts as not met, and nothing starts again.

### Going on from here next time

With **Go on from here next time**, a value goes on where it was when the measurement of the same car starts again.

```text
EngineTime = TOT(0:[0C] gt 0)
FuelUsed   = INTEGRAL([015E] / 3600)
```

- `EngineTime` counts the seconds in which the engine speed `[0C]` is not 0. With the switch on, it is the running time
  of the engine over all measurements of this car. Without it, every measurement starts at 0.
- `FuelUsed` adds up the engine fuel rate `[015E]`, which is in litres per hour, divided by 3600 to get litres per
  second. The result is the fuel used in litres. With the switch on, it goes on from the litres of the measurement
  before.
- The time between two measurements does not count for either of them.

### HOLD and LATCH

```text
Steady = HOLD(val{Fuel level}:val{Sensor fault})
AtStop = LATCH(val{Fuel level}:val{Speed} lt 1)
```

| Reading | Fuel level | Sensor fault | `Steady` | Speed | `AtStop` |
| --- | --- | --- | --- | --- | --- |
| 1 | 60 | 0 | 60 | 0 | 60 |
| 2 | 58 | 0 | 58 | 40 | 60 |
| 3 | 95 | 1 | 58 | 50 | 60 |
| 4 | 57 | 0 | 57 | 0 | 57 |
| 5 | 56 | 0 | 56 | 30 | 57 |

- `HOLD` gives the value, except while its condition is not 0: then it gives the last value from before. `Steady` keeps
  58 while the sensor reports a fault.
- `LATCH` takes the value while its condition is not 0, and gives the value it took last while the condition is 0.
  `AtStop` keeps the level from the last stop while the vehicle moves.
- If the condition of `HOLD` is missing, `HOLD` is missing as well. If the condition of `LATCH` is missing, it counts as
  not met.

### TMED with 0 seconds

`TMED(0:x)` is the median of all readings since the start, at most the last 65,536. Single spikes do not change it, but
it also forgets nothing: after a lasting change it moves to the new value only when more than half of all readings have
it. With **Go on from here next time** the last 10,000 readings are kept for the next measurement as well. For a reference that
follows a change, use a window in seconds, as `FuelReference` does.

### Combining two tanks

Some vehicles have two tanks, or a saddle tank with a sender on each side, and report each tank on its own, in litres or
in percent. The dashboard needs one overall value in litres and one in percent. Derived values, with an empty ModeAndPID
column, work both out from the readings of the two tanks. The overall percent can be set to stand in for the standard
fuel level `012F`. To smooth it with the example above, use `val{FuelPercent}` in place of `[012F]` there.

Two tanks in litres. For example, the BMW 3 Series reports the left and the right half of its tank in litres:
`225949` at `6F1` (extended address `12`, answer at `612`) is "Fuel tank level, left half", and `22594A` at the same
address is "Fuel tank level, right half", both `A/2` in litres (OBDb, CC BY-SA 4.0). Give the two values the names
`TankLeft` and `TankRight`:

```text
FuelLitres  = val{TankLeft} + val{TankRight}
FuelPercent = val{FuelLitres} * 100 / car{TankCapacity}
```

- `FuelLitres` is the fuel in both tanks together.
- `FuelPercent` is that amount as a share of the tank size stored for the car in the Garage (`car{TankCapacity}`),
  so the same equations work for every car with its own tank size. With a tank size of 70 l, 30 l on the left and
  12 l on the right, `FuelLitres` is 42 l and `FuelPercent` is 60 %.
- Without a tank size stored for the car, `FuelPercent` has no value. `FuelLitres` does not need the tank size.
- `FuelPercent` can be set to stand in for `012F`.

Two tanks in percent, with different capacities, for example a main tank of 60 l and an auxiliary tank of 40 l:

```text
FuelLitres  = (val{TankMain} * 60 + val{TankAux} * 40) / 100
FuelPercent = (val{TankMain} * 60 + val{TankAux} * 40) / (60 + 40)
```

- Each percent is turned back into litres with the capacity of its own tank, and the two amounts are added. With the
  main tank at 50 % and the auxiliary tank at 100 %, `FuelLitres` is 70 l and `FuelPercent` is 70 %.
- The plain average of the two percentages, here 75 %, is right only when both tanks have the same capacity.
- Put the capacities of your vehicle in place of 60, 40 and 70. The Garage stores one tank size for the whole car,
  not one for each tank, so the capacity of each tank stays in the equation. When both tanks report litres, as in the
  example above, the tank size of the car is enough.

If one of the tank readings is missing, a sum that needs it is missing as well, and so is a value worked out from that
sum. The result does not drop to the reading of the other tank, which would look like half a tank.

## INTEGRAL(x) gap rule

`INTEGRAL(x)` accumulates `x * dt` only across intervals between consecutive
valid readings of its input. Any gap event closes the open interval and adds
nothing, regardless of how short the gap is:

- adapter disconnect or car switch;
- measurement paused or stopped;
- an exclusive scan or check taking the adapter;
- a failed, missing, or invalid reading of the input;
- an explicit demo-clock jump;
- a backwards clock step.

An input that is no longer requested, for example because the page that needed
it was left, is not a gap: nobody asks for it any more. Its open interval is
closed all the same, so the time it was not requested adds nothing, and a value
that depends on it is invalid while it is not requested. For the distance and
fuel totals, fuel counts as requested only while the fuel source of the car is
requested: the first of `[015E]`, `[0110]`, speed density (`[010B]`, `[010F]`,
`[010C]` with `car{Displacement}`) and `[019D]` that the car has. Another fuel
input that is requested for its own sake, such as `[010C]`, does not make fuel
requested.

In your own formulas there is no time-based gap limit: when the computer sleeps
with the connection open, the whole pause counts as one interval. The distance
and fuel totals below do have one. They leave out every interval longer than
5 seconds, as the trip computer does.

## Override chains

A chain is a list of stages for one value of the car, in the garage under
**Stand-in chains**. Each stage either delivers another value or changes what
comes from the stage before it. The last stage gives the value that the pages,
the recording and the other formulas see.

- `INPUT()` is what goes into the stage. In the first stage that is what the car
  says. The name of the value itself, as `[012F]` in the chain of `[012F]`, means
  the same.
- `RAW(012F)` and `RAW(val{Name})` are the value without its chain.
- `[0105]` reads another standard value and `val{Name}` a calculated one, each
  with its own chain. An own value is read as it is before its chain. What only
  the chain reads is asked along with it.
- In the chain of a value of a truck, `spn{96}` and `RAW(spn{96})` read the other
  values the truck sends. Own formulas outside of such a chain do not have them.
- A chain that gives no value shows none. It never falls back to what the car says.
- An older stand-in for the same value runs before the first stage.
- An imported definition whose request is a standard PID, such as `010C`,
  is offered as the first stage of the chain of that PID, marked as coming
  from that definition and switched off. It is not stored until it is
  switched on, and then it is stored as a stage of the chain. Switched on,
  it stands in for what the car says. A definition turned off for the car is
  not offered. A definition whose header addresses another control unit is
  not offered either; it can still be added by hand as a stage. If several
  imported definitions have the same request, all of them are offered. A
  definition of a pack that is only offered, and not imported, is not
  offered. Switching the stage off or removing it takes the stored stage
  out again. If the switched-on definition gives no value, the PID has
  none. `RAW(010C)` still reads what the car says.
- Chains that read each other in a circle do not run. The others go on.
- **Keep state** saves what a stage or a helper holds over time, as described
  above for own values.
- A chain never asks a control unit that can set off the alarm.
- Values that come out of a chain stay away from the AI assistant.

## Derived fuel car settings

When `car{FuelType}` is set in the garage, three read-only fuel constants are
derived automatically:

- `car{AirFuelRatio}` (petrol: 14.7, diesel: 14.5)
- `car{FuelDensity}` in kg/l (petrol: 0.745, diesel: 0.832)
- `car{FuelCO2}` in kg CO2/l (petrol: 2.37, diesel: 2.65)

## Built-in fuel economy, remaining fuel, and distance to empty values

Distance and fuel totals follow the gap rule above, with a limit of 5 seconds, and
accumulate continuously in the worker whenever the needed readings are being
fetched, independent of whether a trip is defined or started. Totals are saved
per car and excluded from the AI assistant.

- `val{FuelRate}` (l/h): computed in priority order from `[015E]`, `[0110]`
  with `car{AirFuelRatio}` and `car{FuelDensity}`, speed density
  (`[010B]`, `[010F]`, `[010C]`, `car{Displacement}`), `spn{183}`, or
  `[019D]`. `[010C]` below 300 rpm reports 0 l/h. A reading older than 5 seconds
  is not used.
- Distance and fuel totals: `val{DistanceTrip}`, `val{DistanceSinceReset}`,
  `val{DistanceAllTime}`, `val{FuelUsedTrip}`, `val{FuelUsedSinceReset}`,
  `val{FuelUsedAllTime}`.
- A page or board that shows one of them, or a formula that reads it, asks for
  speed, fuel rate and fuel level as far as the value needs them and the car
  has them. Nothing is asked for them otherwise, unless **Collect fuel and
  distance data** is on for the car.
- Economy variants (km/l): `val{FuelEconomyInstantCalculated}`,
  `val{FuelEconomyRecentTime}` (5 s), `val{FuelEconomyTimeWindow}` (30 min
  measured time), `val{FuelEconomyRecentDistance}` (100 km),
  `val{FuelEconomyRecentFuel}` (2x `car{TankCapacity}`),
  `val{FuelEconomyRecent}` (fuel window when `car{TankCapacity}` is set,
  falling back to 500 km), `val{FuelEconomyTrip}`,
  `val{FuelEconomySinceReset}`, `val{FuelEconomyAllTime}`,
  `val{FuelEconomyFuelLog}`, and `spn{185}` (J1939 PGN 65266, bytes 4..5,
  1/512 km/l). They count only the time in which speed and fuel rate were both
  read.
- `val{FuelEconomy}` is the economy to expect: `spn{185}` where a truck sends it,
  otherwise `val{FuelEconomyRecent}`. For the first 50 km after a start the
  long-term average of the car fills that up: the saved total from 50 km on, or
  the fuel log, or the saved total from 5 km on. Before that there is no value.
- Fuel cost (reusing the mixed-tank fuel price from the car's fuel log):
  `val{FuelPrice}`, `val{TripFuelCost}`, `val{FuelCostPerKmInstant}`,
  `val{TripFuelCostPerKm}`.
- Remaining fuel and distance to empty: `val{FuelRemaining}`
  (`[012F] * car{TankCapacity} / 100`, rejecting `[012F]` outside 0..100
  without clamping, and for at most 5 minutes after the last reading) and
  `val{DistanceToEmpty}` (`val{FuelRemaining} * val{FuelEconomy}`, reporting 0 km when fuel is 0 and
  unavailable when fuel > 0 with infinite economy).
- Fuel below empty: `val{FuelBelowEmpty}` (l, negative),
  `val{FuelBelowEmptyPercent}` (share of `car{TankCapacity}`) and
  `val{DistanceBelowEmpty}` (km) count from the moment `[012F]` reaches the gauge
  reading at empty (0 %, or what the Garage says) until the tank is filled or the
  connection ends. Above empty they are 0. They have no value when the level was
  already empty at the start, when it fell by more than 10 points at once, or
  after a gap in fuel or distance. Filled means two readings at least 3 points
  above empty with the engine below 300 rpm.
  `val{FuelReserveBelowEmpty}` is the most fuel this tank ever gave below empty,
  learned at the end of each count or entered in the Garage.
  `val{FuelReserveRemainingBelowEmpty}` and
  `val{DistanceReserveRemainingBelowEmpty}` (times `val{FuelEconomy}`) say what
  would be left of it, only below empty and never under 0. All are estimates: the
  car can stop sooner than the number says. A chain of `[012F]` cannot read the
  counts, because they start from it.
- Saved trips and fuel log of the garage: `val{DistanceSavedTrips}`,
  `val{FuelUsedSavedTrips}`, `val{FuelCostSavedTrips}`,
  `val{FuelEconomySavedTrips}`, `val{FuelCostFuelLog}`. They stay away from the
  AI assistant.
- Counters since the car was new: `val{VehicleLifetimeDistance}`,
  `val{VehicleLifetimeFuel}`, `val{VehicleLifetimeEconomy}`,
  `val{VehicleRecentEconomy}`, and `val{TruckFuelEconomy}` of the truck check.
  They have a value once the app has read the counters or done the check, until
  another car is connected. Showing them asks the car for nothing.
- Traction battery: `val{BatteryHealth}` (%), `val{BatteryPower}` (kW, as the
  pack counts it), `val{BatteryCellSpread}` (V), `val{BatteryCharge}` (%),
  `val{BatteryTemperature}` (°C), from the readings of the battery page, of a
  board with values of the pack, or of the used car check. A health or a cell
  voltage of 0 counts as not measured yet.
- Current trip: `val{TripIdleTime}` (s), `val{TripIdleFuel}` (l),
  `val{TripIdleFuelRate}` (l/h), `val{TripCO2}` (kg), `val{TripCO2PerKm}`
  (g/km), `val{TripAvgSpeed}`, `val{TripMovingAvgSpeed}`, `val{TripMaxSpeed}`
  (km/h), as the trip computer has them. Without a trip they have no value.
