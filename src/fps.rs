//! Frame-rate measurement from Windows presentation events.
//!
//! DXGI and Direct3D 9 report each frame presentation through ETW. Counting
//! those events for a process gives its frame rate without MSI Afterburner
//! or RivaTuner Statistics Server. Reading these events requires the
//! administrator rights that the application requests.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Diagnostics::Etw::{
    CONTROLTRACE_HANDLE, EVENT_CONTROL_CODE_ENABLE_PROVIDER, EVENT_RECORD,
    EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_LOGFILEW, EVENT_TRACE_PROPERTIES,
    EVENT_TRACE_REAL_TIME_MODE, PROCESS_TRACE_MODE_EVENT_RECORD, PROCESS_TRACE_MODE_REAL_TIME,
    ControlTraceW, EnableTraceEx2, OpenTraceW, ProcessTrace, StartTraceW, WNODE_FLAG_TRACED_GUID,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsWindowVisible,
};
use windows::core::{BOOL, GUID, PCWSTR, PWSTR};

const DXGI_PROVIDER: GUID = GUID::from_u128(0xCA11C036_0102_4A2D_A6AD_F03CFED5D3C9);
const D3D9_PROVIDER: GUID = GUID::from_u128(0x783ACA0A_790E_4D7F_8451_AA850511C6B9);
const DXGI_PRESENT_START: u16 = 42;
const DXGI_PRESENT_MULTIPLANE_START: u16 = 55;
const D3D9_PRESENT_START: u16 = 1;
const SESSION_NAME: &str = "LCD395-FPS";

static SELECTED_APPS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static FRAMES: OnceLock<Mutex<HashMap<u32, VecDeque<i64>>>> = OnceLock::new();

fn qpc_frequency() -> i64 {
    // System time is measured in units of 100 nanoseconds.
    10_000_000
}

fn qpc_now() -> i64 {
    let file_time = unsafe { windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime() };
    ((file_time.dwHighDateTime as i64) << 32) | file_time.dwLowDateTime as i64
}

fn ticks_to_seconds(ticks: i64) -> f64 {
    ticks as f64 / qpc_frequency() as f64
}
static STATUS: Mutex<String> = Mutex::new(String::new());
fn frames() -> &'static Mutex<HashMap<u32, VecDeque<i64>>> {
    FRAMES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn set_fps_apps(apps: &[String]) {
    if let Ok(mut selected) = SELECTED_APPS.lock()
        && selected.as_slice() != apps
    {
        selected.clone_from(&apps.to_vec());
    }
}

pub fn has_selected_apps() -> bool {
    SELECTED_APPS
        .lock()
        .map(|apps| !apps.is_empty())
        .unwrap_or(false)
}

pub fn status() -> String {
    STATUS.lock().map(|s| s.clone()).unwrap_or_default()
}

fn set_status(text: String) {
    if let Ok(mut status) = STATUS.lock() {
        *status = text;
    }
}

pub fn start() {
    thread::Builder::new()
        .name("fps".into())
        .spawn(trace_loop)
        .expect("fps thread");
}

fn session_properties() -> Vec<u8> {
    let name: Vec<u16> = SESSION_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    let size = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() + name.len() * 2 + 2;
    let mut buffer = vec![0u8; size];
    unsafe {
        let props = buffer.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES;
        (*props).Wnode.BufferSize = size as u32;
        (*props).Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        // ClientContext 2 selects system-time timestamps, in 100 ns units.
        (*props).Wnode.ClientContext = 2;
        (*props).BufferSize = 64;
        (*props).MinimumBuffers = 4;
        (*props).MaximumBuffers = 16;
        (*props).LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        (*props).FlushTimer = 1;
        (*props).LoggerNameOffset = std::mem::size_of::<EVENT_TRACE_PROPERTIES>() as u32;
        let dest = buffer
            .as_mut_ptr()
            .add(std::mem::size_of::<EVENT_TRACE_PROPERTIES>()) as *mut u16;
        std::ptr::copy_nonoverlapping(name.as_ptr(), dest, name.len());
    }
    buffer
}

fn stop_session() {
    let mut buffer = session_properties();
    let name: Vec<u16> = SESSION_NAME.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = ControlTraceW(
            CONTROLTRACE_HANDLE::default(),
            PCWSTR(name.as_ptr()),
            buffer.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
            EVENT_TRACE_CONTROL_STOP,
        );
    }
}

