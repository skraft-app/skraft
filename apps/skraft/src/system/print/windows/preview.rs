//! The modern print dialog, with its preview (docs/io/printing.md#printing-a-pdf): WinRT's
//! `PrintManager` for the app's window, fed by a document source of ours (`Source`) which
//! Windows asks for the page count (`Paginate`), each preview page at the size it shows it
//! (`MakePage`), then the job (`MakeDocument`) — every page drawn by the same `Painter` as the
//! classic dialog's job. The same on Windows 10 and 11.
//!
//! Windows calls the source from threads of its own; its state is behind a lock. Each call is
//! logged (`RUST_LOG=skraft=info`): the only trace of what Windows asked, when it shows a
//! blank preview.

use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use windows::Data::Pdf::PdfDocument;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Printing::{
    IPrintDocumentSource, IPrintDocumentSource_Impl, PrintManager, PrintMediaSize, PrintOrientation, PrintTaskCompletedEventArgs,
    PrintTaskCompletion, PrintTaskOptions, PrintTaskRequestedEventArgs, PrintTaskSourceRequestedHandler, StandardPrintTaskOptions,
};
use windows::Win32::Foundation::{E_FAIL, HWND};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, ID2D1Image,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::Graphics::Printing::{FinalPageCount, IPrintPreviewDxgiPackageTarget};
use windows::Win32::Storage::Xps::Printing::IPrintDocumentPackageTarget;
use windows::Win32::System::WinRT::Printing::{
    IPrintDocumentPageSource, IPrintDocumentPageSource_Impl, IPrintManagerInterop, IPrintPreviewPageCollection,
    IPrintPreviewPageCollection_Impl,
};
use windows::core::{GUID, HSTRING, IInspectable, IUnknownImpl as _, Interface as _, Ref, implement};

use super::{Painter, at, load};
use crate::kit::paper::Paper;
use crate::system::file::{Inbox, Outcome};

/// The preview's package target (`ID_PREVIEWPACKAGETARGET_DXGI`, documentpackagetarget.h).
const PREVIEW_TARGET: GUID = GUID::from_u128(0x1a6dd0ad_1e2a_4e99_a5ba_91f17818290e);

/// The job page Windows asks for when it leaves the choice to the app: the first.
const APPLICATION_DEFINED: u32 = u32::MAX;

/// What is printed, shared by the dialog's calls.
pub(super) struct Job {
    pub pdf: Arc<[u8]>,
    /// Its first page's size (DIPs): the dialog's orientation and paper at first.
    pub first: [f32; 2],
    /// The job's name in the printer's queue.
    pub name: String,
    pub inbox: Inbox,
    pub ctx: egui::Context,
}

impl Job {
    /// A failure after the dialog, said to the user.
    fn failed(&self, error: String) {
        log::error!("print: {error}");
        self.inbox.put(Outcome::PrintFailed { error });
        self.ctx.request_repaint();
    }
}

thread_local! {
    /// The window's print manager and the handler set on it for the last print, taken off at
    /// the next: the manager is the window's, kept by Windows from one print to the next.
    static LAST: RefCell<Option<(PrintManager, i64)>> = const { RefCell::new(None) };
}

/// Opens the modern print dialog over `owner` for `job`. `Err`: no such dialog here (the
/// classic one then, `super::dialog`).
pub(super) fn show(owner: HWND, job: Job) -> Result<(), String> {
    let job = Arc::new(job);
    let interop = windows::core::factory::<PrintManager, IPrintManagerInterop>().map_err(at("print manager"))?;
    // SAFETY: on the UI thread, which owns `owner`.
    let manager: PrintManager = unsafe { interop.GetForWindow(owner) }.map_err(at("print manager of the window"))?;
    LAST.with(|last| {
        if let Some((manager, token)) = last.borrow_mut().take() {
            let _ = manager.RemovePrintTaskRequested(token);
        }
    });
    let asked = job.clone();
    let handler = TypedEventHandler::new(move |_, args: Ref<PrintTaskRequestedEventArgs>| {
        let done = requested(args.ok()?, &asked);
        if let Err(e) = &done {
            log::error!("print: task request: {e}");
        }
        done
    });
    let token = manager.PrintTaskRequested(&handler).map_err(at("print task handler"))?;
    LAST.with(|last| *last.borrow_mut() = Some((manager.clone(), token)));
    // SAFETY: as above.
    match unsafe { interop.ShowPrintUIForWindowAsync::<IInspectable>(owner) } {
        Ok(_) => Ok(()),
        Err(e) => {
            let _ = manager.RemovePrintTaskRequested(token);
            LAST.with(|last| *last.borrow_mut() = None);
            Err(at("print dialog")(e))
        }
    }
}

