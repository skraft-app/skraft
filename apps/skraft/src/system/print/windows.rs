//! « Imprimer » on Windows (docs/io/printing.md#printing-a-pdf): the modern print dialog with
//! its preview (`preview.rs`); where it cannot open, the classic one
//! (`PrintDlgEx`: printer, pages, copies, its settings), then the PDF's pages drawn by
//! `Windows.Data.Pdf` into a Direct2D print job — vectors and real text, sent to the printer
//! through XPS with the dialog's settings as its print ticket.
//!
//! The dialog runs on the UI thread, modal over the window; the job on a thread of its own,
//! in COM's multithreaded apartment, its failure brought back to the app through the inbox.
//! Every step names itself in its error: the message says where a printer refused.

use std::ffi::c_void;
use std::sync::Arc;

use windows::Data::Pdf::{PdfDocument, PdfPage};
use windows::Storage::Streams::IRandomAccessStream;
use windows::Win32::Foundation::{GlobalFree, HGLOBAL, HMODULE, HWND};
use windows::Win32::Graphics::Direct2D::Common::{D2D_SIZE_F, D2D1_COMPOSITE_MODE_SOURCE_OVER};
use windows::Win32::Graphics::Direct2D::{
    D2D1_COLOR_SPACE_SRGB, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_MULTI_THREADED, D2D1_INTERPOLATION_MODE_LINEAR,
    D2D1_PRINT_CONTROL_PROPERTIES, D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT, D2D1CreateFactory, ID2D1CommandList, ID2D1Device,
    ID2D1DeviceContext, ID2D1Factory1, ID2D1Image, ID2D1PrintControl,
};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device};
use windows::Win32::Graphics::Dxgi::{IDXGIAdapter, IDXGIDevice};
use windows::Win32::Graphics::Gdi::{
    CreateDCW, DEVMODEA, DEVMODEW, DM_ORIENTATION, DM_OUT_BUFFER, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH, DMORIENT_LANDSCAPE,
    DMORIENT_PORTRAIT, DMPAPER_A3, DMPAPER_A4, DMPAPER_LETTER, DeleteDC, GetDeviceCaps, HDC, LOGPIXELSX, LOGPIXELSY, PHYSICALHEIGHT,
    PHYSICALWIDTH,
};
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, IWICImagingFactory};
use windows::Win32::Graphics::Printing::PrintTicket::{PTCloseProvider, PTConvertDevModeToPrintTicket, PTOpenProvider, kPTJobScope};
use windows::Win32::Graphics::Printing::{ClosePrinter, DocumentPropertiesW, GetDefaultPrinterW, OpenPrinterW, PRINTER_HANDLE};
use windows::Win32::Storage::Xps::Printing::{
    IPrintDocumentPackageTarget, IPrintDocumentPackageTargetFactory, PrintDocumentPackageTargetFactory,
};
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IStream, STREAM_SEEK_SET,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::WinRT::Pdf::{IPdfRendererNative, PdfCreateRenderer};
use windows::Win32::System::WinRT::{BSOS_DEFAULT, CreateRandomAccessStreamOverStream};
use windows::Win32::UI::Controls::Dialogs::{
    DEVNAMES, PD_NOCURRENTPAGE, PD_NOSELECTION, PD_PAGENUMS, PD_RESULT_PRINT, PD_RETURNDC, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGEXW,
    PRINTPAGERANGE, PrintDlgExW, START_PAGE_GENERAL,
};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{HSTRING, IUnknown, Interface as _, PCWSTR, PWSTR};

use crate::kit::paper::Paper;
use crate::system::file::{Inbox, Outcome};

mod preview;

/// The page ranges the dialog may give back.
const RANGES: usize = 32;

/// What the dialog chose, for the job.
struct Choice {
    /// The printer's name, NUL-terminated.
    printer: Vec<u16>,
    /// Its settings (a `DEVMODEW` and the driver's bytes after it): paper, copies…
    devmode: Vec<u8>,
    /// The pages asked for, 1-based and inclusive; `None`: all.
    ranges: Option<Vec<(u32, u32)>>,
    /// The paper's size, as set (orientation included), in DIPs; `None` when the printer does
    /// not say: each page then goes at its own size, the ticket's paper taking it.
    paper: Option<[f32; 2]>,
}

