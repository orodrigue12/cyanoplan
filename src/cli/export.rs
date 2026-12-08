//! `cyanoplan export [dossier] [--output dossier] [--pdf [fichier]] [--plantuml-server URL]`

use std::io::Write;
use std::path::PathBuf;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::core::Project;
use crate::i18n::Catalog;
use crate::site::plantuml::{Cache, Renderer};
use crate::site::{Options, build, pdf, print_document};

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let project = Project::load(&target_dir(m));
    if !project.has_docs() {
        let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.trace_no_docs())));
        return 1;
    }
    let renderer = Renderer::detect(m.get_one::<String>("plantuml-server").map(String::as_str));
    let opts = Options {
        plantuml: renderer.clone(),
        live_reload: false,
    };
    let output = m
        .get_one::<PathBuf>("output")
        .map(|o| crate::core::fs::resolve(o))
        .unwrap_or_else(|| project.root().join("site"));
    let mut cache = Cache::default();
    let site = build(&project, &opts, cat, &mut cache);
    if let Err(e) = site.write(&output) {
        let _ = writeln!(
            out,
            "{}\n",
            p.red(&format!(
                "  {}",
                cat.write_failed(&output.display().to_string(), &e.to_string())
            ))
        );
        return 1;
    }
    let _ = writeln!(
        out,
        "{}",
        p.green(&format!(
            "  {}",
            cat.export_written(site.pages(), &output.display().to_string())
        ))
    );
    let _ = writeln!(
        out,
        "{}",
        p.dim(&format!("    {}", cat.export_plantuml(&renderer.describe())))
    );

    if m.contains_id("pdf") && m.value_source("pdf").is_some() {
        let html = output.join("conception.html");
        if let Err(e) = std::fs::write(&html, print_document(&project, &opts, cat, &mut cache)) {
            let _ = writeln!(
                out,
                "{}\n",
                p.red(&format!(
                    "  {}",
                    cat.write_failed(&html.display().to_string(), &e.to_string())
                ))
            );
            return 1;
        }
        let pdf_path = m
            .get_one::<PathBuf>("pdf")
            .map(|f| crate::core::fs::resolve(f))
            .unwrap_or_else(|| output.join("conception.pdf"));
        match pdf::find_browser() {
            None => {
                let _ = writeln!(
                    out,
                    "{}",
                    p.yellow(&format!("  {}", cat.export_pdf_no_browser(&html.display().to_string())))
                );
            }
            Some(browser) => match pdf::print(&browser, &html, &pdf_path) {
                Ok(()) => {
                    let name = browser
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let _ = writeln!(
                        out,
                        "{}",
                        p.green(&format!(
                            "  {}",
                            cat.export_pdf_written(&pdf_path.display().to_string(), &name)
                        ))
                    );
                }
                Err(e) => {
                    let _ = writeln!(
                        out,
                        "{}\n",
                        p.red(&format!("  {}", cat.export_pdf_failed(&e, &html.display().to_string())))
                    );
                    return 1;
                }
            },
        }
    }
    let _ = writeln!(out);
    0
}