/// The dialog asks for its task: made with our source, set to the first page's orientation
/// and paper, the paper and the pages offered.
fn requested(args: &PrintTaskRequestedEventArgs, job: &Arc<Job>) -> windows::core::Result<()> {
    log::info!("print: task requested");
    let sourced = job.clone();
    let source = PrintTaskSourceRequestedHandler::new(move |args| {
        log::info!("print: source requested");
        let source: IPrintDocumentSource = Source { job: sourced.clone(), state: Mutex::default() }.into();
        args.ok()?.SetSource(&source)
    });
    let task = args.Request()?.CreatePrintTask(&HSTRING::from(job.name.as_str()), &source)?;
    let options = task.Options()?;
    let [w, h] = job.first;
    options.SetOrientation(if w > h { PrintOrientation::Landscape } else { PrintOrientation::Portrait })?;
    if let Some(paper) = super::super::paper_of(job.first) {
        options.SetMediaSize(match paper {
            Paper::A4 => PrintMediaSize::IsoA4,
            Paper::A3 => PrintMediaSize::IsoA3,
            Paper::Letter => PrintMediaSize::NorthAmericaLetter,
        })?;
    }
    let shown = options.DisplayedOptions()?;
    for option in [StandardPrintTaskOptions::MediaSize()?, StandardPrintTaskOptions::CustomPageRanges()?] {
        if !(0..shown.Size()?).any(|i| shown.GetAt(i).is_ok_and(|o| o == option)) {
            shown.Append(&option)?;
        }
    }
    let ranges = options.PageRangeOptions()?;
    ranges.SetAllowAllPages(true)?;
    ranges.SetAllowCustomSetOfPages(true)?;
    ranges.SetAllowCurrentPage(false)?;
    let completed = job.clone();
    task.Completed(&TypedEventHandler::new(move |_, args: Ref<PrintTaskCompletedEventArgs>| {
        let completion = args.ok()?.Completion()?;
        log::info!("print: task completed ({})", completion.0);
        if completion == PrintTaskCompletion::Failed {
            completed.failed("the print task failed".into());
        }
        Ok(())
    }))?;
    Ok(())
}

/// The document source the dialog draws its preview and its job from.
#[implement(IPrintDocumentSource, IPrintDocumentPageSource, IPrintPreviewPageCollection)]
struct Source {
    job: Arc<Job>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// The PDF read and what draws it, made at the first call that needs them.
    drawing: Option<(Painter, PdfDocument)>,
    /// Where the preview's pages go.
    preview: Option<IPrintPreviewDxgiPackageTarget>,
    /// The paper the dialog shows (DIPs), from its last pagination.
    paper: Option<[f32; 2]>,
}

// SAFETY: the state is only reached through the lock, one call at a time; Direct2D's factory is
// multithreaded (`Painter::new`), the PDF and the targets are free-threaded.
unsafe impl Send for State {}

impl State {
    fn drawing(&mut self, pdf: &[u8]) -> Result<&(Painter, PdfDocument), String> {
        if self.drawing.is_none() {
            // SAFETY: made on this thread, used under the lock.
            let painter = unsafe { Painter::new() }?;
            self.drawing = Some((painter, load(pdf)?));
        }
        Ok(self.drawing.as_ref().expect("made above"))
    }
}

/// `step`'s error, logged, as COM's.
fn failed(step: &str, e: String) -> windows::core::Error {
    log::error!("print: {step}: {e}");
    windows::core::Error::new(E_FAIL, e)
}

impl IPrintDocumentSource_Impl for Source_Impl {}

impl IPrintDocumentPageSource_Impl for Source_Impl {
    fn GetPreviewPageCollection(&self, target: Ref<IPrintDocumentPackageTarget>) -> windows::core::Result<IPrintPreviewPageCollection> {
        log::info!("print: preview asked");
        // SAFETY: the target Windows gave, asked for its preview part.
        let preview: IPrintPreviewDxgiPackageTarget =
            unsafe { target.ok()?.GetPackageTarget(&PREVIEW_TARGET) }.map_err(|e| failed("preview target", e.to_string()))?;
        self.state.lock().map_err(|_| failed("preview", "lock poisoned".into()))?.preview = Some(preview);
        Ok(self.to_interface())
    }

    fn MakeDocument(&self, options: Ref<IInspectable>, target: Ref<IPrintDocumentPackageTarget>) -> windows::core::Result<()> {
        log::info!("print: job asked");
        let options: PrintTaskOptions = options.ok()?.cast()?;
        let target = target.ok()?;
        let done = (|| {
            let ranges = options.CustomPageRanges().map_err(at("page ranges"))?;
            let ranges = (0..ranges.Size().map_err(at("page ranges"))?)
                .map(|i| {
                    let r = ranges.GetAt(i)?;
                    Ok((r.FirstPageNumber()?.max(1) as u32, r.LastPageNumber()?.max(1) as u32))
                })
                .collect::<windows::core::Result<Vec<_>>>()
                .map_err(at("page ranges"))?;
            let mut state = self.state.lock().map_err(|_| "lock poisoned".to_owned())?;
            let (painter, doc) = state.drawing(&self.job.pdf)?;
            let count = doc.PageCount().map_err(at("page count"))?;
            let pages = super::super::page_indices(count, (!ranges.is_empty()).then_some(&ranges[..]));
            log::info!("print: {} of {count} pages, ranges {ranges:?}", pages.len());
            // SAFETY: under the lock; the control and its pages on this call's thread.
            unsafe {
                let control = painter.print_control(target)?;
                for (n, index) in pages.into_iter().enumerate() {
                    let page = doc.GetPage(index).map_err(at("page"))?;
                    let paper = options.GetPageDescription(n as u32 + 1).map_err(at("page description"))?.PageSize;
                    painter.send(&control, &page, [paper.Width, paper.Height])?;
                }
                control.Close().map_err(at("closing the print job"))
            }
        })();
        done.map_err(|e| {
            self.job.failed(e.clone());
            windows::core::Error::new(E_FAIL, e)
        })
    }
}