pub fn print_pdf(pdf: Vec<u8>, name: &str, frame: &eframe::Frame, inbox: &Inbox, ctx: &egui::Context) -> Result<(), String> {
    let owner = owner(frame).ok_or("no window to own the print dialog")?;
    let pdf: Arc<[u8]> = pdf.into();
    // The pages' count and the first one's size, for the dialog: read on a thread of the
    // multithreaded apartment, where WinRT's calls are waited for, not on the UI thread.
    let read = pdf.clone();
    let (count, first) = std::thread::spawn(move || in_mta(|| pages(&read))).join().map_err(|_| "the PDF's reading panicked")??;
    let job = name.strip_suffix(".pdf").unwrap_or(name).to_owned();
    // The modern dialog, with its preview; else the classic one.
    let modern = preview::Job { pdf: pdf.clone(), first, name: job.clone(), inbox: inbox.clone(), ctx: ctx.clone() };
    match preview::show(owner, modern) {
        Ok(()) => return Ok(()),
        Err(e) => log::warn!("print: no modern print dialog ({e}): the classic one"),
    }
    // SAFETY: on the UI thread, which owns `owner`.
    let Some(choice) = (unsafe { dialog(owner, count, first) })? else { return Ok(()) };
    let (inbox, ctx) = (inbox.clone(), ctx.clone());
    std::thread::spawn(move || {
        // SAFETY: a thread of its own, its COM objects created and released in it.
        if let Err(error) = in_mta(|| unsafe { print(&pdf, &job, &choice) }) {
            log::error!("print: {error}");
            inbox.put(Outcome::PrintFailed { error });
            ctx.request_repaint();
        }
    });
    Ok(())
}

/// The app's window, to own the dialog.
fn owner(frame: &eframe::Frame) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut c_void)),
        _ => None,
    }
}

/// `f` run with COM initialised for this thread, in the multithreaded apartment.
fn in_mta<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    // SAFETY: paired with `CoUninitialize` below, once `f`'s objects are dropped.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().map_err(at("COM"))?;
    let done = f();
    // SAFETY: initialised above.
    unsafe { CoUninitialize() };
    done
}

/// An error of the step `step`, as said to the user.
fn at(step: &'static str) -> impl FnOnce(windows::core::Error) -> String {
    move |e| format!("{step}: {e}")
}

/// The PDF, read by `Windows.Data.Pdf`.
fn load(pdf: &[u8]) -> Result<PdfDocument, String> {
    // SAFETY: the bytes are copied into the stream.
    let stream: IRandomAccessStream = unsafe {
        let bytes = SHCreateMemStream(Some(pdf)).ok_or("SHCreateMemStream: out of memory")?;
        CreateRandomAccessStreamOverStream(&bytes, BSOS_DEFAULT).map_err(at("stream"))?
    };
    PdfDocument::LoadFromStreamAsync(&stream).and_then(|op| op.join()).map_err(at("reading the PDF"))
}

/// The PDF's page count and its first page's size (DIPs).
fn pages(pdf: &[u8]) -> Result<(u32, [f32; 2]), String> {
    let doc = load(pdf)?;
    let count = doc.PageCount().map_err(at("page count"))?;
    let size = doc.GetPage(0).and_then(|p| p.Size()).map_err(at("page size"))?;
    Ok((count, [size.Width, size.Height]))
}

/// The print dialog over `owner`, the default printer set for the first page's orientation
/// and paper; `None` when it is cancelled.
unsafe fn dialog(owner: HWND, count: u32, first: [f32; 2]) -> Result<Option<Choice>, String> {
    let mut ranges = [PRINTPAGERANGE::default(); RANGES];
    let mut pd = PRINTDLGEXW {
        lStructSize: size_of::<PRINTDLGEXW>() as u32,
        hwndOwner: owner,
        // SAFETY: the default printer's settings, ours to hand over.
        hDevMode: unsafe { preset(first) }.unwrap_or_default(),
        Flags: PD_RETURNDC | PD_NOSELECTION | PD_NOCURRENTPAGE | PD_USEDEVMODECOPIESANDCOLLATE,
        nMaxPageRanges: RANGES as u32,
        lpPageRanges: ranges.as_mut_ptr(),
        nMinPage: 1,
        nMaxPage: count.max(1),
        nCopies: 1,
        nStartPage: START_PAGE_GENERAL,
        ..Default::default()
    };
    // SAFETY: `pd` filled as the call asks, `ranges` alive through it.
    let shown = unsafe { PrintDlgExW(&mut pd) }.map_err(at("print dialog"));
    let choice = shown.and_then(|()| {
        if pd.dwResultAction != PD_RESULT_PRINT {
            return Ok(None);
        }
        let ranges = (pd.Flags.0 & PD_PAGENUMS.0 != 0)
            .then(|| ranges[..(pd.nPageRanges as usize).min(RANGES)].iter().map(|r| (r.nFromPage, r.nToPage)).collect());
        // SAFETY: the handles the dialog gave back, alive until freed below.
        unsafe {
            let printer = device_name(pd.hDevNames)?;
            let devmode = global_bytes(pd.hDevMode)?;
            let paper = paper_size(pd.hDC, &printer, &devmode);
            Ok(Some(Choice { printer, devmode, ranges, paper }))
        }
    });
    // SAFETY: the dialog's handles, ours to free.
    unsafe {
        if !pd.hDC.0.is_null() {
            let _ = DeleteDC(pd.hDC);
        }
        for h in [pd.hDevMode, pd.hDevNames] {
            if !h.0.is_null() {
                let _ = GlobalFree(Some(h));
            }
        }
    }
    choice
}

