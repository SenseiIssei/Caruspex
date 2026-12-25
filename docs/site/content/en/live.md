# Live values

The **Live values** page (pro mode) shows what the sensors measure right now. In the beginner mode the **Driving mode** shows the most important values in large type.

![Live values](screenshot-live.png)

## What there is

- Every mode 01 value of SAE J1979 up to PID C4: 145 PIDs with more than 300 readings, grouped and searchable. Which ones your car offers, it says itself.
- Odometer, gear, oil temperature, fuel rate, torque, boost, exhaust temperatures, particulate filter, AdBlue, NOx and hybrid battery, as far as the car reports them.
- A rolling chart for several values at once. Over long windows (up to an hour) the chart thins out old points but keeps every peak and dip.
- Recording to CSV.
- The list of values this car offers, saved as CSV with **Save value list**, or with `caruspex_cli pids`.
- Smallest, average and largest reading for every value, and **your own warning limits**: when a value goes above or below your limit, a message appears on every page, on request with a tone.
- **New fault codes at once**: while values are running, Caruspex asks for pending faults every 30 seconds. When a new code comes up, a message with a tone appears on every page, often before the engine light comes on. It is off until you switch it on, in **Driving mode** or in the settings under **Live values**.
- **Boards**: your own boards with the values you care about, each as a number, a round gauge, a bar or a line of the last minute. They are saved per car. Only what is on screen is read.
- **Windscreen display** in the driving mode: a mirrored picture on black that appears the right way round in the windscreen when the device lies flat on the dashboard.

## Manufacturer and own values

- **Electric car batteries**: state of health, charge, cell voltages with spread and temperatures for Hyundai Kona and Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf and Tesla Model 3 and Y (by listening on the CAN bus), on the page **EV battery**.
- **OBDb values** for about 640 more vehicles (tyre pressure, oil, odometer and more), offered by themselves for the detected car.
- **Extended diagnostic session**: some values of Volkswagen group diesels, such as the measured soot mass and the distance since the last regeneration, are given out by the engine control unit only in its extended diagnostic session. In pro mode Caruspex switches the engine into it while such values are polled, only to read them, marks them with **Session 03** and switches back afterwards. It can be switched off in the settings under **Manufacturer values**. If the control unit refuses, for example while driving, the value shows why.
- **Your own values** in the widely used Torque CSV format, equations included.

![Battery and charging](screenshot-battery.png)

## How fast?

How many values per second arrive depends on the car and the adapter. CAN cars answer fast; cars on the K-Line are slow by design. An OBDLink lets Caruspex ask up to 24 values in one go (see [OBDLink and STN](obdlink-stn.md)); a raw CAN interface is the fastest way.

## Recording and replay

A whole session with the car can be recorded into a file and played back later without the car, handy for troubleshooting. With **Share recording** a recording can be prepared for the project without personal data, see [privacy](privacy.md).

Two saved drives of the same car can be laid on top of each other on the page **Compare drives**: before and after a repair, for example. Every value is compared where both had the same engine speed, road speed or load, and clear differences come first. Recordings, the CSV of the live values and the CSV of `caruspex_cli log` all work. The files stay on your computer.
