//! The demo car for the page, so Caruspex Web can be tried without an
//! adapter (docs/PLAN.md 26.4, docs/WEB-PLAN.md).
//!
//! It answers exactly the commands the session sends, with the replies of
//! the app's own demo car (`caruspex-demo`, five minutes after ignition on):
//! an ELM327 v1.5 on CAN 11 bit, engine and gearbox control units, two
//! stored codes and one pending code, all cleared by mode 04 except the
//! permanent ones. `caruspex-demo` itself does not build for the browser
//! (threads and clocks), so the replies are kept here and a test compares
//! them with it byte for byte.

/// One demo car behind one demo adapter. Fixed text, no allocation beyond
/// the reply.
#[derive(Debug, Default)]
pub struct DemoCar {
    quiet: bool,
    searched: bool,
    cleared: bool,
}

/// After ATZ the adapter prints two empty lines, then its version.
const VERSION_AFTER_RESET: &str = "\r\rELM327 v1.5";
const PROTOCOL_SEARCH: &str = "SEARCHING...\r";
const SUPPORTED_PIDS: &str = "7E8 06 41 00 BE 3F B8 13 AA \r7E9 06 41 00 80 00 00 01 AA ";

impl DemoCar {
    pub fn new() -> Self {
        Self::default()
    }

    /// The adapter's answer to one command line (with or without CR), up to
    /// and including the prompt.
    pub fn answer(&mut self, line: &str) -> String {
        let cmd = line.trim().to_ascii_uppercase();
        let echo = !self.quiet;
        let body: &str = match cmd.as_str() {
            "ATZ" => {
                // The reset turns the echo back on and forgets the protocol.
                self.quiet = false;
                self.searched = false;
                return self.wrap("ATZ", echo, VERSION_AFTER_RESET);
            }
            "ATE0" => {
                self.quiet = true;
                "OK"
            }
            "ATL0" | "ATS1" | "ATH1" | "ATSP0" => "OK",
            "ATDPN" => "A6",
            "ATRV" => "14.1V",
            "0100" => {
                let first = !self.searched;
                self.searched = true;
                let mut reply = String::with_capacity(PROTOCOL_SEARCH.len() + SUPPORTED_PIDS.len());
                if first {
                    reply.push_str(PROTOCOL_SEARCH);
                }
                reply.push_str(SUPPORTED_PIDS);
                return self.wrap(&cmd, echo, &reply);
            }
            "03" if !self.cleared => "7E8 06 43 02 01 71 04 20 AA \r7E9 02 43 00 AA AA AA AA AA ",
            "03" => "7E8 02 43 00 AA AA AA AA AA \r7E9 02 43 00 AA AA AA AA AA ",
            "07" if !self.cleared => "7E8 04 47 01 03 00 AA AA AA \r7E9 02 47 00 AA AA AA AA AA ",
            "07" => "7E8 02 47 00 AA AA AA AA AA \r7E9 02 47 00 AA AA AA AA AA ",
            // Permanent codes stay until the monitors have passed again.
            "0A" => "7E8 06 4A 02 01 71 04 20 AA \r7E9 02 4A 00 AA AA AA AA AA ",
            "0101" if !self.cleared => "7E8 06 41 01 82 07 E5 84 AA \r7E9 06 41 01 00 04 00 00 AA ",
            "0101" => "7E8 06 41 01 00 07 E5 E5 AA \r7E9 06 41 01 00 04 00 00 AA ",
            "04" => {
                self.cleared = true;
                "7E8 01 44 AA AA AA AA AA AA \r7E9 01 44 AA AA AA AA AA AA "
            }
            _ => "?",
        };
        self.wrap(&cmd, echo, body)
    }

    fn wrap(&self, cmd: &str, echo: bool, body: &str) -> String {
        let mut out = String::with_capacity(cmd.len() + body.len() + 6);
        if echo {
            out.push_str(cmd);
            out.push('\r');
        }
        out.push_str(body);
        out.push_str("\r\r>");
        out
    }
}
