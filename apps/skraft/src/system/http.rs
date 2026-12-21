//! A GET of a small public file, off the interface's thread: on a thread with `ureq` on the
//! desktop (or a `file://` read there), with the browser's `fetch` on the web. The one way the app reads the network: the
//! update check's manifest (docs/ui/updates.md), the community's data (docs/ui/community.md).

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// A file read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Got {
    /// Its bytes, and its `ETag` when the server gave one (desktop: the web's own cache keeps it).
    Body(Vec<u8>, Option<String>),
    /// Not changed since the `ETag` given (desktop only).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    NotModified,
}

/// Reads `url` after `delay`, `limit` bytes at most; with `etag`, only if it changed since. The
/// answer comes on the receiver, a repaint of `ctx` asked with it.
pub(crate) fn get(ctx: &egui::Context, url: String, etag: Option<String>, limit: u64, delay: Duration) -> Receiver<Result<Got, String>> {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let thread = std::thread::Builder::new().name("http-get".to_owned()).spawn({
            let tx = tx.clone();
            move || {
                std::thread::sleep(delay);
                let _ = tx.send(native::get(&url, etag.as_deref(), limit));
                ctx.request_repaint();
            }
        });
        if let Err(e) = thread {
            let _ = tx.send(Err(e.to_string()));
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = etag;
        wasm_bindgen_futures::spawn_local(async move {
            let _ = tx.send(web::get(&url, limit, delay).await);
            ctx.request_repaint();
        });
    }
    rx
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::Got;

    const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

    fn agent() -> ureq::Agent {
        use ureq::tls::{Certificate, RootCerts, TlsConfig};
        // The system's certificates: those a proxy of the user's network may add are among them.
        let roots: Vec<_> =
            rustls_native_certs::load_native_certs().certs.iter().map(|c| Certificate::from_der(c.as_ref()).to_owned()).collect();
        // ring, deprecated by rustls 0.23.48 for lacking post-quantum key exchange: kept, since
        // this only reads public files, and aws-lc-rs would bring a C toolchain to the build.
        #[allow(deprecated)]
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::new_with_certs(&roots))
            .unversioned_rustls_crypto_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
            .build();
        ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .user_agent(concat!("Skraft/", env!("CARGO_PKG_VERSION")))
            .http_status_as_error(false)
            .tls_config(tls)
            .build()
            .into()
    }

    pub(super) fn get(url: &str, etag: Option<&str>, limit: u64) -> Result<Got, String> {
        // A local file, as a server would give it: the guide's images read fixed data
        // (scripts/guide-shots.sh).
        if let Some(path) = url.strip_prefix("file://") {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            return if bytes.len() as u64 > limit { Err(format!("larger than {limit} bytes")) } else { Ok(Got::Body(bytes, None)) };
        }
        let mut request = agent().get(url);
        if let Some(etag) = etag {
            request = request.header("If-None-Match", etag);
        }
        let mut response = request.call().map_err(|e| e.to_string())?;
        match response.status().as_u16() {
            304 => Ok(Got::NotModified),
            200..=299 => {
                let etag = response.headers().get("etag").and_then(|v| v.to_str().ok()).map(str::to_owned);
                let body = response.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string())?;
                Ok(Got::Body(body, etag))
            }
            status => Err(format!("HTTP {status}")),
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::Got;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    fn text(e: wasm_bindgen::JsValue) -> String {
        e.as_string().or_else(|| e.dyn_ref::<js_sys::Error>().map(|e| String::from(e.message()))).unwrap_or_else(|| format!("{e:?}"))
    }

    pub(super) async fn get(url: &str, limit: u64, delay: std::time::Duration) -> Result<Got, String> {
        let window = web_sys::window().ok_or("no window")?;
        if !delay.is_zero() {
            let wait = js_sys::Promise::new(&mut |done, _| {
                let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&done, delay.as_millis() as i32);
            });
            JsFuture::from(wait).await.map_err(text)?;
        }
        let response: web_sys::Response = JsFuture::from(window.fetch_with_str(url)).await.map_err(text)?.dyn_into().map_err(text)?;
        if !response.ok() {
            return Err(format!("HTTP {}", response.status()));
        }
        let buffer = JsFuture::from(response.array_buffer().map_err(text)?).await.map_err(text)?;
        let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
        if bytes.len() as u64 > limit {
            return Err(format!("larger than {limit} bytes"));
        }
        Ok(Got::Body(bytes, None))
    }
}