fn trace_loop() {
    loop {
        stop_session();
        let mut buffer = session_properties();
        let name: Vec<u16> = SESSION_NAME.encode_utf16().chain(std::iter::once(0)).collect();
        let mut handle = CONTROLTRACE_HANDLE::default();
        let started = unsafe {
            StartTraceW(
                &mut handle,
                PCWSTR(name.as_ptr()),
                buffer.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES,
            )
        };
        if started.is_err() {
            set_status(format!(
                "Unable to start FPS session: error {}",
                started.0
            ));
            thread::sleep(Duration::from_secs(30));
            continue;
        }

        let mut enabled = true;
        for provider in [DXGI_PROVIDER, D3D9_PROVIDER] {
            let result = unsafe {
                EnableTraceEx2(
                    handle,
                    &provider,
                    EVENT_CONTROL_CODE_ENABLE_PROVIDER.0 as u32,
                    5,
                    u64::MAX,
                    0,
                    0,
                    None,
                )
            };
            if result.is_err() && provider == DXGI_PROVIDER {
                enabled = false;
                set_status(format!(
                    "Unable to enable frame tracking: error {}",
                    result.0
                ));
            }
        }
        if !enabled {
            stop_session();
            thread::sleep(Duration::from_secs(30));
            continue;
        }

        let mut logfile = EVENT_TRACE_LOGFILEW::default();
        let mut logger_name = name.clone();
        logfile.LoggerName = PWSTR(logger_name.as_mut_ptr());
        logfile.Anonymous1.ProcessTraceMode =
            PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
        logfile.Anonymous2.EventRecordCallback = Some(on_event);
        let trace = unsafe { OpenTraceW(&mut logfile) };
        if trace.Value == u64::MAX {
            set_status("Unable to open FPS event stream".into());
            stop_session();
            thread::sleep(Duration::from_secs(30));
            continue;
        }
        set_status("Measuring FPS from Windows frame present events".into());
        unsafe {
            let _ = ProcessTrace(&[trace], None, None);
        }
        stop_session();
        thread::sleep(Duration::from_secs(5));
    }
}

unsafe extern "system" fn on_event(record: *mut EVENT_RECORD) {
    if record.is_null() {
        return;
    }
    let record = unsafe { &*record };
    let id = record.EventHeader.EventDescriptor.Id;
    let provider = record.EventHeader.ProviderId;
    let present = (provider == DXGI_PROVIDER
        && (id == DXGI_PRESENT_START || id == DXGI_PRESENT_MULTIPLANE_START))
        || (provider == D3D9_PROVIDER && id == D3D9_PRESENT_START);
    if !present {
        return;
    }
    let pid = record.EventHeader.ProcessId;
    if pid == 0 || pid == std::process::id() {
        return;
    }
    // Use the event timestamp. ETW delivers events in batches, so the time
    // when the callback runs would put many frames at the same instant.
    let event_time = record.EventHeader.TimeStamp;
    if event_time <= 0 {
        return;
    }
    if let Ok(mut map) = frames().lock() {
        let queue = map.entry(pid).or_default();
        if queue.back().is_some_and(|last| event_time < *last) {
            queue.push_back(event_time);
            let mut sorted: Vec<i64> = queue.drain(..).collect();
            sorted.sort_unstable();
            queue.extend(sorted);
        } else {
            queue.push_back(event_time);
        }
        let limit = 4 * qpc_frequency();
        while queue
            .front()
            .is_some_and(|time| event_time - *time > limit)
        {
            queue.pop_front();
        }
        if map.len() > 512 {
            let now = qpc_now();
            map.retain(|_, queue| {
                queue
                    .back()
                    .is_some_and(|time| now - *time < 10 * qpc_frequency())
            });
        }
    }
}

fn process_names() -> HashMap<u32, String> {
    let mut names = HashMap::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return names;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|c| *c == 0)
                    .unwrap_or(entry.szExeFile.len());
                names.insert(
                    entry.th32ProcessID,
                    String::from_utf16_lossy(&entry.szExeFile[..end]),
                );
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    names
}

fn foreground_pid() -> Option<u32> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        (pid != 0).then_some(pid)
    }
}

