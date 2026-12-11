//! « Imprimer » (docs/io/printing.md): a PDF the app made handed to the system's printing,
//! which brings its own dialog (printer, copies, pages, paper) and preview.
//!
//! - **macOS**: PDFKit's print operation, its dialog a sheet over the window (it does not
//!   block the event loop); a page larger than the printer's paper shrunk to fit, the others
//!   printed at their size (a drawing's scale kept).
//! - **Windows**: the PDF written to the temporary folder, then the shell's « print » verb,
//!   carried out by the application registered for PDFs.
//! - **Linux**: no common print dialog to call: the PDF opened in the system's viewer, which
//!   prints.
//! - **Web**: the PDF in a hidden frame of the page, whose `print()` opens the browser's
//!   dialog.

/// Prints `pdf` (named `name`, a file name ending in `.pdf`, as the system's queue and a
/// temporary copy show it). `Err` with what went wrong, said to the user.
#[cfg(target_os = "macos")]
pub fn print_pdf(pdf: Vec<u8>, _name: &str, frame: &eframe::Frame) -> Result<(), String> {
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

#[cfg(windows)]
pub fn print_pdf(pdf: Vec<u8>, name: &str, _frame: &eframe::Frame) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt as _;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let path = temporary(pdf, name)?;
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let (verb, file) = (wide("print".as_ref()), wide(path.as_os_str()));
    // SAFETY: two NUL-terminated strings alive through the call, no window, no parameters.
    let done =
        unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    // Above 32: carried out; else no application prints PDFs here.
    if done as usize > 32 { Ok(()) } else { Err(format!("ShellExecute print: {}", done as usize)) }
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn print_pdf(pdf: Vec<u8>, name: &str, _frame: &eframe::Frame) -> Result<(), String> {
    let path = temporary(pdf, name)?;
    crate::app::open_file(&path.display().to_string());
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn print_pdf(pdf: Vec<u8>, _name: &str, _frame: &eframe::Frame) -> Result<(), String> {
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
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "macos")))]
fn temporary(pdf: Vec<u8>, name: &str) -> Result<std::path::PathBuf, String> {
    let dir = std::env::temp_dir().join("Skraft");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(name);
    std::fs::write(&path, pdf).map_err(|e| e.to_string())?;
    Ok(path)
}
