//! How the GPU the app draws with is named.

/// Its name and wgpu's backend, for the render statistics; empty where its name is not known (in
/// a browser).
pub fn label(info: &wgpu::AdapterInfo) -> String {
    if info.name.is_empty() { String::new() } else { format!("{} · {:?}", info.name, info.backend) }
}

/// All that tells it apart, its driver too, for the logs and the reports.
pub fn details(info: &wgpu::AdapterInfo) -> String {
    format!("{} ({:?}, {:?}, driver {} {})", info.name, info.device_type, info.backend, info.driver, info.driver_info)
}
