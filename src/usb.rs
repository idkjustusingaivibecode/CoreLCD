use crate::config::log_line;
use crate::protocol;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_List_SizeW,
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CR_SUCCESS,
};
use windows::Win32::Devices::Usb::{
    PIPE_TRANSFER_TIMEOUT, WinUsb_AbortPipe, WinUsb_Free, WinUsb_Initialize,
    WinUsb_QueryInterfaceSettings, WinUsb_QueryPipe, WinUsb_SetPipePolicy,
    WinUsb_SetPowerPolicy, WinUsb_WritePipe, WINUSB_INTERFACE_HANDLE, WINUSB_PIPE_INFORMATION,
    USB_INTERFACE_DESCRIPTOR,
    AUTO_SUSPEND,
};
use windows::Win32::Foundation::{CloseHandle, ERROR_IO_PENDING, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OVERLAPPED, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::core::{GUID, PCWSTR};

const INTERFACE_GUID: GUID = GUID::from_u128(0x1d4b2365_4749_48ea_b38a_7c6fdddd7e26);
const TRANSFER_TIMEOUT_MS: u32 = 3000;

#[derive(Clone, Debug, Default)]
pub struct UsbStatus {
    pub connected: bool,
    pub message: String,
    pub frames_sent: u64,
    pub reconnects: u64,
    pub last_error: String,
    pub endpoints: String,
}

pub struct UsbShared {
    pub frame: Mutex<Option<Arc<Vec<u8>>>>,
    pub status: Mutex<UsbStatus>,
    pub brightness: AtomicU8,
    pub angle: AtomicU16,
    pub settings_dirty: AtomicBool,
    pub reconnect: AtomicBool,
    pub generation: AtomicU64,
    pub stop: AtomicBool,
    /// true when the active screen uses an animated GIF backdrop (allows faster frame cadence).
    pub animated_gif: AtomicBool,
    /// Configured GIF frame rate (2, 5, or 10 FPS).
    pub gif_fps: AtomicU8,
    /// true when a new frame comes from user edits/screen switches -> send immediately.
    pub frame_urgent: AtomicBool,
    /// Manual USB recovery request (triggered only when clicking the Disconnected status pill).
    pub manual_recover: AtomicBool,
    /// Optional startup delay (seconds) when autostarted via `--tray` so Windows USB PnP & MCU settle.
    pub initial_delay_secs: u64,
}

impl UsbShared {
    pub fn new(brightness: u8, angle: u16) -> Arc<Self> {
        Self::new_with_startup_delay(brightness, angle, 0)
    }

    pub fn new_with_startup_delay(brightness: u8, angle: u16, initial_delay_secs: u64) -> Arc<Self> {
        Arc::new(Self {
            frame: Mutex::new(None),
            status: Mutex::new(UsbStatus {
                message: "Searching for LCD-395...".into(),
                ..Default::default()
            }),
            brightness: AtomicU8::new(brightness),
            angle: AtomicU16::new(angle),
            settings_dirty: AtomicBool::new(true),
            reconnect: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            stop: AtomicBool::new(false),
            animated_gif: AtomicBool::new(false),
            gif_fps: AtomicU8::new(10),
            frame_urgent: AtomicBool::new(false),
            manual_recover: AtomicBool::new(false),
            initial_delay_secs,
        })
    }

    pub fn set_frame(&self, jpeg: Vec<u8>) {
        if let Ok(mut frame) = self.frame.lock() {
            *frame = Some(Arc::new(jpeg));
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    pub fn request_reconnect(&self) {
        self.reconnect.store(true, Ordering::SeqCst);
    }

    /// Render thread notifies whether the current screen has an animated GIF backdrop.
    pub fn set_animated(&self, animated: bool) {
        self.animated_gif.store(animated, Ordering::SeqCst);
    }

    /// Update configured animated GIF refresh rate (2, 5, or 10 FPS).
    pub fn set_gif_fps(&self, fps: u8) {
        self.gif_fps.store(fps.clamp(2, 10), Ordering::SeqCst);
    }

    /// Queue a new frame triggered by user edit or screen switch for immediate dispatch.
    pub fn set_frame_urgent(&self, jpeg: Vec<u8>) {
        self.frame_urgent.store(true, Ordering::SeqCst);
        self.set_frame(jpeg);
    }

    /// Triggered when clicking the Disconnected pill: reopen and attempt a one-shot USB recovery.
    pub fn request_manual_recover(&self) {
        self.manual_recover.store(true, Ordering::SeqCst);
        self.reconnect.store(true, Ordering::SeqCst);
    }
}

pub fn start(shared: Arc<UsbShared>) {
    thread::Builder::new()
        .name("usb-sender".into())
        .spawn(move || sender_loop(shared))
        .expect("usb thread");
}

struct Device {
    file: HANDLE,
    usb: WINUSB_INTERFACE_HANDLE,
    out_pipe: u8,
    command_pipe: u8,
    in_pipe: Option<u8>,
    description: String,
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            let _ = WinUsb_Free(self.usb);
            let _ = CloseHandle(self.file);
        }
    }
}

fn interface_paths() -> Vec<String> {
    unsafe {
        let mut len = 0u32;
        let status = CM_Get_Device_Interface_List_SizeW(
            &mut len,
            &INTERFACE_GUID,
            PCWSTR::null(),
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        );
        if status != CR_SUCCESS || len <= 1 {
            return Vec::new();
        }
        let mut buffer = vec![0u16; len as usize];
        let status = CM_Get_Device_Interface_ListW(
            &INTERFACE_GUID,
            PCWSTR::null(),
            &mut buffer,
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
        );
        if status != CR_SUCCESS {
            return Vec::new();
        }
        buffer
            .split(|c| *c == 0)
            .filter(|part| !part.is_empty())
            .map(String::from_utf16_lossy)
            .filter(|p| p.to_ascii_lowercase().contains("vid_38c1&pid_000a"))
            .collect()
    }
}

fn open_device() -> Result<Device, String> {
    let paths = interface_paths();
    if paths.is_empty() {
        return Err("LCD-395 not found. Will reconnect automatically when detected.".into());
    }
    let mut last_error = String::new();
    for path in paths {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let file = unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                (FILE_GENERIC_READ | FILE_GENERIC_WRITE).0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
                None,
            )
        };
        let file = match file {
            Ok(handle) if !handle.is_invalid() => handle,
            Ok(_) => {
                last_error = "Unable to open LCD-395".into();
                continue;
            }
            Err(err) => {
                let code = err.code().0 as u32 & 0xffff;
                last_error = if code == 5 || code == 32 {
                    format!("{} ({code})", "LCD-395 is in use by another application (error code)")
                } else {
                    format!("{}: {err}", "Unable to open LCD-395")
                };
                continue;
            }
        };
        let mut usb = WINUSB_INTERFACE_HANDLE::default();
        if let Err(err) = unsafe { WinUsb_Initialize(file, &mut usb) } {
            unsafe {
                let _ = CloseHandle(file);
            }
            last_error = format!("{}: {err}", "WinUSB failed to initialize LCD-395");
            continue;
        }

        let mut descriptor = USB_INTERFACE_DESCRIPTOR::default();
        let _ = unsafe { WinUsb_QueryInterfaceSettings(usb, 0, &mut descriptor) };
        let mut out_pipes = Vec::new();
        let mut in_pipe = None;
        let mut pipes = Vec::new();
        for index in 0..descriptor.bNumEndpoints {
            let mut info = WINUSB_PIPE_INFORMATION::default();
            if unsafe { WinUsb_QueryPipe(usb, 0, index, &mut info) }.is_ok() {
                pipes.push(format!(
                    "0x{:02X}/type{}/{}",
                    info.PipeId, info.PipeType.0, info.MaximumPacketSize
                ));
                // Bulk = 2
                if info.PipeType.0 == 2 {
                    if info.PipeId & 0x80 == 0 {
                        out_pipes.push(info.PipeId);
                    } else if in_pipe.is_none() {
                        in_pipe = Some(info.PipeId);
                    }
                }
            }
        }
        let out_pipe = out_pipes
            .iter()
            .copied()
            .find(|pipe| *pipe == 0x02)
            .or_else(|| out_pipes.first().copied());
        let command_pipe = out_pipes
            .iter()
            .copied()
            .find(|pipe| *pipe == 0x04)
            .or_else(|| out_pipes.last().copied());
        let Some(out_pipe) = out_pipe else {
            unsafe {
                let _ = WinUsb_Free(usb);
                let _ = CloseHandle(file);
            }
            last_error = format!("{} ({})", "LCD-395 has no bulk OUT endpoint", pipes.join(", "));
            continue;
        };

        let command_pipe = command_pipe.unwrap_or(out_pipe);
        let timeout = TRANSFER_TIMEOUT_MS;
        unsafe {
            let _ = WinUsb_SetPipePolicy(
                usb,
                command_pipe,
                PIPE_TRANSFER_TIMEOUT,
                4,
                &timeout as *const u32 as *const _,
            );
            let _ = WinUsb_SetPipePolicy(
                usb,
                out_pipe,
                PIPE_TRANSFER_TIMEOUT,
                4,
                &timeout as *const u32 as *const _,
            );
            if let Some(input) = in_pipe {
                let _ = WinUsb_SetPipePolicy(
                    usb,
                    input,
                    PIPE_TRANSFER_TIMEOUT,
                    4,
                    &timeout as *const u32 as *const _,
                );
            }
            let disable: u8 = 0;
            let _ = WinUsb_SetPowerPolicy(
                usb,
                AUTO_SUSPEND,
                1,
                &disable as *const u8 as *const _,
            );
        }
        return Ok(Device {
            file,
            usb,
            out_pipe,
            command_pipe,
            in_pipe,
            description: format!(
                "{} OUT 0x{out_pipe:02X}, {} OUT 0x{command_pipe:02X}; {}", "frame", "cmd",
                pipes.join(", ")
            ),
        });
    }
    Err(last_error)
}

