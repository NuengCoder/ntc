//! GPU adapters and their utilization, shared by `sys --all` and
//! `serve mycom --all`.
//!
//! Adapter names come from the platform hardware probe (`spec`), so every
//! adapter a machine has — including integrated Intel/AMD and virtual displays —
//! stays in the list. Utilization comes from the OS: on Windows the WDDM "GPU
//! Engine" performance counters that Task Manager reads (vendor-neutral, so AMD
//! and Intel report as well as NVIDIA), with `nvidia-smi` as a fallback; on
//! Linux the `amdgpu` sysfs counter. Everything is optional: a machine with no
//! usable probe simply reports adapters without percentages.

use std::process::Command;

#[cfg(windows)]
use std::collections::HashMap;

/// One detected GPU and, when the driver exposes a counter, its utilization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GpuAdapter {
    pub name: String,
    /// Percent of the sampling window the busiest engine was busy. `None` for
    /// adapters (virtual displays, drivers without counters) that expose none.
    pub usage: Option<u64>,
}

impl GpuAdapter {
    /// `NVIDIA GeForce RTX 3060 12%`, or the bare name without a counter.
    pub(crate) fn label(&self) -> String {
        match self.usage {
            Some(usage) => format!("{} {}%", self.name, usage),
            None => self.name.clone(),
        }
    }
}

/// Every GPU the platform reports, with a utilization percent where one can be
/// read. The platform list is the base so adapters without counters stay in the
/// result.
pub(crate) fn gpu_adapters() -> Vec<GpuAdapter> {
    let mut gpus: Vec<GpuAdapter> = crate::shell::commands::builtin::spec::gpu_names()
        .into_iter()
        .map(|name| GpuAdapter { name, usage: None })
        .collect();
    for (name, usage) in gpu_usage_rows() {
        match gpus.iter().position(|gpu| same_adapter(&gpu.name, &name)) {
            Some(index) => {
                // First reading wins: a machine can expose several adapters that
                // share a name (an iGPU and an indirect display), and the first
                // one is the real card.
                if gpus[index].usage.is_none() {
                    gpus[index].usage = usage;
                }
            }
            None => gpus.push(GpuAdapter { name, usage }),
        }
    }
    gpus
}

/// `(name, usage)` rows from the OS counters, falling back to `nvidia-smi` when
/// the platform exposes nothing. Cheap enough for a live dashboard to re-poll:
/// it never re-enumerates adapters.
pub(crate) fn gpu_usage_rows() -> Vec<(String, Option<u64>)> {
    let mut rows = platform_usage_rows();
    if rows.is_empty() {
        rows = nvidia_gpu_rows().unwrap_or_default();
    }
    // Keep one row per adapter; duplicate names come from indirect/display-only
    // adapters that report the same description as the real card.
    let mut seen: Vec<String> = Vec::new();
    rows.retain(|(name, _)| {
        if seen.iter().any(|kept| same_adapter(kept, name)) {
            return false;
        }
        seen.push(name.clone());
        true
    });
    rows
}

