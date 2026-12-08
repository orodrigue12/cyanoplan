//! Terminal styles. Colours are written as ANSI codes and removed by
//! `anstream` when the output is not a terminal or `NO_COLOR` is set.

use anstyle::{AnsiColor, Style};

use crate::i18n::Catalog;

#[derive(Debug, Clone, Copy, Default)]
pub struct Painter;

impl Painter {
    fn paint(self, style: Style, text: &str) -> String {
        format!("{style}{text}{style:#}")
    }

    pub fn red(self, t: &str) -> String {
        self.paint(AnsiColor::Red.on_default(), t)
    }
    pub fn green(self, t: &str) -> String {
        self.paint(AnsiColor::Green.on_default(), t)
    }
    pub fn yellow(self, t: &str) -> String {
        self.paint(AnsiColor::Yellow.on_default(), t)
    }
    pub fn blue(self, t: &str) -> String {
        self.paint(AnsiColor::Blue.on_default(), t)
    }
    pub fn dim(self, t: &str) -> String {
        self.paint(Style::new().dimmed(), t)
    }
    pub fn bold(self, t: &str) -> String {
        self.paint(Style::new().bold(), t)
    }
    pub fn red_bold(self, t: &str) -> String {
        self.paint(AnsiColor::Red.on_default().bold(), t)
    }
    pub fn yellow_bold(self, t: &str) -> String {
        self.paint(AnsiColor::Yellow.on_default().bold(), t)
    }
    pub fn green_bold(self, t: &str) -> String {
        self.paint(AnsiColor::Green.on_default().bold(), t)
    }
    pub fn blue_bold(self, t: &str) -> String {
        self.paint(AnsiColor::Blue.on_default().bold(), t)
    }
}

/// The banner printed before every command, followed by a blank line.
pub fn banner(cat: &dyn Catalog) -> String {
    let p = Painter;
    format!(
        "{}{}",
        p.blue_bold("\n  ◆ Cyanoplan"),
        p.dim(&format!(" v{} — {}\n", crate::VERSION, cat.tagline()))
    )
}
