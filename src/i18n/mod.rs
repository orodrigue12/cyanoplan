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
    MissingFile { path: String },
    UnreplacedVariable { variable: String, file: String },
    RuleTestedButUndefined { rule: String, file: String },
    RuleWithoutSpecification { rule: String },
    NotInMatrix { id: String },
    UseCaseWithoutSheet { use_case: String },
    EventWithoutAsyncApiMessage { event: String },
    ScreensWithoutWireframe { screens: Vec<String> },
    OpenQuestions { count: usize },
    LayersNotValidated { layers: Vec<(String, String)> },
    InvalidConfig { reason: String },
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
    /// Next steps after `init`; `bold` wraps the parts to emphasise.
    fn init_next_steps(&self, bold: &dyn Fn(&str) -> String) -> String;
    fn init_example_notice(&self) -> &'static str;
    fn stats(&self, rules: usize, use_cases: usize, events: usize, screens: usize) -> String;
    fn summary_errors(&self, errors: usize, warnings: usize) -> String;
    fn summary_warnings(&self, warnings: usize) -> String;
    fn summary_ok(&self) -> &'static str;
}

/// The catalogue of a language.
pub fn catalog(lang: Lang) -> &'static dyn Catalog {
    match lang {
        Lang::Fr => &French,
    }
}
