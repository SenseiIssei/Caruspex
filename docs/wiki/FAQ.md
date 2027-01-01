# FAQ

### Does Caruspex cost anything?

No. It is free software under the MIT licence, without adverts, accounts or paid extras.

### Which adapter should I buy?

For most people a USB ELM327 with an FTDI or CH340 chip or an OBDLink. For an iPhone it has to be Bluetooth LE, Wi-Fi or the
OBDLink MX+. See [Choosing an adapter](Choosing-an-adapter.md).

### Does it work with my car?

With almost every car that has OBD-II. How to find out more is on [Vehicles and coverage](Vehicles-and-coverage.md).

### Has it been tested on my car?

Probably not yet. The honest list is on [Tested cars](Tested-cars.md).

### Can Caruspex damage my car?

Reading changes nothing. The few things that change something ask first, see [Safety and limits](Safety-and-limits.md).

### Can it code, flash, change the mileage or teach keys?

This version cannot code. Flashing, mileage and keys: never, see [What it never does](Safety-and-limits.md#what-it-never-does).

### Is there an app for the iPhone?

It is in test and not in the App Store yet. See [Phones and tablets](Phones-and-tablets.md#iphone-and-ipad).

### Do I need the internet?

No. Fault texts, catalog and recalls are built in. Only the update check uses the internet, and only after you said yes. A
problem report goes out only when you send it. The average fuel price of a country is only fetched if you pick one in the trip computer.

### Does Caruspex send my data anywhere?

Not by itself, see [Privacy](Privacy.md).

### Can an AI read my car?

Yes, if you set it up yourself. What it can do and who gets the answers is on [AI programs](AI-programs.md).

### Why does my adapter say version 2.1 and still fail?

Many cheap adapters claim a newer version than they are. The **Adapter** page shows what yours can really do.

### Why did the fault come back after clearing?

Because its cause is still there. Clearing is not a repair, see
[Faults and what to do](Faults-and-what-to-do.md#clearing-faults).

### Can I leave the adapter plugged in?

Better not. Many adapters draw current all the time and can empty the 12 V battery, and an open Bluetooth or Wi-Fi adapter
can be used by others nearby.

### Is there a version for the browser?

[Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html) is a prototype for Chrome and Edge that reads and
clears fault codes.

### Can I use Caruspex in my workshop or in my own program?

Yes, the MIT licence allows it. Some of the data has its own licence, see
[Data sources and licences](Data-sources-and-licences.md).

### How can I help?

With a [test report](Tested-cars.md#add-your-car), a better [translation](Translations.md), a
[bug report](Reporting-a-problem.md) or [code](Building-and-testing.md).
