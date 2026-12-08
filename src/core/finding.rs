//! Result of a check: a severity, a translatable message and, when it
//! applies, the place in the design it points to.

use crate::i18n::Message;
use crate::model::Location;

/// How serious a finding is. The order matters: errors are reported first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    /// Code used in `cyanoplan.json` and in JSON output.
    pub fn code(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }

    /// Reads a level of `cyanoplan.json`: `Some(None)` means `off`.
    pub fn parse_level(value: &str) -> Option<Option<Self>> {
        match value {
            "error" => Some(Some(Self::Error)),
            "warning" => Some(Some(Self::Warning)),
            "info" => Some(Some(Self::Info)),
            "off" => Some(None),
            _ => None,
        }
    }
}

/// One problem or remark produced by a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Identifier of the check that produced it (for example `rule-without-spec`).
    pub check: &'static str,
    /// Set from the check's default or from `cyanoplan.json` when checks run.
    pub severity: Severity,
    pub message: Message,
    pub location: Option<Location>,
}

impl Finding {
    pub fn new(check: &'static str, message: Message) -> Self {
        Self {
            check,
            severity: Severity::Info,
            message,
            location: None,
        }
    }

    /// Points the finding to a place in the design.
    pub fn at(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }
}
