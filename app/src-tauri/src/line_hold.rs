//! The log lines of the live loop on their way to the window. The raw log
//! writes a line for every request, 50 a second, and every event wakes the
//! whole browser: so while the loop reads, the lines wait here and go out
//! together with the values. The log file and the problem reports get each
//! line at once, before it comes here.
use std::sync::Mutex;

#[derive(Default)]
pub struct LineHold(Mutex<Held>);

#[derive(Default)]
struct Held {
    on: bool,
    lines: Vec<String>,
}

impl LineHold {
    pub fn set(&self, on: bool) {
        if let Ok(mut held) = self.0.lock() {
            held.on = on;
        }
    }

    /// The lines to send now: none while they are held, else this one after
    /// those that waited, so the order stays.
    pub fn add(&self, line: &str) -> Vec<String> {
        let Ok(mut held) = self.0.lock() else {
            return vec![line.to_string()];
        };
        held.lines.push(line.to_string());
        if held.on {
            return Vec::new();
        }
        std::mem::take(&mut held.lines)
    }

    /// Ends the hold and hands out what waited.
    pub fn release(&self) -> Vec<String> {
        self.0.lock().map_or_else(
            |_| Vec::new(),
            |mut held| {
                held.on = false;
                std::mem::take(&mut held.lines)
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_lines_go_out_together_and_in_order() {
        let hold = LineHold::default();
        assert_eq!(hold.add("a"), ["a"]);
        hold.set(true);
        assert!(hold.add("b").is_empty());
        assert!(hold.add("c").is_empty());
        // A line from elsewhere does not overtake those that wait.
        hold.set(false);
        assert_eq!(hold.add("d"), ["b", "c", "d"]);
        hold.set(true);
        assert!(hold.add("e").is_empty());
        assert_eq!(hold.release(), ["e"]);
        // Released for good, also when the tick that held them broke off.
        assert_eq!(hold.add("f"), ["f"]);
        assert!(hold.release().is_empty());
    }
}
