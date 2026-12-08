//! Result of a check: a severity and a translatable message.

use crate::i18n::Message;

/// How serious a finding is. The order matters: errors are reported first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// One problem or remark produced by a check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Identifier of the check that produced it (for example `rules-spec`).
    pub check: &'static str,
    pub severity: Severity,
    pub message: Message,
}

impl Finding {
    pub fn error(check: &'static str, message: Message) -> Self {
        Self {
            check,
            severity: Severity::Error,
            message,
        }
    }

    pub fn warning(check: &'static str, message: Message) -> Self {
        Self {
            check,
            severity: Severity::Warning,
            message,
        }
    }

    pub fn info(check: &'static str, message: Message) -> Self {
        Self {
            check,
            severity: Severity::Info,
            message,
        }
    }
}