impl IPrintPreviewPageCollection_Impl for Source_Impl {
    fn Paginate(&self, page: u32, options: Ref<IInspectable>) -> windows::core::Result<()> {
        let page = if page == APPLICATION_DEFINED { 1 } else { page };
        let options: PrintTaskOptions = options.ok()?.cast()?;
        let paper = options.GetPageDescription(page).map_err(|e| failed("page description", e.to_string()))?.PageSize;
        let mut state = self.state.lock().map_err(|_| failed("pagination", "lock poisoned".into()))?;
        let count = state.drawing(&self.job.pdf).and_then(|(_, doc)| doc.PageCount().map_err(at("page count")));
        let count = count.map_err(|e| failed("pagination", e))?;
        log::info!("print: paginate from page {page}: {count} pages on {} × {}", paper.Width, paper.Height);
        state.paper = Some([paper.Width, paper.Height]);
        let preview = state.preview.as_ref().ok_or_else(|| failed("pagination", "no preview target".into()))?;
        // SAFETY: the target the dialog gave. The pages drawn for the former options (another
        // paper) are dropped first, as Microsoft's sample does.
        unsafe {
            preview.InvalidatePreview()?;
            preview.SetJobPageCount(FinalPageCount, count)
        }
    }

    fn MakePage(&self, page: u32, width: f32, height: f32) -> windows::core::Result<()> {
        let page = if page == APPLICATION_DEFINED { 1 } else { page };
        log::info!("print: preview page {page} at {width} × {height}");
        let mut state = self.state.lock().map_err(|_| failed("preview", "lock poisoned".into()))?;
        let paper = state.paper;
        let preview = state.preview.clone().ok_or_else(|| failed("preview", "no preview target".into()))?;
        let (painter, doc) = state.drawing(&self.job.pdf).map_err(|e| failed("preview", e))?;
        // SAFETY: under the lock; the surface ours until handed to the preview.
        unsafe { preview_page(painter, doc, &preview, page, [width, height], paper) }.map_err(|e| failed("preview", e))
    }
}

/// Page `page` (1-based) drawn on the paper `paper` (DIPs; the page's own size when unknown),
/// fitted into the `size` pixels the dialog offers, handed to the preview.
unsafe fn preview_page(
    painter: &Painter,
    doc: &PdfDocument,
    preview: &IPrintPreviewDxgiPackageTarget,
    page: u32,
    size: [f32; 2],
    paper: Option<[f32; 2]>,
) -> Result<(), String> {
    unsafe {
        let pdf_page = doc.GetPage(page - 1).map_err(at("page"))?;
        let page_size = pdf_page.Size().map_err(at("page size"))?;
        let page_size = [page_size.Width, page_size.Height];
        let paper = paper.unwrap_or(page_size);
        let drawn = painter.drawn(&pdf_page)?;
        // The paper fitted into the room the dialog offers, keeping its own proportions: the
        // room may still have the former paper's (the target refuses a surface that does not
        // match the paper).
        let scale = (size[0] / paper[0]).min(size[1] / paper[1]);
        let pixels = [((paper[0] * scale).round() as u32).max(1), ((paper[1] * scale).round() as u32).max(1)];
        let desc = D3D11_TEXTURE2D_DESC {
            Width: pixels[0],
            Height: pixels[1],
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture: Option<ID3D11Texture2D> = None;
        painter.d3d().CreateTexture2D(&desc, None, Some(&mut texture)).map_err(at("preview texture"))?;
        let surface: IDXGISurface = texture.ok_or("preview texture: none")?.cast().map_err(at("preview surface"))?;
        // The paper's DIPs to the surface's pixels.
        let dpi = 96.0 * scale;
        let properties = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let context = &painter.context;
        let bitmap = context.CreateBitmapFromDxgiSurface(&surface, Some(&properties)).map_err(at("preview bitmap"))?;
        context.SetTarget(&bitmap);
        context.SetDpi(dpi, dpi);
        context.BeginDraw();
        context.Clear(Some(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }));
        painter.place(&drawn, page_size, paper);
        let ended = context.EndDraw(None, None);
        context.SetTarget(None::<&ID2D1Image>);
        context.SetDpi(96.0, 96.0);
        ended.map_err(at("drawing the preview"))?;
        preview
            .DrawPage(page, &surface, dpi, dpi)
            .map_err(|e| format!("handing the preview ({} × {} px for {} × {} DIPs): {e}", pixels[0], pixels[1], paper[0], paper[1]))
    }
}
