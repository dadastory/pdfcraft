/// Told every frame whether any tab has unsaved work, or an OCR review is not yet accepted or
/// rejected, so a host page can warn before leaving.
pub type HostDirtyFn = Box<dyn FnMut(bool)>;

/// Host publication and resource hooks keep cloud publication separate from a file download.
pub type HostAssetReply = Box<dyn FnOnce(&mut crate::PdfCraftApp, &egui::Context, String, Vec<u8>)>;
pub type HostPublicationFn = Box<dyn Fn(pdfcraft_engine::DocId, u64, bool) -> Result<(), String>>;
pub type HostFilesFn = Box<dyn Fn(crate::files::FilePurpose, bool, crate::files::FileRequest)>;
pub type HostOpenedFn = Box<dyn Fn(pdfcraft_engine::DocId, &std::sync::Arc<Vec<u8>>)>;
pub type HostAssetFn = Box<dyn Fn(pdfcraft_engine::DocId, u64, HostAssetReply)>;
pub(crate) type HostSaveContinuation = Box<dyn FnOnce(&mut crate::PdfCraftApp, &egui::Context)>;
/// Delivers a saved document to an embedding web page: name, bytes, and whether Save As was requested.
pub type HostSaveFn = Box<dyn Fn(&str, &[u8], bool) -> Result<(), String>>;
