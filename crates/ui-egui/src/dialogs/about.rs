//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use crate::PdfCraftApp;
use craft::ui::patterns::form_dialogs::{AboutInfo, AboutTab, HostedAbout};

fn info() -> AboutInfo {
    AboutInfo::new("PDF Editor", tl!("Based on PdfCraft, licensed under MIT OR Apache-2.0."), pdfcraft_engine::build_info::version())
        .built_with("Rendering: hayro · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)")
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
#[test]
fn embedded_about_has_no_outbound_links() {
    assert!(info().links.is_empty());
}
