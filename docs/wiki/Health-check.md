# Health check

One button, a short measurement, and a score from 0 to 100. Every lost point is explained.

<img src="../screenshot-health.png" alt="Result of a health check" width="800">

## How to do it

1. Connect and start the engine. A warm engine gives the best result.
2. Open **Health check**, choose 15, 30 or 90 seconds and start.
3. Read the findings from top to bottom: the worst come first.

## What is checked

Fault codes and engine light, readiness, fuel mixture, oxygen sensors, misfires, cooling and other temperatures, the 12 V
supply, the car's own component tests (mode 06), and how far the car has driven since the memory was cleared or with the
light on. Trucks have checks of their own.

What the car did not answer is listed separately. The result never claims to know more than the car said.

## How the score is made

It starts at 100. Each notice costs 3 points, each warning 12, each serious finding 30. With a warning the score is never
above 84, with a serious finding never above 49, so that one big problem cannot hide behind many good results. If the car
answers none of the checks, there is no score.

## The single checks

Two pages in Pro mode show the details:

- **Checks and emissions**: the readiness monitors since clearing and on this drive, how to finish the open ones, and the
  freeze frame. A roadworthiness test wants the monitors complete.
- **Component monitoring**: the results of the car's own tests with the measured value and its limits, not only pass or
  fail. They are kept in the [garage](Garage-and-backup.md), and from the third result on Caruspex shows whether a value is
  heading for its limit.

**Checks and emissions** also has a field for typed adapter commands such as `ATI` or `0100`. Only what reads or sets up
the adapter is allowed.
