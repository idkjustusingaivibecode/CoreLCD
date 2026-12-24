use crate::config::{log_line, Metric};
use nvml_wrapper::Nvml;
use nvml_wrapper::enum_wrappers::device::{Clock, TemperatureSensor};
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
};
use windows::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PdhAddEnglishCounterW,
    PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterValue, PdhOpenQueryW,
};
use windows::Win32::System::Power::{CallNtPowerInformation, ProcessorInformation};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::core::PCWSTR;

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub values: HashMap<Metric, Option<f64>>,
    pub cpu_temp_source: String,
    pub fps_app: String,
    pub notes: Vec<String>,
}

#[repr(C)]
struct NvmlFanSpeedInfo {
    version: u32,
    fan: u32,
    speed: u32,
}

/// Reads the GPU fan speed in RPM through NVML (`nvmlDeviceGetFanSpeedRPM`).
fn nvml_fan_rpm(fan: u32) -> Option<f64> {
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    type Init = unsafe extern "C" fn() -> i32;
    type Handle = unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
    type FanRpm = unsafe extern "C" fn(*mut c_void, *mut NvmlFanSpeedInfo) -> i32;

    static API: std::sync::OnceLock<Option<(Handle, FanRpm)>> = std::sync::OnceLock::new();
    let api = API.get_or_init(|| unsafe {
        let name: Vec<u16> = "nvml.dll".encode_utf16().chain(std::iter::once(0)).collect();
        let library = LoadLibraryW(PCWSTR(name.as_ptr())).ok()?;
        let init = GetProcAddress(library, windows::core::s!("nvmlInit_v2"))?;
        let handle = GetProcAddress(library, windows::core::s!("nvmlDeviceGetHandleByIndex_v2"))?;
        let rpm = GetProcAddress(library, windows::core::s!("nvmlDeviceGetFanSpeedRPM"))?;
        let init: Init = std::mem::transmute(init);
        if init() != 0 {
            return None;
        }
        Some((std::mem::transmute(handle), std::mem::transmute(rpm)))
    });
    let (get_handle, get_rpm) = (*api)?;
    unsafe {
        let mut device: *mut c_void = std::ptr::null_mut();
        if get_handle(0, &mut device) != 0 || device.is_null() {
            return None;
        }
        let mut info = NvmlFanSpeedInfo {
            version: (std::mem::size_of::<NvmlFanSpeedInfo>() as u32) | (1 << 24),
            fan,
            speed: 0,
        };
        if get_rpm(device, &mut info) != 0 {
            return None;
        }
        (info.speed < 100_000).then_some(info.speed as f64)
    }
}

impl Snapshot {
    pub fn get(&self, metric: Metric) -> Option<f64> {
        self.values.get(&metric).copied().flatten()
    }
}

pub type SharedSensors = Arc<Mutex<Snapshot>>;

pub fn start() -> SharedSensors {
    crate::fps::start();
    let shared = Arc::new(Mutex::new(Snapshot::default()));
    let thread_shared = shared.clone();
    thread::Builder::new()
        .name("sensors".into())
        .spawn(move || sensor_loop(thread_shared))
        .expect("sensor thread");
    shared
}

fn filetime_u64(ft: windows::Win32::Foundation::FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64
}

struct CpuTimes {
    idle: u64,
    kernel: u64,
    user: u64,
}

fn cpu_times() -> Option<CpuTimes> {
    unsafe {
        let mut idle = Default::default();
        let mut kernel = Default::default();
        let mut user = Default::default();
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
        Some(CpuTimes {
            idle: filetime_u64(idle),
            kernel: filetime_u64(kernel),
            user: filetime_u64(user),
        })
    }
}

fn commit_charge() -> Option<f64> {
    unsafe {
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut status).is_err() {
            return None;
        }
        Some(
            status.ullTotalPageFile.saturating_sub(status.ullAvailPageFile) as f64
                / 1024.0
                / 1024.0
                / 1024.0,
        )
    }
}

/// FPS published by RivaTuner Statistics Server in "RTSSSharedMemoryV2".
/// This remains readable when MSI Afterburner is closed, as long as RTSS runs.
fn read_rtss_fps() -> Option<f64> {
    unsafe {
        let name: Vec<u16> = "RTSSSharedMemoryV2"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())).ok()?;
        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            let _ = CloseHandle(handle);
            return None;
        }
        let result = parse_rtss(view);
        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(handle);
        result
    }
}

