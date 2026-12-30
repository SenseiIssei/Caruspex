# Reporting a problem

## The easy way

Press **Report a problem** in the title bar or in the settings. Caruspex makes a report on your device and shows you the
**exact text** before anything happens with it. Add a sentence if you like, then choose:

| Way | Who sees what |
|---|---|
| **Report on GitHub** | the report is public, with the name of your account |
| **Send by email** | only I get it, with your mail address |
| **Send anonymously** | only I get it, without your name; the server sees your IP address and does not store it |

You can also copy or save it. If the server cannot be reached, the report waits on your device and goes out later. A long report
goes along packed, as one long word at the end. If it is too long even for that, Caruspex copies it and says where to paste it.

| In the report | Never in the report |
|---|---|
| version, system, language | the last seven characters of the VIN |
| the error message | serial numbers and the immobiliser number |
| kind of adapter and the protocol | addresses and the name of the adapter |
| make, model and year of the car | your notes in the garage |
| the last requests to the car with their answers | your home folder |
| the last pages and buttons, and what the program was doing | what you typed anywhere else |

## Control units are missing, or it does not connect

Press **Check the whole car**. The button is next to the error when connecting fails, on the start page when control
units were not found, in the window **Report a problem** and in the settings. Switch the ignition on, stay parked and
wait a few minutes. Caruspex only reads: the adapter, the car, every value once, the faults and each control unit.

At the end there is **one file** with everything the adapter and the car said, with times. You can look at all of it first;
what is never in a report is not in there either. **Send the file** sends it to my server and shows a number that you can
name on GitHub. If that does not work, **Save and open a mail** saves the file, shows it in its folder and opens a mail to
me: drag the file into it. Please do not post it on GitHub, where everybody can read it.

## Which way

| What | Where |
|---|---|
| something does not work | [bug report](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| it works, or does not, on my car | [test report](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| I miss something | [feature request](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| I have a question | [discussions](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| a security hole | privately, see [Security](Security.md) |
| a question, or no GitHub account | mail to [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

German and English are both fine.

## What helps most

1. The version of Caruspex and of your system.
2. Make, model, year and engine of the car.
3. The adapter, with the name printed on it.
4. What you did, what you expected and what happened.
5. A [recording](Reports-and-recordings.md#recordings) made with **Share recording**.

**Everything on GitHub is public.** Do not post your full VIN, your number plate or your name.

I look after Caruspex alone in my free time. I read every report, but I cannot promise when I get to it.
