//! « Imprimer » (docs/io/printing.md): a PDF the app made handed to the system's printing,
//! which brings its own dialog (printer, copies, pages, paper) and preview.
//!
//! - **macOS**: PDFKit's print operation, its dialog a sheet over the window (it does not
//!   block the event loop); a page larger than the printer's paper shrunk to fit, the others
//!   printed at their size (a drawing's scale kept).
//! - **Windows**: the system's print dialog, then the PDF's pages drawn as vectors into a
//!   Direct2D print job (`windows.rs`); a page larger than the paper shrunk to fit, as on macOS.
//! - **Linux**: no common print dialog to call: the PDF opened in the system's viewer, which
//!   prints.
//! - **Web**: the PDF in a hidden frame of the page, whose `print()` opens the browser's
//!   dialog.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::print_pdf;

#[cfg(not(windows))]
use crate::system::file::Inbox;

/// Prints `pdf` (named `name`, a file name ending in `.pdf`, as the system's queue and a
/// temporary copy show it). `Err` with what went wrong, said to the user; a failure after the
/// system's dialog (Windows) arrives later in `inbox`.
#[cfg(target_os = "macos")]
pub fn print_pdf(pdf: Vec<u8>, _name: &str, frame: &eframe::Frame, _inbox: &Inbox, _ctx: &egui::Context) -> Result<(), String> {
    use objc2::{AnyThread as _, MainThreadMarker};
    use objc2_foundation::NSData;
    use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};

    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let window = match frame.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::AppKit(h)) => {
            // SAFETY: the handle's view is the app's, alive while its window is.
            let view: &objc2_app_kit::NSView = unsafe { h.ns_view.cast().as_ref() };
            view.window()
        }
        _ => None,
    };
    let data = NSData::with_bytes(&pdf);
    // SAFETY: PDFKit's documented calls, on the main thread. The document and its operation
    // are kept until the next print: the sheet runs after this returns, and the operation does
    // not keep its document alive.
    unsafe {
        let doc = PDFDocument::initWithData(PDFDocument::alloc(), &data).ok_or("PDFKit cannot read the PDF")?;
        let info = objc2_app_kit::NSPrintInfo::sharedPrintInfo();
        let op = doc
            .printOperationForPrintInfo_scalingMode_autoRotate(Some(&info), PDFPrintScalingMode::PageScaleDownToFit, true, mtm)
            .ok_or("PDFKit gives no print operation")?;
        op.setShowsPrintPanel(true);
        op.setShowsProgressPanel(true);
        LAST.with(|last| *last.borrow_mut() = Some((doc, op.clone())));
        match window {
            Some(w) => op.runOperationModalForWindow_delegate_didRunSelector_contextInfo(&w, None, None, std::ptr::null_mut()),
            None => {
                op.runOperation();
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
thread_local! {
    /// The last print's document and operation, alive while its sheet may run.
    static LAST: std::cell::RefCell<Option<(objc2::rc::Retained<objc2_pdf_kit::PDFDocument>, objc2::rc::Retained<objc2_app_kit::NSPrintOperation>)>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn print_pdf(pdf: Vec<u8>, name: &str, _frame: &eframe::Frame, _inbox: &Inbox, _ctx: &egui::Context) -> Result<(), String> {
    let path = temporary(pdf, name)?;
    crate::system::open::file(&path.display().to_string());
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn print_pdf(pdf: Vec<u8>, _name: &str, _frame: &eframe::Frame, _inbox: &Inbox, _ctx: &egui::Context) -> Result<(), String> {
    use wasm_bindgen::JsCast as _;
    let js = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(&pdf[..]));
    let props = web_sys::BlobPropertyBag::new();
    props.set_type("application/pdf");
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &props).map_err(js)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js)?;
    let doc = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    // The frame of the last print, if any, gives its place.
    if let Some(old) = doc.get_element_by_id(FRAME_ID) {
        if let Some(src) = old.get_attribute("src") {
            let _ = web_sys::Url::revoke_object_url(&src);
        }
        old.remove();
    }
    let frame: web_sys::HtmlIFrameElement = doc.create_element("iframe").map_err(js)?.dyn_into().map_err(|_| "no iframe")?;
    frame.set_id(FRAME_ID);
    // Out of sight, yet laid out: a frame not displayed prints nothing in some browsers.
    let _ = frame.style().set_css_text("position:fixed;right:0;bottom:0;width:1px;height:1px;border:0;opacity:0");
    let target = frame.clone();
    let onload = wasm_bindgen::closure::Closure::once_into_js(move || {
        if let Some(w) = target.content_window() {
            let _ = w.focus();
            let _ = w.print();
        }
    });
    frame.set_onload(Some(onload.unchecked_ref()));
    frame.set_src(&url);
    doc.body().ok_or("no body")?.append_child(&frame).map_err(js)?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
const FRAME_ID: &str = "skraft-print";

/// `pdf` written as `name` in a folder of the app's in the temporary folder, for the
/// application that prints it: kept there (the printing may read it later), the next print
/// of the same name overwriting it.
#[cfg(all(unix, not(target_os = "macos")))]
fn temporary(pdf: Vec<u8>, name: &str) -> Result<std::path::PathBuf, String> {
    let dir = std::env::temp_dir().join("Skraft");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(name);
    std::fs::write(&path, pdf).map_err(|e| e.to_string())?;
    Ok(path)
}

/// The pages to print, 0-based and in their order, from the dialog's ranges (1-based,
/// inclusive; past the last page dropped); all of them without ranges.
#[cfg_attr(not(windows), allow(dead_code))]
fn page_indices(count: u32, ranges: Option<&[(u32, u32)]>) -> Vec<u32> {
    match ranges {
        None => (0..count).collect(),
        Some(ranges) => ranges.iter().flat_map(|&(from, to)| from.max(1) - 1..to.min(count)).collect(),
    }
}

/// How a page of size `page` is laid on a paper of size `paper` (same unit), as a 2D affine
/// transform's `[M11, M12, M21, M22, M31, M32]` (row vectors, y down): turned a quarter when
/// their orientations differ, shrunk when it is larger than the paper — never enlarged, a
/// drawing printed on its paper keeping its scale — and centred.
#[cfg_attr(not(windows), allow(dead_code))]
fn placement(page: [f32; 2], paper: [f32; 2]) -> [f32; 6] {
    let landscape = |[w, h]: [f32; 2]| w > h * 1.01;
    let portrait = |[w, h]: [f32; 2]| h > w * 1.01;
    let turned = (landscape(page) && portrait(paper)) || (portrait(page) && landscape(paper));
    let [w, h] = if turned { [page[1], page[0]] } else { page };
    let s = (paper[0] / w).min(paper[1] / h).min(1.0);
    let (x, y) = ((paper[0] - s * w) / 2.0, (paper[1] - s * h) / 2.0);
    // Turned clockwise: (x, y) → (page height − y, x).
    if turned { [0.0, s, -s, 0.0, x + s * page[1], y] } else { [s, 0.0, 0.0, s, x, y] }
}

/// The paper a page of size `size` (DIPs, 96 per inch) is, either way round.
#[cfg_attr(not(windows), allow(dead_code))]
fn paper_of(size: [f32; 2]) -> Option<crate::kit::paper::Paper> {
    let mm = |d: f32| d / 96.0 * 25.4;
    let (a, b) = (mm(size[0].min(size[1])), mm(size[0].max(size[1])));
    crate::kit::paper::Paper::ALL.into_iter().find(|p| {
        let [w, h] = p.mm();
        (a - w).abs() < 2.0 && (b - h).abs() < 2.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::paper::Paper;

    /// Where `t` takes the point `p`.
    fn apply(t: [f32; 6], [x, y]: [f32; 2]) -> [f32; 2] {
        [x * t[0] + y * t[2] + t[4], x * t[1] + y * t[3] + t[5]]
    }

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
    }

    #[test]
    fn pages_follow_the_ranges() {
        assert_eq!(page_indices(3, None), vec![0, 1, 2]);
        assert_eq!(page_indices(10, Some(&[(2, 3), (7, 7)])), vec![1, 2, 6]);
        assert_eq!(page_indices(4, Some(&[(3, 9)])), vec![2, 3]);
    }

    #[test]
    fn a_page_on_its_own_paper_keeps_its_place() {
        let a4 = [793.7, 1122.5];
        assert_eq!(placement(a4, a4), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn a_smaller_page_is_centred_not_enlarged() {
        let t = placement([100.0, 200.0], [300.0, 400.0]);
        assert!(near(apply(t, [0.0, 0.0]), [100.0, 100.0]));
        assert!(near(apply(t, [100.0, 200.0]), [200.0, 300.0]));
    }

    #[test]
    fn a_larger_page_is_shrunk_to_fit() {
        let t = placement([1000.0, 2000.0], [500.0, 2000.0]);
        assert!(near(apply(t, [0.0, 0.0]), [0.0, 500.0]));
        assert!(near(apply(t, [1000.0, 2000.0]), [500.0, 1500.0]));
    }

    #[test]
    fn a_landscape_page_turns_on_portrait_paper() {
        let (page, paper) = ([1122.5, 793.7], [793.7, 1122.5]);
        let t = placement(page, paper);
        // Clockwise: the page's top left at the paper's top right, its bottom left at the top left.
        assert!(near(apply(t, [0.0, 0.0]), [793.7, 0.0]));
        assert!(near(apply(t, [0.0, 793.7]), [0.0, 0.0]));
        assert!(near(apply(t, [1122.5, 793.7]), [0.0, 1122.5]));
    }

    #[test]
    fn papers_known_either_way_round() {
        let dips = |mm: f32| mm / 25.4 * 96.0;
        assert_eq!(paper_of([dips(210.0), dips(297.0)]), Some(Paper::A4));
        assert_eq!(paper_of([dips(420.0), dips(297.0)]), Some(Paper::A3));
        assert_eq!(paper_of([dips(279.4), dips(215.9)]), Some(Paper::Letter));
        assert_eq!(paper_of([dips(594.0), dips(841.0)]), None);
    }
}