unsafe fn parse_rtss(view: MEMORY_MAPPED_VIEW_ADDRESS) -> Option<f64> {
    let header = unsafe { std::slice::from_raw_parts(view.Value as *const u8, 64) };
    // Signature 'RTSS' stored as 0x52545353.
    if read_u32(header, 0)? != 0x5254_5353 {
        return None;
    }
    let entry_size = read_u32(header, 8)? as usize;
    let offset = read_u32(header, 12)? as usize;
    let count = read_u32(header, 16)? as usize;
    let foreground = read_u32(header, 56)? as usize;
    if entry_size < 284 || count == 0 || count > 256 {
        return None;
    }
    let total = offset.checked_add(count.checked_mul(entry_size)?)?;
    if total > 64 * 1024 * 1024 {
        return None;
    }
    let data = unsafe { std::slice::from_raw_parts(view.Value as *const u8, total) };
    let fps_of = |index: usize| -> Option<f64> {
        let base = offset + index * entry_size;
        let pid = read_u32(data, base)?;
        if pid == 0 {
            return None;
        }
        let t0 = read_u32(data, base + 268)?;
        let t1 = read_u32(data, base + 272)?;
        let frames = read_u32(data, base + 276)?;
        if t0 == 0 || t1 <= t0 {
            return None;
        }
        let fps = 1000.0 * frames as f64 / (t1 - t0) as f64;
        (fps.is_finite() && fps >= 0.0 && fps < 10000.0).then_some(fps)
    };
    if foreground < count
        && let Some(fps) = fps_of(foreground)
    {
        return Some(fps);
    }
    (0..count).find_map(fps_of)
}

fn ram() -> (Option<f64>, Option<f64>) {
    unsafe {
        let mut status = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut status).is_err() {
            return (None, None);
        }
        let used = status.ullTotalPhys.saturating_sub(status.ullAvailPhys) as f64 / 1024.0 / 1024.0 / 1024.0;
        (Some(status.dwMemoryLoad as f64), Some(used))
    }
}

fn disk_usage() -> Option<f64> {
    let mut total = 0u64;
    let mut free = 0u64;
    let mut found = false;
    for letter in b'A'..=b'Z' {
        let root: Vec<u16> = format!("{}:\\", letter as char)
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let drive_type = unsafe {
            windows::Win32::Storage::FileSystem::GetDriveTypeW(PCWSTR(root.as_ptr()))
        };
        if drive_type != 3 {
            continue;
        }
        unsafe {
            let mut avail = 0u64;
            let mut size = 0u64;
            let mut free_bytes = 0u64;
            if GetDiskFreeSpaceExW(
                PCWSTR(root.as_ptr()),
                Some(&mut avail),
                Some(&mut size),
                Some(&mut free_bytes),
            )
            .is_ok()
                && size > 0
            {
                total += size;
                free += free_bytes;
                found = true;
            }
        }
    }
    if found && total > 0 {
        Some((total - free) as f64 * 100.0 / total as f64)
    } else {
        None
    }
}

fn network_bytes() -> Option<(u64, u64)> {
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return None;
        }
        let count = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), count);
        let mut input = 0u64;
        let mut output = 0u64;
        for row in rows {
            // Skip loopback and interfaces that are not operational.
            if row.Type == 24 || row.OperStatus.0 != 1 {
                continue;
            }
            input = input.saturating_add(row.InOctets);
            output = output.saturating_add(row.OutOctets);
        }
        FreeMibTable(table as *const c_void);
        Some((input, output))
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPower {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

fn cpu_frequency() -> Option<f64> {
    let count = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let mut info = vec![ProcessorPower::default(); count.max(1)];
    let size = (info.len() * std::mem::size_of::<ProcessorPower>()) as u32;
    unsafe {
        let status = CallNtPowerInformation(
            ProcessorInformation,
            None,
            0,
            Some(info.as_mut_ptr() as *mut c_void),
            size,
        );
        if status.is_err() {
            return None;
        }
    }
    let max = info.iter().map(|p| p.current_mhz).max().unwrap_or(0);
    if max == 0 { None } else { Some(max as f64) }
}

struct PdhCounters {
    query: PDH_HQUERY,
    read: PDH_HCOUNTER,
    write: PDH_HCOUNTER,
    performance: PDH_HCOUNTER,
}

impl PdhCounters {
    fn open() -> Option<Self> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 {
                return None;
            }
            let add = |path: &str| {
                let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
                let mut counter = PDH_HCOUNTER::default();
                let status = PdhAddEnglishCounterW(query, PCWSTR(wide.as_ptr()), 0, &mut counter);
                if status == 0 { Some(counter) } else { None }
            };
            let read = add(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec")?;
            let write = add(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec")?;
            let performance = add(r"\Processor Information(_Total)\% Processor Performance")?;
            PdhCollectQueryData(query);
            Some(Self {
                query,
                read,
                write,
                performance,
            })
        }
    }

    fn value(counter: PDH_HCOUNTER) -> Option<f64> {
        unsafe {
            let mut value = PDH_FMT_COUNTERVALUE::default();
            if PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut value) != 0 {
                return None;
            }
            Some(value.Anonymous.doubleValue)
        }
    }

    fn sample(&self) -> (Option<f64>, Option<f64>, Option<f64>) {
        unsafe {
            PdhCollectQueryData(self.query);
        }
        (
            Self::value(self.read),
            Self::value(self.write),
            Self::value(self.performance),
        )
    }
}

