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
| `MIN(a:b)`, `MAX(a:b)`, `CLAMP(x:lo:hi)`, `ABS(a)`, `INT(a)`, `ROUND(a)`, `MOD(a:b)` | `CLAMP` keeps `x` within `lo` to `hi` (`lo <= hi`); `INT` drops the fraction; `ROUND` rounds to the nearest integer (half away from zero); `MOD` gives the remainder in `[0, b)` for `b > 0` |
| `EXP(a)`, `LN(a)`, `SQRT(a)`, `SIN(a)`, `COS(a)`, `TANH(a)`, `ACOS(a)` | e^a, natural log (a > 0), square root (a >= 0), sine and cosine in radians, hyperbolic tangent, inverse cosine in radians (-1 <= a <= 1) |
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
- A type marker can be placed before inline points: `INTERP(a:'linear':0=0:10=100)` (the default) or `INTERP(a:'step':0=0:10=100)`. A step curve returns the `y` of the lower point between two points, and at an interior point the `y` of the point before it. A quoted word followed by `)` is still a table name, so a table named `step` works as `INTERP(a:'step')`.
- The named form takes the table from `lookupTables` of the car in the Garage, where each table is either a list of points `[x, y]` (linear) or an object `{"points": [[x, y], ...], "interp": "step"}` (`"linear"` when omitted). A table without points, `[]`, gives `a` unchanged, also outside any range.
- A name that the car has no table for, and a table with one point, with two points of the same `x`, or with a point that is not a finite number, give no valid result (`#`).
- Points written in the equation need at least two points.

## Other values

| Written | Meaning |
| --- | --- |
| `val{Name}` | the value with this name or short name |
| `[22C218]` | the value with this ModeAndPID |
| `[0C]`, `[010C]` | the standard PID as the car answers it, here the engine speed. It need not be in the list. A value that stands in for the PID is not used here, read it by its name with `val{Name}` |
| `BARO()` | the air pressure in psi |
| `TIME()` | seconds since the app started (in demo vehicle packs, the simulation time in seconds) |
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
- Only the branch that is taken is worked out. `if A gt 0 then B/A else 0` never divides by zero. Stateful functions in an untaken if branch, an unused COALESCE argument, or an unmatched LOOKUP entry do not advance. Both sides of and and or are evaluated every step.
- `else if` works. Without `else`, a condition that is not met gives no data.
- `a lt b lt c` is an error. Write `a lt b and b lt c`.
- `LT`, `GT`, `OR` and `IF` are still byte names where a value is due.

## Texts

A text stands in single quotes: `if val{Oil pressure} lt 0.5 and [0C] gt 500 then 'LOW' else 'OK'`.

| Written | Result |
| --- | --- |
| `STR(x)`, `NUM(s)` | a number as text, a text as number (returns the carried number of a `LABEL`, otherwise reads the number written in the text) |
| `LABEL(n:s)` | a value that displays as the text `s` and carries the number `n` for arithmetic, number comparisons and `NUM` |
| `CONCAT(a:b:...)` | all of them as one text |
| `CONTAINS(s:part)` | 1 if the text s contains the text part, else 0 |
| `LEN(s)`, `LOWER(s)`, `UPPER(s)` | length, lower case, upper case |

- Texts are compared character by character, and `'a'` is not `'A'`.
- A number and a text cannot be compared, except for a text from `LABEL`, which compares by its number. Convert one of them.
- A quoted result of `LOOKUP` is a text. In calculations, the looked-up input counts, as in Torque. `NUM` reads the number written in that text, and comparing it with a number is an error. For example, with A = 1, `NUM(LOOKUP(A::1='10':2='20'))` gives 10 and `LOOKUP(A::1='10':2='20') + 1` gives 2. Use `LABEL(n:'text')` when the entry should carry a number `n` for calculations, `NUM` and comparisons.