/// The default printer's settings, turned to the orientation and, when it is one, the paper of
/// a page of `size` (DIPs): what the dialog shows first. `None`: no default printer.
unsafe fn preset(size: [f32; 2]) -> Option<HGLOBAL> {
    unsafe {
        let mut len = 0u32;
        let _ = GetDefaultPrinterW(None, &mut len);
        if len == 0 {
            return None;
        }
        let mut name = vec![0u16; len as usize];
        if !GetDefaultPrinterW(Some(PWSTR(name.as_mut_ptr())), &mut len).as_bool() {
            return None;
        }
        let name = PCWSTR(name.as_ptr());
        let mut printer = PRINTER_HANDLE::default();
        OpenPrinterW(name, &mut printer, None).ok()?;
        let filled = (|| {
            let bytes = DocumentPropertiesW(None, printer, name, None, None, 0);
            if bytes <= 0 {
                return None;
            }
            let h = GlobalAlloc(GMEM_MOVEABLE, bytes as usize).ok()?;
            let dm = GlobalLock(h) as *mut DEVMODEW;
            if dm.is_null() || DocumentPropertiesW(None, printer, name, Some(dm), None, DM_OUT_BUFFER.0) < 0 {
                let _ = GlobalUnlock(h);
                let _ = GlobalFree(Some(h));
                return None;
            }
            let dm = &mut *dm;
            let landscape = size[0] > size[1];
            dm.Anonymous1.Anonymous1.dmOrientation = if landscape { DMORIENT_LANDSCAPE } else { DMORIENT_PORTRAIT } as i16;
            dm.dmFields |= DM_ORIENTATION;
            if let Some(paper) = super::paper_of(size) {
                dm.Anonymous1.Anonymous1.dmPaperSize = match paper {
                    Paper::A4 => DMPAPER_A4,
                    Paper::A3 => DMPAPER_A3,
                    Paper::Letter => DMPAPER_LETTER,
                } as i16;
                dm.dmFields |= DM_PAPERSIZE;
                dm.dmFields &= !(DM_PAPERLENGTH | DM_PAPERWIDTH);
            }
            let _ = GlobalUnlock(h);
            Some(h)
        })();
        let _ = ClosePrinter(printer);
        filled
    }
}

/// The printer's name in the dialog's `DEVNAMES`, NUL-terminated.
unsafe fn device_name(h: HGLOBAL) -> Result<Vec<u16>, String> {
    unsafe {
        let names = GlobalLock(h) as *const DEVNAMES;
        if names.is_null() {
            return Err("print dialog: no printer".into());
        }
        let mut c = (names as *const u16).add((*names).wDeviceOffset as usize);
        let mut name = Vec::new();
        while *c != 0 {
            name.push(*c);
            c = c.add(1);
        }
        name.push(0);
        let _ = GlobalUnlock(h);
        Ok(name)
    }
}

/// The dialog's `DEVMODEW`, with the driver's bytes after it.
unsafe fn global_bytes(h: HGLOBAL) -> Result<Vec<u8>, String> {
    unsafe {
        let dm = GlobalLock(h) as *const DEVMODEW;
        if dm.is_null() {
            return Err("print dialog: no printer settings".into());
        }
        let len = ((*dm).dmSize as usize + (*dm).dmDriverExtra as usize).min(GlobalSize(h));
        let bytes = std::slice::from_raw_parts(dm as *const u8, len).to_vec();
        let _ = GlobalUnlock(h);
        Ok(bytes)
    }
}