impl Drop for PdhCounters {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

struct HwinfoReading {
    cpu_temp: Option<f64>,
    board_temp: Option<f64>,
    cpu_power: Option<f64>,
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(offset..offset + 4)?.try_into().ok()?))
}

fn read_f64(data: &[u8], offset: usize) -> Option<f64> {
    Some(f64::from_le_bytes(data.get(offset..offset + 8)?.try_into().ok()?))
}

fn read_cstr(data: &[u8], offset: usize, len: usize) -> String {
    let slice = data.get(offset..offset + len).unwrap_or(&[]);
    let end = slice.iter().position(|b| *b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).into_owned()
}

struct AfterburnerReading {
    cpu_temp: Option<f64>,
    board_temp: Option<f64>,
    cpu_power: Option<f64>,
    gpu_fan: Option<f64>,
    gpu_fan2: Option<f64>,
    gpu_fan_rpm: Option<f64>,
    gpu_fan_rpm2: Option<f64>,
    fps: Option<f64>,
    ram_used_mb: Option<f64>,
    gpu_memory_used_mb: Option<f64>,
    gpu_memory_usage: Option<f64>,
    gpu_memory_clock: Option<f64>,
    gpu_video_usage: Option<f64>,
    gpu_bus_usage: Option<f64>,
    commit_charge_mb: Option<f64>,
}

fn read_f32(data: &[u8], offset: usize) -> Option<f32> {
    Some(f32::from_le_bytes(data.get(offset..offset + 4)?.try_into().ok()?))
}

/// MSI Afterburner publishes its monitoring sources in the shared memory
/// mapping named "MAHMSharedMemory". CPU temperature has source ID 0x80 and
/// CPU power has source ID 0x100.
fn read_afterburner() -> Option<AfterburnerReading> {
    unsafe {
        let name: Vec<u16> = "MAHMSharedMemory"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())).ok()?;
        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            let _ = CloseHandle(handle);
            return None;
        }
        let result = parse_afterburner(view);
        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(handle);
        result
    }
}

