# Garage and backup

Every car that Caruspex has seen gets an entry in the **Garage**, usually recognised by its VIN. Everything stays on your device.

## What a car has

| Tab | What is in it |
|---|---|
| History | every check with score, faults and odometer; a warning when the odometer went down |
| Service | what is due when, by distance or time; **For the calendar** saves the dates as a file for your phone or computer |
| Trips | the trips of the trip computer |
| Fuel log | fill-ups; two full ones give the real consumption |
| Scans | the last scans of all control units and what changed between them |
| Component tests | how close the car's own tests come to their limits over time |
| Note | whatever you want to remember, the size of the fuel tank, and the fuel and engine size the trip computer uses |
| Calibration | curves of this car and the observations collected for them |

## Cars without a VIN

Many older cars do not report a VIN. Caruspex recognises them by other things, for example the serial number of the engine
control unit. If it is not sure, it asks.

- **Add car without VIN** creates such a car by hand.
- **This adapter stays in this vehicle** ties an adapter to one car. That helps when the car reports nothing at all.
- If it was the wrong car, **Not this vehicle: save as new car** puts it right.
- Pick the model on the start page. Fault texts and extra values then go by it, also the next time.

## Backup

1. **Back up garage** saves everything into one JSON file.
2. **Load backup** adds the cars from such a file. It deletes nothing, and a car that is in both
   is merged. For a car that is already in the Garage, its single settings are restored from the backup: name, description, note, body style, model, own 3D model, fuel tank size and its source, fuel, engine size and fuel level source. Boards, own values and lookup tables are merged item by item: items only in the backup are added, items only on the car stay, and an item in both comes from the backup. Records such as the fuel log and trips are joined. If a restored setting or item differs, Caruspex lists the changes and asks before replacing them. Cancel loads nothing. If the backup has no valid value for a setting, the car keeps its current value and Caruspex tells you.

This is also the way to take your garage to another computer. The file contains full VINs and your notes, so do not post it
publicly.

**Remove** deletes one car with its history. That cannot be undone.

## Where the files are

**Open storage location** in the settings opens the folder. The garage is one file, `garage.json`. If it cannot be opened,
because a backup program is holding it for example, Caruspex says so and tries again. If it is damaged, it is not written over,
and the last three copies are kept.

## Calibration

Some sensors measure something related to the value you want to see, and a curve converts one into the other: the position of a fuel sender float to the fuel in the tank, battery voltage to remaining charge, or the voltage of a temperature sensor to the temperature. `INTERP(expr:'name')` in an equation reads such a curve from a named table of the car, whose points otherwise have to be typed into `garage.json` by hand.

The **Calibration** tab of a car collects the observations from which such a curve can be worked out. Each car can have several curves, stored in `calibration/<car>/<curve>/` next to `garage.json`.

- **Curves.** Add a curve from a preset (fuel level, battery charge, temperature or pressure, custom sensor) and change its settings: the name of the table, the sensor on the x axis with its request, pack and header, the output unit, whether the curve rises or falls, an optional rate sensor whose readings are added up over time (fuel rate or battery current), an optional capacity such as the tank size, and which recording modes the curve uses. The fuel preset takes the fuel level source and the tank size of the car. Changing the sensors of a curve that already has observations is refused, so data from different sensors is not mixed; create another curve instead.
- **Data collection.** Collecting while driving and keeping the raw readings are off until you turn them on for a curve. Drives are only recorded, as raw samples, for later or offline analysis. The status line says whether data is being collected, and the tab shows how much of the 8 MiB store of the car is used. When the store is full, collection pauses and the tab offers to delete the observations of one curve.
- **Recording by hand.** Guided measured steps: start a session, wait until the reading is steady, take the start reading, add a measured amount such as the litres at the pump, and record the next steady reading, as often as needed. Reference points: wait until the reading is steady and enter the known true value. Both work while collecting while driving is off. They need the selected car to be connected.
- **Collected data.** Observations are listed by type: relative observations (a change between two sensor readings) and absolute observations (a known value at one sensor reading). Each can be excluded, included again or deleted. Measurements written by older versions stay in the file unchanged, and the tab says that measurements from older versions are not used any more. The data of one curve can be exported as JSON or JSONL, which is enough to work out a curve yourself and enter it as a table.

While driving, the collector records the sensor reading before any curve is applied and writes raw samples of the drive, which are recorded for later or offline analysis. Stored observations have no date, position or VIN. Demo and replay connections never read or write the calibration data of a car. **Delete all data** removes the calibration data too.

Collection runs in the background of the app whenever the car is connected, regardless of which page is open. On Android, Caruspex also starts a foreground service with a silent ongoing notification while collection is active, so it keeps collecting when you switch apps or turn the screen off; the service stops when you disconnect or turn collection off. Android 13 and newer ask once for notification permission so the ongoing notification can be shown. A started trip computer keeps the service running in the same way, and the service stays up while collection or the trip computer needs it. The setting **Keep running in the background** controls the service and is on by default.

## Reserve below empty

The gauge shows empty before the tank is empty. Caruspex remembers the most fuel that ever came after that. Both values are in the note tab of the car, and a backup contains them. After changing the gauge reading at empty or the source of the fuel level, please check whether the reserve is still right.

This is no guarantee. The car can stop sooner, and a fuel pump that runs dry gets damaged. Refuel in time.

## Limits of the fuel gauge

Near the top or the bottom of the tank, some fuel gauges stop rising or are not reliable, and the shown fuel level does not say so. The reserve section in the note tab of the car has two more optional values:

- **The gauge stops at … %**: at this level and above, the optional tile **Fuel level with below empty** shows **> N %**, where N is this value.
- **Reliable from … %**: below this level, that tile is yellow and shows the fuel level with **?**.

Enter the fuel level in the percent that you see. These values work with and without a calibration curve. Leave a field empty, and the tile does not show that state. Below empty, the tile is red. The normal fuel level tile stays as it is, and a backup contains both values.
