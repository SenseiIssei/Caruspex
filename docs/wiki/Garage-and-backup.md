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

- **Curves.** Add a curve from a preset (fuel level, battery charge, temperature or pressure, custom sensor) and change its settings: the name of the table, the sensor on the x axis with its request, pack and header, the output unit, whether the curve rises or falls, an optional trusted range for sensors with dead zones, an optional rate sensor whose readings are added up over time (fuel rate or battery current), an optional capacity such as the tank size, and which recording modes the curve uses. The fuel preset takes the fuel level source and the tank size of the car. Changing the sensors of a curve that already has observations is refused, so data from different sensors is not mixed; create another curve instead.
- **Data collection.** Collecting while driving and keeping the raw readings are off until you turn them on for a curve. The status line says whether data is being collected, and the tab shows how much of the 8 MiB store of the car is used. When the store is full, collection pauses and the tab offers to delete the observations of one curve.
- **Recording by hand.** Guided measured steps: start a session, wait until the reading is steady, take the start reading, add a measured amount such as the litres at the pump, and record the next steady reading, as often as needed. Reference points: wait until the reading is steady and enter the known true value. Both work while collecting while driving is off. They need the selected car to be connected.
- **Collected data.** Observations are listed by type: drives, settled stops, measured steps and reference points. Each can be excluded, included again or deleted. The data of one curve can be exported as JSON or JSONL, which is enough to work out a curve yourself and enter it as a table.
- **Calculating a curve.** The card **Calculate and use curve** shows the table in use and the calculated proposal as a curve picture, and for curves whose input and output have the same unit also a deviation picture (corrected value minus sensor reading). Its y axis runs from -35 % to +10 %, and a value below 0 means that the gauge reads higher than the corrected value. Parts of the range without data are drawn dashed. The card shows the reliability of the proposal as a number out of 100 (good, fair or preliminary), how much of the range has data, and the estimated capacity when there is one. Choose a calculation method among those the collected data supports, or leave it on automatic, and press **Calculate now**. **Calculate a curve at the end of each trip** is off until you turn it on; then the end of each trip calculates a new proposal in the background. A proposal never changes the table in use by itself.
- **Using a curve.** **Use this curve** asks once, says that the feature is experimental, and writes the proposal to the table of the curve in the Garage. A table that was there before, for example one entered by hand, is kept as a copy. **Discard** drops the proposal and leaves the table in use as it is. **Go back to the previous table** restores the kept copy, or **Go back to the plain sensor value** removes the table when there was none before. If the table was edited by hand after the curve was applied, using another proposal, going back and deleting the curve ask first; if you continue, the edited table is kept in the Garage under a name such as `fuel_level_saved_1`. Deleting a curve that is in use restores the table from before the curve. If saving fails, nothing is changed.
- **The fuel level 012F.** While a fuel curve is in use, the fuel level 012F is read from the sensor of that curve and passed through the table in use, so 012F shows the share of the full tank. The sensor is the one stored in the curve, for example a manufacturer value, or 012F itself. The values stored for the car are not changed. **Use this curve** is refused, and nothing is written, if a value is used as the standard value for the fuel level and reads a different value than the sensor of the curve; the message names that value. If such a value is set later, while the curve is in use, 012F shows that value instead of the curve, and the card **Calculate and use curve** says that the fuel curve in use is not used for 012F and why. The card also says so if the sensor of the curve cannot be read as the source of 012F, is switched off for the car or is not read, if the table of the curve is no longer in the Garage, or if another fuel curve in use is the one 012F follows. **Go back to the previous table** (or **Go back to the plain sensor value**) restores the kept copy, or removes the table when there was none before, and stops using the curve for 012F. 012F is then read again as before: from the value used as its standard value, from the fuel source found for the car, or from the car's own 012F. A curve that is not a fuel curve, such as a battery curve, does not change 012F.
- **Offline calculation.** The command line tool can fit a curve from an exported file without the app: `caruspex_cli calibrate export.json`. It prints the fitted table and the quality score out of 100. `--method` chooses the method, `--trusted-min` and `--trusted-max` override the trusted range, `--json` prints the result as JSON, `--chart file.svg` writes the curve and deviation pictures, and `--animate file.html` writes an animation of how the curve changes as observations are added. `--reference curve.json` overlays a known curve on the pictures, on the last frame of the animation only unless `--reference-all-frames` is given.

While driving, the collector records the sensor reading before any curve is applied, stores short segments of moving driving and, separately, stops at which the reading settled. Stored observations have no date, position or VIN. Demo and replay connections never read or write the calibration data of a car. **Delete all data** removes the calibration data too.

Collection runs in the background of the app whenever the car is connected, regardless of which page is open. On Android, Caruspex also starts a foreground service with a silent ongoing notification while collection is active, so it keeps collecting when you switch apps or turn the screen off; the service stops when you disconnect or turn collection off. Android 13 and newer ask once for notification permission so the ongoing notification can be shown. A started trip computer keeps the service running in the same way, and the service stays up while collection or the trip computer needs it. The setting **Keep running in the background** controls the service and is on by default.
