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