- A custom value carries the flag `Is Text` in its saved CSV file: `true` or `false`. The value dialog uses it to offer text-valued standard PIDs before any live reading. A custom value saved without this column loads unchanged, and the app works out from its formula whether it gives a text. Standard PIDs keep their own detection.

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
- A chain carries text as well as numbers. A stage `INPUT()` passes a text on
  unchanged, and a source stage or a stand-in can replace a text with a text,
  for example on the fuel system status `[0103]`. The text of the car enters the
  chain like a `LABEL`: the text shown to the user, and the status number the car
  sent. `INPUT() eq 2` and arithmetic such as `INPUT() + 1` use that number.
  Comparing `INPUT()` with the text depends on the language of the app. A `LABEL` or quoted `LOOKUP` result keeps
  its text and its carried number for the next stage. A chain whose stage gives
  such a result shows the text, where it showed the carried number before.
- A stage whose factor is 1 and offset is 0, without a unit conversion between
  different units, passes a text unchanged. Any other factor, offset or unit
  conversion is arithmetic. Arithmetic on a text without a number gives `#`, and
  the stages after it get no value either, never 0. A text that carries a number
  is calculated with that number.
- A chain on `[0103]` replaces its first value. The second fuel system stays as
  the car reports it.
- The live values page shows the text of a text chain end. Its CSV recording
  writes that text in quotes. Line charts leave text values out. Over-time
  functions use the number a text carries; a text without a number is an invalid
  input and stores nothing.
- An older stand-in for the same value runs before the first stage.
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

## Vehicle pack formulas

Demo vehicle packs can use this formula language in `{"formula": "..."}` signals, in an event's `"when"` condition, and in the `at_s`, `disconnect.seconds`, `silence.seconds`, `delay.ms` and `set_signal.value` event fields. Inside a pack formula, `val{name}` reads a pack signal; vehicle-only references (`[...]`, `A` to `ZZ`, `BARO()`, `car{...}`) are not allowed.

Formula signals advance once per fixed simulation step (`"step_s"`, default `0.1` s, range `0.01` to `1` s), with timed events interleaved in time order between steps. A `{"formula": "..."}` object may also appear inline inside `math`, `if` or `steps` signals: it gets an internal step slot (not readable with `val{...}`), runs in dependency order, and inside an `if` branch advances only when that branch is taken. Pack-level named curves live under `"curves"` (`{"points": [...], "interp": "linear" | "step"}`).

Pack signals may attach ordered chain stages under `"then"` (or `"stages"`), using the same `ChainStage` model as Garage override chains: each stage receives the previous value as `INPUT()` and may write a formula directly (`{"formula": "...", "helpers": [...], "factor": 1, "offset": 0, "enabled": true}`) or use the legacy modifier keys (`curve`, `steps`, `noise`, `slosh`, `clamp`, `quantize`, `modulo`, plus top-level `clamp` and `quantize`), which load as formula stages. For any formula signal or chain with stateful or random stages, the chain-end value is stored once per simulation step so `val{...}`, `FEEDBACK(val{...}:start)`, events, replies, and logs all observe the same value.

A pack formula or pack chain end keeps a text result, like Garage override chains: a `LABEL` or quoted `LOOKUP` result keeps its text and the number it carries, and a text without a number stays a text. Other pack formulas read that text with `val{...}` and `FEEDBACK`. A reply with `"encode": "ascii"` sends the text itself. Numeric replies and other numeric consumers use the carried number; a text without a number gives them no value.

The following functions are available only in vehicle pack formulas (they are rejected in own values):

