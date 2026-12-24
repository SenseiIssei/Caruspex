# Code style and safety rules

## Safety rules

They apply to everything that talks to a car and are not up for discussion in a pull request.

- **Reading is the default.** Connecting, scanning and reading never change anything in the car.
- **What makes the car do something asks first**, in plain words, and never starts by itself.
- **Never** coding, writing adaptation values, flashing or memory writes.
- **Never** anything about the immobiliser, keys, mileage, tachographs or switching off emission control, also not hidden or
  for testing.
- **Keep the timing.** The pauses that real control units need stay.
- **Private data stays private.** No VIN, place or name leaves the device without the user's action.

## House rules

- Small pull requests: one fix or one feature.
- Comments explain *why*, not what the next line does.
- Plain words in the interface. They speak to a car owner, not to an engineer.
- Say honestly what was tested and what was not.
- No long dashes (U+2014 and U+2013) in code, comments and texts.
- No code from GPL projects or without a clear licence.
- A new dependency needs a permissive licence. Afterwards run `python tools/gen_notices.py`.

## Rust and TypeScript

- `cargo fmt`, and no warnings from `clippy`.
- Errors are `Result<T, String>` with a message that the user can read.
- `unsafe` only where the operating system needs it, in the modules that already have it.
- A parser must never panic, whatever the car answers.
- Actions in workflows are pinned by commit, with the version in a comment.

More in [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) and [crates/README.md](../../crates/README.md).
