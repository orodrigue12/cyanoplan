//! `cyanoplan serve [dossier] [--port 4000] [--open] [--plantuml-server URL]`

use std::io::Write;
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use clap::ArgMatches;

use super::style::Painter;
use super::target_dir;
use crate::core::Project;
use crate::i18n::Catalog;
use crate::site::plantuml::{Cache, Renderer};
use crate::site::server::{Shared, fingerprint, run as serve_forever};
use crate::site::{Options, build};

pub fn run(m: &ArgMatches, cat: &dyn Catalog, out: &mut dyn Write) -> u8 {
    let p = Painter;
    let root = target_dir(m);
    let port = m.get_one::<u16>("port").copied().unwrap_or(4000);
    let opts = Options {
        plantuml: Renderer::detect(m.get_one::<String>("plantuml-server").map(String::as_str)),
        live_reload: true,
    };
    let project = Project::load(&root);
    if !project.has_docs() {
        let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.trace_no_docs())));
        return 1;
    }
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            let _ = writeln!(out, "{}\n", p.red(&format!("  {}", cat.serve_failed(&e.to_string()))));
            return 1;
        }
    };
    let addr = listener.local_addr().map(|a| a.to_string()).unwrap_or_default();
    let url = format!("http://{addr}/");
    // Snapshot before the first build: a change made while it is served is
    // always seen by the loop below.
    let mut last = fingerprint(&root);
    let mut cache = Cache::default();
    let shared = Arc::new(Shared::default());
    shared.replace(build(&project, &opts, cat, &mut cache));
    let _ = writeln!(out, "{}", p.green(&format!("  {}", cat.serve_listening(&url))));
    let _ = writeln!(
        out,
        "{}",
        p.dim(&format!("    {}", cat.export_plantuml(&opts.plantuml.describe())))
    );
    let _ = out.flush();
    {
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || serve_forever(listener, shared));
    }
    if m.get_flag("open") {
        open_browser(&url);
    }
    loop {
        std::thread::sleep(Duration::from_millis(400));
        let now = fingerprint(&root);
        if now == last {
            continue;
        }
        last = now;
        let site = build(&Project::load(&root), &opts, cat, &mut cache);
        let pages = site.pages();
        shared.replace(site);
        let _ = writeln!(out, "{}", p.dim(&format!("  {}", cat.serve_rebuilt(pages))));
        let _ = out.flush();
    }
}

fn open_browser(url: &str) {
    let (program, args): (&str, Vec<&str>) = if cfg!(target_os = "macos") {
        ("open", vec![url])
    } else if cfg!(windows) {
        ("cmd", vec!["/C", "start", "", url])
    } else {
        ("xdg-open", vec![url])
    };
    let _ = std::process::Command::new(program).args(args).spawn();
}