| Written | Result |
| --- | --- |
| `RANDOM([type][:curve=...][:limits=low~high])` | one deterministic draw: `'uniform'` in [0, 1) (default) or `'normal'` (mean 0, std 1), optionally mapped through a named or inline curve `('step':0=0:0.7=1:0.9=2)` and directly restricted to `limits` without clamping |
| `POISSON(mean[:limits=low~high])` | whole-number count for `mean` in 0..1,000,000, directly truncated when `limits` is given |
| `BINOMIAL(n:p[:limits=low~high])` | whole-number successes in `n` tries (0..1,000,000) with probability `p` (0..1) |
| `GAMMA(shape:scale[:limits=low~high])` | positive draw for `shape > 0` and `scale > 0` |
| `KEEP(x:s)`, `KEEP(x:'run')`, `KEEP(x:until=c)` | holds the value of `x` for each `s`-second interval, for the whole run, or until `c` next becomes non-zero |
| `SMOOTHNOISE(x:T)` | linear interpolation between draws of `x` at the start of each `T`-second interval (`x` may contain only random draws, constants, math, and constant/named curves) |
| `FEEDBACK(x:start)` | previous simulation step's value of `x`, or `start` on the first step (keeps the last valid value across a gap; `RESET` returns to `start`) |
| `STATE(start:cond1=next1:cond2=next2:...)` | state machine starting at `start`; on each later step, the first true condition picks its `next` state, otherwise the state stays |
| `STATETIME(x)` | seconds spent in the current value of `x` (0 on the initial step and on each entry step) |
| `STATEPREV(x)` | previous value of `x` before the last change (no value before the first change) |
| `STATEENTERED(x)`, `STATEENTERED(x:s)` | 1 on the step `x` changes to a new value (or to `s`), 0 otherwise (0 on the initial step) |


Stateful functions (`KEEP`, `FEEDBACK`, `STATE`, `STATETIME`, `STATEPREV`, `STATEENTERED`, `HOLD`, `LATCH`, `TOT`, `SLEW`, `TMED`, `INTEGRAL`, `AVG`, `RAVG`, `TAVG`, `EWMAF`, `RDLY`, `TDLY`, `RATE`, `RMIN`, `RMAX`) advance **exactly once every step** when they are evaluated. `if`, `and`, `or`, `COALESCE` and `LOOKUP` only choose which result is used. Stateful functions do not advance in an untaken if branch, an unused COALESCE argument, or an unmatched LOOKUP entry. Both sides of and and or are evaluated every step; an error in a branch that is not taken is ignored and does not fail the result. Reading `val{Name}` only reads that signal's current-step value and never advances anything.

**Start values:** the pack loader warns about a function that cannot produce its defined result without a start value and is missing one. Today these functions are `FEEDBACK` and `STATE`, which already require a start value when the equation is parsed. The same lint covers any future function with that requirement. `HOLD`, `LATCH`, `STATEPREV`, `RDLY` and `TDLY` do not warn: they have no value until data arrives, and no value is invented for them.

**`RESET` and loops:** a `RESET(expr:cond)` condition reads the current step and clears `expr`'s stored state before `expr` advances on that step. Because signals within a step run in dependency order, a cycle between signals is rejected unless it goes through an explicit one-step delay (`FEEDBACK(val{...}:start)`), the standard algebraic-loop rule.

State machine rules:

- **Initial step (`t = 0`) and `RESET`:** `STATE(start:...)` evaluates `start`, stores it, and skips the transition conditions on that step. `STATETIME(x)` returns `0`, `STATEPREV(x)` returns no value (there is no previous state yet), and `STATEENTERED(x)` returns `0` (so `KEEP(...:until=STATEENTERED(val{s}))` draws once at `t = 0` and sees a clean rising edge on the first real transition). Wrapping any of them in `RESET(expr:cond)` clears its slot when `cond` is true, so the reset step behaves like `t = 0`.
- **Evaluation order within a step:** signals run in dependency order. On steps after `t = 0`, `STATE` tests `cond1`, `cond2`, ... in order and stops at the first finite non-zero condition, evaluating only that branch's `next` expression. Downstream signals reading `val{s}` on the same step see the new state immediately, with `STATETIME(val{s}) = 0`, `STATEPREV(val{s})` set to the state just left, and `STATEENTERED(val{s}) = 1`.
- **No-value inputs:** if `start`, a tested condition, the chosen `next` value, or the input to `STATETIME` / `STATEPREV` / `STATEENTERED` has no value or is not finite, the function returns no value and leaves its stored state unchanged.
