# Garage and backup

Every car that Caruspex has seen gets an entry in the **Garage**, recognised by its VIN. Everything stays on your device.

## What a car has

| Tab | What is in it |
|---|---|
| History | every check with score, faults and odometer; a warning when the odometer went down |
| Service | what is due when, by distance or time |
| Trips | the trips of the trip computer |
| Fuel log | fill-ups; two full ones give the real consumption |
| Scans | the last scans of all control units and what changed between them |
| Component tests | how close the car's own tests come to their limits over time |
| Note | whatever you want to remember |

Older cars without a VIN in the control unit cannot be recognised again.

## Backup

1. **Back up garage** saves everything into one JSON file.
2. **Load backup** adds the cars from such a file. It deletes nothing.

This is also the way to take your garage to another computer. The file contains full VINs and your notes, so do not post it
publicly.

**Remove** deletes one car with its history. That cannot be undone.

## Where the files are

**Open storage location** in the settings opens the folder. The garage is one file, `garage.json`. If it cannot be opened,
because a backup program is holding it for example, Caruspex says so and tries again. If it is damaged, the old file is kept.