unsafe fn parse_afterburner(view: MEMORY_MAPPED_VIEW_ADDRESS) -> Option<AfterburnerReading> {
    let header = unsafe { std::slice::from_raw_parts(view.Value as *const u8, 32) };
    // Signature 'MAHM'
    // Multi-character constant 'MAHM' is stored as the integer 0x4D41484D.
    if read_u32(header, 0)? != 0x4D41_484D {
        return None;
    }
    let header_size = read_u32(header, 8)? as usize;
    let entry_count = read_u32(header, 12)? as usize;
    let entry_size = read_u32(header, 16)? as usize;
    if header_size < 24 || entry_count > 4096 || entry_size < 1324 {
        return None;
    }
    let total = header_size + entry_count * entry_size;
    if total > 16 * 1024 * 1024 {
        return None;
    }
    let data = unsafe { std::slice::from_raw_parts(view.Value as *const u8, total) };
    let mut result = AfterburnerReading {
        cpu_temp: None,
        board_temp: None,
        cpu_power: None,
        gpu_fan: None,
        gpu_fan2: None,
        gpu_fan_rpm: None,
        gpu_fan_rpm2: None,
        fps: None,
        ram_used_mb: None,
        gpu_memory_used_mb: None,
        gpu_memory_usage: None,
        gpu_memory_clock: None,
        gpu_video_usage: None,
        gpu_bus_usage: None,
        commit_charge_mb: None,
    };
    for i in 0..entry_count {
        let base = header_size + i * entry_size;
        let name = read_cstr(data, base, 260);
        let value = read_f32(data, base + 1300)? as f64;
        let source_id = read_u32(data, base + 1320)?;
        if !value.is_finite() || value >= f32::MAX as f64 {
            continue;
        }
        let name_lower = name.to_lowercase();
        let exact_cpu_temp = name_lower == "cpu temperature";
        let exact_cpu_power = name_lower == "cpu power";
        if exact_cpu_temp && value > 0.0 && value < 150.0 {
            result.cpu_temp = Some(value);
        } else if result.cpu_temp.is_none()
            && source_id == 0x80
            && value > 0.0
            && value < 150.0
        {
            result.cpu_temp = Some(value);
        }
        if exact_cpu_power && value >= 0.0 && value < 1000.0 {
            result.cpu_power = Some(value);
        } else if result.cpu_power.is_none()
            && source_id == 0x100
            && value >= 0.0
            && value < 1000.0
        {
            result.cpu_power = Some(value);
        }
        match name_lower.as_str() {
            "fan speed" if (0.0..=100.0).contains(&value) => result.gpu_fan = Some(value),
            "fan speed 2" if (0.0..=100.0).contains(&value) => result.gpu_fan2 = Some(value),
            "fan tachometer" if (0.0..100000.0).contains(&value) => result.gpu_fan_rpm = Some(value),
            "fan tachometer 2" if (0.0..100000.0).contains(&value) => {
                result.gpu_fan_rpm2 = Some(value)
            }
            "framerate" if (0.0..10000.0).contains(&value) => result.fps = Some(value),
            "ram usage" if value >= 0.0 => result.ram_used_mb = Some(value),
            "memory usage" if value >= 0.0 => result.gpu_memory_used_mb = Some(value),
            "fb usage" if (0.0..=100.0).contains(&value) => result.gpu_memory_usage = Some(value),
            "memory clock" if value >= 0.0 => result.gpu_memory_clock = Some(value),
            "vid usage" if (0.0..=100.0).contains(&value) => result.gpu_video_usage = Some(value),
            "bus usage" if (0.0..=100.0).contains(&value) => result.gpu_bus_usage = Some(value),
            "commit charge" if value >= 0.0 => result.commit_charge_mb = Some(value),
            _ => {}
        }
        if result.board_temp.is_none()
            && (name_lower == "motherboard temperature" || source_id == 0xF2 && name_lower.contains("temperature"))
            && value > 0.0
            && value < 150.0
        {
            result.board_temp = Some(value);
        }
    }
    Some(result)
}

fn read_hwinfo() -> Option<HwinfoReading> {
    unsafe {
        let name: Vec<u16> = "Global\\HWiNFO_SENS_SM2"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(name.as_ptr())).ok()?;
        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            let _ = CloseHandle(handle);
            return None;
        }
        let result = parse_hwinfo(view);
        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(handle);
        result
    }
}

