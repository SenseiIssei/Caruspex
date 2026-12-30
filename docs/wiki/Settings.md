# Settings

Everything applies at once, except language and appearance, which change at the next start.

## Everyday settings

| Setting | What it does |
|---|---|
| Mode | Beginner or Pro, see [Finding your way around](Finding-your-way-around.md) |
| Open setup assistant | leads from the adapter to the first connection again |
| High contrast, font size | easier to read, also in sunlight |
| Connect to the last used port on startup | saves a click if you always use the same adapter |
| Watch for new fault codes while measuring | asks every 30 seconds, off at first |

## Connection and measuring

These are for difficult adapters. The defaults fit almost everyone.

| Setting | Default | When to change it |
|---|---|---|
| Adapter baud rate | automatic | you know the speed and want to connect faster |
| Protocol order | K-line first | *CAN first* finds newer cars a little faster |
| Patience with the adapter | 100 % | more for a sluggish clone |
| Timing | standard | *faster* only with a good adapter |
| Interval between two requests | 20 ms | 0 means as fast as the adapter can |
| Chart time window | 60 s | up to one hour |
| Extended diagnostic session | on | switch it off if you do not want it, see [Live values](Live-values.md#values-of-the-maker) |
| Attempts for persistent clear | 5 | |
| Ask before clearing | on | leave it on |
| Keep running in the background (Android only) | on | switch it off if the trip computer and the calibration should stop when the app is not on the screen |

## Window and language

- **Language**: 19 languages, or the one of your system. **Appearance**: dark, light or like the system.
- Check for a new version and **Install updates automatically**, see
  [Updates and verifying downloads](Updates-and-verifying-downloads.md).

- **Units** and **Currency**: by region or picked by hand, for example miles, °F, gallons and mpg.

## What belongs to one car

Fuel, engine size, tank size, boards and own values are not in the settings. Caruspex keeps them with each car in the
[garage](Garage-and-backup.md) and changes them by itself when you connect to another car. They are part of the backup.

## AI reads along

An AI program on this computer may use the connection of Caruspex, only for reading and only until you close Caruspex. It is
off until you switch it on. What that means is on [AI programs](AI-programs.md).

## Your data

- **Log**: the log can also be written into a file. Unlike the window, the file hides nothing and can contain the full VIN.
- **Open storage location** shows the folder with everything Caruspex has stored.
- **Delete all data** deletes the garage, the calibration data, the settings and the reports on this device. It cannot be undone. Nothing changes in
  the car. Files you saved yourself stay.