fn fps_of(queue: &VecDeque<i64>, now: i64) -> Option<f64> {
    let last = *queue.back()?;
    // Events can arrive about one second after they occur because ETW
    // delivers them in buffered batches.
    if ticks_to_seconds(now - last) > 3.5 {
        return None;
    }
    let frequency = qpc_frequency();
    let window_end = last;
    let mut recent: Vec<i64> = queue
        .iter()
        .copied()
        .filter(|time| window_end - *time <= frequency)
        .collect();
    if recent.len() < 2 {
        recent = queue
            .iter()
            .copied()
            .filter(|time| window_end - *time <= 3 * frequency)
            .collect();
    }
    if recent.len() < 2 {
        return None;
    }
    let span = ticks_to_seconds(recent[recent.len() - 1] - recent[0]);
    if span <= 0.0 {
        return None;
    }
    let fps = (recent.len() - 1) as f64 / span;
    (fps.is_finite() && fps > 0.0 && fps < 10000.0).then_some(fps)
}

/// Returns the frame rate and the executable name it belongs to.
pub fn current_fps() -> (Option<f64>, String) {
    let now = qpc_now();
    let names = process_names();
    let selected = SELECTED_APPS.lock().map(|s| s.clone()).unwrap_or_default();
    let Ok(map) = frames().lock() else {
        return (None, String::new());
    };
    let foreground = foreground_pid();

    let matches_selected = |pid: u32| {
        names.get(&pid).is_some_and(|name| {
            selected
                .iter()
                .any(|saved| saved.eq_ignore_ascii_case(name))
        })
    };

    if !selected.is_empty() {
        if let Some(pid) = foreground
            && matches_selected(pid)
            && let Some(fps) = map.get(&pid).and_then(|queue| fps_of(queue, now))
        {
            return (Some(fps), names.get(&pid).cloned().unwrap_or_default());
        }
        let mut best: Option<(f64, String, usize)> = None;
        for (pid, queue) in map.iter() {
            if !matches_selected(*pid) {
                continue;
            }
            if let Some(fps) = fps_of(queue, now) {
                let count = queue.len();
                if best.as_ref().is_none_or(|(_, _, previous)| count > *previous) {
                    best = Some((fps, names.get(pid).cloned().unwrap_or_default(), count));
                }
            }
        }
        return match best {
            Some((fps, name, _)) => (Some(fps), name),
            None => (None, String::new()),
        };
    }

    if let Some(pid) = foreground
        && pid != std::process::id()
        && let Some(fps) = map.get(&pid).and_then(|queue| fps_of(queue, now))
    {
        let name = names.get(&pid).cloned().unwrap_or_default();
        if !name.eq_ignore_ascii_case("dwm.exe") {
            return (Some(fps), name);
        }
    }
    (None, String::new())
}

struct WindowList {
    items: Vec<(String, String)>,
    names: HashMap<u32, String>,
}

unsafe extern "system" fn enum_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let list = &mut *(lparam.0 as *mut WindowList);
        if !IsWindowVisible(hwnd).as_bool() || GetWindowTextLengthW(hwnd) == 0 {
            return BOOL(1);
        }
        let mut title = [0u16; 256];
        let length = GetWindowTextW(hwnd, &mut title);
        if length <= 0 {
            return BOOL(1);
        }
        let title = String::from_utf16_lossy(&title[..length as usize]);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == std::process::id() {
            return BOOL(1);
        }
        if let Some(exe) = list.names.get(&pid)
            && !list
                .items
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(exe))
        {
            list.items.push((exe.clone(), title));
        }
        BOOL(1)
    }
}

const IGNORED_PROCESSES: &[&str] = &[
    "svchost.exe",
    "dwm.exe",
    "explorer.exe",
    "conhost.exe",
    "csrss.exe",
    "winlogon.exe",
    "searchhost.exe",
    "runtimebroker.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "textinputhost.exe",
    "applicationframehost.exe",
    "systemsettings.exe",
    "system",
    "idle",
    "registry",
    "smss.exe",
    "lsass.exe",
    "services.exe",
    "fontdrvhost.exe",
    "sihost.exe",
    "ctfmon.exe",
    "taskhostw.exe",
    "spoolsv.exe",
    "msmpeng.exe",
    "corelcd.exe",
    "monito.exe",
    "lhmreader.exe",
    "lcd-395.exe",
];

fn is_ignored_process(exe: &str) -> bool {
    let lower = exe.to_ascii_lowercase();
    IGNORED_PROCESSES.iter().any(|&p| p == lower)
}

/// Applications that currently have a visible window: executable name and title.
/// Excludes noisy Windows background and shell processes.
pub fn windowed_applications() -> Vec<(String, String)> {
    let mut list = WindowList {
        items: Vec::new(),
        names: process_names(),
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_window),
            LPARAM(&mut list as *mut WindowList as isize),
        );
    }
    list.items.retain(|(exe, title)| !is_ignored_process(exe) && !title.trim().is_empty());
    list.items
        .sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    list.items
}