unsafe fn parse_hwinfo(view: MEMORY_MAPPED_VIEW_ADDRESS) -> Option<HwinfoReading> {
    let header = unsafe { std::slice::from_raw_parts(view.Value as *const u8, 48) };
    if read_u32(header, 0)? != 0x5369_5748 {
        return None;
    }
    let sensor_offset = read_u32(header, 20)? as usize;
    let sensor_size = read_u32(header, 24)? as usize;
    let sensor_count = read_u32(header, 28)? as usize;
    let reading_offset = read_u32(header, 32)? as usize;
    let reading_size = read_u32(header, 36)? as usize;
    let reading_count = read_u32(header, 40)? as usize;
    if sensor_count > 4096 || reading_count > 16384 || sensor_size < 264 || reading_size < 316 {
        return None;
    }
    let total = (reading_offset + reading_count * reading_size)
        .max(sensor_offset + sensor_count * sensor_size);
    if total > 64 * 1024 * 1024 {
        return None;
    }
    let data = unsafe { std::slice::from_raw_parts(view.Value as *const u8, total) };
    let mut sensors = Vec::with_capacity(sensor_count);
    for i in 0..sensor_count {
        let base = sensor_offset + i * sensor_size;
        let original = read_cstr(data, base + 8, 128);
        let user = read_cstr(data, base + 136, 128);
        sensors.push(format!("{original} {user}"));
    }

    let mut result = HwinfoReading {
        cpu_temp: None,
        board_temp: None,
        cpu_power: None,
    };
    let mut cpu_temp_rank = 0;
    for i in 0..reading_count {
        let base = reading_offset + i * reading_size;
        let kind = read_u32(data, base)?;
        let sensor_index = read_u32(data, base + 4)? as usize;
        let label = format!(
            "{} {}",
            read_cstr(data, base + 12, 128),
            read_cstr(data, base + 140, 128)
        );
        let value = read_f64(data, base + 284)?;
        if !value.is_finite() {
            continue;
        }
        let sensor = sensors.get(sensor_index).cloned().unwrap_or_default();
        let sensor_lower = sensor.to_lowercase();
        let label_lower = label.to_lowercase();
        if kind == 1 {
            if sensor_lower.contains("cpu") {
                let rank = if label_lower.contains("tctl/tdie") {
                    5
                } else if label_lower.contains("tdie") {
                    4
                } else if label_lower.contains("cpu package") || label_lower.contains("package") {
                    3
                } else if label_lower.contains("tctl") {
                    2
                } else {
                    1
                };
                if rank >= cpu_temp_rank && value > 0.0 && value < 150.0 {
                    cpu_temp_rank = rank;
                    result.cpu_temp = Some(value);
                }
            } else if result.board_temp.is_none()
                && (sensor_lower.contains("motherboard")
                    || sensor_lower.contains("mainboard")
                    || label_lower.contains("motherboard"))
                && value > 0.0
                && value < 150.0
            {
                result.board_temp = Some(value);
            }
        } else if kind == 5
            && sensor_lower.contains("cpu")
            && (label_lower.contains("package") || label_lower.contains("cpu ppt"))
            && result.cpu_power.is_none()
        {
            result.cpu_power = Some(value);
        }
    }
    Some(result)
}

struct LhmHelper {
    child: Option<Child>,
    output: PathBuf,
    last_attempt: Option<Instant>,
    status: String,
    fans: HashMap<Metric, f64>,
}

impl LhmHelper {
    fn new() -> Self {
        Self {
            child: None,
            output: crate::config::data_dir().join("lhm-sensors.txt"),
            last_attempt: None,
            status: "LibreHardwareMonitor has not started".into(),
            fans: HashMap::new(),
        }
    }