/// The paper chosen, in DIPs: measured on the context the dialog gave back, else on one made
/// for the printer and its settings (some dialogs give none back, issue #49); `None` when
/// neither says, logged.
unsafe fn paper_size(dc: HDC, printer: &[u16], devmode: &[u8]) -> Option<[f32; 2]> {
    let measure = |dc: HDC| {
        if dc.0.is_null() {
            return Err("no context".to_owned());
        }
        let caps = |i| unsafe { GetDeviceCaps(Some(dc), i) };
        let found = [caps(PHYSICALWIDTH), caps(PHYSICALHEIGHT), caps(LOGPIXELSX), caps(LOGPIXELSY)];
        let [w, h, dpi_x, dpi_y] = found;
        if w > 0 && h > 0 && dpi_x > 0 && dpi_y > 0 {
            Ok([w as f32 / dpi_x as f32 * 96.0, h as f32 / dpi_y as f32 * 96.0])
        } else {
            Err(format!("width, height, dpi: {found:?}"))
        }
    };
    let given = measure(dc);
    if let Ok(paper) = given {
        return Some(paper);
    }
    // SAFETY: the printer's name, NUL-terminated, and its settings, alive through the call;
    // the context ours to delete.
    let made = unsafe {
        let own = CreateDCW(PCWSTR::null(), PCWSTR(printer.as_ptr()), PCWSTR::null(), Some(devmode.as_ptr() as *const DEVMODEW));
        let made = measure(own);
        if !own.0.is_null() {
            let _ = DeleteDC(own);
        }
        made
    };
    match made {
        Ok(paper) => Some(paper),
        Err(e) => {
            log::warn!("print: no paper size (dialog's context: {}; printer's: {e}): pages at their own size", given.unwrap_err());
            None
        }
    }
}

/// The dialog's settings as an XPS print ticket.
unsafe fn ticket(printer: &[u16], devmode: &[u8]) -> Result<IStream, String> {
    unsafe {
        let provider = PTOpenProvider(PCWSTR(printer.as_ptr()), 1).map_err(at("print ticket provider"))?;
        let stream = CreateStreamOnHGlobal(HGLOBAL::default(), true).and_then(|s| {
            PTConvertDevModeToPrintTicket(provider, devmode.len() as u32, devmode.as_ptr() as *const DEVMODEA, kPTJobScope, &s)?;
            s.Seek(0, STREAM_SEEK_SET, None)?;
            Ok(s)
        });
        let _ = PTCloseProvider(provider);
        stream.map_err(at("print ticket"))
    }
}