fn write_packet(device: &Device, data: &[u8]) -> Result<(), String> {
    write_pipe(device, device.out_pipe, data)
}

fn write_command(device: &Device, data: &[u8]) -> Result<(), String> {
    write_pipe(device, device.command_pipe, data)
}

fn write_pipe(device: &Device, pipe: u8, data: &[u8]) -> Result<(), String> {
    unsafe {
        let event = CreateEventW(None, true, false, PCWSTR::null())
            .map_err(|e| format!("{}: {e}", "Failed to create USB transfer event"))?;
        let mut overlapped = OVERLAPPED::default();
        overlapped.hEvent = event;
        let mut transferred = 0u32;
        let result = WinUsb_WritePipe(
            device.usb,
            pipe,
            data,
            Some(&mut transferred),
            Some(&mut overlapped),
        );
        let outcome = match result {
            Ok(()) => Ok(()),
            Err(err) if err.code() == ERROR_IO_PENDING.to_hresult() => {
                let wait = WaitForSingleObject(event, TRANSFER_TIMEOUT_MS + 500);
                if wait == WAIT_OBJECT_0 {
                    match GetOverlappedResult(device.file, &overlapped, &mut transferred, false) {
                        Ok(()) => Ok(()),
                        Err(e) => Err(format!("{}: {e}", "USB transfer failed")),
                    }
                } else {
                    let _ = CancelIoEx(device.file, Some(&overlapped));
                    let _ = WinUsb_AbortPipe(device.usb, pipe);
                    let _ = WaitForSingleObject(event, 1000);
                    let _ = GetOverlappedResult(device.file, &overlapped, &mut transferred, false);
                    if wait == WAIT_TIMEOUT {
                        Err("USB write timed out".into())
                    } else {
                        Err("USB transfer wait failed".into())
                    }
                }
            }
            Err(err) => Err(format!("{}: {err}", "USB transfer failed")),
        };
        let _ = CloseHandle(event);
        outcome?;
        if transferred as usize != data.len() {
            return Err(format!(
                "{}: {transferred}/{} bytes", "Incomplete USB transfer",
                data.len()
            ));
        }
        Ok(())
    }
}

