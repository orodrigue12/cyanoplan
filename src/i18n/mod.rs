//! User-facing text. French is the default and only language for now; an
//! English catalogue will implement the same [`Catalog`] trait.

mod fr;

pub use fr::French;

/// Supported languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Fr,
}

/// Messages produced by the checks. They carry data, not text, so that
/// they can be translated and later exported as JSON or SARIF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    MissingFile {
        path: String,
    },
    UnreplacedVariable {
        variable: String,
        file: String,
    },
    RuleTestedButUndefined {
        rule: String,
        file: String,
    },
    RuleWithoutSpecification {
        rule: String,
    },
    NotInMatrix {
        id: String,
    },
    UseCaseWithoutSheet {
        use_case: String,
    },
    EventWithoutAsyncApiMessage {
        event: String,
    },
    ScreensWithoutWireframe {
        screens: Vec<String>,
    },
    OpenQuestions {
        count: usize,
    },
    LayersNotValidated {
        layers: Vec<(String, String)>,
    },
    InvalidConfig {
        reason: String,
    },
    DuplicateId {
        id: String,
        first: String,
        second: String,
    },
    UnknownReference {
        id: String,
        at: String,
    },
    UseCaseWithoutBehavior {
        use_case: String,
    },
    UseCaseWithoutScreen {
        use_case: String,
    },
    StatusMismatch {
        name: String,
        format: String,
        at: String,
        missing: Vec<String>,
        extra: Vec<String>,
    },
    EventNotInDomainModel {
        event: String,
    },
    ForbiddenTerm {
        synonym: String,
        term: String,
        at: String,
    },
    NfrWithoutAdr {
        nfr: String,
    },
    MatrixOutdated,
    UnknownCheck {
        check: String,
    },
    InvalidSeverity {
        check: String,
        value: String,
    },
}

/// Everything the command line prints, in one language.
pub trait Catalog: Sync {
    fn message(&self, message: &Message) -> String;
    fn tagline(&self) -> &'static str;
    fn help(&self) -> &'static str;
    fn unknown_command(&self, command: &str) -> String;
    fn unexpected_argument(&self, argument: &str) -> String;
    fn missing_value(&self, argument: &str) -> String;
    fn invalid_arguments(&self) -> String;
    fn init_created(&self, count: usize, target: &str) -> String;
    fn init_skipped(&self, count: usize) -> String;
    fn init_failed(&self, reason: &str) -> String;
    fn init_profile(&self, id: &str, label: &str) -> String;
    fn init_cancelled(&self) -> &'static str;
    fn prompt_name(&self) -> &'static str;
    fn add_error(&self, error: &crate::add::AddError) -> String;
    fn add_written(&self, id: &str, file: &str, created: bool, dry_run: bool) -> String;
    fn add_next_steps(&self, id: &str) -> String;
    fn status_profile(&self, profile: &str) -> String;
    fn status_headers(&self) -> [&'static str; 5];
    fn status_global(&self, errors: usize, warnings: usize) -> String;
    fn coverage_title(&self) -> &'static str;
    fn coverage_rules(&self, c: (usize, usize)) -> String;
    fn coverage_behavior(&self, c: (usize, usize)) -> String;
    fn coverage_screens(&self, c: (usize, usize)) -> String;
    fn coverage_wireframes(&self, c: (usize, usize)) -> String;
    fn coverage_adr(&self, c: (usize, usize)) -> String;
    fn status_next(&self, layer: &str) -> String;
    fn status_all_validated(&self) -> String;
    fn validate_error(&self, error: &crate::status::ValidateError) -> String;
    fn validate_done(&self, layer: &str, from: Option<&str>, to: &str) -> String;
    fn validate_forced(&self, warnings: usize) -> String;
    fn prompt_profile(&self) -> &'static str;
    fn prompt_confirm(&self, name: &str, profile: &str, target: &str) -> String;
    /// Next steps after `init`; `bold` wraps the parts to emphasise.
    fn init_next_steps(&self, bold: &dyn Fn(&str) -> String) -> String;
    fn init_example_notice(&self) -> &'static str;
    fn stats(&self, rules: usize, use_cases: usize, events: usize, screens: usize) -> String;
    fn summary_errors(&self, errors: usize, warnings: usize) -> String;
    fn summary_warnings(&self, warnings: usize) -> String;
    fn summary_ok(&self) -> &'static str;
    /// One-line description of a check (SARIF rules, documentation).
    fn check_description(&self, check: &str) -> &'static str;
    /// Heading of a design layer (`00-vision` → `00 · Vision`).
    fn layer_label(&self, layer: &str) -> &'static str;
    /// Verb shown on graph edges for a link kind code (`tests` → `teste`).
    fn link_label(&self, kind: &str) -> &'static str;
    fn files_label(&self) -> &'static str;
    /// Column headings of the traceability matrix.
    fn matrix_headers(&self) -> [&'static str; 7];
    /// A new `matrice.md`, around the generated block.
    fn matrix_document(&self, block: &str) -> String;
    fn trace_written(&self, file: &str, rows: usize) -> String;
    fn trace_unchanged(&self, file: &str) -> String;
    fn trace_outdated(&self, file: &str) -> String;
    fn trace_up_to_date(&self, file: &str) -> String;
    fn trace_no_docs(&self) -> String;
    fn write_failed(&self, file: &str, reason: &str) -> String;
    fn graph_written(&self, file: &str, elements: usize, links: usize) -> String;
}

/// The catalogue of a language.
pub fn catalog(lang: Lang) -> &'static dyn Catalog {
    match lang {
        Lang::Fr => &French,
    }
}
