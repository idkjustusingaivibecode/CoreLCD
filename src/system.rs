use crate::config::{install_dir, log_line};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{
    RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
    HPOWERNOTIFY,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, HKEY,
};
use windows::Win32::System::Threading::{CreateEventW, CreateMutexW, SetEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
    DEVICE_NOTIFY_WINDOW_HANDLE, HWND_MESSAGE, MSG, RegisterDeviceNotificationW,
    UnregisterDeviceNotification, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW, WM_DEVICECHANGE,
    WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND, DBT_DEVICEARRIVAL,
    DBT_DEVICEREMOVECOMPLETE, DEV_BROADCAST_DEVICEINTERFACE_W, DBT_DEVTYP_DEVICEINTERFACE,
};
use windows::core::{GUID, PCWSTR, w};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("LCD-395");
const MUTEX_NAME: PCWSTR = w!("Local\\LCD395MonitorSingleInstance");
const SHOW_EVENT: PCWSTR = w!("Local\\LCD395MonitorShowWindow");
const USB_GUID: GUID = GUID::from_u128(0xa5dcbf10_6530_11d2_901f_00c04fb951ed);

pub struct SingleInstance {
    _mutex: HANDLE,
    pub show_event: HANDLE,
}

pub enum InstanceResult {
    First(SingleInstance),
    AlreadyRunning,
}

pub fn acquire_instance() -> InstanceResult {
    unsafe {
        let mutex = CreateMutexW(None, true, MUTEX_NAME).unwrap_or_default();
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(event) = CreateEventW(None, false, false, SHOW_EVENT) {
                let _ = SetEvent(event);
                let _ = CloseHandle(event);
            }
            if !mutex.is_invalid() {
                let _ = CloseHandle(mutex);
            }
            return InstanceResult::AlreadyRunning;
        }
        let show_event = CreateEventW(None, false, false, SHOW_EVENT).unwrap_or_default();
        InstanceResult::First(SingleInstance {
            _mutex: mutex,
            show_event,
        })
    }
}

pub fn installed_exe() -> PathBuf {
    install_dir().join("LCD-395.exe")
}

pub fn copy_to_install_dir() -> std::io::Result<PathBuf> {
    let current = std::env::current_exe()?;
    let dest = installed_exe();
    std::fs::create_dir_all(install_dir())?;
    let same = current
        .canonicalize()
        .ok()
        .zip(dest.canonicalize().ok())
        .is_some_and(|(a, b)| a == b);
    if !same {
        std::fs::copy(&current, &dest)?;
        let source_dir = current.parent().map(|p| p.join("lhm"));
        if let Some(source_dir) = source_dir {
            if source_dir.is_dir() {
                let target = install_dir().join("lhm");
                let _ = std::fs::create_dir_all(&target);
                if let Ok(entries) = std::fs::read_dir(source_dir) {
                    for entry in entries.flatten() {
                        let _ = std::fs::copy(entry.path(), target.join(entry.file_name()));
                    }
                }
            }
        }
    }
    Ok(dest)
}

const STARTUP_TASK: &str = "LCD-395";

fn schtasks(args: &[&str]) -> std::io::Result<std::process::Output> {
    let mut command = std::process::Command::new("schtasks");
    command.args(args);
    command.creation_flags(0x0800_0000);
    command.output()
}

fn remove_run_entry() {
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, KEY_SET_VALUE, &mut key).is_ok() {
            let _ = RegDeleteValueW(key, RUN_VALUE);
            let _ = RegCloseKey(key);
        }
    }
}

pub fn startup_enabled() -> bool {
    if schtasks(&["/Query", "/TN", STARTUP_TASK])
        .is_ok_and(|output| output.status.success())
    {
        return true;
    }
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, KEY_READ, &mut key).is_err() {
            return false;
        }
        let mut size = 0u32;
        let status = RegQueryValueExW(key, RUN_VALUE, None, None, None, Some(&mut size));
        let _ = RegCloseKey(key);
        status.is_ok()
    }
}

pub fn set_startup(enabled: bool) -> Result<String, String> {
    if enabled {
        let exe = copy_to_install_dir().map_err(|e| format!("{}: {e}", "Failed to copy executable"))?;
        // A logon task with highest privileges starts the application as
        // administrator without asking for permission at every sign-in.
        let command = format!("\"{}\" --tray", exe.display());
        let output = schtasks(&[
            "/Create",
            "/TN",
            STARTUP_TASK,
            "/TR",
            &command,
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/F",
        ])
        .map_err(|e| format!("{}: {e}", "Failed to create startup task"))?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Err(format!("{}. {message} {stdout}", "Failed to create elevated startup task"));
        }
        remove_run_entry();
        Ok(format!(
            "Enabled elevated Windows startup: {}",
            exe.display()
        ))
    } else {
        let _ = schtasks(&["/Delete", "/TN", STARTUP_TASK, "/F"]);
        remove_run_entry();
        Ok("Disabled Windows startup".into())
    }
}