    fn ensure_running(&mut self) {
        if LHM_SHUTDOWN.load(std::sync::atomic::Ordering::SeqCst) {
            if let Some(child) = &mut self.child {
                let _ = child.kill();
                let _ = child.wait();
                self.child = None;
            }
            return;
        }
        if let Some(child) = &mut self.child {
            if matches!(child.try_wait(), Ok(None)) {
                if self.status.contains("unable to read CPU temperature")
                    && self
                        .last_attempt
                        .is_some_and(|t| t.elapsed() > Duration::from_secs(15))
                {
                    let _ = child.kill();
                    let _ = child.wait();
                    self.child = None;
                } else {
                    return;
                }
            } else {
                self.child = None;
            }
        }
        if self
            .last_attempt
            .is_some_and(|t| t.elapsed() < Duration::from_secs(30))
        {
            return;
        }
        self.last_attempt = Some(Instant::now());
        let mut candidates = Vec::new();
        if let Ok(current) = std::env::current_exe() {
            if let Some(parent) = current.parent() {
                candidates.push(parent.join("lhm"));
            }
        }
        candidates.push(crate::config::install_dir().join("lhm"));
        candidates.push(crate::config::data_dir().join("lhm"));
        let dir = candidates
            .iter()
            .find(|dir| dir.join("LhmReader.exe").exists())
            .cloned()
            .unwrap_or_else(|| crate::config::data_dir().join("lhm"));
        let exe = dir.join("LhmReader.exe");
        if !exe.exists() {
            self.status = "LibreHardwareMonitor helper (LhmReader.exe) not found".into();
            return;
        }
        let mut command = Command::new(&exe);
        command
            .arg(&self.output)
            .arg(std::process::id().to_string())
            .current_dir(&dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        match command.spawn() {
            Ok(child) => {
                LHM_CHILD_PID.store(child.id(), std::sync::atomic::Ordering::SeqCst);
                self.child = Some(child);
                self.status = "Reading LibreHardwareMonitor".into();
            }
            Err(err) => {
                self.status = format!("{}: {err}", "Failed to start LibreHardwareMonitor");
            }
        }
    }

    fn read(&mut self) -> (Option<f64>, Option<f64>, Option<f64>) {
        self.ensure_running();
        let Ok(meta) = std::fs::metadata(&self.output) else {
            return (None, None, None);
        };
        if meta
            .modified()
            .ok()
            .and_then(|m| m.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(10))
        {
            self.fans.clear();
            return (None, None, None);
        }
        let Ok(text) = std::fs::read_to_string(&self.output) else {
            return (None, None, None);
        };
        let mut cpu = None;
        let mut board = None;
        let mut power = None;
        self.fans.clear();
        for line in text.lines() {
            let mut parts = line.trim_start_matches('\u{feff}').splitn(2, '=');
            let key = parts.next().unwrap_or("").trim();
            let value = parts.next().unwrap_or("").trim();
            match key {
                "cpu_temp" => cpu = value.parse::<f64>().ok().filter(|v| *v > 0.0 && *v < 150.0),
                "board_temp" => board = value.parse::<f64>().ok().filter(|v| *v > 0.0 && *v < 150.0),
                "cpu_power" => power = value.parse::<f64>().ok().filter(|v| *v > 0.0),
                "status" => self.status = value.to_string(),
                key if key.starts_with("fan_rpm_") || key.starts_with("fan_pct_") => {
                    let metric = match key {
                        "fan_rpm_CPU Fan" => Some(Metric::CpuFanRpm),
                        "fan_pct_CPU Fan" => Some(Metric::CpuFanPercent),
                        "fan_rpm_Pump Fan" => Some(Metric::PumpFanRpm),
                        "fan_rpm_System Fan #1" => Some(Metric::SystemFan1Rpm),
                        "fan_rpm_System Fan #2" => Some(Metric::SystemFan2Rpm),
                        "fan_rpm_System Fan #3" => Some(Metric::SystemFan3Rpm),
                        "fan_rpm_System Fan #4" => Some(Metric::SystemFan4Rpm),
                        "fan_rpm_System Fan #5" => Some(Metric::SystemFan5Rpm),
                        "fan_rpm_System Fan #6" => Some(Metric::SystemFan6Rpm),
                        _ => None,
                    };
                    if let (Some(metric), Ok(number)) = (metric, value.parse::<f64>())
                        && number.is_finite()
                        && number >= 0.0
                    {
                        self.fans.insert(metric, number);
                    }
                }
                _ => {}
            }
        }
        (cpu, board, power)
    }
}

impl Drop for LhmHelper {
    fn drop(&mut self) {
        if let Some(child) = &mut self.child {
            let _ = child.kill();
        }
    }
}

/// PID of the spawned LhmReader.exe helper (0 = none), so the UI thread can kill it on exit.
static LHM_CHILD_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Set when the app is exiting: the sensor thread must not respawn the helper.
static LHM_SHUTDOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Cleanly terminate the LibreHardwareMonitor helper (LhmReader.exe) on app exit,
/// so it is never left orphaned and never blocks the shutdown.
pub fn shutdown_lhm() {
    use std::sync::atomic::Ordering;
    LHM_SHUTDOWN.store(true, Ordering::SeqCst);
    let pid = LHM_CHILD_PID.swap(0, Ordering::SeqCst);
    if pid == 0 {
        return;
    }
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
        if let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(handle, 0);
            let _ = CloseHandle(handle);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").arg(pid.to_string()).status();
    }
}