/// A Direct3D device for Direct2D: the graphics card's, else WARP (software).
unsafe fn d3d_device() -> Result<ID3D11Device, String> {
    let create = |kind: D3D_DRIVER_TYPE| {
        let mut device = None;
        // SAFETY: the documented call, its out-parameter alive through it.
        unsafe {
            D3D11CreateDevice(
                None::<&IDXGIAdapter>,
                kind,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
        }
        .map(|()| device)
    };
    create(D3D_DRIVER_TYPE_HARDWARE)
        .or_else(|_| create(D3D_DRIVER_TYPE_WARP))
        .map_err(at("Direct3D device"))?
        .ok_or_else(|| "Direct3D device: none".into())
}

/// The job: the chosen pages of `pdf` sent to the printer the dialog chose.
unsafe fn print(pdf: &[u8], job: &str, choice: &Choice) -> Result<(), String> {
    let doc = load(pdf)?;
    let count = doc.PageCount().map_err(at("page count"))?;
    unsafe {
        let ticket = ticket(&choice.printer, &choice.devmode)?;
        let targets: IPrintDocumentPackageTargetFactory =
            CoCreateInstance(&PrintDocumentPackageTargetFactory, None, CLSCTX_INPROC_SERVER).map_err(at("print target factory"))?;
        let target = targets
            .CreateDocumentPackageTargetForPrintJob(PCWSTR(choice.printer.as_ptr()), &HSTRING::from(job), None::<&IStream>, &ticket)
            .map_err(at("print job"))?;
        let painter = Painter::new()?;
        let control = painter.print_control(&target)?;
        for index in super::page_indices(count, choice.ranges.as_deref()) {
            let page = doc.GetPage(index).map_err(at("page"))?;
            let size = page.Size().map_err(at("page size"))?;
            let paper = choice.paper.unwrap_or([size.Width, size.Height]);
            painter.send(&control, &page, paper)?;
        }
        control.Close().map_err(at("closing the print job"))
    }
}

/// What draws the PDF's pages: Direct2D and `Windows.Data.Pdf`'s renderer on one Direct3D
/// device (the graphics card's, else WARP). Its factory is multithreaded: the modern
/// dialog calls the preview from threads of its own (`preview.rs`), one at a time.
pub(super) struct Painter {
    device: ID2D1Device,
    d3d: ID3D11Device,
    pub(super) context: ID2D1DeviceContext,
    renderer: IPdfRendererNative,
}

impl Painter {
    pub(super) unsafe fn new() -> Result<Self, String> {
        unsafe {
            let d3d = d3d_device()?;
            let dxgi: IDXGIDevice = d3d.cast().map_err(at("DXGI device"))?;
            let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_MULTI_THREADED, None).map_err(at("Direct2D factory"))?;
            let device = d2d.CreateDevice(&dxgi).map_err(at("Direct2D device"))?;
            let context = device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE).map_err(at("Direct2D context"))?;
            let renderer = PdfCreateRenderer(&dxgi).map_err(at("PDF renderer"))?;
            Ok(Self { device, d3d, context, renderer })
        }
    }

    /// The Direct3D device, for the preview's surfaces.
    pub(super) fn d3d(&self) -> &ID3D11Device {
        &self.d3d
    }

    /// A Direct2D print control sending its pages to `target`.
    pub(super) unsafe fn print_control(&self, target: &IPrintDocumentPackageTarget) -> Result<ID2D1PrintControl, String> {
        unsafe {
            let wic: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).map_err(at("WIC factory"))?;
            // What cannot stay vector (none of what Skraft draws, but a drawing's pictures) is
            // rasterised at 300 dpi.
            let properties = D2D1_PRINT_CONTROL_PROPERTIES {
                fontSubset: D2D1_PRINT_FONT_SUBSET_MODE_DEFAULT,
                rasterDPI: 300.0,
                colorSpace: D2D1_COLOR_SPACE_SRGB,
            };
            self.device.CreatePrintControl(&wic, target, Some(&properties)).map_err(at("print control"))
        }
    }

    /// `page` as the renderer draws it, at its own size (DIPs), in a command list.
    pub(super) unsafe fn drawn(&self, page: &PdfPage) -> Result<ID2D1CommandList, String> {
        unsafe {
            let context = &self.context;
            let drawn = context.CreateCommandList().map_err(at("command list"))?;
            context.SetTarget(&drawn);
            context.BeginDraw();
            let rendered = page.cast::<IUnknown>().and_then(|page| self.renderer.RenderPageToDeviceContext(&page, context, None));
            let ended = context.EndDraw(None, None);
            context.SetTarget(None::<&ID2D1Image>);
            rendered.map_err(at("drawing a page"))?;
            ended.and_then(|()| drawn.Close()).map_err(at("drawing a page"))?;
            Ok(drawn)
        }
    }

    /// `drawn`, a page of size `page` (DIPs), placed on `paper` (`super::placement`: turned,
    /// shrunk to fit, centred) into the context's target, between its `BeginDraw` and
    /// `EndDraw`. A command list drawn into another is played back: it stays vector.
    pub(super) unsafe fn place(&self, drawn: &ID2D1CommandList, page: [f32; 2], paper: [f32; 2]) {
        let [m11, m12, m21, m22, m31, m32] = super::placement(page, paper);
        unsafe {
            self.context.SetTransform(&windows_numerics::Matrix3x2 { M11: m11, M12: m12, M21: m21, M22: m22, M31: m31, M32: m32 });
            self.context.DrawImage(drawn, None, None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
            self.context.SetTransform(&windows_numerics::Matrix3x2::identity());
        }
    }

    /// `page` sent to `control` on a sheet of `paper` (DIPs).
    pub(super) unsafe fn send(&self, control: &ID2D1PrintControl, page: &PdfPage, paper: [f32; 2]) -> Result<(), String> {
        unsafe {
            let size = page.Size().map_err(at("page size"))?;
            let drawn = self.drawn(page)?;
            let sheet = self.context.CreateCommandList().map_err(at("command list"))?;
            self.context.SetTarget(&sheet);
            self.context.BeginDraw();
            self.place(&drawn, [size.Width, size.Height], paper);
            let ended = self.context.EndDraw(None, None).and_then(|()| sheet.Close());
            self.context.SetTarget(None::<&ID2D1Image>);
            ended.map_err(at("placing a page"))?;
            let paper = D2D_SIZE_F { width: paper[0], height: paper[1] };
            control.AddPage(&sheet, paper, None::<&IStream>, None, None).map_err(at("sending a page"))
        }
    }
}