/// Autostart black-LCD fix: when startup is enabled but the copy that Windows
/// launches at logon differs from the running executable, refresh that copy
/// and the logon task so the latest build runs at boot.
pub fn refresh_startup_copy() -> Option<String> {
    if !startup_enabled() {
        return None;
    }
    let current = std::env::current_exe().ok()?;
    let dest = installed_exe();
    let same_path = current
        .canonicalize()
        .ok()
        .zip(dest.canonicalize().ok())
        .is_some_and(|(a, b)| a == b);
    if same_path {
        return None;
    }
    let differs = match (std::fs::read(&current), std::fs::read(&dest)) {
        (Ok(a), Ok(b)) => a != b,
        (Ok(_), Err(_)) => true,
        _ => false,
    };
    if !differs {
        return None;
    }
    Some(match set_startup(true) {
        Ok(_) => "Updated Windows startup copy to the current version".to_string(),
        Err(e) => format!("{}: {e}", "Could not update Windows startup copy"),
    })
}

pub fn zmatrices_task_state() -> String {
    let output = std::process::Command::new("schtasks")
        .args(["/Query", "/TN", "ZMatrices", "/FO", "LIST"])
        .creation_flags(0x0800_0000)
        .output();
    match output {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            if text.to_lowercase().contains("disabled") || text.contains("\u{0110}\u{00e3} t\u{1eaf}t") {
                "Disabled".into()
            } else {
                "Enabled".into()
            }
        }
        Ok(_) => "Not found".into(),
        Err(_) => "Unavailable".into(),
    }
}

pub fn disable_zmatrices_task() -> Result<(), String> {
    let output = std::process::Command::new("schtasks")
        .args(["/Change", "/TN", "ZMatrices", "/DISABLE"])
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        log_line("User confirmed disabling ZMatrices scheduled task");
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Err(format!("{}. {message} {stdout}", "Failed to disable ZMatrices task"))
    }
}

trait CreationFlags {
    fn creation_flags(&mut self, flags: u32) -> &mut Self;
}

impl CreationFlags for std::process::Command {
    fn creation_flags(&mut self, flags: u32) -> &mut Self {
        use std::os::windows::process::CommandExt;
        CommandExt::creation_flags(self, flags)
    }
}

pub struct Events {
    pub usb_changed: Arc<AtomicBool>,
    pub resumed: Arc<AtomicBool>,
}

static USB_CHANGED: AtomicBool = AtomicBool::new(false);
static RESUMED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_DEVICECHANGE {
        let event = wparam.0 as u32;
        if event == DBT_DEVICEARRIVAL || event == DBT_DEVICEREMOVECOMPLETE {
            USB_CHANGED.store(true, Ordering::SeqCst);
        }
    }
    if msg == WM_POWERBROADCAST {
        let event = wparam.0 as u32;
        if event == PBT_APMRESUMEAUTOMATIC || event == PBT_APMRESUMESUSPEND {
            RESUMED.store(true, Ordering::SeqCst);
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[repr(C)]
struct DeviceNotificationFilter {
    dbcc_size: u32,
    dbcc_devicetype: u32,
    dbcc_reserved: u32,
    dbcc_classguid: GUID,
    dbcc_name: u16,
}

pub fn start_event_monitor() -> Events {
    std::thread::Builder::new()
        .name("system-events".into())
        .spawn(|| unsafe {
            let instance = GetModuleHandleW(None).unwrap_or_default();
            let class_name = w!("LCD395EventWindow");
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                w!("LCD-395 events"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance.into()),
                None,
            );
            let mut notification = None;
            if let Ok(hwnd) = hwnd {
                let filter = DeviceNotificationFilter {
                    dbcc_size: std::mem::size_of::<DeviceNotificationFilter>() as u32,
                    dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE.0,
                    dbcc_reserved: 0,
                    dbcc_classguid: USB_GUID,
                    dbcc_name: 0,
                };
                notification = RegisterDeviceNotificationW(
                    hwnd.into(),
                    &filter as *const _ as *const _,
                    DEVICE_NOTIFY_WINDOW_HANDLE,
                )
                .ok();
                let _ = DEV_BROADCAST_DEVICEINTERFACE_W::default();
            }

            let power: Option<HPOWERNOTIFY> = hwnd.ok().and_then(|hwnd| {
                RegisterSuspendResumeNotification(
                    windows::Win32::Foundation::HANDLE(hwnd.0),
                    windows::Win32::UI::WindowsAndMessaging::REGISTER_NOTIFICATION_FLAGS(DEVICE_NOTIFY_WINDOW_HANDLE.0),
                )
                .ok()
            });
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                DispatchMessageW(&msg);
            }
            if let Some(handle) = notification {
                let _ = UnregisterDeviceNotification(handle);
            }
            if let Some(handle) = power {
                let _ = UnregisterSuspendResumeNotification(handle);
            }
        })
        .expect("event thread");

    Events {
        usb_changed: Arc::new(AtomicBool::new(false)),
        resumed: Arc::new(AtomicBool::new(false)),
    }
}

pub fn take_usb_changed() -> bool {
    USB_CHANGED.swap(false, Ordering::SeqCst)
}

pub fn take_resumed() -> bool {
    RESUMED.swap(false, Ordering::SeqCst)
}