/// Utilization from the OS performance counters. Windows reads the WDDM
/// counters Task Manager uses; Linux reads the `amdgpu` `gpu_busy_percent`
/// files; other platforms report nothing.
#[cfg(windows)]
fn platform_usage_rows() -> Vec<(String, Option<u64>)> {
    let samples = pdh_engine_samples().unwrap_or_default();
    if samples.is_empty() {
        return Vec::new();
    }
    // A counter instance is one process on one engine, so engine load is the sum
    // across the processes using it; the adapter's number is its busiest engine,
    // exactly how Task Manager aggregates.
    let mut per_engine: HashMap<(u64, u32, u32, String), f64> = HashMap::new();
    for sample in samples {
        *per_engine
            .entry((sample.luid, sample.phys, sample.engine, sample.kind))
            .or_default() += sample.percent;
    }
    let mut per_adapter: HashMap<u64, f64> = HashMap::new();
    for ((luid, _, _, _), percent) in per_engine {
        let slot = per_adapter.entry(luid).or_insert(0.0);
        *slot = slot.max(percent.clamp(0.0, 100.0));
    }
    dxgi_adapters()
        .into_iter()
        .filter_map(|(luid, name)| {
            per_adapter
                .get(&luid)
                .map(|percent| (name, Some(percent.round() as u64)))
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn platform_usage_rows() -> Vec<(String, Option<u64>)> {
    linux_usage_rows()
}

/// Linux variant, also compiled by the test build on other hosts so the parser
/// and the sysfs walk are type-checked even without a Linux box.
#[cfg(any(target_os = "linux", test))]
fn linux_usage_rows() -> Vec<(String, Option<u64>)> {
    let cards = amdgpu_cards();
    if cards.is_empty() {
        return Vec::new();
    }
    let Some(out) = run_capture("lspci", &["-D", "-nn"]) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for (bdf, name) in out.lines().filter_map(parse_lspci_display_line) {
        if let Some((_, percent)) = cards
            .iter()
            .find(|(card, _)| card.eq_ignore_ascii_case(&bdf))
        {
            rows.push((name, Some(*percent)));
        }
    }
    rows
}

#[cfg(not(any(windows, target_os = "linux")))]
fn platform_usage_rows() -> Vec<(String, Option<u64>)> {
    Vec::new()
}

/// `nvidia-smi --query-gpu=name,utilization.gpu` rows, one per adapter.
fn nvidia_gpu_rows() -> Option<Vec<(String, Option<u64>)>> {
    let out = run_capture(
        "nvidia-smi",
        &[
            "--query-gpu=name,utilization.gpu",
            "--format=csv,noheader,nounits",
        ],
    )?;
    let rows: Vec<(String, Option<u64>)> = out.lines().filter_map(parse_nvidia_row).collect();
    (!rows.is_empty()).then_some(rows)
}

/// `NVIDIA GeForce RTX 3060, 12` → (`NVIDIA GeForce RTX 3060`, `Some(12)`). A
/// driver that reports `[N/A]` keeps the bare name with no percentage.
fn parse_nvidia_row(line: &str) -> Option<(String, Option<u64>)> {
    let line = line.trim().trim_end_matches('\r');
    if line.is_empty() {
        return None;
    }
    let Some((name, usage)) = line.rsplit_once(',') else {
        return Some((line.to_string(), None));
    };
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let usage = usage.trim().trim_end_matches('%').trim();
    let percent = usage.parse::<f64>().ok().map(|n| n.round() as u64);
    Some((name.to_string(), percent))
}

/// True when two adapter names describe the same card. WMI, DXGI and
/// `nvidia-smi` disagree on spacing and punctuation, so compare letters and
/// digits only.
fn same_adapter(a: &str, b: &str) -> bool {
    fn key(name: &str) -> String {
        let lower = name
            .to_lowercase()
            .replace("(r)", "")
            .replace("(tm)", "")
            .replace(['®', '™'], "");
        lower.chars().filter(|c| c.is_alphanumeric()).collect()
    }
    key(a) == key(b)
}

/// Run a program and return its stdout, or `None` when it is missing or fails.
fn run_capture(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// One `\GPU Engine(*)\Utilization Percentage` sample.
#[cfg(windows)]
struct EngineSample {
    luid: u64,
    phys: u32,
    engine: u32,
    kind: String,
    percent: f64,
}

/// Read the WDDM GPU engine counters. Utilization is a rate, so PDH needs a
/// baseline sample and a second one a moment later; the counters are registered
/// under their English names, which resolves on localized Windows too.
#[cfg(windows)]
fn pdh_engine_samples() -> Option<Vec<EngineSample>> {
    use windows_sys::Win32::System::Performance::{
        PdhAddEnglishCounterW, PdhCloseQuery, PdhOpenQueryW,
    };

    let path: Vec<u16> = "\\GPU Engine(*)\\Utilization Percentage"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut query = 0isize;
        if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 {
            return None;
        }
        let mut counter = 0isize;
        if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 {
            PdhCloseQuery(query);
            return None;
        }
        let samples = read_counter_array(query, counter);
        PdhCloseQuery(query);
        samples
    }
}

/// Two PDH samples 250 ms apart, then every instance of the engine counter.
#[cfg(windows)]
unsafe fn read_counter_array(query: isize, counter: isize) -> Option<Vec<EngineSample>> {
    use windows_sys::Win32::System::Performance::{
        PdhCollectQueryData, PdhGetFormattedCounterArrayW, PDH_FMT_COUNTERVALUE_ITEM_W,
        PDH_FMT_DOUBLE,
    };

    const PDH_MORE_DATA: u32 = 0x8000_07D2;
    if PdhCollectQueryData(query) != 0 {
        return None;
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
    if PdhCollectQueryData(query) != 0 {
        return None;
    }
    let mut size = 0u32;
    let mut count = 0u32;
    let status = PdhGetFormattedCounterArrayW(
        counter,
        PDH_FMT_DOUBLE,
        &mut size,
        &mut count,
        std::ptr::null_mut(),
    );
    if status != PDH_MORE_DATA {
        return None;
    }
    let words = (size as usize + 7) / 8;
    let mut buffer = vec![0u64; words.max(1)];
    let status = PdhGetFormattedCounterArrayW(
        counter,
        PDH_FMT_DOUBLE,
        &mut size,
        &mut count,
        buffer.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W,
    );
    if status != 0 {
        return None;
    }
    let items = std::slice::from_raw_parts(
        buffer.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W,
        count as usize,
    );
    let mut samples = Vec::with_capacity(count as usize);
    for item in items {
        let Some(name) = wide_ptr_to_string(item.szName) else {
            continue;
        };
        let Some((luid, phys, engine, kind)) = parse_gpu_engine_instance(&name) else {
            continue;
        };
        samples.push(EngineSample {
            luid,
            phys,
            engine,
            kind,
            percent: item.FmtValue.Anonymous.doubleValue,
        });
    }
    Some(samples)
}

/// Friendly names for the adapters, keyed by LUID — the only identifier the
/// counters carry. This is the same DXGI enumeration Task Manager uses.
///
/// `windows-sys` has no DXGI bindings, so the three COM calls are bound here
/// directly: `IDXGIFactory1::EnumAdapters1` (vtable slot 12),
/// `IDXGIAdapter1::GetDesc1` (slot 10) and `IUnknown::Release` (slot 2).
#[cfg(windows)]
fn dxgi_adapters() -> Vec<(u64, String)> {
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    // {770aae78-f26f-4dba-a829-253c83d1b387}
    const IID_IDXGIFACTORY1: Guid = Guid {
        data1: 0x770a_ae78,
        data2: 0xf26f,
        data3: 0x4dba,
        data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
    };
    const DXGI_ADAPTER_FLAG_SOFTWARE: u32 = 0x2;

    #[repr(C)]
    struct AdapterDesc1 {
        description: [u16; 128],
        vendor_id: u32,
        device_id: u32,
        sub_sys_id: u32,
        revision: u32,
        dedicated_video_memory: usize,
        dedicated_system_memory: usize,
        shared_system_memory: usize,
        luid_low: u32,
        luid_high: i32,
        flags: u32,
    }

    type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    type GetDesc1 = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc1) -> i32;
    type Release = unsafe extern "system" fn(*mut c_void) -> u32;

    #[link(name = "dxgi")]
    extern "system" {
        fn CreateDXGIFactory1(riid: *const Guid, factory: *mut *mut c_void) -> i32;
    }

    /// Read a COM vtable entry as a function pointer.
    unsafe fn vtable_fn<T: Copy>(object: *mut c_void, index: usize) -> T {
        let vtable = *(object as *mut *const usize);
        std::mem::transmute_copy(&*vtable.add(index))
    }

    let mut adapters = Vec::new();
    let mut factory: *mut c_void = std::ptr::null_mut();
    unsafe {
        if CreateDXGIFactory1(&IID_IDXGIFACTORY1, &mut factory) != 0 || factory.is_null() {
            return adapters;
        }
        let enum_adapters: EnumAdapters1 = vtable_fn(factory, 12);
        let release_factory: Release = vtable_fn(factory, 2);
        for index in 0..16u32 {
            let mut adapter: *mut c_void = std::ptr::null_mut();
            if enum_adapters(factory, index, &mut adapter) != 0 || adapter.is_null() {
                break;
            }
            let get_desc: GetDesc1 = vtable_fn(adapter, 10);
            let release_adapter: Release = vtable_fn(adapter, 2);
            let mut desc: AdapterDesc1 = std::mem::zeroed();
            if get_desc(adapter, &mut desc) == 0 && desc.flags & DXGI_ADAPTER_FLAG_SOFTWARE == 0 {
                let len = desc
                    .description
                    .iter()
                    .position(|c| *c == 0)
                    .unwrap_or(desc.description.len());
                let name = String::from_utf16_lossy(&desc.description[..len])
                    .trim()
                    .to_string();
                if !name.is_empty() {
                    let luid = ((desc.luid_high as u32 as u64) << 32) | desc.luid_low as u64;
                    adapters.push((luid, name));
                }
            }
            release_adapter(adapter);
        }
        release_factory(factory);
    }
    adapters
}

/// `pid_1234_luid_0x00000000_0x0000C4A8_phys_0_eng_1_engtype_3D` →
/// (`0x0000_0000_0000_C4A8`, phys, engine, `3D`).
#[cfg(windows)]
fn parse_gpu_engine_instance(name: &str) -> Option<(u64, u32, u32, String)> {
    let parts: Vec<&str> = name.trim().split('_').collect();
    let luid_at = parts.iter().position(|part| *part == "luid")?;
    let high = parse_hex(parts.get(luid_at + 1)?)?;
    let low = parse_hex(parts.get(luid_at + 2)?)?;
    let phys_at = parts.iter().position(|part| *part == "phys")?;
    let engine_at = parts.iter().position(|part| *part == "eng")?;
    let kind_at = parts.iter().position(|part| *part == "engtype")?;
    let phys = parts.get(phys_at + 1)?.parse::<u32>().ok()?;
    let engine = parts.get(engine_at + 1)?.parse::<u32>().ok()?;
    let kind = parts.get(kind_at + 1..)?.join("_");
    if kind.is_empty() {
        return None;
    }
    Some((((high as u64) << 32) | low as u64, phys, engine, kind))
}

/// `0x0000C4A8` → `0xC4A8`.
#[cfg(windows)]
fn parse_hex(text: &str) -> Option<u32> {
    u32::from_str_radix(text.trim_start_matches("0x").trim_start_matches("0X"), 16).ok()
}

/// Read a NUL-terminated wide string from a PDH counter item.
#[cfg(windows)]
unsafe fn wide_ptr_to_string(ptr: *const u16) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    Some(String::from_utf16_lossy(std::slice::from_raw_parts(
        ptr, len,
    )))
}

/// `0000:03:00.0 VGA compatible controller: … Navi 21 [1002:73bf] (rev c1)` →
/// (`0000:03:00.0`, `Advanced Micro Devices, Inc. … [1002:73bf]`). The name is
/// trimmed the same way `spec` trims `lspci`, so both lists agree.
#[cfg(any(target_os = "linux", test))]
fn parse_lspci_display_line(line: &str) -> Option<(String, String)> {
    let lower = line.to_lowercase();
    if !(lower.contains("vga compatible")
        || lower.contains("3d controller")
        || lower.contains("display controller"))
    {
        return None;
    }
    let (bdf, rest) = line.trim().split_once(' ')?;
    if !bdf.contains(':') || !bdf.contains('.') {
        return None;
    }
    let mut name = rest.to_string();
    if let Some(pos) = name.find(": ") {
        name = name[pos + 2..].to_string();
    }
    if let Some(rev) = name.find(" (rev") {
        name.truncate(rev);
    }
    let name = name.trim().to_string();
    (!name.is_empty()).then(|| (bdf.to_ascii_lowercase(), name))
}

/// AMD cards that expose a busy percentage through the `amdgpu` driver, keyed by
/// PCI address so they can be matched to the `lspci` names.
#[cfg(any(target_os = "linux", test))]
fn amdgpu_cards() -> Vec<(String, u64)> {
    let mut cards = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return cards;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(suffix) = file_name
            .to_string_lossy()
            .strip_prefix("card")
            .map(str::to_string)
        else {
            continue;
        };
        if suffix.is_empty() || !suffix.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let dir = entry.path().join("device");
        let vendor = std::fs::read_to_string(dir.join("vendor")).unwrap_or_default();
        if vendor.trim() != "0x1002" {
            continue;
        }
        let Ok(percent) = std::fs::read_to_string(dir.join("gpu_busy_percent")) else {
            continue;
        };
        let Ok(percent) = percent.trim().parse::<u64>() else {
            continue;
        };
        let uevent = std::fs::read_to_string(dir.join("uevent")).unwrap_or_default();
        let Some(bdf) = uevent
            .lines()
            .find_map(|line| line.strip_prefix("PCI_SLOT_NAME="))
        else {
            continue;
        };
        cards.push((bdf.trim().to_ascii_lowercase(), percent.min(100)));
    }
    cards
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_labels_show_usage_only_when_known() {
        let known = GpuAdapter {
            name: "NVIDIA GeForce RTX 3060".to_string(),
            usage: Some(12),
        };
        assert_eq!(known.label(), "NVIDIA GeForce RTX 3060 12%");
        let integrated = GpuAdapter {
            name: "Intel(R) UHD Graphics".to_string(),
            usage: None,
        };
        assert_eq!(integrated.label(), "Intel(R) UHD Graphics");
    }

    #[test]
    fn nvidia_rows_keep_name_and_utilization() {
        assert_eq!(
            parse_nvidia_row("NVIDIA GeForce RTX 3060, 12"),
            Some(("NVIDIA GeForce RTX 3060".to_string(), Some(12)))
        );
        assert_eq!(
            parse_nvidia_row("NVIDIA GeForce RTX 3060, [N/A]"),
            Some(("NVIDIA GeForce RTX 3060".to_string(), None))
        );
        assert_eq!(parse_nvidia_row("  "), None);
    }

    #[test]
    fn adapter_names_match_across_tools() {
        assert!(same_adapter(
            "NVIDIA GeForce RTX 5060 Laptop GPU",
            "NVIDIA GeForce RTX 5060 Laptop GPU"
        ));
        assert!(same_adapter("Intel(R) UHD Graphics", "intel uhd graphics"));
        assert!(!same_adapter(
            "Intel(R) UHD Graphics",
            "NVIDIA GeForce RTX 5060 Laptop GPU"
        ));
    }

    #[cfg(windows)]
    #[test]
    fn gpu_engine_instances_are_parsed() {
        assert_eq!(
            parse_gpu_engine_instance(
                "pid_4242_luid_0x00000000_0x0000C4A8_phys_0_eng_1_engtype_3D"
            ),
            Some((0x0000_0000_0000_C4A8, 0, 1, "3D".to_string()))
        );
        assert_eq!(
            parse_gpu_engine_instance(
                "pid_9_luid_0x00000000_0x0000BEEF_phys_0_eng_3_engtype_VideoDecode"
            ),
            Some((0xBEEF, 0, 3, "VideoDecode".to_string()))
        );
        assert_eq!(
            parse_gpu_engine_instance(
                "pid_9_luid_0x00000001_0x00000002_phys_0_eng_0_engtype_Compute_0"
            ),
            Some(((1 << 32) | 2, 0, 0, "Compute_0".to_string()))
        );
        assert_eq!(parse_gpu_engine_instance("pid_9_eng_0"), None);
        assert_eq!(parse_gpu_engine_instance(""), None);
    }

    #[test]
    fn lspci_display_lines_are_parsed() {
        let line = "0000:03:00.0 VGA compatible controller [0300]: Advanced Micro Devices, Inc. [AMD/ATI] Navi 21 [Radeon RX 6800/6800 XT / 6900 XT] [1002:73bf] (rev c1)";
        assert_eq!(
            parse_lspci_display_line(line),
            Some((
                "0000:03:00.0".to_string(),
                "Advanced Micro Devices, Inc. [AMD/ATI] Navi 21 [Radeon RX 6800/6800 XT / 6900 XT] [1002:73bf]".to_string()
            ))
        );
        assert_eq!(
            parse_lspci_display_line(
                "0000:00:1f.3 Audio device [0403]: Intel Corporation [8086:a2f0]"
            ),
            None
        );
    }

    #[test]
    fn linux_probe_is_safe_without_sysfs() {
        // On a non-Linux host there is no /sys/class/drm, so the walk must just
        // report nothing instead of failing.
        assert!(linux_usage_rows().is_empty() || cfg!(target_os = "linux"));
    }
}