fn sensor_loop(shared: SharedSensors) {
    let nvml = Nvml::init().ok();
    let pdh = PdhCounters::open();
    let mut previous_cpu = cpu_times();
    let mut previous_net = network_bytes().map(|b| (b, Instant::now()));
    let mut lhm = LhmHelper::new();
    let mut logged_temp_status = String::new();

    loop {
        let started = Instant::now();
        let mut snapshot = Snapshot::default();

        if let (Some(prev), Some(now)) = (&previous_cpu, cpu_times()) {
            let idle = now.idle.saturating_sub(prev.idle);
            let total = now
                .kernel
                .saturating_sub(prev.kernel)
                .saturating_add(now.user.saturating_sub(prev.user));
            if total > 0 {
                let usage = (1.0 - idle as f64 / total as f64) * 100.0;
                snapshot
                    .values
                    .insert(Metric::CpuUsage, Some(usage.clamp(0.0, 100.0)));
            }
            previous_cpu = Some(now);
        } else {
            previous_cpu = cpu_times();
        }

        let (ram_usage, ram_used) = ram();
        snapshot.values.insert(Metric::RamUsage, ram_usage);
        snapshot.values.insert(Metric::RamUsed, ram_used);
        snapshot.values.insert(Metric::DiskUsage, disk_usage());

        let mut base_freq = cpu_frequency();
        if let Some(pdh) = &pdh {
            let (read, write, performance) = pdh.sample();
            snapshot
                .values
                .insert(Metric::DiskRead, read.map(|v| v / 1024.0 / 1024.0));
            snapshot
                .values
                .insert(Metric::DiskWrite, write.map(|v| v / 1024.0 / 1024.0));
            if let (Some(freq), Some(perf)) = (base_freq, performance) {
                if perf > 0.0 {
                    base_freq = Some(freq * perf / 100.0);
                }
            }
        }
        snapshot.values.insert(Metric::CpuFreq, base_freq);

        if let Some(now_bytes) = network_bytes() {
            if let Some((prev, at)) = previous_net {
                let seconds = at.elapsed().as_secs_f64();
                if seconds > 0.0 {
                    let down = now_bytes.0.saturating_sub(prev.0) as f64 / seconds / 1024.0 / 1024.0;
                    let up = now_bytes.1.saturating_sub(prev.1) as f64 / seconds / 1024.0 / 1024.0;
                    snapshot.values.insert(Metric::NetDown, Some(down));
                    snapshot.values.insert(Metric::NetUp, Some(up));
                }
            }
            previous_net = Some((now_bytes, Instant::now()));
        }

        if let Some(nvml) = &nvml {
            if let Ok(device) = nvml.device_by_index(0) {
                snapshot.values.insert(
                    Metric::GpuTemp,
                    device
                        .temperature(TemperatureSensor::Gpu)
                        .ok()
                        .map(|v| v as f64),
                );
                snapshot.values.insert(
                    Metric::GpuUsage,
                    device.utilization_rates().ok().map(|u| u.gpu as f64),
                );
                snapshot.values.insert(
                    Metric::GpuFreq,
                    device.clock_info(Clock::Graphics).ok().map(|v| v as f64),
                );
                snapshot.values.insert(
                    Metric::GpuPower,
                    device.power_usage().ok().map(|v| v as f64 / 1000.0),
                );
            } else {
                snapshot.notes.push("Unable to read NVIDIA GPU via NVML".into());
            }
        } else {
            snapshot
                .notes
                .push("NVML unavailable; NVIDIA GPU sensors could not be read".into());
        }

        let afterburner = read_afterburner();
        let hwinfo = read_hwinfo();
        let mut cpu_temp = None;
        let mut board_temp = None;
        let mut cpu_power = None;
        let mut source = String::new();

        // LibreHardwareMonitor reads the CPU sensors directly through PawnIO
        // when the application runs with administrator rights.
        let (lhm_cpu, lhm_board, lhm_power) = lhm.read();
        for (metric, value) in &lhm.fans {
            snapshot.values.insert(*metric, Some(*value));
        }
        if lhm_cpu.is_some() {
            cpu_temp = lhm_cpu;
            source = "LibreHardwareMonitor".into();
        }
        board_temp = lhm_board;
        cpu_power = lhm_power;

        if cpu_temp.is_none() || board_temp.is_none() || cpu_power.is_none() {
        if let Some(a) = &afterburner {
            if cpu_temp.is_none() {
                cpu_temp = a.cpu_temp;
                if cpu_temp.is_some() {
                    source = "MSI Afterburner".into();
                }
            }
            if board_temp.is_none() {
                board_temp = a.board_temp;
            }
            if cpu_power.is_none() {
                cpu_power = a.cpu_power;
            }
        }
        }
        if let Some(h) = &hwinfo {
            if cpu_temp.is_none() {
                cpu_temp = h.cpu_temp;
                if cpu_temp.is_some() {
                    source = "HWiNFO".into();
                }
            }
            if board_temp.is_none() {
                board_temp = h.board_temp;
            }
            if cpu_power.is_none() {
                cpu_power = h.cpu_power;
            }
        }
        if cpu_temp.is_none() {
            let hw = if hwinfo.is_none() {
                "HWiNFO is not running or shared memory is disabled"
            } else {
                "HWiNFO did not report CPU temperature"
            };
            let ab = if afterburner.is_none() {
                "MSI Afterburner is not running"
            } else {
                "MSI Afterburner did not report CPU temperature"
            };
            source = format!("{}: {ab}; {hw}; {}", "No readings", lhm.status);
        }
        if source != logged_temp_status {
            log_line(&format!("{}: {source}", "CPU temperature source"));
            logged_temp_status = source.clone();
        }
        snapshot.cpu_temp_source = source;
        snapshot.values.insert(Metric::CpuTemp, cpu_temp);
        snapshot.values.insert(Metric::BoardTemp, board_temp);
        snapshot.values.insert(Metric::CpuPower, cpu_power);

        let mut gpu_fan = afterburner.as_ref().and_then(|a| a.gpu_fan);
        if gpu_fan.is_none()
            && let Some(nvml) = &nvml
            && let Ok(device) = nvml.device_by_index(0)
        {
            gpu_fan = device.fan_speed(0).ok().map(|v| v as f64);
        }
        snapshot.values.insert(Metric::GpuFan, gpu_fan);
        let mut gpu_fan2 = afterburner.as_ref().and_then(|a| a.gpu_fan2);
        let mut vram_used = None;
        let mut vram_usage = None;
        let mut vram_clock = None;
        let mut video_usage = None;
        if let Some(nvml) = &nvml
            && let Ok(device) = nvml.device_by_index(0)
        {
            if gpu_fan2.is_none() && device.num_fans().unwrap_or(0) > 1 {
                gpu_fan2 = device.fan_speed(1).ok().map(|v| v as f64);
            }
            if let Ok(memory) = device.memory_info() {
                vram_used = Some(memory.used as f64 / 1024.0 / 1024.0 / 1024.0);
                if memory.total > 0 {
                    vram_usage = Some(memory.used as f64 * 100.0 / memory.total as f64);
                }
            }
            vram_clock = device.clock_info(Clock::Memory).ok().map(|v| v as f64);
            video_usage = device
                .encoder_utilization()
                .ok()
                .map(|u| u.utilization as f64);
        }
        snapshot.values.insert(Metric::GpuFan2, gpu_fan2);
        let mut gpu_fan_rpm = nvml_fan_rpm(0)
            .or_else(|| afterburner.as_ref().and_then(|a| a.gpu_fan_rpm));
        // A stopped GPU fan reports 0%. Show 0 RPM in that case instead of "--".
        if gpu_fan_rpm.is_none() && gpu_fan == Some(0.0) {
            gpu_fan_rpm = Some(0.0);
        }
        snapshot.values.insert(Metric::GpuFanRpm, gpu_fan_rpm);
        snapshot.values.insert(
            Metric::GpuFanRpm2,
            afterburner.as_ref().and_then(|a| a.gpu_fan_rpm2),
        );
        let (measured_fps, fps_app) = crate::fps::current_fps();
        let selected_apps = crate::fps::has_selected_apps();
        let fps = if measured_fps.is_some() || selected_apps {
            measured_fps
        } else {
            afterburner
                .as_ref()
                .and_then(|a| a.fps)
                .or_else(read_rtss_fps)
        };
        snapshot.fps_app = fps_app;
        snapshot.values.insert(Metric::Fps, fps);

        let ab = afterburner.as_ref();
        snapshot.values.insert(
            Metric::GpuMemoryUsed,
            ab.and_then(|a| a.gpu_memory_used_mb)
                .map(|mb| mb / 1024.0)
                .or(vram_used),
        );
        snapshot.values.insert(
            Metric::GpuMemoryUsage,
            ab.and_then(|a| a.gpu_memory_usage).or(vram_usage),
        );
        snapshot.values.insert(
            Metric::GpuMemoryClock,
            ab.and_then(|a| a.gpu_memory_clock).or(vram_clock),
        );
        snapshot.values.insert(
            Metric::GpuVideoUsage,
            ab.and_then(|a| a.gpu_video_usage).or(video_usage),
        );
        snapshot
            .values
            .insert(Metric::GpuBusUsage, ab.and_then(|a| a.gpu_bus_usage));
        snapshot.values.insert(
            Metric::CommitCharge,
            ab.and_then(|a| a.commit_charge_mb)
                .map(|mb| mb / 1024.0)
                .or_else(commit_charge),
        );
        if snapshot.get(Metric::RamUsed).is_none()
            && let Some(mb) = afterburner.as_ref().and_then(|a| a.ram_used_mb)
        {
            snapshot
                .values
                .insert(Metric::RamUsed, Some(mb / 1024.0));
        }

        if let Ok(mut guard) = shared.lock() {
            *guard = snapshot;
        }

        let elapsed = started.elapsed();
        if elapsed < Duration::from_secs(1) {
            thread::sleep(Duration::from_secs(1) - elapsed);
        }
    }
}

#[allow(dead_code)]
fn _handle_type(_: HANDLE) {}
