//! How urgent something is, shared by the fault code database and the health
//! check so both rate a finding the same way.

use caruspex_i18n::l;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Severity {
    /// Worth knowing, nothing to do.
    Info,
    /// Fix it some time, the car is fine to drive.
    Low,
    /// Fix it soon, consumption or emissions suffer.
    #[default]
    Medium,
    /// Get it looked at in the next days, damage can follow.
    High,
    /// Stop driving, risk of engine damage or to safety.
    Critical,
}

impl Severity {
    /// Whether a fault of this weight should be seen by a workshop soon. A
    /// serious one also while it is only pending; a medium one may still go
    /// away on its own until the control unit has confirmed it. The fault
    /// list, "what to do" and the health check all go by this rule.
    pub fn look_soon(self, confirmed: bool) -> bool {
        match self {
            Severity::Critical | Severity::High => true,
            Severity::Medium => confirmed,
            Severity::Low | Severity::Info => false,
        }
    }
}

/// Short label for the traffic light, in the active language.
pub fn severity_label(s: Severity) -> &'static str {
    match s {
        Severity::Info => l("Hinweis", "Note"),
        Severity::Low => l("Gering", "Low"),
        Severity::Medium => l("Mittel", "Medium"),
        Severity::High => l("Hoch", "High"),
        Severity::Critical => l("Kritisch", "Critical"),
    }
}
