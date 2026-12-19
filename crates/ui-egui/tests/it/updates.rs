//! Help ▸ Check for updates (issue #28), with stand-in release sources (no network): the source is
//! the `CheckSource` given in the services the app is built with.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use craft::host::Host;
use craft::update::updater::CheckSource;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::settings::import_json;

use crate::control::{info, services_asking};
use crate::support::AppHarness as _;

fn release(tag: &str) -> craft::update::Release {
    craft::update::Release {
        tag: tag.to_string(),
        version: craft::update::parse_version(tag),
        html_url: format!("https://github.com/storytold/pdfcraft/releases/tag/{tag}"),
        ..Default::default()
    }
}

/// A source that counts the times it is asked and always offers `v99.0.0`.
fn counting_source(calls: &Arc<AtomicUsize>) -> CheckSource {
    let calls = calls.clone();
    Arc::new(move || {
        calls.fetch_add(1, SeqCst);
        Ok(Some(release("v99.0.0")))
    })
}

/// An app on the default host whose update check asks `source`.
fn app_asking(source: CheckSource) -> PdfCraftApp {
    let host = Arc::new(Host::builder(info()).build());
    let mut app = PdfCraftApp::with_host(host, services_asking(Some(source)));
    app.set_option(&egui::Context::default(), "language", "en").unwrap();
    app
}

/// The desktop app's start, with `settings` applied, and the count of what the source was asked.
fn started_with(settings: &'static str) -> (Harness<'static, PdfCraftApp>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let source = counting_source(&calls);
    let h = Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = app_asking(source);
            app.set_startup_update_check(true);
            app.apply_settings(&import_json(settings).0);
            app
        }
    });
    (h, calls)
}

#[test]
fn pinned_host_build_does_not_offer_a_standalone_update() {
    let (mut h, calls) = started_with("{}");
    h.run_steps(6);
    assert_eq!(calls.load(SeqCst), 0);
    assert!(h.query_by_label_contains("Checking for updates").is_none());
}

#[test]
fn legacy_startup_and_retired_commands_never_query_for_updates() {
    let (mut h, calls) = started_with(r#"{"check_updates_at_start":true}"#);
    h.run_steps(6);
    for id in ["help.check_updates", "help.github", "help.app_page", "help.discord", "help.website"] {
        assert!(!h.execute(id));
    }
    h.run_steps(6);
    assert_eq!(calls.load(SeqCst), 0);
}