fn send_image(device: &Device, jpeg: &[u8]) -> Result<(), String> {
    for packet in protocol::image_packets(jpeg) {
        write_packet(device, &packet)?;
    }
    Ok(())
}

fn send_settings(device: &Device, angle: u16, brightness: u8) -> Result<(), String> {
    let settings = protocol::settings_command(angle, brightness);
    let enable = protocol::display_enable_command();
    write_command(device, &settings)?;
    write_command(device, &enable)?;
    log_line(&format!(
        "{} OUT 0x{:02X}: {:02X?} / {:02X?}", "Sent settings and display-on command to",
        device.command_pipe,
        &settings[..6],
        &enable[..4]
    ));
    Ok(())
}


fn update_status(shared: &UsbShared, f: impl FnOnce(&mut UsbStatus)) {
    if let Ok(mut status) = shared.status.lock() {
        f(&mut status);
    }
}

fn try_manual_recover_usb() {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    log_line("User clicked Disconnected pill: scanning and restarting errored LCD-395 USB device...");
    // 1. Restart any wedged LCD-395 or failed-enumeration USB device (requires elevated task, fails silently otherwise)
    let script = r#"
        Get-PnpDevice -ErrorAction SilentlyContinue |
          Where-Object { $_.InstanceId -match 'VID_38C1&PID_000A|VID_0000&PID_0001|VID_0000&PID_0002' -and $_.Present -eq $true -and $_.Status -eq 'Error' } |
          ForEach-Object { pnputil /restart-device $_.InstanceId | Out-Null }
        pnputil /scan-devices | Out-Null
    "#;
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

fn sender_loop(shared: Arc<UsbShared>) {
    let mut device: Option<Device> = None;
    let mut reconnects = 0u64;
    let mut frames_sent = 0u64;
    let mut had_connection = false;
    let mut last_error_logged = String::new();
    let mut last_process_check = Instant::now() - Duration::from_secs(10);
    let mut last_sent_gen = u64::MAX;
    let mut last_send_time = Instant::now() - Duration::from_secs(10);
    let mut consecutive_failures = 0u32;
    let mut disconnect_since: Option<Instant> = None;
    let mut throttle_until: Option<Instant> = None;
    let mut throttle_level: u8 = 0;
    let ui_grace = Duration::from_millis(2500);
    // Short loop poll (50ms) for instant user-edit feedback; actual sends are gated by min_send_gap.
    let interval = Duration::from_millis(50);
    let static_gap = Duration::from_millis(1000);
    let _animated_gap = Duration::from_millis(500);
    let keepalive = Duration::from_secs(5);
    let frame_watchdog = Duration::from_secs(7);
    let mut reconfirm_at: Option<Instant> = None;
    let mut boot_reconfirm_at: Option<Instant> = None;
    let mut logged_first_frame = false;

    // === Item 1 (Autostart Black-LCD Fix): wait for Windows USB PnP & LCD-395 MCU to settle on --tray boot ===
    if shared.initial_delay_secs > 0 {
        log_line(&format!(
            "{} {}s",
            "Tray autostart: waiting for USB & LCD-395 MCU to settle",
            shared.initial_delay_secs
        ));
        let deadline = Instant::now() + Duration::from_secs(shared.initial_delay_secs);
        while !shared.stop.load(Ordering::SeqCst) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(200));
        }
    }

    while !shared.stop.load(Ordering::SeqCst) {
        let cycle = Instant::now();
        if last_process_check.elapsed() >= Duration::from_secs(2) {
            last_process_check = Instant::now();
        }

        if crate::system::take_resumed() {
            log_line("Windows resumed from sleep; reopening LCD-395");
            shared.settings_dirty.store(true, Ordering::SeqCst);
            shared.request_reconnect();
            consecutive_failures = 0;
        }
        if crate::system::take_usb_changed() {
            let connected = shared.status.lock().map(|s| s.connected).unwrap_or(false);
            if !connected && !interface_paths().is_empty() {
                log_line("USB topology changed: LCD-395 reappeared");
                thread::sleep(Duration::from_millis(350));
                shared.request_reconnect();
                consecutive_failures = 0;
            } else if connected {
                // Bus event while connected: re-assert display-on + settings and force a fresh full frame.
                shared.settings_dirty.store(true, Ordering::SeqCst);
                last_sent_gen = u64::MAX;
            }
        }

        // USB recovery only runs when the user clicks the Disconnected pill directly (no background pnputil loop).
        if shared.manual_recover.swap(false, Ordering::SeqCst) {
            try_manual_recover_usb();
            thread::sleep(Duration::from_millis(1200));
            last_sent_gen = u64::MAX;
        }

        if shared.reconnect.swap(false, Ordering::SeqCst) {
            if device.take().is_some() {
                log_line("Reopening LCD-395 connection on system request");
            }
            last_sent_gen = u64::MAX;
        }

        if device.is_none() {
            match open_device() {
                Ok(opened) => {
                    if had_connection {
                        reconnects += 1;
                    }
                    had_connection = true;
                    let description = opened.description.clone();
                    log_line(&format!("{}: {description}", "Connected to LCD-395. Endpoints"));
                    // Cold boot can drop the first picture if the panel is enabled
                    // before a frame exists. Wait for the renderer, then turn the
                    // display on and push that frame immediately.
                    let frame_wait_deadline = Instant::now() + Duration::from_secs(4);
                    while !shared.stop.load(Ordering::SeqCst)
                        && shared.frame.lock().ok().and_then(|f| f.as_ref().map(|_| ())).is_none()
                        && Instant::now() < frame_wait_deadline
                    {
                        thread::sleep(Duration::from_millis(50));
                    }
                    let angle = shared.angle.load(Ordering::SeqCst);
                    let brightness = shared.brightness.load(Ordering::SeqCst);
                    if let Err(err) = send_settings(&opened, angle, brightness) {
                        consecutive_failures = consecutive_failures.saturating_add(1);
                        let backoff_ms = (500u64 * (1u64 << consecutive_failures.min(3))).min(3000);
                        update_status(&shared, |s| {
                            s.connected = false;
                            s.last_error = err.clone();
                            s.message = format!("{}: {err}", "Opened LCD-395 but failed to send settings");
                        });
                        log_line(&format!("{}: {err} ({backoff_ms}ms)", "Failed to send settings, retrying in"));
                        drop(opened);
                        thread::sleep(Duration::from_millis(backoff_ms));
                        continue;
                    }
                    // Let the LCD-395 MCU settle after display_enable before streaming the first JPEG
                    thread::sleep(Duration::from_millis(300));
                    if let Some(frame) = shared.frame.lock().ok().and_then(|f| f.clone()) {
                        if let Err(err) = send_image(&opened, &frame) {
                            log_line(&format!("{}: {err}", "First LCD frame failed"));
                        } else {
                            log_line(&format!(
                                "{} ({} bytes)",
                                "First LCD frame sent",
                                frame.len()
                            ));
                            logged_first_frame = true;
                            // Some cold-boot MCU revisions stay dark until display-on
                            // is repeated after the first image.
                            let _ = send_settings(&opened, angle, brightness);
                        }
                    }
                    shared.settings_dirty.store(false, Ordering::SeqCst);
                    last_sent_gen = u64::MAX;
                    last_send_time = Instant::now();
                    // Schedule post-connect settings + full-frame reconfirmation (handles cold-boot MCU lag)
                    reconfirm_at = Some(Instant::now() + Duration::from_secs(3));
                    boot_reconfirm_at = if shared.initial_delay_secs > 0 {
                        Some(Instant::now() + Duration::from_secs(8))
                    } else {
                        None
                    };
                    let _ = opened.in_pipe;
                    device = Some(opened);
                    update_status(&shared, |s| {
                        s.connected = true;
                        s.message = "Connected to LCD-395 and streaming".into();
                        s.endpoints = description;
                        s.reconnects = reconnects;
                        s.last_error.clear();
                    });
                    last_error_logged.clear();
                }
                Err(err) => {
                    let message = format!("{err}. {}", "Make sure the stock cooler software is closed.");
                    let show_disconnected = !had_connection
                        || disconnect_since.map(|t| t.elapsed() >= ui_grace).unwrap_or(true);
                    update_status(&shared, |s| {
                        if show_disconnected {
                            s.connected = false;
                            s.message = message.clone();
                        }
                        s.last_error = err.clone();
                        s.reconnects = reconnects;
                    });
                    if err != last_error_logged {
                        log_line(&format!("{}: {message}", "LCD-395 connection"));
                        last_error_logged = err;
                    }
                    let _ = disconnect_since.get_or_insert_with(Instant::now);
                    thread::sleep(Duration::from_millis(600));
                    continue;
                }
            }
        }

        let Some(current) = device.as_ref() else {
            continue;
        };

        let mut failure = None;
        if reconfirm_at.is_some_and(|t| Instant::now() >= t) {
            reconfirm_at = None;
            shared.settings_dirty.store(true, Ordering::SeqCst);
            last_sent_gen = u64::MAX;
        }
        if boot_reconfirm_at.is_some_and(|t| Instant::now() >= t) {
            boot_reconfirm_at = None;
            shared.settings_dirty.store(true, Ordering::SeqCst);
            last_sent_gen = u64::MAX;
        }
        if shared.settings_dirty.swap(false, Ordering::SeqCst) {
            let angle = shared.angle.load(Ordering::SeqCst);
            let brightness = shared.brightness.load(Ordering::SeqCst);
            if let Err(err) = send_settings(current, angle, brightness) {
                failure = Some(err);
            } else {
                thread::sleep(Duration::from_millis(40));
            }
        }

        if failure.is_none() {
            let current_gen = shared.generation.load(Ordering::SeqCst);
            let urgent = shared.frame_urgent.load(Ordering::SeqCst);
            let min_gap = if shared.animated_gif.load(Ordering::SeqCst) {
                let now = Instant::now();
                if throttle_until.is_some_and(|until| now >= until) {
                    throttle_until = None;
                    throttle_level = 0;
                }
                let base_fps = shared.gif_fps.load(Ordering::SeqCst).clamp(2, 10) as u64;
                let eff_fps = match throttle_level {
                    0 => base_fps,
                    1 => base_fps.min(5),
                    _ => 2,
                };
                Duration::from_millis((1000 / eff_fps).max(80))
            } else {
                static_gap
            };
            let first_after_connect = last_sent_gen == u64::MAX;
            let changed = current_gen != last_sent_gen;
            let should_send = first_after_connect
                || (changed && (urgent || last_send_time.elapsed() >= min_gap))
                || last_send_time.elapsed() >= keepalive;
            if should_send {
                let frame = shared.frame.lock().ok().and_then(|f| f.clone());
                if let Some(frame) = frame {
                    match send_image(current, &frame) {
                        Ok(()) => {
                            frames_sent += 1;
                            last_sent_gen = current_gen;
                            last_send_time = Instant::now();
                            shared.frame_urgent.store(false, Ordering::SeqCst);
                            consecutive_failures = 0;
                            disconnect_since = None;
                            if !logged_first_frame {
                                logged_first_frame = true;
                                log_line(&format!(
                                    "{} ({} bytes)",
                                    "First LCD frame sent",
                                    frame.len()
                                ));
                            }
                            update_status(&shared, |s| {
                                s.connected = true;
                                s.frames_sent = frames_sent;
                                s.reconnects = reconnects;
                                s.message = "Connected to LCD-395 and streaming".into();
                            });
                        }
                        Err(err) => {
                            failure = Some(format!(
                                "{err} ({}: {:.1} KB / {} B)", "JPEG payload",
                                frame.len() as f64 / 1024.0,
                                frame.len()
                            ))
                        }
                    }
                }
            } else if last_send_time.elapsed() >= frame_watchdog
                && shared.frame.lock().ok().and_then(|f| f.as_ref().map(|_| ())).is_some()
            {
                // Watchdog: no successful frame delivered within 7s while a frame exists -> force clean reconnect
                failure = Some("No frame sent within 7s watchdog; reconnecting LCD-395".into());
            }
        }

        if let Some(err) = failure {
            if shared.animated_gif.load(Ordering::SeqCst) && shared.gif_fps.load(Ordering::SeqCst) > 2 {
                throttle_level = (throttle_level + 1).min(2);
                throttle_until = Some(Instant::now() + Duration::from_secs(30));
            }
            consecutive_failures = consecutive_failures.saturating_add(1);
            let started = *disconnect_since.get_or_insert_with(Instant::now);
            let show_disconnected = started.elapsed() >= ui_grace;
            let backoff_ms = (500u64 * (1u64 << consecutive_failures.min(3))).min(3000);
            log_line(&format!("{} {backoff_ms}ms: {err}", "LCD-395 write error, reconnecting in"));
            update_status(&shared, |s| {
                if show_disconnected {
                    s.connected = false;
                    s.message = format!("{}: {err}. {}", "Lost LCD-395 connection", "Reconnecting...");
                }
                s.last_error = err.clone();
            });
            if let Some(dev) = device.take() {
                unsafe {
                    let _ = WinUsb_AbortPipe(dev.usb, dev.out_pipe);
                    let _ = WinUsb_AbortPipe(dev.usb, dev.command_pipe);
                }
                drop(dev);
            }
            last_sent_gen = u64::MAX;
            thread::sleep(Duration::from_millis(backoff_ms));
            continue;
        }

        let elapsed = cycle.elapsed();
        if elapsed < interval {
            thread::sleep(interval - elapsed);
        }
    }
    drop(device);
}
