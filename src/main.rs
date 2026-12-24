#![windows_subsystem = "windows"]

mod config;
mod cute;
mod fps;
mod protocol;
mod render;
mod sensors;
mod system;
mod usb;
mod widgets;

use config::{
    ClockStyle, ClusterItemKind, ClusterLayout, Config, DateFormat, FrameShape, LabelMode, LabelPos, Metric, MetricIcon, Screen, ScreenKind, WidgetVisual,
    StyleGroup, WidgetCardKind, WidgetStyle, import_background, log_line, snap_angle,
};
use render::{DragTarget, HitBox, Renderer};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

fn main() {
    // Ensure working directory matches the executable folder (Task Scheduler defaults to System32).
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let _ = std::env::set_current_dir(dir);
        }
    }
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--sensor-dump") {
        let (cfg, _) = config::load();
        fps::set_fps_apps(&cfg.fps_apps);
        let sensors = sensors::start();
        std::thread::sleep(Duration::from_secs(4));
        let snapshot = sensors.lock().unwrap().clone();
        let mut lines = Vec::new();
        for metric in Metric::ALL {
            let (value, unit) = render::format_metric(metric, snapshot.get(metric), false);
            lines.push(format!("{}: {}{}", metric.label(), value, unit));
        }
        lines.push(format!("{}: {}", "CPU temperature source", snapshot.cpu_temp_source));
        lines.push(format!("{}: {}", "FPS app", snapshot.fps_app));
        lines.push(format!("{}: {}", "FPS status", fps::status()));
        let text = lines.join("\n");
        let _ = std::fs::write(config::data_dir().join("sensor-dump.txt"), &text);
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--preview") {
        if let Some(path) = args.get(pos + 1) {
            let (cfg, _) = config::load();
            let sensors = sensors::start();
            std::thread::sleep(Duration::from_secs(3));
            let snapshot = sensors.lock().unwrap().clone();
            let mut renderer = Renderer::new();
            let index = if args.iter().any(|a| a == "--stats") {
                cfg.screens
                    .iter()
                    .position(|s| s.kind == ScreenKind::Stats)
                    .unwrap_or(0)
            } else {
                cfg.selected_index()
            };
            let mut screen = cfg.screens[index].clone();
            if let Some(sp) = args.iter().position(|a| a == "--style") {
                if let Some(st) = args.get(sp + 1) {
                    let style = match st.as_str() {
                        "bento" | "modern" => Some(WidgetStyle::BentoGlass),
                        "light" | "light_frosted" => Some(WidgetStyle::LightFrosted),
                        "arc" => Some(WidgetStyle::ArcGauges),
                        "sparkline" => Some(WidgetStyle::MinimalSparkline),
                        "cyberpunk" | "gaming" => Some(WidgetStyle::CyberpunkGaming),
                        "anime" | "showcase" => Some(WidgetStyle::AnimeShowcase),
                        "metro" | "full" => Some(WidgetStyle::MetroFull),
                        "space" | "galaxy" => Some(WidgetStyle::SpaceGalaxy),
                        "graphs" | "minimal" => Some(WidgetStyle::MinimalGraphs),
                        "analog" => Some(WidgetStyle::AnalogMinimal),
                        "retro" => Some(WidgetStyle::RetroDigital),
                        "mochi" | "mochi_cat" => Some(WidgetStyle::MochiCat),
                        "bunny" | "bunny_milk" => Some(WidgetStyle::BunnyMilk),
                        "chicks" | "sunny_chicks" => Some(WidgetStyle::SunnyChicks),
                        "strawberry" | "strawberry_milk" => Some(WidgetStyle::StrawberryMilk),
                        "cloud" | "sleepy_cloud" => Some(WidgetStyle::SleepyCloud),
                        "moon" | "moon_kitty" => Some(WidgetStyle::MoonKitty),
                        "boba" | "boba_tea" => Some(WidgetStyle::BobaTea),
                        "bear" | "forest_bear" => Some(WidgetStyle::ForestBear),
                        "classic" => Some(WidgetStyle::Classic),
                        _ => None,
                    };
                    if let Some(s) = style {
                        screen.kind = ScreenKind::Stats;
                        screen.apply_widget_style(s);
                    }
                }
            }
            let (pixmap, _) = renderer.render(&screen, &snapshot, cfg.fahrenheit, Instant::now());
            let out_path = std::path::Path::new(path);
            let is_jpg = out_path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
            if is_jpg {
                if let Ok(jpeg) = render::encode_jpeg(&pixmap) {
                    let _ = std::fs::write(out_path, jpeg);
                }
            } else {
                let _ = render::save_png(&pixmap, out_path);
            }
            return;
        }
    }

    let qa_preview = args.iter().any(|a| a == "--qa-preview");
    let initial_tab: u8 = args
        .windows(2)
        .find(|w| w[0] == "--tab")
        .and_then(|w| w[1].parse::<u8>().ok())
        .unwrap_or(0)
        .min(3);
    let instance = if qa_preview {
        None
    } else {
        match system::acquire_instance() {
            system::InstanceResult::First(instance) => Some(instance),
            system::InstanceResult::AlreadyRunning => return,
        }
    };
    let start_hidden = !qa_preview && args.iter().any(|a| a == "--tray");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(if qa_preview { "CoreLCD (QA Preview)" } else { APP_NAME })
            .with_inner_size([1240.0, 760.0])
            .with_min_inner_size([1080.0, 680.0])
            .with_visible(!start_hidden)
            .with_decorations(false)
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_close_button(false)
            .with_icon(Arc::new(window_icon())),
        ..Default::default()
    };
    let show_event = instance.as_ref().map(|i| i.show_event.0 as isize).unwrap_or(0);
    let _ = eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, start_hidden, show_event, qa_preview, initial_tab)))),
    );
    drop(instance);
}

/// Display name for the application (topbar, window title, system tray).
/// Config directory `%APPDATA%\LCD-395\`, single-instance mutex, and LCD-395 USB
/// identifiers remain unchanged to preserve existing saved screens.
const APP_NAME: &str = "CoreLCD";

/// Embedded 512x512 RGBA CoreLCD application icon.
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/corelcd.png");

/// Dedicated crisp 32x32 RGBA system tray icon.
const TRAY_ICON_PNG: &[u8] = include_bytes!("../assets/corelcd-tray-32.png");

fn tray_icon_rgba() -> (Vec<u8>, u32, u32) {
    if let Ok(img) = image::load_from_memory_with_format(TRAY_ICON_PNG, image::ImageFormat::Png) {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        return (rgba.into_raw(), w, h);
    }
    app_icon_rgba(32)
}

/// Enable Windows 11 dark native context menus (system tray) via undocumented uxtheme ordinals 135 & 136.
fn enable_dark_menus() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        use windows::core::{PCSTR, w};
        if let Ok(uxtheme) = LoadLibraryW(w!("uxtheme.dll")) {
            if let Some(f) = GetProcAddress(uxtheme, PCSTR(135usize as *const u8)) {
                let set_mode: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
                let _ = set_mode(2); // ForceDark
            }
            if let Some(f) = GetProcAddress(uxtheme, PCSTR(136usize as *const u8)) {
                let flush: unsafe extern "system" fn() = std::mem::transmute(f);
                flush();
            }
        }
    }
}

/// Decode embedded PNG icon and resize to `size`x`size` RGBA; falls back to vector ring.
fn app_icon_rgba(size: u32) -> (Vec<u8>, u32, u32) {
    static SOURCE: std::sync::OnceLock<Option<image::RgbaImage>> = std::sync::OnceLock::new();
    let source = SOURCE.get_or_init(|| {
        image::load_from_memory_with_format(APP_ICON_PNG, image::ImageFormat::Png)
            .ok()
            .map(|img| img.to_rgba8())
    });
    match source {
        Some(img) => {
            let resized = image::imageops::resize(img, size, size, image::imageops::FilterType::Lanczos3);
            (resized.into_raw(), size, size)
        }
        None => (fallback_icon_rgba(size), size, size),
    }
}

fn fallback_icon_rgba(size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let center = size as f32 / 2.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < center - 1.0 {
                let ring = dist > center * 0.62 && dist < center * 0.78;
                let hand = dx.abs() < size as f32 * 0.05 && dy < 0.0 && dy > -center * 0.6;
                if ring || hand {
                    data.extend_from_slice(&[240, 245, 255, 255]);
                } else {
                    data.extend_from_slice(&[28, 92, 170, 255]);
                }
            } else {
                data.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    data
}

fn window_icon() -> egui::IconData {
    let (rgba, width, height) = app_icon_rgba(64);
    egui::IconData {
        rgba,
        width,
        height,
    }
}

/// Topbar CoreLCD icon texture, loaded once and cached in egui memory.
fn corelcd_topbar_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("corelcd_topbar_icon");
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return tex;
    }
    let (rgba, w, h) = app_icon_rgba(64);
    let tex = ctx.load_texture(
        "corelcd_topbar_icon",
        egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

#[derive(Default)]
struct OutputView {
    displayed_id: u64,
    hits: Vec<HitBox>,
    preview: Option<Vec<u8>>,
    generation: u64,
    mix_remaining: f32,
    background_errors: std::collections::HashMap<u64, String>,
    notice: String,
}

struct OutputShared {
    config: std::sync::Mutex<Config>,
    view: std::sync::Mutex<OutputView>,
    visible: std::sync::atomic::AtomicBool,
    stop: std::sync::atomic::AtomicBool,
    mix_skip: std::sync::atomic::AtomicU64,
}

fn start_output_worker(
    shared: Arc<OutputShared>,
    sensors: sensors::SharedSensors,
    usb: Arc<usb::UsbShared>,
) {
    std::thread::Builder::new()
        .name("render".into())
        .spawn(move || {
            let mut renderer = Renderer::new();
            let started = Instant::now();
            let mut mix_started = Instant::now();
            let mut mix_position = 0usize;
            let mut displayed_id = shared
                .config
                .lock()
                .map(|c| c.selected_id)
                .unwrap_or(1);
            let mut was_mix = false;
            let mut last_key = String::new();
            let mut last_content_key: Option<String> = None;
            let mut last_preview_generation = 0u64;
            let mut last_mix_skip = 0u64;
            let mut shuffle_seed: u64 = 0x9E37_79B9_7F4A_7C15;
            let mut notice = String::new();

            while !shared.stop.load(Ordering::SeqCst) {
                let config = shared.config.lock().map(|c| c.clone()).unwrap_or_default();
                let ids: Vec<u64> = config
                    .screens
                    .iter()
                    .filter(|s| s.include_in_mix)
                    .map(|s| s.id)
                    .collect();

                if !config.mix_enabled {
                    displayed_id = config.selected_id;
                    was_mix = false;
                } else if ids.is_empty() {
                    displayed_id = config.selected_id;
                } else if ids.len() == 1 {
                    displayed_id = ids[0];
                    mix_position = 0;
                } else {
                    if !was_mix || !ids.contains(&displayed_id) {
                        mix_position = 0;
                        displayed_id = ids[0];
                        mix_started = Instant::now();
                    }
                    was_mix = true;
                    mix_position = ids.iter().position(|id| *id == displayed_id).unwrap_or(0);
                    let interval_secs = config.mix_interval_secs.clamp(5, 3600) as u64;
                    let cur_skip = shared.mix_skip.load(Ordering::SeqCst);
                    let skipped = cur_skip != last_mix_skip;
                    if skipped {
                        last_mix_skip = cur_skip;
                    }
                    if skipped || mix_started.elapsed() >= Duration::from_secs(interval_secs) {
                        mix_started = Instant::now();
                        if config.mix_shuffle && ids.len() > 1 {
                            shuffle_seed = shuffle_seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                            let mut next_pos = ((shuffle_seed >> 33) as usize) % ids.len();
                            if next_pos == mix_position {
                                next_pos = (mix_position + 1) % ids.len();
                            }
                            mix_position = next_pos;
                        } else {
                            mix_position = (mix_position + 1) % ids.len();
                        }
                        displayed_id = ids[mix_position];
                    }
                }

                let index = config
                    .screens
                    .iter()
                    .position(|s| s.id == displayed_id)
                    .unwrap_or(0);
                let Some(screen) = config.screens.get(index).cloned() else {
                    std::thread::sleep(Duration::from_millis(200));
                    continue;
                };
                let snapshot = sensors.lock().map(|s| s.clone()).unwrap_or_default();
                let animated = renderer.background_is_animated(&screen);
                usb.set_animated(animated);
                usb.set_gif_fps(10);
                let sensor_key = Metric::ALL
                    .iter()
                    .map(|m| {
                        snapshot
                            .get(*m)
                            .map(|v| ((v * 10.0).round() as i64).to_string())
                            .unwrap_or_else(|| "-".into())
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let visible = shared.visible.load(Ordering::SeqCst);
                let key = format!(
                    "{}|{}|{}|{}|{}|{}|{}",
                    serde_json::to_string(&screen).unwrap_or_default(),
                    chrono::Local::now().format("%H:%M:%S"),
                    sensor_key,
                    config.fahrenheit,
                    if animated {
                        started.elapsed().as_millis() / 50
                    } else {
                        0
                    },
                    config.angle,
                    visible
                );
                let mix_remaining = if config.mix_enabled && ids.len() > 1 {
                    (config.mix_interval_secs.clamp(5, 3600) as f32 - mix_started.elapsed().as_secs_f32()).max(0.0)
                } else {
                    0.0
                };

                // User-controlled content key (screen config, active screen, units, rotation, visibility).
                let content_key = format!(
                    "{}|{}|{}|{}|{}",
                    serde_json::to_string(&screen).unwrap_or_default(),
                    displayed_id,
                    config.fahrenheit,
                    config.angle,
                    visible
                );
                let user_changed = last_content_key.as_deref() != Some(content_key.as_str());

                if key != last_key {
                    let rendered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        renderer.render(&screen, &snapshot, config.fahrenheit, started)
                    }));
                    match rendered {
                        Ok((pixmap, hits)) => {
                            match render::encode_jpeg(&pixmap) {
                                Ok(jpeg) => {
                                    if user_changed {
                                        usb.set_frame_urgent(jpeg);
                                    } else {
                                        usb.set_frame(jpeg);
                                    }
                                    last_content_key = Some(content_key.clone());
                                    notice.clear();
                                }
                                Err(err) => {
                                    notice = format!(
                                        "{err}. {}", "Continuing with the last valid frame."
                                    );
                                }
                            }
                            let preview = if visible {
                                Some(
                                    pixmap
                                        .pixels()
                                        .iter()
                                        .flat_map(|p| [p.red(), p.green(), p.blue(), 255])
                                        .collect::<Vec<_>>(),
                                )
                            } else {
                                None
                            };
                            last_preview_generation += 1;
                            if let Ok(mut view) = shared.view.lock() {
                                view.displayed_id = displayed_id;
                                view.hits = hits;
                                if preview.is_some() {
                                    view.preview = preview;
                                }
                                view.generation = last_preview_generation;
                                view.mix_remaining = mix_remaining;
                                view.background_errors = renderer.background_errors.clone();
                                view.notice = notice.clone();
                            }
                            last_key = key;
                        }
                        Err(_) => {
                            notice =
                                "Frame render error. Continuing with the last valid frame.".into();
                            if let Ok(mut view) = shared.view.lock() {
                                view.notice = notice.clone();
                            }
                        }
                    }
                } else if let Ok(mut view) = shared.view.lock() {
                    view.displayed_id = displayed_id;
                    view.mix_remaining = mix_remaining;
                }

                std::thread::sleep(if animated {
                    Duration::from_millis(50)
                } else {
                    Duration::from_millis(100)
                });
            }
        })
        .expect("render thread");
}

fn find_app_window() -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, GetWindowThreadProcessId};
    use windows::core::BOOL;

    struct Search {
        pid: u32,
        found: Option<HWND>,
    }
    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let search = &mut *(lparam.0 as *mut Search);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == search.pid {
                let mut title = [0u16; 64];
                let len = GetWindowTextW(hwnd, &mut title);
                if len > 0 && String::from_utf16_lossy(&title[..len as usize]) == APP_NAME {
                    search.found = Some(hwnd);
                    return BOOL(0);
                }
            }
            BOOL(1)
        }
    }
    let mut search = Search {
        pid: std::process::id(),
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(&mut search as *mut Search as isize));
    }
    search.found
}

fn set_window_visible(visible: bool) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    };
    if let Some(hwnd) = find_app_window() {
        unsafe {
            if visible {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            } else {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

static WINDOW_VISIBLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static QUIT_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// UI context, so the tray thread can wake the (possibly hidden) window when Quit is chosen.
static UI_CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();
/// Ensures the clean-exit sequence runs only once.
static EXIT_STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static TRAY_NEXT_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TRAY_MIX_TOGGLE_REQUESTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn start_window_control(
    show_event: isize,
    tray_show: tray_icon::menu::MenuId,
    tray_next: tray_icon::menu::MenuId,
    tray_mix: tray_icon::menu::MenuId,
    tray_reconnect: tray_icon::menu::MenuId,
    tray_quit: tray_icon::menu::MenuId,
    usb: Arc<usb::UsbShared>,
    output: Arc<OutputShared>,
) {
    std::thread::Builder::new()
        .name("window-control".into())
        .spawn(move || loop {
            if QUIT_REQUESTED.load(Ordering::SeqCst) {
                break;
            }
            let mut show = false;
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == tray_show {
                    show = true;
                } else if event.id == tray_next {
                    output.mix_skip.fetch_add(1, Ordering::SeqCst);
                    TRAY_NEXT_REQUESTED.store(true, Ordering::SeqCst);
                } else if event.id == tray_mix {
                    TRAY_MIX_TOGGLE_REQUESTED.store(true, Ordering::SeqCst);
                } else if event.id == tray_reconnect {
                    log_line("Tray: Reconnect USB requested");
                    usb.request_manual_recover();
                } else if event.id == tray_quit {
                    QUIT_REQUESTED.store(true, Ordering::SeqCst);
                    // Wake the UI even if the window is hidden/minimized so update() runs the clean exit.
                    if let Some(ctx) = UI_CTX.get() {
                        ctx.request_repaint();
                    }
                    // Last-resort watchdog: if the UI thread never processes the quit, still exit.
                    std::thread::spawn(|| {
                        std::thread::sleep(Duration::from_millis(1500));
                        std::process::exit(0);
                    });
                    if let Some(hwnd) = find_app_window() {
                        unsafe {
                            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                                Some(hwnd),
                                windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                                windows::Win32::Foundation::WPARAM(0),
                                windows::Win32::Foundation::LPARAM(0),
                            );
                        }
                    }
                }
            }
            while let Ok(event) = tray_icon::TrayIconEvent::receiver().try_recv() {
                if matches!(
                    event,
                    tray_icon::TrayIconEvent::DoubleClick { .. }
                        | tray_icon::TrayIconEvent::Click {
                            button: tray_icon::MouseButton::Left,
                            button_state: tray_icon::MouseButtonState::Up,
                            ..
                        }
                ) {
                    show = true;
                }
            }
            if show_event != 0 {
                unsafe {
                    let handle = windows::Win32::Foundation::HANDLE(show_event as *mut _);
                    if windows::Win32::System::Threading::WaitForSingleObject(handle, 0)
                        == windows::Win32::Foundation::WAIT_OBJECT_0
                    {
                        show = true;
                    }
                }
            }
            if show {
                WINDOW_VISIBLE.store(true, Ordering::SeqCst);
                set_window_visible(true);
                // The UI thread owns the real viewport visibility. Wake it so the
                // first shown frame is painted instead of leaving a black window.
                if let Some(ctx) = UI_CTX.get() {
                    ctx.request_repaint();
                }
            }
            std::thread::sleep(Duration::from_millis(150));
        })
        .expect("window control thread");
}

#[derive(Clone, Copy, Debug)]
enum CanvasDrag {
    MoveCluster { id: u32, offset_x: f32, offset_y: f32 },
    ResizeCluster { id: u32, corner: u8, start_mx: f32, start_my: f32, orig_x: f32, orig_y: f32, orig_w: f32, orig_h: f32 },
    RotateCluster { id: u32, cx: f32, cy: f32 },
    MoveItem { cluster_id: u32, item_id: u32, offset_x: f32, offset_y: f32 },
    ScaleItem { cluster_id: u32, item_id: u32, start_dist: f32, orig_scale: f32, cx: f32, cy: f32 },
    RotateItem { cluster_id: u32, item_id: u32, cx: f32, cy: f32 },
}

fn rot_pt(x: f32, y: f32, cx: f32, cy: f32, deg: f32) -> (f32, f32) {
    let rad = deg.to_radians();
    let (s, c) = rad.sin_cos();
    let dx = x - cx;
    let dy = y - cy;
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

/// Shared Cluster rotate-handle geometry (canvas 480x480 coordinates), used for BOTH drawing
/// and hit-testing. Returns (stem anchor on the cluster edge, handle center).
/// If the top stem handle would land outside [14..=466], it flips to the bottom stem; if that is
/// still outside, the handle is clamped inside [14..=466] on both axes.
fn cluster_rotate_handle_canvas(cl: &config::Cluster) -> ((f32, f32), (f32, f32)) {
    let ccx = cl.x + cl.w * 0.5;
    let ccy = cl.y + cl.h * 0.5;
    let inside = |p: (f32, f32)| (14.0..=466.0).contains(&p.0) && (14.0..=466.0).contains(&p.1);
    let mut anchor = rot_pt(ccx, cl.y, ccx, ccy, cl.rotation);
    let mut handle = rot_pt(ccx, cl.y - 22.0, ccx, ccy, cl.rotation);
    if !inside(handle) {
        let bottom_anchor = rot_pt(ccx, cl.y + cl.h, ccx, ccy, cl.rotation);
        let bottom_handle = rot_pt(ccx, cl.y + cl.h + 20.0, ccx, ccy, cl.rotation);
        anchor = bottom_anchor;
        handle = bottom_handle;
        if !inside(handle) {
            handle = (handle.0.clamp(14.0, 466.0), handle.1.clamp(14.0, 466.0));
        }
    }
    (anchor, handle)
}

fn unrot_pt(x: f32, y: f32, cx: f32, cy: f32, deg: f32) -> (f32, f32) {
    rot_pt(x, y, cx, cy, -deg)
}

struct App {
    config: Config,
    saved_json: String,
    renderer: Renderer,
    sensors: sensors::SharedSensors,
    usb: Arc<usb::UsbShared>,
    started: Instant,
    mix_started: Instant,
    mix_position: usize,
    displayed_id: u64,
    selected_target: Option<DragTarget>,
    drag: Option<(DragTarget, egui::Vec2)>,
    hits: Vec<HitBox>,
    preview: Option<egui::TextureHandle>,
    preview_key: String,
    last_render: Instant,
    last_sent_key: String,
    tray: Option<TrayIcon>,
    tray_status_item: MenuItem,
    tray_mix_item: CheckMenuItem,
    last_tray_connected: Option<bool>,
    tray_show: tray_icon::menu::MenuId,
    tray_quit: tray_icon::menu::MenuId,
    visible: bool,
    /// eframe shows the window after the first painted frame. Tray startup must
    /// hide that empty frame again, or Windows logon leaves a black window.
    tray_boot_hide: bool,
    tray_boot_frames: u8,
    quitting: bool,
    show_event: isize,
    notice: String,
    rename_buffer: String,
    confirm_disable_task: bool,
    task_state: String,
    startup_message: String,
    last_config_check: Instant,
    ctx: egui::Context,
    output: Arc<OutputShared>,
    preview_generation: u64,
    mix_remaining: f32,
    renderer_background_errors: std::collections::HashMap<u64, String>,
    font_choices: Vec<(String, String)>,
    fps_window_open: bool,
    fps_pick_mode: bool,
    fps_app_choices: Vec<(String, String)>,
    fps_filter: String,
    studio_tab: u8,
    style_group: StyleGroup,
    style_thumbs: std::collections::HashMap<WidgetStyle, egui::TextureHandle>,
    screen_thumbs: std::collections::HashMap<u64, (String, egui::TextureHandle)>,
    custom_thumbs: std::collections::HashMap<u64, (String, egui::TextureHandle)>,
    icon_thumbs: std::collections::HashMap<MetricIcon, egui::TextureHandle>,
    selected_cluster_id: Option<u32>,
    selected_item_id: Option<u32>,
    canvas_drag: Option<CanvasDrag>,
    /// Last cluster whose settings box was auto-scrolled to the top in the right Edit panel.
    last_scrolled_cluster_id: Option<u32>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, start_hidden: bool, show_event: isize, qa_preview: bool, initial_tab: u8) -> Self {
        install_ui_font(&cc.egui_ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(10, 12, 16);
        visuals.window_fill = egui::Color32::from_rgb(16, 19, 26);
        visuals.extreme_bg_color = egui::Color32::from_rgb(14, 18, 27);
        visuals.selection.bg_fill = egui::Color32::from_rgb(14, 116, 144);
        visuals.selection.stroke = egui::Stroke::new(1.5, egui::Color32::from_rgb(56, 189, 248));
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20));
        cc.egui_ctx.set_visuals(visuals);
        let (mut config, notice) = config::load();
        config.startup = system::startup_enabled();
        if !qa_preview {
            let _ = config::save(&config);
        }
        let sensors = sensors::start();
        let startup_delay = if start_hidden { 10 } else { 0 };
        let usb = usb::UsbShared::new_with_startup_delay(config.brightness, config.angle, startup_delay);
        usb.set_gif_fps(10);
        if !qa_preview {
            usb::start(usb.clone());
            system::start_event_monitor();
            log_line("CoreLCD started");
            if let Some(msg) = system::refresh_startup_copy() {
                log_line(&msg);
            }
        }

        enable_dark_menus();
        let menu = Menu::new();
        let tray_status_item = MenuItem::new(
            "CoreLCD · Disconnected",
            false,
            None,
        );
        let show = MenuItem::new("Open CoreLCD", true, None);
        let next_screen = MenuItem::new("Next Screen", true, None);
        let tray_mix_item = CheckMenuItem::new(
            "Auto-Cycle (Mix)",
            true,
            config.mix_enabled,
            None,
        );
        let reconnect = MenuItem::new("Reconnect USB", true, None);
        let quit = MenuItem::new("Quit", true, None);
        let _ = menu.append(&tray_status_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&show);
        let _ = menu.append(&next_screen);
        let _ = menu.append(&tray_mix_item);
        let _ = menu.append(&reconnect);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit);
        let tray = if qa_preview {
            None
        } else {
            TrayIconBuilder::new()
                .with_tooltip("CoreLCD — 4-inch USB LCD")
                .with_menu(Box::new(menu))
                .with_icon({
                    let (rgba, w, h) = tray_icon_rgba();
                    Icon::from_rgba(rgba, w, h).expect("tray icon")
                })
                .build()
                .ok()
        };

        let output = Arc::new(OutputShared {
            config: std::sync::Mutex::new(config.clone()),
            view: std::sync::Mutex::new(OutputView {
                displayed_id: config.selected_id,
                ..Default::default()
            }),
            visible: std::sync::atomic::AtomicBool::new(!start_hidden),
            stop: std::sync::atomic::AtomicBool::new(false),
            mix_skip: std::sync::atomic::AtomicU64::new(0),
        });
        start_output_worker(output.clone(), sensors.clone(), usb.clone());
        WINDOW_VISIBLE.store(!start_hidden, Ordering::SeqCst);
        if !qa_preview {
            start_window_control(
                show_event,
                show.id().clone(),
                next_screen.id().clone(),
                tray_mix_item.id().clone(),
                reconnect.id().clone(),
                quit.id().clone(),
                usb.clone(),
                output.clone(),
            );
        }

        let selected_id = config.selected_id;
        let fps_pick_mode = !config.fps_apps.is_empty();
        let rename_buffer = config.screens[config.selected_index()].name.clone();
        let saved_json = serde_json::to_string(&config).unwrap_or_default();
        let ctx = cc.egui_ctx.clone();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_millis(250));
                wake.request_repaint();
            }
        });

        Self {
            config,
            saved_json,
            renderer: Renderer::new(),
            sensors,
            usb,
            started: Instant::now(),
            mix_started: Instant::now(),
            mix_position: 0,
            displayed_id: selected_id,
            selected_target: None,
            drag: None,
            hits: Vec::new(),
            preview: None,
            preview_key: String::new(),
            last_render: Instant::now() - Duration::from_secs(5),
            last_sent_key: String::new(),
            tray,
            tray_status_item,
            tray_mix_item,
            last_tray_connected: None,
            tray_show: show.id().clone(),
            tray_quit: quit.id().clone(),
            visible: !start_hidden,
            tray_boot_hide: start_hidden,
            tray_boot_frames: 0,
            quitting: false,
            show_event,
            notice: notice.unwrap_or_default(),
            rename_buffer,
            confirm_disable_task: false,
            task_state: system::zmatrices_task_state(),
            startup_message: String::new(),
            last_config_check: Instant::now(),
            ctx,
            output,
            preview_generation: 0,
            mix_remaining: 0.0,
            renderer_background_errors: std::collections::HashMap::new(),
            font_choices: render::available_fonts(),
            fps_window_open: false,
            fps_pick_mode,
            fps_app_choices: fps::windowed_applications(),
            fps_filter: String::new(),
            studio_tab: initial_tab,
            style_group: StyleGroup::All,
            style_thumbs: std::collections::HashMap::new(),
            screen_thumbs: std::collections::HashMap::new(),
            custom_thumbs: std::collections::HashMap::new(),
            icon_thumbs: std::collections::HashMap::new(),
            selected_cluster_id: None,
            selected_item_id: None,
            canvas_drag: None,
            last_scrolled_cluster_id: None,
        }
    }

    fn mix_ids(&self) -> Vec<u64> {
        self.config
            .screens
            .iter()
            .filter(|s| s.include_in_mix)
            .map(|s| s.id)
            .collect()
    }

    fn update_mix(&mut self) {
        if !self.config.mix_enabled {
            self.displayed_id = self.config.selected_id;
            return;
        }
        let ids = self.mix_ids();
        if ids.is_empty() {
            self.displayed_id = self.config.selected_id;
            return;
        }
        if ids.len() == 1 {
            self.displayed_id = ids[0];
            self.mix_position = 0;
            return;
        }
        if !ids.contains(&self.displayed_id) {
            self.mix_position = 0;
            self.displayed_id = ids[0];
            self.mix_started = Instant::now();
            return;
        }
        if self.mix_position >= ids.len() || ids[self.mix_position] != self.displayed_id {
            self.mix_position = ids.iter().position(|id| *id == self.displayed_id).unwrap_or(0);
        }
        if self.mix_started.elapsed() >= Duration::from_secs(self.config.mix_interval_secs.clamp(5, 3600) as u64) {
            self.mix_started = Instant::now();
            self.mix_position = (self.mix_position + 1) % ids.len();
            self.displayed_id = ids[self.mix_position];
        }
    }

    fn displayed_index(&self) -> usize {
        self.config
            .screens
            .iter()
            .position(|s| s.id == self.displayed_id)
            .unwrap_or_else(|| self.config.selected_index())
    }

    /// Clean exit: save config, stop workers, drop tray icon, kill LhmReader.exe,
    /// close the viewport, and guarantee process exit within ~300 ms via a watchdog.
    fn begin_clean_exit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        if EXIT_STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        let _ = config::save(&self.config);
        self.usb.stop.store(true, Ordering::SeqCst);
        self.output.stop.store(true, Ordering::SeqCst);
        self.tray.take();
        sensors::shutdown_lhm();
        log_line("CoreLCD exited");
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            std::process::exit(0);
        });
    }

    fn save_if_changed(&mut self) {
        if self.last_config_check.elapsed() < Duration::from_millis(700) {
            return;
        }
        self.last_config_check = Instant::now();
        let json = serde_json::to_string(&self.config).unwrap_or_default();
        if json != self.saved_json {
            match config::save(&self.config) {
                Ok(()) => self.saved_json = json,
                Err(err) => self.notice = format!("{}: {err}", "Failed to save config"),
            }
        }
    }

    fn handle_tray(&mut self) {
        let want_visible = WINDOW_VISIBLE.load(Ordering::SeqCst);
        if want_visible && !self.visible {
            self.show_window(&self.ctx.clone());
        } else if !want_visible && self.visible {
            self.hide_window(&self.ctx.clone());
        } else {
            self.visible = want_visible;
        }
        if QUIT_REQUESTED.load(Ordering::SeqCst) {
            self.quitting = true;
        }
        let connected = self.usb.status.lock().map(|s| s.connected).unwrap_or(false);
        if self.last_tray_connected != Some(connected) {
            self.last_tray_connected = Some(connected);
            self.tray_status_item.set_text(if connected {
                "CoreLCD · Connected"
            } else {
                "CoreLCD · Disconnected"
            });
        }
        if TRAY_MIX_TOGGLE_REQUESTED.swap(false, Ordering::SeqCst) {
            self.config.mix_enabled = !self.config.mix_enabled;
            self.mix_started = Instant::now();
            self.mix_position = 0;
            if self.config.mix_enabled {
                if let Some(&first) = self.mix_ids().first() {
                    self.displayed_id = first;
                }
            }
        }
        if TRAY_NEXT_REQUESTED.swap(false, Ordering::SeqCst) {
            if !self.config.mix_enabled && self.config.screens.len() > 1 {
                let next_idx = (self.config.selected_index() + 1) % self.config.screens.len();
                let next_id = self.config.screens[next_idx].id;
                self.config.selected_id = next_id;
                self.displayed_id = next_id;
                self.rename_buffer = self.config.screens[next_idx].name.clone();
            }
        }
        self.tray_mix_item.set_checked(self.config.mix_enabled);
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.visible = true;
        WINDOW_VISIBLE.store(true, Ordering::SeqCst);
        self.output.visible.store(true, Ordering::SeqCst);
        // Win32 ShowWindow alone leaves eframe convinced the viewport is hidden,
        // so the opened window stays an unpainted black rectangle.
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        set_window_visible(true);
        ctx.request_repaint();
    }

    fn hide_window(&mut self, ctx: &egui::Context) {
        self.visible = false;
        WINDOW_VISIBLE.store(false, Ordering::SeqCst);
        self.output.visible.store(false, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        set_window_visible(false);
    }

    fn publish_config(&self) {
        if let Ok(mut shared) = self.output.config.lock() {
            *shared = self.config.clone();
        }
        self.output
            .visible
            .store(self.visible, Ordering::SeqCst);
    }

    fn render_output(&mut self) {
        self.publish_config();
        let Ok(view) = self.output.view.lock() else {
            return;
        };
        self.displayed_id = view.displayed_id;
        self.hits = view.hits.clone();
        self.mix_remaining = view.mix_remaining;
        self.renderer_background_errors = view.background_errors.clone();
        if !view.notice.is_empty() {
            self.notice = view.notice.clone();
        }
        if self.visible && view.generation != self.preview_generation {
            if let Some(rgba) = &view.preview {
                let image = egui::ColorImage::from_rgba_unmultiplied([480, 480], rgba);
                match &mut self.preview {
                    Some(texture) => texture.set(image, egui::TextureOptions::NEAREST),
                    None => {
                        self.preview = Some(self.ctx.load_texture(
                            "preview",
                            image,
                            egui::TextureOptions::NEAREST,
                        ));
                    }
                }
            }
            self.preview_generation = view.generation;
        }
    }

    fn screen_list(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        let ctx = ui.ctx().clone();
        let screen_ids: Vec<u64> = self.config.screens.iter().map(|s| s.id).collect();
        let mut refreshed = 0usize;
        for &sid in &screen_ids {
            if self.ensure_screen_thumb(&ctx, sid) {
                refreshed += 1;
                if refreshed >= 2 {
                    ctx.request_repaint();
                    break;
                }
            }
        }
        // Drop thumbs for deleted screens
        self.screen_thumbs.retain(|id, _| screen_ids.contains(id));

        let mut select = None;
        let mut action: Option<(&str, usize)> = None;
        let count = self.config.screens.len();
        let avail = ui.available_width().max(300.0);
        let gap = 10.0;
        let col_w = ((avail - gap - 4.0) * 0.5).floor().max(136.0);
        let inner_w = (col_w - 16.0).max(110.0);

        for row in screen_ids.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &sid in row {
                    let Some(screen) = self.config.screens.iter().find(|s| s.id == sid) else {
                        continue;
                    };
                    let selected = screen.id == self.config.selected_id;
                    let active = self.config.mix_enabled && screen.id == self.displayed_id;
                    let kind = if screen.kind == ScreenKind::Clock {
                        "Clock"
                    } else {
                        screen.widget_style.label()
                    };
                    let stroke = if selected {
                        egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(56, 189, 248))
                    } else {
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 24))
                    };
                    let bg = if selected {
                        egui::Color32::from_rgb(18, 34, 48)
                    } else {
                        egui::Color32::from_rgb(20, 25, 35)
                    };
                    let frame_resp = egui::Frame::NONE
                        .fill(bg)
                        .stroke(stroke)
                        .corner_radius(10.0)
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_width(inner_w);
                            ui.vertical(|ui| {
                                if let Some((_, tex)) = self.screen_thumbs.get(&sid) {
                                    let img = egui::Image::new((tex.id(), egui::vec2(inner_w, inner_w)))
                                        .corner_radius(7.0);
                                    ui.add(img);
                                } else {
                                    let (rect, _) = ui.allocate_exact_size(egui::vec2(inner_w, inner_w), egui::Sense::hover());
                                    ui.painter().rect_filled(rect, 7.0, egui::Color32::from_rgb(15, 23, 42));
                                }
                                ui.add_space(5.0);
                                let title = if active {
                                    format!("▶ {}", screen.name)
                                } else {
                                    screen.name.clone()
                                };
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(title)
                                            .strong()
                                            .size(12.5)
                                            .color(if selected {
                                                egui::Color32::from_rgb(56, 189, 248)
                                            } else {
                                                egui::Color32::WHITE
                                            }),
                                    )
                                    .truncate(),
                                );
                                let _ = kind;
                            });
                        });
                    if frame_resp.response.interact(egui::Sense::click()).clicked() {
                        select = Some(sid);
                    }
                }
            });
            ui.add_space(8.0);
        }
        if let Some(id) = select {
            self.config.selected_id = id;
            if !self.config.mix_enabled {
                self.displayed_id = id;
            }
            self.rename_buffer = self.config.screens[self.config.selected_index()].name.clone();
            self.selected_target = None;
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Add Clock").clicked() {
                let id = self.config.allocate_id();
                let mut screen = Screen::clock(id);
                screen.name = format!("{} {}", "Clock", self.config.screens.len() + 1);
                self.config.screens.push(screen);
                self.config.selected_id = id;
                self.rename_buffer = self.config.screens[self.config.selected_index()].name.clone();
            }
            if ui.button("Add Stats Screen").clicked() {
                let id = self.config.allocate_id();
                let mut screen = Screen::stats(id);
                screen.name = format!("{} {}", "PC Stats", self.config.screens.len() + 1);
                self.config.screens.push(screen);
                self.config.selected_id = id;
                self.rename_buffer = self.config.screens[self.config.selected_index()].name.clone();
            }
        });
        let index = self.config.selected_index();
        ui.horizontal(|ui| {
            if ui.button("Duplicate").clicked() {
                action = Some(("copy", index));
            }
            if ui
                .add_enabled(index > 0, egui::Button::new("Up"))
                .clicked()
            {
                action = Some(("up", index));
            }
            if ui
                .add_enabled(index + 1 < count, egui::Button::new("Down"))
                .clicked()
            {
                action = Some(("down", index));
            }
            if ui
                .add_enabled(count > 1, egui::Button::new("Delete"))
                .clicked()
            {
                action = Some(("delete", index));
            }
        });
        if count <= 1 {
            ui.small("Cannot delete the last screen.");
        }
        if let Some((kind, index)) = action {
            match kind {
                "copy" => {
                    let id = self.config.allocate_id();
                    let mut copy = self.config.screens[index].clone();
                    copy.id = id;
                    copy.name = format!("{} ({})", copy.name, "copy");
                    self.config.screens.insert(index + 1, copy);
                    self.config.selected_id = id;
                }
                "up" => self.config.screens.swap(index, index - 1),
                "down" => self.config.screens.swap(index, index + 1),
                "delete" if self.config.screens.len() > 1 => {
                    self.config.screens.remove(index);
                    self.config.selected_id = self.config.screens[index.min(self.config.screens.len() - 1)].id;
                }
                _ => {}
            }
            self.rename_buffer = self.config.screens[self.config.selected_index()].name.clone();
        }

        ui.add_space(6.0);
        ui.label("Screen Name");
        if ui.text_edit_singleline(&mut self.rename_buffer).changed() {
            let index = self.config.selected_index();
            self.config.screens[index].name = self.rename_buffer.clone();
        }

        ui.separator();
        ui.heading("Mix Mode");
        let before = self.config.mix_enabled;
        ui.checkbox(&mut self.config.mix_enabled, "Enable Mix Mode");
        if before != self.config.mix_enabled {
            self.mix_started = Instant::now();
            self.mix_position = 0;
            if self.config.mix_enabled {
                if let Some(first) = self.mix_ids().first() {
                    self.displayed_id = *first;
                }
            }
        }
        ui.small("Automatically cycles through checked screens at the configured interval.");
        ui.label("Included Screens:");
        for screen in &mut self.config.screens {
            ui.checkbox(&mut screen.include_in_mix, &screen.name);
        }
        if self.config.mix_enabled {
            let ids = self.mix_ids();
            if ids.len() <= 1 {
                ui.small("Only one screen is included; keeping it active.");
            } else {
                ui.small(format!(
                    "{} {:.0}s", "Switching in",
                    self.mix_remaining.ceil()
                ));
            }
        }
    }

    fn ensure_icon_thumb(&mut self, ctx: &egui::Context, icon: MetricIcon) -> egui::TextureId {
        if let Some(tex) = self.icon_thumbs.get(&icon) {
            return tex.id();
        }
        let rgba = widgets::render_icon_rgba(icon, 28, [226, 232, 240]);
        let img = egui::ColorImage::from_rgba_unmultiplied([28, 28], &rgba);
        let tex = ctx.load_texture(format!("icon_{icon:?}"), img, egui::TextureOptions::LINEAR);
        let id = tex.id();
        self.icon_thumbs.insert(icon, tex);
        id
    }

    fn ensure_custom_thumb(&mut self, ctx: &egui::Context, preset_id: u64) -> bool {
        let Some(preset) = self.config.custom_presets.iter().find(|p| p.id == preset_id).cloned() else {
            return false;
        };
        let key = serde_json::to_string(&preset.screen).unwrap_or_default();
        if self.custom_thumbs.get(&preset_id).is_some_and(|(k, _)| *k == key) {
            return false;
        }
        let snapshot = self.sensors.lock().map(|s| s.clone()).unwrap_or_default();
        let (pixmap, _) = self.renderer.render(&preset.screen, &snapshot, self.config.fahrenheit, self.started);
        let rgba: Vec<u8> = pixmap
            .pixels()
            .iter()
            .flat_map(|p| [p.red(), p.green(), p.blue(), 255])
            .collect();
        let img = egui::ColorImage::from_rgba_unmultiplied([480, 480], &rgba);
        let tex = ctx.load_texture(format!("custom_preset_{preset_id}"), img, egui::TextureOptions::LINEAR);
        self.custom_thumbs.insert(preset_id, (key, tex));
        true
    }

    fn preview_panel(&mut self, ui: &mut egui::Ui) {
        let available = ui.available_size();
        let bezel_pad = 10.0_f32;
        let side = (available.x - 40.0).min(available.y - 96.0).clamp(260.0, 480.0).round();
        let bezel_total = side + bezel_pad * 2.0;
        let top_pad = ((available.y - (bezel_total + 56.0)) * 0.5).max(8.0);
        let sel = self.config.selected_index();
        let editable = self.displayed_id == self.config.selected_id && self.studio_tab == 0;

        // Keyboard Delete removes selected inner widget OR selected cluster when not typing in a text box
        if editable && !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Delete)) {
            if let Some(screen) = self.config.screens.get_mut(sel) {
                if let (Some(cid), Some(iid)) = (self.selected_cluster_id, self.selected_item_id) {
                    screen.remove_item_from_cluster(cid, iid);
                    self.selected_item_id = None;
                } else if let Some(cid) = self.selected_cluster_id {
                    screen.remove_cluster(cid);
                    self.selected_cluster_id = None;
                }
            }
        }

        ui.vertical_centered(|ui| {
            ui.add_space(top_pad);
            let (bezel_rect, _) = ui.allocate_exact_size(egui::vec2(bezel_total, bezel_total), egui::Sense::hover());
            ui.painter().rect_filled(bezel_rect, 18.0, egui::Color32::from_rgb(5, 7, 11));
            ui.painter().rect_stroke(
                bezel_rect,
                18.0,
                egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 26)),
                egui::StrokeKind::Inside,
            );

            let rect = bezel_rect.shrink(bezel_pad);
            // Hit-test the whole bezel so handles that stick out of the 480x480 LCD (rotate handle,
            // floating X badge near edges) stay clickable/draggable. Coordinates stay mapped to rect.
            let response = ui.interact(bezel_rect, ui.id().with("lcd_preview_canvas"), egui::Sense::click_and_drag());
            if let Some(texture) = &self.preview {
                ui.painter().image(
                    texture.id(),
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }

            // Hardware rotation only rotates the physical LCD; preview always stays upright at 0°!
            let scale = side / 480.0;
            let to_screen = |x: f32, y: f32| -> egui::Pos2 {
                egui::pos2(rect.min.x + x * scale, rect.min.y + y * scale)
            };
            let from_screen = |pos: egui::Pos2| -> (f32, f32) {
                ((pos.x - rect.min.x) / scale, (pos.y - rect.min.y) / scale)
            };

            if editable
                && (response.clicked() || response.drag_started())
                && self.config.screens.get(sel).is_some_and(|s| s.clusters.is_empty())
            {
                if let Some(screen) = self.config.screens.get_mut(sel) {
                    screen.ensure_editable_clusters();
                    let hit = response.interact_pointer_pos().map(&from_screen);
                    let mut pick = None;
                    if let Some((mx, my)) = hit {
                        for cl in screen.clusters.iter().rev() {
                            let ccx = cl.x + cl.w * 0.5;
                            let ccy = cl.y + cl.h * 0.5;
                            let (lx, ly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                            if lx >= cl.x && lx <= cl.x + cl.w && ly >= cl.y && ly <= cl.y + cl.h {
                                pick = Some(cl.id);
                                break;
                            }
                        }
                    }
                    self.selected_cluster_id = pick.or_else(|| screen.clusters.first().map(|c| c.id));
                    self.selected_item_id = None;
                }
            }

            let has_clusters = self.config.screens.get(sel).is_some_and(|s| !s.clusters.is_empty());

            if editable && has_clusters {
                // Validate selection IDs still exist
                if let Some(screen) = self.config.screens.get(sel) {
                    if let Some(cid) = self.selected_cluster_id {
                        if let Some(cl) = screen.clusters.iter().find(|c| c.id == cid) {
                            if let Some(iid) = self.selected_item_id {
                                if !cl.items.iter().any(|it| it.id == iid) {
                                    self.selected_item_id = None;
                                }
                            }
                        } else {
                            self.selected_cluster_id = None;
                            self.selected_item_id = None;
                        }
                    }
                }

                // Compute floating 22x22 X badge rect & handle positions for selected Cluster / Item
                let mut delete_badge_center: Option<egui::Pos2> = None;
                let mut delete_is_item = false;

                if let Some(screen) = self.config.screens.get(sel) {
                    if let Some(cid) = self.selected_cluster_id {
                        if let Some(cl) = screen.clusters.iter().find(|c| c.id == cid) {
                            // Clip overlay boxes/handles to the 480x480 LCD so nothing overflows it.
                            let canvas_painter = ui.painter().with_clip_rect(rect);
                            let ccx = cl.x + cl.w * 0.5;
                            let ccy = cl.y + cl.h * 0.5;
                            let c_corners = [
                                rot_pt(cl.x, cl.y, ccx, ccy, cl.rotation),
                                rot_pt(cl.x + cl.w, cl.y, ccx, ccy, cl.rotation),
                                rot_pt(cl.x + cl.w, cl.y + cl.h, ccx, ccy, cl.rotation),
                                rot_pt(cl.x, cl.y + cl.h, ccx, ccy, cl.rotation),
                            ];
                            let sc_corners: Vec<egui::Pos2> = c_corners.iter().map(|&(x, y)| to_screen(x, y)).collect();
                            let sky = egui::Color32::from_rgb(56, 189, 248);
                            canvas_painter.add(egui::Shape::closed_line(sc_corners.clone(), egui::Stroke::new(2.0, sky)));

                            // 4 corner resize handles
                            for &p in &sc_corners {
                                canvas_painter.circle_filled(p, 5.0, egui::Color32::from_rgb(10, 14, 22));
                                canvas_painter.circle_stroke(p, 5.0, egui::Stroke::new(2.0, sky));
                            }

                            // Rotation stem & handle (shared helper keeps it inside the LCD)
                            let (top_mid, rot_h) = cluster_rotate_handle_canvas(cl);
                            let p_top = to_screen(top_mid.0, top_mid.1);
                            let p_rot = to_screen(rot_h.0, rot_h.1);
                            canvas_painter.line_segment([p_top, p_rot], egui::Stroke::new(1.5, sky));
                            canvas_painter.circle_filled(p_rot, 5.5, egui::Color32::from_rgb(10, 14, 22));
                            canvas_painter.circle_stroke(p_rot, 5.5, egui::Stroke::new(2.0, sky));

                            if matches!(self.canvas_drag, Some(CanvasDrag::RotateCluster { id, .. }) if id == cid) {
                                canvas_painter.text(
                                    p_rot + egui::vec2(12.0, -6.0),
                                    egui::Align2::LEFT_CENTER,
                                    format!("↻ {:.0}°", cl.rotation),
                                    egui::FontId::proportional(11.5),
                                    sky,
                                );
                            }

                            // Floating 22x22 X badge outside top-right corner of Cluster (unless an inner item is selected)
                            if self.selected_item_id.is_none() {
                                let badge_c = rot_pt(cl.x + cl.w + 10.0, cl.y - 10.0, ccx, ccy, cl.rotation);
                                delete_badge_center = Some(to_screen(badge_c.0, badge_c.1));
                                delete_is_item = false;
                            }

                            // If an inner widget is selected, draw emerald #34D399 box + scale + rotate + X badge
                            if let Some(iid) = self.selected_item_id {
                                let eff_rects = cl.item_rects();
                                if let (Some(it), Some(&(_, irx, iry, iw, ih))) = (
                                    cl.items.iter().find(|x| x.id == iid),
                                    eff_rects.iter().find(|r| r.0 == iid),
                                ) {
                                    let icx_local = irx + iw * 0.5;
                                    let icy_local = iry + ih * 0.5;
                                    let item_to_canvas = |lx: f32, ly: f32| -> (f32, f32) {
                                        let (rx, ry) = rot_pt(lx, ly, icx_local, icy_local, it.rotation);
                                        rot_pt(cl.x + rx, cl.y + ry, ccx, ccy, cl.rotation)
                                    };
                                    let i_corners = [
                                        item_to_canvas(irx, iry),
                                        item_to_canvas(irx + iw, iry),
                                        item_to_canvas(irx + iw, iry + ih),
                                        item_to_canvas(irx, iry + ih),
                                    ];
                                    let si_corners: Vec<egui::Pos2> = i_corners.iter().map(|&(x, y)| to_screen(x, y)).collect();
                                    let em = egui::Color32::from_rgb(52, 211, 153);
                                    canvas_painter.add(egui::Shape::closed_line(si_corners.clone(), egui::Stroke::new(2.0, em)));

                                    // Bottom-right corner Scale handle
                                    let p_sc = si_corners[2];
                                    canvas_painter.circle_filled(p_sc, 5.0, egui::Color32::from_rgb(10, 14, 22));
                                    canvas_painter.circle_stroke(p_sc, 5.0, egui::Stroke::new(2.0, em));

                                    // Top circular Rotate stem handle
                                    let it_top = item_to_canvas(icx_local, it.rel_y);
                                    let it_rot = item_to_canvas(icx_local, it.rel_y - 18.0);
                                    let p_it_top = to_screen(it_top.0, it_top.1);
                                    let p_it_rot = to_screen(it_rot.0, it_rot.1);
                                    canvas_painter.line_segment([p_it_top, p_it_rot], egui::Stroke::new(1.5, em));
                                    canvas_painter.circle_filled(p_it_rot, 5.0, egui::Color32::from_rgb(10, 14, 22));
                                    canvas_painter.circle_stroke(p_it_rot, 5.0, egui::Stroke::new(2.0, em));

                                    if matches!(self.canvas_drag, Some(CanvasDrag::RotateItem { item_id, .. }) if item_id == iid) {
                                        canvas_painter.text(
                                            p_it_rot + egui::vec2(10.0, -6.0),
                                            egui::Align2::LEFT_CENTER,
                                            format!("↻ {:.0}°", it.rotation),
                                            egui::FontId::proportional(11.5),
                                            em,
                                        );
                                    }

                                    let badge_c = item_to_canvas(it.rel_x + iw + 10.0, it.rel_y - 10.0);
                                    delete_badge_center = Some(to_screen(badge_c.0, badge_c.1));
                                    delete_is_item = true;
                                }
                            }
                        }
                    }
                }

                // Render & interact with the floating 22x22 X badge (dark circle default -> #EF4444 red on hover!)
                let mut badge_clicked = false;
                // Keep the 22x22 floating X badge fully inside the 480x480 LCD (canvas [14..=466]).
                let delete_badge_center = delete_badge_center.map(|bc| {
                    let safe = rect.shrink(13.0);
                    egui::pos2(bc.x.clamp(safe.min.x, safe.max.x), bc.y.clamp(safe.min.y, safe.max.y))
                });
                if let Some(bc) = delete_badge_center {
                    let badge_rect = egui::Rect::from_center_size(bc, egui::vec2(22.0, 22.0));
                    let badge_resp = ui.interact(badge_rect, ui.id().with("floating_delete_x"), egui::Sense::click());
                    let hovered = badge_resp.hovered();
                    let fill = if hovered {
                        egui::Color32::from_rgb(239, 68, 68) // #EF4444 red on hover
                    } else {
                        egui::Color32::from_rgba_unmultiplied(17, 22, 34, 235)
                    };
                    let stroke = if hovered {
                        egui::Stroke::new(1.5, egui::Color32::from_rgb(254, 202, 202))
                    } else {
                        egui::Stroke::new(1.2, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 70))
                    };
                    ui.painter().circle_filled(bc, 11.0, fill);
                    ui.painter().circle_stroke(bc, 11.0, stroke);
                    let x_col = if hovered { egui::Color32::WHITE } else { egui::Color32::from_rgb(226, 232, 240) };
                    ui.painter().line_segment([bc + egui::vec2(-4.0, -4.0), bc + egui::vec2(4.0, 4.0)], egui::Stroke::new(1.8, x_col));
                    ui.painter().line_segment([bc + egui::vec2(4.0, -4.0), bc + egui::vec2(-4.0, 4.0)], egui::Stroke::new(1.8, x_col));
                    if badge_resp.clicked() {
                        badge_clicked = true;
                        if let Some(screen) = self.config.screens.get_mut(sel) {
                            if delete_is_item {
                                if let (Some(cid), Some(iid)) = (self.selected_cluster_id, self.selected_item_id) {
                                    screen.remove_item_from_cluster(cid, iid);
                                    self.selected_item_id = None;
                                }
                            } else if let Some(cid) = self.selected_cluster_id {
                                screen.remove_cluster(cid);
                                self.selected_cluster_id = None;
                            }
                        }
                    }
                }

                // Handle Drag Start (handles first, then selected inner item, then clusters)
                if !badge_clicked && response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let (mx, my) = from_screen(pos);
                        let mut started_drag = None;
                        if let Some(screen) = self.config.screens.get(sel) {
                            // 1. Check selected inner item handles first
                            if let (Some(cid), Some(iid)) = (self.selected_cluster_id, self.selected_item_id) {
                                if let Some(cl) = screen.clusters.iter().find(|c| c.id == cid) {
                                    let eff_rects = cl.item_rects();
                                    if let (Some(it), Some(&(_, irx, iry, iw, ih))) = (
                                        cl.items.iter().find(|x| x.id == iid),
                                        eff_rects.iter().find(|r| r.0 == iid),
                                    ) {
                                        let ccx = cl.x + cl.w * 0.5;
                                        let ccy = cl.y + cl.h * 0.5;
                                        let icx = irx + iw * 0.5;
                                        let icy = iry + ih * 0.5;
                                        let item_to_canvas = |lx: f32, ly: f32| {
                                            let (rx, ry) = rot_pt(lx, ly, icx, icy, it.rotation);
                                            rot_pt(cl.x + rx, cl.y + ry, ccx, ccy, cl.rotation)
                                        };
                                        let (scx, scy) = item_to_canvas(irx + iw, iry + ih);
                                        let (rtx, rty) = item_to_canvas(icx, iry - 18.0);
                                        let (ic_canv_x, ic_canv_y) = rot_pt(cl.x + icx, cl.y + icy, ccx, ccy, cl.rotation);
                                        if (mx - rtx).hypot(my - rty) <= 16.0 {
                                            started_drag = Some(CanvasDrag::RotateItem { cluster_id: cid, item_id: iid, cx: ic_canv_x, cy: ic_canv_y });
                                        } else if (mx - scx).hypot(my - scy) <= 16.0 {
                                            let dist = (mx - ic_canv_x).hypot(my - ic_canv_y).max(10.0);
                                            started_drag = Some(CanvasDrag::ScaleItem { cluster_id: cid, item_id: iid, start_dist: dist, orig_scale: it.scale, cx: ic_canv_x, cy: ic_canv_y });
                                        } else {
                                            // Check inside item body
                                            let (ulx, uly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                                            let (ilx, ily) = unrot_pt(ulx - cl.x, uly - cl.y, icx, icy, it.rotation);
                                            if ilx >= irx - 4.0 && ilx <= irx + iw + 4.0 && ily >= iry - 4.0 && ily <= iry + ih + 4.0 {
                                                started_drag = Some(CanvasDrag::MoveItem {
                                                    cluster_id: cid,
                                                    item_id: iid,
                                                    offset_x: (ulx - cl.x) - irx,
                                                    offset_y: (uly - cl.y) - iry,
                                                });
                                            }
                                        }
                                    }
                                }
                            }

                            // 2. Check selected Cluster handles (rotate, 4 resize corners)
                            if started_drag.is_none() {
                                if let Some(cid) = self.selected_cluster_id {
                                    if let Some(cl) = screen.clusters.iter().find(|c| c.id == cid) {
                                        let ccx = cl.x + cl.w * 0.5;
                                        let ccy = cl.y + cl.h * 0.5;
                                        let (rtx, rty) = cluster_rotate_handle_canvas(cl).1;
                                        if (mx - rtx).hypot(my - rty) <= 16.0 {
                                            started_drag = Some(CanvasDrag::RotateCluster { id: cid, cx: ccx, cy: ccy });
                                        } else {
                                            let corners = [
                                                rot_pt(cl.x, cl.y, ccx, ccy, cl.rotation),
                                                rot_pt(cl.x + cl.w, cl.y, ccx, ccy, cl.rotation),
                                                rot_pt(cl.x + cl.w, cl.y + cl.h, ccx, ccy, cl.rotation),
                                                rot_pt(cl.x, cl.y + cl.h, ccx, ccy, cl.rotation),
                                            ];
                                            for (ci, &(cxp, cyp)) in corners.iter().enumerate() {
                                                if (mx - cxp).hypot(my - cyp) <= 16.0 {
                                                    started_drag = Some(CanvasDrag::ResizeCluster {
                                                        id: cid,
                                                        corner: ci as u8,
                                                        start_mx: mx,
                                                        start_my: my,
                                                        orig_x: cl.x,
                                                        orig_y: cl.y,
                                                        orig_w: cl.w,
                                                        orig_h: cl.h,
                                                    });
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // 3. If a Cluster is selected, grabbing any inner widget drags it directly (one motion)
                            if started_drag.is_none() {
                                if let Some(cid) = self.selected_cluster_id {
                                    if let Some(cl) = screen.clusters.iter().find(|c| c.id == cid) {
                                        let ccx = cl.x + cl.w * 0.5;
                                        let ccy = cl.y + cl.h * 0.5;
                                        let (lx, ly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                                        if lx >= cl.x && lx <= cl.x + cl.w && ly >= cl.y && ly <= cl.y + cl.h {
                                            let mut hit_item = None;
                                            let eff_rects = cl.item_rects();
                                            for &(iid, irx, iry, iw, ih) in eff_rects.iter().rev() {
                                                if let Some(it) = cl.items.iter().find(|x| x.id == iid) {
                                                    let icx = irx + iw * 0.5;
                                                    let icy = iry + ih * 0.5;
                                                    let (ilx, ily) = unrot_pt(lx - cl.x, ly - cl.y, icx, icy, it.rotation);
                                                    if ilx >= irx - 4.0 && ilx <= irx + iw + 4.0 && ily >= iry - 4.0 && ily <= iry + ih + 4.0 {
                                                        hit_item = Some((iid, irx, iry));
                                                        break;
                                                    }
                                                }
                                            }
                                            if let Some((iid, rx, ry)) = hit_item {
                                                self.selected_item_id = Some(iid);
                                                started_drag = Some(CanvasDrag::MoveItem {
                                                    cluster_id: cid,
                                                    item_id: iid,
                                                    offset_x: (lx - cl.x) - rx,
                                                    offset_y: (ly - cl.y) - ry,
                                                });
                                            } else {
                                                self.selected_item_id = None;
                                                started_drag = Some(CanvasDrag::MoveCluster {
                                                    id: cid,
                                                    offset_x: mx - cl.x,
                                                    offset_y: my - cl.y,
                                                });
                                            }
                                        }
                                    }
                                }
                            }

                            // 4. Otherwise drag topmost hit cluster
                            if started_drag.is_none() {
                                for cl in screen.clusters.iter().rev() {
                                    let ccx = cl.x + cl.w * 0.5;
                                    let ccy = cl.y + cl.h * 0.5;
                                    let (lx, ly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                                    if lx >= cl.x && lx <= cl.x + cl.w && ly >= cl.y && ly <= cl.y + cl.h {
                                        self.selected_cluster_id = Some(cl.id);
                                        self.selected_item_id = None;
                                        started_drag = Some(CanvasDrag::MoveCluster {
                                            id: cl.id,
                                            offset_x: mx - cl.x,
                                            offset_y: my - cl.y,
                                        });
                                        break;
                                    }
                                }
                            }
                        }
                        self.canvas_drag = started_drag;
                    }
                }

                // Handle Active Dragging
                if response.dragged() {
                    if let (Some(drag), Some(pos)) = (self.canvas_drag, response.interact_pointer_pos()) {
                        let (mx, my) = from_screen(pos);
                        if let Some(screen) = self.config.screens.get_mut(sel) {
                            match drag {
                                CanvasDrag::MoveCluster { id, offset_x, offset_y } => {
                                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == id) {
                                        let nx = ((mx - offset_x) / 4.0).round() * 4.0;
                                        let ny = ((my - offset_y) / 4.0).round() * 4.0;
                                        cl.x = nx;
                                        cl.y = ny;
                                        cl.clamp();
                                        cl.clamp_rotated_in_480();
                                    }
                                }
                                CanvasDrag::ResizeCluster { id, corner, start_mx, start_my, orig_x, orig_y, orig_w, orig_h } => {
                                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == id) {
                                        let rad = (-cl.rotation).to_radians();
                                        let (s_a, c_a) = rad.sin_cos();
                                        let dx_raw = mx - start_mx;
                                        let dy_raw = my - start_my;
                                        let dx = dx_raw * c_a - dy_raw * s_a;
                                        let dy = dx_raw * s_a + dy_raw * c_a;
                                        match corner {
                                            0 => { cl.x = orig_x + dx; cl.y = orig_y + dy; cl.w = orig_w - dx; cl.h = orig_h - dy; }
                                            1 => { cl.y = orig_y + dy; cl.w = orig_w + dx; cl.h = orig_h - dy; }
                                            2 => { cl.w = orig_w + dx; cl.h = orig_h + dy; }
                                            _ => { cl.x = orig_x + dx; cl.w = orig_w - dx; cl.h = orig_h + dy; }
                                        }
                                        cl.clamp();
                                        cl.clamp_rotated_in_480();
                                    }
                                }
                                CanvasDrag::RotateCluster { id, cx, cy } => {
                                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == id) {
                                        let ang = (my - cy).atan2(mx - cx).to_degrees() + 90.0;
                                        cl.rotation = snap_angle(ang);
                                        cl.clamp();
                                        cl.clamp_rotated_in_480();
                                    }
                                }
                                CanvasDrag::MoveItem { cluster_id, item_id, offset_x, offset_y } => {
                                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == cluster_id) {
                                        let ccx = cl.x + cl.w * 0.5;
                                        let ccy = cl.y + cl.h * 0.5;
                                        let (ulx, uly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                                        let (cw, ch) = (cl.w, cl.h);
                                        if cl.layout != ClusterLayout::Free {
                                            cl.bake_layout_to_free();
                                        }
                                        if let Some(it) = cl.items.iter_mut().find(|x| x.id == item_id) {
                                            it.rel_x = (ulx - cl.x) - offset_x;
                                            it.rel_y = (uly - cl.y) - offset_y;
                                            it.clamp_in(cw, ch);
                                        }
                                    }
                                }
                                CanvasDrag::ScaleItem { cluster_id, item_id, start_dist, orig_scale, cx, cy } => {
                                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == cluster_id) {
                                        let (cw, ch) = (cl.w, cl.h);
                                        if let Some(it) = cl.items.iter_mut().find(|x| x.id == item_id) {
                                            let dist = (mx - cx).hypot(my - cy).max(8.0);
                                            it.scale = (orig_scale * (dist / start_dist)).clamp(0.5, 2.5);
                                            it.clamp_in(cw, ch);
                                        }
                                    }
                                }
                                CanvasDrag::RotateItem { cluster_id, item_id, cx, cy } => {
                                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == cluster_id) {
                                        let cl_rot = cl.rotation;
                                        if let Some(it) = cl.items.iter_mut().find(|x| x.id == item_id) {
                                            let ang = (my - cy).atan2(mx - cx).to_degrees() + 90.0 - cl_rot;
                                            it.rotation = snap_angle(ang);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if response.drag_stopped() {
                    self.canvas_drag = None;
                    ui.ctx().request_repaint();
                }

                // 2-Stage Click Selection: 1st click selects Cluster; click inside ALREADY-selected Cluster selects inner Widget!
                if !badge_clicked && response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let (mx, my) = from_screen(pos);
                        let mut new_cid = None;
                        let mut new_iid = None;
                        if let Some(screen) = self.config.screens.get(sel) {
                            // If a cluster is already selected, check if click hit an inner item inside it
                            if let Some(cur_cid) = self.selected_cluster_id {
                                if let Some(cl) = screen.clusters.iter().find(|c| c.id == cur_cid) {
                                    let ccx = cl.x + cl.w * 0.5;
                                    let ccy = cl.y + cl.h * 0.5;
                                    let (lx, ly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                                    if lx >= cl.x && lx <= cl.x + cl.w && ly >= cl.y && ly <= cl.y + cl.h {
                                        new_cid = Some(cur_cid);
                                        for it in cl.items.iter().rev() {
                                            let (iw, ih) = it.scaled_size();
                                            let icx = it.rel_x + iw * 0.5;
                                            let icy = it.rel_y + ih * 0.5;
                                            let (ilx, ily) = unrot_pt(lx - cl.x, ly - cl.y, icx, icy, it.rotation);
                                            if ilx >= it.rel_x - 4.0 && ilx <= it.rel_x + iw + 4.0 && ily >= it.rel_y - 4.0 && ily <= it.rel_y + ih + 4.0 {
                                                new_iid = Some(it.id);
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            // Otherwise 1st click selects topmost hit Cluster (not inner item)
                            if new_cid.is_none() {
                                for cl in screen.clusters.iter().rev() {
                                    let ccx = cl.x + cl.w * 0.5;
                                    let ccy = cl.y + cl.h * 0.5;
                                    let (lx, ly) = unrot_pt(mx, my, ccx, ccy, cl.rotation);
                                    if lx >= cl.x && lx <= cl.x + cl.w && ly >= cl.y && ly <= cl.y + cl.h {
                                        new_cid = Some(cl.id);
                                        break;
                                    }
                                }
                            }
                        }
                        self.selected_cluster_id = new_cid;
                        self.selected_item_id = new_iid;
                    }
                }
            } else if editable {
                // Standard built-in style card dragging (preview stays upright at 0°)
                if let Some(target) = self.selected_target {
                    if let Some(hit) = self.hits.iter().find(|h| h.target == target) {
                        let bounds = egui::Rect::from_min_max(
                            to_screen(hit.x, hit.y),
                            to_screen(hit.x + hit.w, hit.y + hit.h),
                        );
                        ui.painter().rect_stroke(
                            bounds.expand(3.0),
                            3.0,
                            egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(56, 189, 248)),
                            egui::StrokeKind::Outside,
                        );
                    }
                }
                if response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let (x, y) = from_screen(pos);
                        let found = self
                            .hits
                            .iter()
                            .rev()
                            .find(|h| x >= h.x - 4.0 && x <= h.x + h.w + 4.0 && y >= h.y - 4.0 && y <= h.y + h.h + 4.0)
                            .map(|h| h.target);
                        if let Some(target) = found {
                            self.selected_target = Some(target);
                            let (ox, oy) = self.target_position(target);
                            self.drag = Some((target, egui::vec2(x - ox as f32, y - oy as f32)));
                        }
                    }
                }
                if response.dragged() {
                    if let (Some((target, offset)), Some(pos)) = (self.drag, response.interact_pointer_pos()) {
                        let (x, y) = from_screen(pos);
                        self.set_target_position(target, (x - offset.x).round() as i32, (y - offset.y).round() as i32);
                    }
                }
                if response.drag_stopped() {
                    self.drag = None;
                }
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let (x, y) = from_screen(pos);
                        self.selected_target = self
                            .hits
                            .iter()
                            .rev()
                            .find(|h| x >= h.x && x <= h.x + h.w && y >= h.y && y <= h.y + h.h)
                            .map(|h| h.target);
                    }
                }
            }

            ui.add_space(14.0);
            // 4-Button Action Bar below Preview: + Add · Image / GIF · Save Custom · Reset
            let dock_w = 438.0_f32.min(available.x - 24.0).max(340.0);
            ui.allocate_ui(egui::vec2(dock_w, 42.0), |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(17, 22, 34))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20)))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let add_btn = egui::Button::new(
                                egui::RichText::new("+ Add")
                                    .size(12.5)
                                    .strong()
                                    .color(egui::Color32::from_rgb(10, 12, 16)),
                            )
                            .fill(egui::Color32::from_rgb(56, 189, 248))
                            .corner_radius(8.0)
                            .min_size(egui::vec2(78.0, 28.0));
                            if ui.add(add_btn).on_hover_text("Add a new Cluster Frame").clicked() {
                                if let Some(screen) = self.config.screens.get_mut(sel) {
                                    // Fix C: on a built-in layout (no clusters yet), first convert the
                                    // current layout into editable clusters so it is preserved, then
                                    // append the new cluster and select it.
                                    if screen.clusters.is_empty() {
                                        screen.ensure_editable_clusters();
                                    }
                                    let cid = screen.add_cluster();
                                    self.selected_cluster_id = Some(cid);
                                    self.selected_item_id = None;
                                }
                            }

                            let bg_btn = egui::Button::new(
                                egui::RichText::new("Image / GIF")
                                    .size(12.5)
                                    .color(egui::Color32::from_rgb(226, 232, 240)),
                            )
                            .fill(egui::Color32::from_rgb(26, 33, 48))
                            .corner_radius(8.0)
                            .min_size(egui::vec2(96.0, 28.0));
                            if ui.add(bg_btn).clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Image / GIF", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
                                    .pick_file()
                                {
                                    if let Ok(name) = import_background(&path) {
                                        if let Some(screen) = self.config.screens.get_mut(sel) {
                                            screen.background = Some(name);
                                        }
                                    }
                                }
                            }

                            let save_btn = egui::Button::new(
                                egui::RichText::new("Save Custom")
                                    .size(12.5)
                                    .color(egui::Color32::from_rgb(52, 211, 153)),
                            )
                            .fill(egui::Color32::from_rgb(18, 40, 38))
                            .corner_radius(8.0)
                            .min_size(egui::vec2(106.0, 28.0));
                            if ui.add(save_btn).on_hover_text("Save current screen to Custom tab").clicked() {
                                if let Some(screen) = self.config.screens.get_mut(sel) {
                                    screen.ensure_editable_clusters();
                                }
                                if let Some(screen) = self.config.screens.get(sel).cloned() {
                                    let count = self.config.custom_presets.len() + 1;
                                    let name = format!("{} {count}", "Custom");
                                    self.config.save_custom_preset(&screen, name);
                                    self.selected_cluster_id = screen.clusters.first().map(|c| c.id);
                                    self.selected_item_id = None;
                                    self.style_group = StyleGroup::Custom;
                                    self.notice = "Saved to Custom tab!".into();
                                }
                            }

                            let reset_btn = egui::Button::new(
                                egui::RichText::new("Reset")
                                    .size(12.5)
                                    .color(egui::Color32::from_rgb(226, 232, 240)),
                            )
                            .fill(egui::Color32::from_rgb(26, 33, 48))
                            .corner_radius(8.0)
                            .min_size(egui::vec2(74.0, 28.0));
                            if ui.add(reset_btn).clicked() {
                                if let Some(screen) = self.config.screens.get_mut(sel) {
                                    screen.reset_to_factory_defaults();
                                    self.selected_cluster_id = None;
                                    self.selected_item_id = None;
                                }
                            }
                        });
                    });
            });
        });
    }

    fn target_position(&self, target: DragTarget) -> (i32, i32) {
        let screen = &self.config.screens[self.config.selected_index()];
        match target {
            DragTarget::Clock => (screen.clock_x, screen.clock_y),
            DragTarget::Date => (screen.date_x, screen.date_y),
            DragTarget::Element(i) => screen
                .elements
                .get(i)
                .map(|e| (e.x, e.y))
                .unwrap_or((0, 0)),
            DragTarget::WidgetCard(i) => screen
                .widget_cards
                .get(i)
                .map(|c| (c.x, c.y))
                .unwrap_or((0, 0)),
        }
    }

    fn set_target_position(&mut self, target: DragTarget, x: i32, y: i32) {
        let index = self.config.selected_index();
        let screen = &mut self.config.screens[index];
        let x = x.clamp(0, 472);
        let y = y.clamp(0, 472);
        match target {
            DragTarget::Clock => {
                screen.clock_x = x;
                screen.clock_y = y;
            }
            DragTarget::Date => {
                screen.date_x = x;
                screen.date_y = y;
            }
            DragTarget::Element(i) => {
                if let Some(element) = screen.elements.get_mut(i) {
                    element.x = x;
                    element.y = y;
                }
            }
            DragTarget::WidgetCard(i) => {
                if let Some(card) = screen.widget_cards.get_mut(i) {
                    card.x = x.clamp(0, 456);
                    card.y = y.clamp(0, 456);
                }
            }
        }
    }

    #[allow(dead_code)]
    fn properties(&mut self, ui: &mut egui::Ui) {
        let index = self.config.selected_index();
        let screen_id = self.config.screens[index].id;
        let self_fps_apps = self.config.fps_apps.clone();
        let mut fps_window_open = false;
        {
            let screen = &mut self.config.screens[index];


            ui.add_space(4.0);
            ui.label("Background");
            ui.horizontal(|ui| {
                if ui.button("Choose Background...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Images", &["jpg", "jpeg", "png", "gif"])
                        .pick_file()
                    {
                        match import_background(&path) {
                            Ok(name) => {
                                screen.background = Some(name);
                            }
                            Err(err) => {
                                log_line(&format!("{}: {err}", "Failed to copy background image"));
                            }
                        }
                    }
                }
                if ui
                    .add_enabled(screen.background.is_some(), egui::Button::new("Default Backdrop"))
                    .clicked()
                {
                    screen.background = None;
                }
            });
            match &screen.background {
                Some(name) => {
                    ui.small(format!("{}: {name}", "Background"));
                }
                None => {
                    ui.small("Default backdrop");
                }
            }
        }
        if let Some(error) = self.renderer_background_errors.get(&screen_id) {
            ui.colored_label(egui::Color32::from_rgb(255, 180, 100), error);
        }

        let screen = &mut self.config.screens[index];
        let supports_widget = screen.kind == ScreenKind::Stats
            || (screen.kind == ScreenKind::Clock && screen.clock_style == ClockStyle::WithStats);
        if supports_widget {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Style:");
                let current_style = screen.widget_style;
                let mut picked = current_style;
                egui::ComboBox::from_id_salt("widget-style")
                    .selected_text(current_style.label())
                    .show_ui(ui, |ui| {
                        for st in WidgetStyle::ALL {
                            ui.selectable_value(&mut picked, st, st.label());
                        }
                    });
                if picked != current_style {
                    screen.apply_widget_style(picked);
                    self.selected_target = None;
                }
            });
        }

        if supports_widget && screen.widget_style.is_widget() {
            ui.horizontal(|ui| {
                ui.checkbox(&mut screen.show_seconds, "Show seconds");
                ui.checkbox(&mut screen.widget_show_labels, "Show labels");
                ui.checkbox(&mut screen.widget_show_units, "Show units");
            });
            ui.horizontal(|ui| {
                ui.label("Clock:");
                let mut is_12h = screen.clock_style == ClockStyle::Digital12;
                if ui.selectable_label(!is_12h, "24-hour").clicked() {
                    is_12h = false;
                }
                if ui.selectable_label(is_12h, "12-hour (AM/PM)").clicked() {
                    is_12h = true;
                }
                screen.clock_style = if is_12h {
                    ClockStyle::Digital12
                } else {
                    ClockStyle::Digital24
                };
            });
            ui.horizontal(|ui| {
                ui.label("Date:");
                egui::ComboBox::from_id_salt("widget-date-format")
                    .selected_text(screen.date_format.label())
                    .show_ui(ui, |ui| {
                        for format in DateFormat::ALL {
                            ui.selectable_value(&mut screen.date_format, format, format.label());
                        }
                    });
            });
            font_picker(ui, "widget-font-bold", &mut screen.clock_font, &self.font_choices);
            ui.add_space(4.0);
            if ui.button("Reset Default Layout").clicked() {
                screen.reset_widget_layout();
                self.selected_target = None;
            }

            ui.separator();
            ui.label("Widget Cards");
            for (i, card) in screen.widget_cards.iter_mut().enumerate() {
                let selected = self.selected_target == Some(DragTarget::WidgetCard(i));
                egui::CollapsingHeader::new(card.kind.label())
                    .id_salt(("widget-card", i))
                    .default_open(selected)
                    .show(ui, |ui| {
                        ui.checkbox(&mut card.visible, "Show card");
                        position_editor(ui, &mut card.x, &mut card.y);
                    });
            }

            ui.add_space(4.0);
            egui::CollapsingHeader::new("Add extra metric cards (Network, Fans, VRAM...)")
                .id_salt("widget-extra-metrics")
                .default_open(false)
                .show(ui, |ui| {
                    for metric in Metric::EXTRA_WIDGET_METRICS {
                        let mut enabled = screen.has_visible_card(WidgetCardKind::Metric(metric));
                        if ui.checkbox(&mut enabled, metric.label()).changed() {
                            screen.toggle_extra_metric_card(metric, enabled);
                        }
                    }
                });

            ui.add_space(6.0);
            if ui.button("Select FPS Target Apps...").clicked() {
                fps_window_open = true;
            }
            if self_fps_apps.is_empty() {
                ui.small("Auto: automatically detects the game currently being played.");
            } else {
                ui.small(format!("{}: {}", "Pinned FPS apps", self_fps_apps.join(", ")));
            }

            screen.clamp_positions();
            if fps_window_open {
                self.fps_app_choices = fps::windowed_applications();
                self.fps_window_open = true;
            }
            return;
        }

        let stats_clock = screen.kind == ScreenKind::Stats;
        if stats_clock {
            ui.separator();
            egui::CollapsingHeader::new("Clock")
                .id_salt("stats-clock")
                .default_open(true)
                .show(ui, |ui| {
                    ui.checkbox(&mut screen.show_clock, "Show clock and date");
                });
        }
        if screen.kind == ScreenKind::Clock || (stats_clock && screen.show_clock) {
            ui.separator();
            ui.label("Clock Style");
            egui::ComboBox::from_id_salt("clock-style")
                .selected_text(screen.clock_style.label())
                .show_ui(ui, |ui| {
                    for style in ClockStyle::ALL {
                        ui.selectable_value(&mut screen.clock_style, style, style.label());
                    }
                });
            if screen.clock_style == ClockStyle::WithStats && screen.elements.is_empty() {
                screen.elements = Screen::stats(0).elements;
                for element in &mut screen.elements {
                    element.y += 120;
                    element.size = 32.0;
                    element.clamp();
                }
            }
            ui.checkbox(&mut screen.show_seconds, "Show seconds");
            ui.horizontal(|ui| {
                ui.label("Date Format:");
                egui::ComboBox::from_id_salt("date-format")
                    .selected_text(screen.date_format.label())
                    .show_ui(ui, |ui| {
                        for format in DateFormat::ALL {
                            ui.selectable_value(&mut screen.date_format, format, format.label());
                        }
                    });
            });
            ui.add_space(4.0);
            ui.label("Clock");
            position_editor(ui, &mut screen.clock_x, &mut screen.clock_y);
            ui.add(egui::Slider::new(&mut screen.clock_size, 12.0..=180.0).text("Size"));
            ui.horizontal(|ui| {
                ui.label("Text Color");
                ui.color_edit_button_srgb(&mut screen.clock_color);
            });
            font_picker(ui, "clock-font", &mut screen.clock_font, &self.font_choices);
            if screen.date_format != DateFormat::None {
                ui.label("Date");
                position_editor(ui, &mut screen.date_x, &mut screen.date_y);
                ui.add(egui::Slider::new(&mut screen.date_size, 10.0..=80.0).text("Date Size"));
                font_picker(ui, "date-font", &mut screen.date_font, &self.font_choices);
                ui.horizontal(|ui| {
                    ui.label("Date Color");
                    let mut color = screen.date_color.unwrap_or([215, 222, 235]);
                    if ui.color_edit_button_srgb(&mut color).changed() {
                        screen.date_color = Some(color);
                    }
                });
            }
        }

        let show_elements = screen.kind == ScreenKind::Stats
            || (screen.kind == ScreenKind::Clock && screen.clock_style == ClockStyle::WithStats);
        if show_elements {
            ui.separator();
            ui.label("Visible Metrics");
            ui.small("All metrics are listed below. Uncheck “Show” to hide any metric.");
            ui.horizontal(|ui| {
                if ui.button("Show All").clicked() {
                    for element in &mut screen.elements {
                        element.visible = true;
                    }
                }
                if ui.button("Hide All").clicked() {
                    for element in &mut screen.elements {
                        element.visible = false;
                    }
                }
            });
            for (i, element) in screen.elements.iter_mut().enumerate() {
                let selected = self.selected_target == Some(DragTarget::Element(i));
                egui::CollapsingHeader::new(element.metric.label())
                    .id_salt(("element", i))
                    .default_open(selected)
                    .show(ui, |ui| {
                        ui.checkbox(&mut element.visible, "Show");
                        ui.horizontal(|ui| {
                            ui.label("Display Name:");
                            let original = element.metric.short_label();
                            let hidden = element.name_hides_element();
                            let mut text = if hidden {
                                String::new()
                            } else {
                                element.display_label().to_string()
                            };
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut text)
                                    .id_salt(("display-name", i))
                                    .desired_width(190.0)
                                    .hint_text(
                                        egui::RichText::new("<hide>")
                                            .italics()
                                            .family(egui::FontFamily::Name("italic".into()))
                                            .color(egui::Color32::from_rgba_unmultiplied(190, 195, 205, 105)),
                                    ),
                            );
                            if response.changed() {
                                element.display_name = if text == original {
                                    None
                                } else {
                                    Some(text)
                                };
                            }
                        });
                        if element.name_hides_element() {
                            ui.small("Name is empty so this metric is hidden on screen.");
                        }
                        position_editor(ui, &mut element.x, &mut element.y);
                        ui.add(egui::Slider::new(&mut element.size, 10.0..=160.0).text("Font Size"));
                        ui.horizontal(|ui| {
                            ui.label("Text Color");
                            ui.color_edit_button_srgb(&mut element.color);
                            ui.checkbox(&mut element.show_label, "Show label");
                            ui.checkbox(&mut element.show_unit, "Show unit");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Label Color");
                            let mut color = element.label_color.unwrap_or([190, 200, 215]);
                            if ui.color_edit_button_srgb(&mut color).changed() {
                                element.label_color = Some(color);
                            }
                        });
                        font_picker(ui, ("element-font", i), &mut element.font, &self.font_choices);
                        if element.metric == Metric::Fps {
                            ui.add_space(4.0);
                            if ui.button("Select FPS Target Apps...").clicked() {
                                fps_window_open = true;
                            }
                            if self_fps_apps.is_empty() {
                                ui.small("Auto: automatically detects the game currently being played.");
                            } else {
                                ui.small(format!("{}: {}", "Pinned FPS apps", self_fps_apps.join(", ")));
                            }
                        }
                    });
            }
        }
        screen.clamp_positions();
        if fps_window_open {
            self.fps_window_open = true;
            self.fps_app_choices = fps::windowed_applications();
        }
    }

    fn fps_app_window(&mut self, ctx: &egui::Context) {
        if !self.fps_window_open {
            return;
        }
        let mut open = true;
        egui::Window::new("FPS Target Applications")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(420.0)
            .default_height(460.0)
            .show(ctx, |ui| {
                ui.label("Select games or apps to track FPS. Leave empty to automatically track the foreground app.");
                ui.horizontal(|ui| {
                    if ui.button("Refresh List").clicked() {
                        self.fps_app_choices = fps::windowed_applications();
                    }
                    if ui.button("Add .exe...").clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .add_filter("Applications", &["exe"])
                            .pick_file()
                        && let Some(name) = path.file_name().and_then(|name| name.to_str())
                    {
                        let name = name.to_string();
                        if !self
                            .config
                            .fps_apps
                            .iter()
                            .any(|saved| saved.eq_ignore_ascii_case(&name))
                        {
                            self.config.fps_apps.push(name.clone());
                        }
                        if !self
                            .fps_app_choices
                            .iter()
                            .any(|(exe, _)| exe.eq_ignore_ascii_case(&name))
                        {
                            self.fps_app_choices.push((name.clone(), name));
                        }
                    }
                });
                ui.add(egui::TextEdit::singleline(&mut self.fps_filter).hint_text("Search apps..."));
                ui.separator();

                let mut choices = self.fps_app_choices.clone();
                for saved in &self.config.fps_apps {
                    if !choices
                        .iter()
                        .any(|(exe, _)| exe.eq_ignore_ascii_case(saved))
                    {
                        choices.push((saved.clone(), format!("{saved} ({})", "saved")));
                    }
                }
                choices.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
                let filter = self.fps_filter.to_lowercase();
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .show(ui, |ui| {
                        for (exe, title) in choices {
                            if !filter.is_empty()
                                && !exe.to_lowercase().contains(&filter)
                                && !title.to_lowercase().contains(&filter)
                            {
                                continue;
                            }
                            let mut checked = self
                                .config
                                .fps_apps
                                .iter()
                                .any(|saved| saved.eq_ignore_ascii_case(&exe));
                            let label = if title.is_empty() || title.eq_ignore_ascii_case(&exe) {
                                exe.clone()
                            } else {
                                format!("{exe} — {title}")
                            };
                            if ui.checkbox(&mut checked, label).changed() {
                                if checked {
                                    self.config.fps_apps.push(exe);
                                } else {
                                    self.config
                                        .fps_apps
                                        .retain(|saved| !saved.eq_ignore_ascii_case(&exe));
                                }
                            }
                        }
                    });
                ui.separator();
                if self.config.fps_apps.is_empty() {
                    ui.small("Auto: automatically detects the game currently being played.");
                } else {
                    ui.small(format!("{}: {}", "Saved", self.config.fps_apps.join(", ")));
                    if ui.button("Clear All").clicked() {
                        self.config.fps_apps.clear();
                    }
                }
            });
        if !open {
            self.fps_window_open = false;
        }
    }

    fn general(&mut self, ui: &mut egui::Ui) {
        let old_brightness = self.config.brightness;
        let old_angle = self.config.angle;
        ui.add(egui::Slider::new(&mut self.config.brightness, 0..=100).text("Brightness"));
        ui.horizontal(|ui| {
            ui.label("Rotation:");
            for angle in [0, 90, 180, 270] {
                ui.selectable_value(&mut self.config.angle, angle, format!("{angle}°"));
            }
        });
        if old_brightness != self.config.brightness || old_angle != self.config.angle {
            self.usb
                .brightness
                .store(self.config.brightness, Ordering::SeqCst);
            self.usb.angle.store(self.config.angle, Ordering::SeqCst);
            self.usb.settings_dirty.store(true, Ordering::SeqCst);
        }
        ui.horizontal(|ui| {
            ui.label("Temperature Unit:");
            ui.selectable_value(&mut self.config.fahrenheit, false, "°C");
            ui.selectable_value(&mut self.config.fahrenheit, true, "°F");
        });

        let mut startup = self.config.startup;
        if ui.checkbox(&mut startup, "Start with Windows").changed() {
            match system::set_startup(startup) {
                Ok(message) => {
                    self.config.startup = startup;
                    self.startup_message = message;
                }
                Err(err) => self.startup_message = err,
            }
        }
        ui.small(format!(
            "{}: {}", "Startup executable",
            system::installed_exe().display()
        ));
        if !self.startup_message.is_empty() {
            ui.small(&self.startup_message);
        }

        ui.add_space(6.0);
        ui.label(format!("{}: {}", "Stock Cooler Startup Task", self.task_state));
        if self.task_state != "Disabled" && self.task_state != "Not found" {
            ui.small("This task can relaunch the stock cooler software on login and contend for the USB display.");
            if !self.confirm_disable_task {
                if ui.button("Disable ZMatrices Task...").clicked() {
                    self.confirm_disable_task = true;
                }
            } else {
                ui.label("Disable the ZMatrices scheduled task?");
                ui.horizontal(|ui| {
                    if ui.button("Confirm Disable").clicked() {
                        match system::disable_zmatrices_task() {
                            Ok(()) => self.notice = "ZMatrices task disabled.".into(),
                            Err(err) => self.notice = err,
                        }
                        self.task_state = system::zmatrices_task_state();
                        self.confirm_disable_task = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm_disable_task = false;
                    }
                });
            }
        }

    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let status = self.usb.status.lock().map(|s| s.clone()).unwrap_or_default();
        let color = if status.connected {
            egui::Color32::from_rgb(110, 220, 130)
        } else {
            egui::Color32::from_rgb(255, 150, 110)
        };
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(color, &status.message);
            ui.separator();
            ui.label(format!("{}: {}", "Frames sent", status.frames_sent));
            ui.label(format!("{}: {}", "Reconnects", status.reconnects));
            if !status.last_error.is_empty() {
                ui.label(format!("{}: {}", "Last error", status.last_error));
            }
        });
        let snapshot = self.sensors.lock().map(|s| s.clone()).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.small(format!("{}: {}", "CPU temperature", snapshot.cpu_temp_source));
            for note in &snapshot.notes {
                ui.small(note);
            }
            if !status.endpoints.is_empty() {
                ui.small(format!("USB: {}", status.endpoints));
            }
        });
        if !self.notice.is_empty() {
            ui.colored_label(egui::Color32::from_rgb(255, 210, 120), &self.notice);
        }
    }
}

fn font_picker(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    selected: &mut String,
    fonts: &[(String, String)],
) {
    let current = if selected.is_empty() {
        "Default (Segoe UI)".to_string()
    } else {
        fonts
            .iter()
            .find(|(_, path)| path == selected)
            .map(|(name, _)| name.clone())
            .unwrap_or_else(|| {
                std::path::Path::new(selected)
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .unwrap_or(selected)
                    .to_string()
            })
    };
    ui.horizontal(|ui| {
        ui.label("Font");
        egui::ComboBox::from_id_salt(id)
            .selected_text(current)
            .width(190.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(selected, String::new(), "Default (Segoe UI)");
                for (name, path) in fonts {
                    ui.selectable_value(selected, path.clone(), name);
                }
            });
    });
}

fn position_editor(ui: &mut egui::Ui, x: &mut i32, y: &mut i32) {
    ui.horizontal(|ui| {
        ui.label("X");
        ui.add(egui::DragValue::new(x).range(0..=472));
        ui.label("Y");
        ui.add(egui::DragValue::new(y).range(0..=472));
    });
}

#[allow(dead_code)]
fn rotate_point(x: f32, y: f32, angle: u16) -> (f32, f32) {
    match angle {
        90 => (479.0 - y, x),
        180 => (479.0 - x, 479.0 - y),
        270 => (y, 479.0 - x),
        _ => (x, y),
    }
}

#[allow(dead_code)]
fn unrotate_point(x: f32, y: f32, angle: u16) -> (f32, f32) {
    match angle {
        90 => (y, 479.0 - x),
        180 => (479.0 - x, 479.0 - y),
        270 => (479.0 - y, x),
        _ => (x, y),
    }
}

fn install_ui_font(ctx: &egui::Context) {
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("segoe".into(), Arc::new(egui::FontData::from_owned(bytes.clone())));
        let fallback_font = bytes;
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
        if let Ok(sym_bytes) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
            fonts
                .font_data
                .insert("segoe-sym".into(), Arc::new(egui::FontData::from_owned(sym_bytes)));
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(1, "segoe-sym".into());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("segoe-sym".into());
        }
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .push("segoe".into());
        let italic = std::fs::read(r"C:\Windows\Fonts\segoeuii.ttf").unwrap_or_else(|_| fallback_font.clone());
        fonts
            .font_data
            .insert("segoe-italic".into(), Arc::new(egui::FontData::from_owned(italic)));
        fonts.families.insert(
            egui::FontFamily::Name("italic".into()),
            vec!["segoe-italic".into()],
        );
        ctx.set_fonts(fonts);
    }
}

fn ios_toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(36.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg = egui::Color32::from_rgb(
        (42.0 + (56.0 - 42.0) * how_on) as u8,
        (50.0 + (189.0 - 50.0) * how_on) as u8,
        (68.0 + (248.0 - 68.0) * how_on) as u8,
    );
    let r = rect.height() * 0.5;
    ui.painter().rect_filled(rect, r, bg);
    let cx = egui::lerp((rect.left() + r)..=(rect.right() - r), how_on);
    ui.painter().circle_filled(egui::pos2(cx, rect.center().y), r - 2.5, egui::Color32::WHITE);
    response
}

fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(10.5)
            .strong()
            .color(egui::Color32::from_rgb(100, 116, 139)),
    );
    ui.add_space(5.0);
}

impl App {
    fn studio_top_bar(&mut self, ui: &mut egui::Ui) {
        // Drag the frameless window from anywhere on the topbar background
        let bar_rect = ui.max_rect();
        let drag_resp = ui.interact(bar_rect, ui.id().with("topbar_drag"), egui::Sense::click_and_drag());
        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        ui.horizontal_centered(|ui| {
            // Embedded CoreLCD icon (assets/corelcd.png) beside the app title
            let texture = corelcd_topbar_texture(ui.ctx());
            ui.add(
                egui::Image::new((texture.id(), egui::vec2(24.0, 24.0)))
                    .corner_radius(6.0)
                    .sense(egui::Sense::hover()),
            );
            ui.add_space(5.0);
            ui.label(egui::RichText::new(APP_NAME).strong().size(15.0).color(egui::Color32::WHITE));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Crisp vector X button at top-right corner -> hides window to system tray
                let (x_rect, x_resp) = ui.allocate_exact_size(egui::vec2(28.0, 26.0), egui::Sense::click());
                let x_bg = if x_resp.hovered() {
                    egui::Color32::from_rgba_unmultiplied(239, 68, 68, 190)
                } else {
                    egui::Color32::from_rgb(24, 30, 42)
                };
                let x_fg = if x_resp.hovered() {
                    egui::Color32::WHITE
                } else {
                    egui::Color32::from_rgb(203, 213, 225)
                };
                ui.painter().rect_filled(x_rect, 7.0, x_bg);
                let c = x_rect.center();
                let d = 4.5_f32;
                let st = egui::Stroke::new(1.6_f32, x_fg);
                ui.painter().line_segment([egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)], st);
                ui.painter().line_segment([egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)], st);
                if x_resp.on_hover_text("Minimize to System Tray").clicked() {
                    self.hide_window(&self.ctx.clone());
                }
                ui.add_space(8.0);

                let connected = self.usb.status.lock().map(|s| s.connected).unwrap_or(false);
                let (dot_col, bg_col, txt) = if connected {
                    (
                        egui::Color32::from_rgb(52, 211, 153),
                        egui::Color32::from_rgba_unmultiplied(52, 211, 153, 26),
                        "● Connected",
                    )
                } else {
                    (
                        egui::Color32::from_rgb(248, 113, 113),
                        egui::Color32::from_rgba_unmultiplied(248, 113, 113, 26),
                        "● Disconnected",
                    )
                };
                let pill_resp = egui::Frame::NONE
                    .fill(bg_col)
                    .corner_radius(99.0)
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(txt).size(12.0).color(dot_col).strong());
                    })
                    .response
                    .interact(egui::Sense::click());
                if !connected && pill_resp.on_hover_text("Click to reconnect now").clicked() {
                    log_line("User clicked Disconnected pill: requesting USB reconnect & recovery");
                    self.usb.request_manual_recover();
                }
            });
        });
    }

    fn studio_left_panel(&mut self, ui: &mut egui::Ui) {
        // Top 3 crisp tabs: Edit | Mix | Device
        let tab_w = ((ui.available_width() - 10.0) / 3.0).floor().max(84.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for (idx, label) in [
                (0u8, "✎ Edit"),
                (1u8, "⟳ Mix"),
                (2u8, "⚙ Device"),
            ] {
                let active = self.studio_tab == idx;
                let btn = egui::Button::new(
                    egui::RichText::new(label)
                        .size(12.5)
                        .strong()
                        .color(if active {
                            egui::Color32::from_rgb(56, 189, 248)
                        } else {
                            egui::Color32::from_rgb(148, 163, 184)
                        }),
                )
                .fill(if active {
                    egui::Color32::from_rgb(19, 38, 56)
                } else {
                    egui::Color32::TRANSPARENT
                })
                .stroke(if active {
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(56, 189, 248, 90))
                } else {
                    egui::Stroke::NONE
                })
                .corner_radius(8.0)
                .min_size(egui::vec2(tab_w, 30.0));
                if ui.add(btn).clicked() {
                    self.studio_tab = idx;
                }
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);

        match self.studio_tab {
            1 => self.studio_tab_mix_v2(ui),
            2 => self.studio_tab_device_v2(ui),
            _ => self.studio_tab_edit_v2(ui),
        }
    }

    fn studio_tab_edit_v2(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // Pre-warm visual 28x28 icon textures when an inner widget is selected
        let icon_tex_ids: Vec<(MetricIcon, egui::TextureId)> = if self.selected_item_id.is_some() {
            MetricIcon::ALL
                .iter()
                .map(|&ic| (ic, self.ensure_icon_thumb(&ctx, ic)))
                .collect()
        } else {
            Vec::new()
        };

        let sel = self.config.selected_index();
        let fonts = self.font_choices.clone();
        let mut sel_cid = self.selected_cluster_id;
        let mut sel_iid = self.selected_item_id;

        egui::ScrollArea::vertical()
            .id_salt("v2_edit_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let Some(screen) = self.config.screens.get_mut(sel) else {
                    return;
                };

                // 1. LABEL MODE (clean 3-segment pill, zero ◆/◈ placeholders)
                section_label(ui, "LABEL MODE");
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(17, 22, 34))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16)))
                    .corner_radius(9.0)
                    .inner_margin(egui::Margin::same(3))
                    .show(ui, |ui| {
                        let seg_w = ((ui.available_width() - 6.0) / 3.0).max(74.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            for (mode, short_lbl) in [
                                (LabelMode::IconOnly, "Icon"),
                                (LabelMode::IconAndText, "Icon + Text"),
                                (LabelMode::TextOnly, "Text"),
                            ] {
                                let active = screen.label_mode == mode;
                                let btn = egui::Button::new(
                                    egui::RichText::new(short_lbl)
                                        .size(12.5)
                                        .strong()
                                        .color(if active {
                                            egui::Color32::from_rgb(56, 189, 248)
                                        } else {
                                            egui::Color32::from_rgb(148, 163, 184)
                                        }),
                                )
                                .fill(if active {
                                    egui::Color32::from_rgb(24, 42, 60)
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .corner_radius(7.0)
                                .min_size(egui::vec2(seg_w, 28.0));
                                if ui.add(btn).clicked() {
                                    screen.label_mode = mode;
                                }
                            }
                        });
                    });

                ui.add_space(10.0);

                // 2. Time Format — hidden when editing an Analog Clock widget
                let editing_analog_clock = sel_cid
                    .and_then(|cid| screen.clusters.iter().find(|c| c.id == cid))
                    .and_then(|cl| sel_iid.and_then(|iid| cl.items.iter().find(|it| it.id == iid)))
                    .is_some_and(|it| it.kind == ClusterItemKind::Clock && it.visual == WidgetVisual::AnalogClock);
                if !editing_analog_clock {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Time Format")
                            .size(13.5)
                            .color(egui::Color32::from_rgb(226, 232, 240)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let is_12 = screen.clock_style == ClockStyle::Digital12;
                        let b12 = egui::Button::new(
                            egui::RichText::new("12h").size(12.0).strong().color(if is_12 {
                                egui::Color32::from_rgb(10, 12, 16)
                            } else {
                                egui::Color32::from_rgb(148, 163, 184)
                            }),
                        )
                        .fill(if is_12 { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgb(24, 30, 42) })
                        .corner_radius(6.0)
                        .min_size(egui::vec2(42.0, 24.0));
                        if ui.add(b12).clicked() {
                            screen.clock_style = ClockStyle::Digital12;
                        }

                        let is_24 = screen.clock_style != ClockStyle::Digital12;
                        let b24 = egui::Button::new(
                            egui::RichText::new("24h").size(12.0).strong().color(if is_24 {
                                egui::Color32::from_rgb(10, 12, 16)
                            } else {
                                egui::Color32::from_rgb(148, 163, 184)
                            }),
                        )
                        .fill(if is_24 { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgb(24, 30, 42) })
                        .corner_radius(6.0)
                        .min_size(egui::vec2(42.0, 24.0));
                        if ui.add(b24).clicked() {
                            screen.clock_style = ClockStyle::Digital24;
                        }
                    });
                });
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // 3. CLUSTERS / FRAMES BAR (selector chips only; "+ Add" lives in the bottom bar below Preview)
                ui.horizontal(|ui| {
                    section_label(ui, "FRAMES / CLUSTERS");
                });

                if !screen.clusters.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                        for cl in &screen.clusters {
                            let active = sel_cid == Some(cl.id);
                            let chip = egui::Button::new(
                                egui::RichText::new(&cl.name)
                                    .size(12.5)
                                    .strong()
                                    .color(if active {
                                        egui::Color32::from_rgb(10, 12, 16)
                                    } else {
                                        egui::Color32::from_rgb(203, 213, 225)
                                    }),
                            )
                            .fill(if active {
                                egui::Color32::from_rgb(56, 189, 248)
                            } else {
                                egui::Color32::from_rgb(24, 30, 42)
                            })
                            .corner_radius(7.0);
                            if ui.add(chip).clicked() {
                                sel_cid = Some(cl.id);
                                sel_iid = None;
                            }
                        }
                    });
                }

                // Contextual Inspector: Inner Widget OR Selected Cluster
                let mut delete_cluster_id: Option<u32> = None;
                let mut delete_item_pair: Option<(u32, u32)> = None;

                if let Some(cid) = sel_cid {
                    if let Some(cl) = screen.clusters.iter_mut().find(|c| c.id == cid) {
                        ui.add_space(8.0);
                        let showing_item = sel_iid.and_then(|iid| cl.items.iter().position(|x| x.id == iid));

                        if let Some(item_idx) = showing_item {
                            // ── PER-WIDGET INSPECTOR ──
                            let it = &mut cl.items[item_idx];
                            let iid = it.id;
                            egui::Frame::NONE
                                .fill(egui::Color32::from_rgb(14, 24, 32))
                                .stroke(egui::Stroke::new(1.2, egui::Color32::from_rgb(52, 211, 153)))
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui.button(egui::RichText::new("← Frame").size(12.0)).clicked() {
                                            sel_iid = None;
                                        }
                                        ui.label(
                                            egui::RichText::new(it.kind.label())
                                                .size(13.5)
                                                .strong()
                                                .color(egui::Color32::from_rgb(52, 211, 153)),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let del = egui::Button::new(
                                                egui::RichText::new("×").size(14.0).strong().color(egui::Color32::WHITE),
                                            )
                                            .fill(egui::Color32::from_rgb(185, 28, 28))
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2(24.0, 24.0));
                                            if ui.add(del).clicked() {
                                                delete_item_pair = Some((cid, iid));
                                            }
                                        });
                                    });

                                    ui.add_space(8.0);
                                    // Contextual Widget Visual Style
                                    let is_clock_item = matches!(it.kind, ClusterItemKind::Clock | ClusterItemKind::Date);
                                    if it.kind == ClusterItemKind::Clock {
                                        ui.label(
                                            egui::RichText::new("Clock Style")
                                                .size(12.5)
                                                .color(egui::Color32::from_rgb(148, 163, 184)),
                                        );
                                        ui.add_space(3.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            let bw = ((ui.available_width() - 8.0) / 3.0).max(58.0);
                                            for vis in WidgetVisual::CLOCK_STYLES {
                                                let active = it.visual == vis;
                                                let btn = egui::Button::new(
                                                    egui::RichText::new(vis.clock_label()).size(12.5).color(if active {
                                                        egui::Color32::from_rgb(10, 12, 16)
                                                    } else {
                                                        egui::Color32::from_rgb(203, 213, 225)
                                                    }),
                                                )
                                                .fill(if active { egui::Color32::from_rgb(52, 211, 153) } else { egui::Color32::from_rgb(24, 30, 42) })
                                                .corner_radius(6.0)
                                                .min_size(egui::vec2(bw, 26.0));
                                                if ui.add(btn).clicked() {
                                                    it.visual = vis;
                                                }
                                            }
                                        });
                                    } else if !is_clock_item && it.kind != ClusterItemKind::CustomText {
                                        ui.label(
                                            egui::RichText::new("Visual Style")
                                                .size(12.5)
                                                .color(egui::Color32::from_rgb(148, 163, 184)),
                                        );
                                        ui.add_space(3.0);
                                        for row in WidgetVisual::METRIC_STYLES.chunks(3) {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                                                let bw = ((ui.available_width() - 8.0) / 3.0).max(58.0);
                                                for &vis in row {
                                                    let active = it.visual == vis;
                                                    let btn = egui::Button::new(
                                                        egui::RichText::new(vis.label()).size(12.5).color(if active {
                                                            egui::Color32::from_rgb(10, 12, 16)
                                                        } else {
                                                            egui::Color32::from_rgb(203, 213, 225)
                                                        }),
                                                    )
                                                    .fill(if active { egui::Color32::from_rgb(52, 211, 153) } else { egui::Color32::from_rgb(24, 30, 42) })
                                                    .corner_radius(6.0)
                                                    .min_size(egui::vec2(bw, 26.0));
                                                    if ui.add(btn).clicked() {
                                                        it.visual = vis;
                                                    }
                                                }
                                            });
                                        }
                                        if it.visual == WidgetVisual::Radar || screen.widget_style == WidgetStyle::ThermalRadar {
                                            ui.add_space(3.0);
                                            let active = it.visual == WidgetVisual::Radar;
                                            let rbtn = egui::Button::new(
                                                egui::RichText::new("Radar").size(12.5).color(if active {
                                                    egui::Color32::from_rgb(10, 12, 16)
                                                } else {
                                                    egui::Color32::from_rgb(203, 213, 225)
                                                }),
                                            )
                                            .fill(if active { egui::Color32::from_rgb(52, 211, 153) } else { egui::Color32::from_rgb(24, 30, 42) })
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2(84.0, 24.0));
                                            if ui.add(rbtn).clicked() {
                                                it.visual = WidgetVisual::Radar;
                                            }
                                        }
                                        if it.visual == WidgetVisual::Rings {
                                            ui.add_space(6.0);
                                            let ring_labels = [
                                                "Ring 1",
                                                "Ring 2",
                                                "Ring 3",
                                            ];
                                            let sensor_opts = [
                                                ClusterItemKind::CpuLoad,
                                                ClusterItemKind::CpuTemp,
                                                ClusterItemKind::GpuLoad,
                                                ClusterItemKind::GpuTemp,
                                                ClusterItemKind::Ram,
                                                ClusterItemKind::Vram,
                                                ClusterItemKind::Fps,
                                                ClusterItemKind::Fan,
                                                ClusterItemKind::Pump,
                                                ClusterItemKind::NetDown,
                                            ];
                                            for r_idx in 0..3 {
                                                ui.horizontal(|ui| {
                                                    ui.label(egui::RichText::new(ring_labels[r_idx]).size(12.5));
                                                    egui::ComboBox::from_id_salt(("ring_metric", iid, r_idx))
                                                        .selected_text(it.ring_kinds[r_idx].label())
                                                        .width(120.0)
                                                        .show_ui(ui, |ui| {
                                                            for &opt in &sensor_opts {
                                                                ui.selectable_value(&mut it.ring_kinds[r_idx], opt, opt.label());
                                                            }
                                                        });
                                                });
                                            }
                                        }
                                    }

                                    ui.add_space(8.0);
                                    // Custom Label
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Label").size(13.0));
                                        let mut buf = it.label_override.clone().unwrap_or_default();
                                        let te = egui::TextEdit::singleline(&mut buf)
                                            .hint_text(it.kind.short_tag())
                                            .desired_width(ui.available_width());
                                        if ui.add(te).changed() {
                                            it.label_override = if buf.trim().is_empty() { None } else { Some(buf) };
                                        }
                                    });

                                    ui.add_space(6.0);
                                    // Show Unit — per widget
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Show Unit").size(13.0));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ios_toggle(ui, &mut it.show_unit);
                                        });
                                    });

                                    ui.add_space(6.0);
                                    // Label Position: Top / Bottom / Left / Right
                                    ui.label(egui::RichText::new("Label Position").size(12.5).color(egui::Color32::from_rgb(148, 163, 184)));
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let pw = ((ui.available_width() - 12.0) / 4.0).max(48.0);
                                        for pos in LabelPos::ALL {
                                            let active = it.label_pos == pos;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(pos.label()).size(12.0).color(if active {
                                                    egui::Color32::from_rgb(10, 12, 16)
                                                } else {
                                                    egui::Color32::from_rgb(203, 213, 225)
                                                }),
                                            )
                                            .fill(if active { egui::Color32::from_rgb(52, 211, 153) } else { egui::Color32::from_rgb(24, 30, 42) })
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2(pw, 24.0));
                                            if ui.add(btn).clicked() {
                                                it.label_pos = pos;
                                            }
                                        }
                                    });

                                    ui.add_space(6.0);
                                    // Per-widget Label Mode (Auto / Icon / Icon+Text / Text)
                                    ui.label(egui::RichText::new("Label Mode").size(12.5).color(egui::Color32::from_rgb(148, 163, 184)));
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        for (opt, lbl) in [
                                            (None, "Auto"),
                                            (Some(LabelMode::IconOnly), "Icon"),
                                            (Some(LabelMode::IconAndText), "Both"),
                                            (Some(LabelMode::TextOnly), "Text"),
                                        ] {
                                            let active = it.label_mode == opt;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(lbl).size(11.5).color(if active {
                                                    egui::Color32::from_rgb(10, 12, 16)
                                                } else {
                                                    egui::Color32::from_rgb(203, 213, 225)
                                                }),
                                            )
                                            .fill(if active { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgb(24, 30, 42) })
                                            .corner_radius(6.0);
                                            if ui.add(btn).clicked() {
                                                it.label_mode = opt;
                                            }
                                        }
                                    });

                                    ui.add_space(6.0);
                                    // Visual 6-column 28x28 Vector Icon Picker (Auto + 25 crisp icons!)
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Icon Picker").size(12.5).color(egui::Color32::from_rgb(148, 163, 184)));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let is_auto = it.icon_override.is_none();
                                            if ui.selectable_label(is_auto, "Auto").clicked() {
                                                it.icon_override = None;
                                            }
                                        });
                                    });
                                    ui.add_space(3.0);
                                    for row in icon_tex_ids.chunks(6) {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                                            for &(ic, tid) in row {
                                                let active = it.icon_override == Some(ic);
                                                let img_btn = egui::Button::image(egui::Image::new((tid, egui::vec2(24.0, 24.0))))
                                                    .fill(if active {
                                                        egui::Color32::from_rgb(20, 62, 74)
                                                    } else {
                                                        egui::Color32::from_rgb(20, 26, 38)
                                                    })
                                                    .stroke(if active {
                                                        egui::Stroke::new(1.5, egui::Color32::from_rgb(56, 189, 248))
                                                    } else {
                                                        egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16))
                                                    })
                                                    .corner_radius(6.0)
                                                    .min_size(egui::vec2(30.0, 30.0));
                                                if ui.add(img_btn).on_hover_text(ic.label()).clicked() {
                                                    it.icon_override = Some(ic);
                                                }
                                            }
                                        });
                                    }

                                    ui.add_space(8.0);
                                    // Scale & Rotation
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Scale").size(12.5));
                                        let mut pct = (it.scale * 100.0).round();
                                        if ui.add(egui::Slider::new(&mut pct, 50.0..=250.0).suffix("%")).changed() {
                                            it.scale = pct / 100.0;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Rotate").size(12.5));
                                        for deg in [0.0_f32, 90.0, 180.0, 270.0] {
                                            let act = (it.rotation - deg).abs() < 1.0;
                                            if ui.selectable_label(act, format!("{deg:.0}°")).clicked() {
                                                it.rotation = deg;
                                            }
                                        }
                                    });
                                    let mut rot_v = it.rotation;
                                    if ui.add(egui::Slider::new(&mut rot_v, 0.0..=359.0).suffix("°")).changed() {
                                        it.rotation = snap_angle(rot_v);
                                    }

                                    ui.add_space(6.0);
                                    // Accent Color Swatches (18x18px)
                                    ui.label(egui::RichText::new("Color").size(12.5).color(egui::Color32::from_rgb(148, 163, 184)));
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                                        if ui.selectable_label(it.color.is_none(), "Auto").clicked() {
                                            it.color = None;
                                        }
                                        for &rgb in &[
                                            [248u8, 250, 252],
                                            [56, 189, 248],
                                            [52, 211, 153],
                                            [250, 204, 21],
                                            [251, 146, 60],
                                            [244, 114, 182],
                                            [192, 132, 252],
                                            [239, 68, 68],
                                        ] {
                                            let act = it.color == Some(rgb);
                                            let (r, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                                            ui.painter().rect_filled(r, 4.0, egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                                            if act {
                                                ui.painter().rect_stroke(r.expand(1.5), 5.0, egui::Stroke::new(2.0, egui::Color32::WHITE), egui::StrokeKind::Outside);
                                            }
                                            if resp.clicked() {
                                                it.color = Some(rgb);
                                            }
                                        }
                                    });
                                });
                            cl.clamp();
                        } else {
                            // ── CLUSTER / FRAME INSPECTOR ──
                            // Fix A: the box keeps its full natural height inside the scroll area.
                            let cluster_box = egui::Frame::NONE
                                .fill(egui::Color32::from_rgb(15, 21, 32))
                                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(56, 189, 248)))
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(egui::TextEdit::singleline(&mut cl.name).desired_width(140.0));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let del = egui::Button::new(
                                                egui::RichText::new("Delete").size(12.0).color(egui::Color32::WHITE),
                                            )
                                            .fill(egui::Color32::from_rgb(185, 28, 28))
                                            .corner_radius(6.0);
                                            if ui.add(del).clicked() {
                                                delete_cluster_id = Some(cid);
                                            }
                                        });
                                    });

                                    ui.add_space(8.0);
                                    // Layout: Free | Row | Column | Grid
                                    ui.label(
                                        egui::RichText::new("Layout")
                                            .size(12.5)
                                            .color(egui::Color32::from_rgb(148, 163, 184)),
                                    );
                                    ui.add_space(2.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let lw = ((ui.available_width() - 12.0) / 4.0).max(48.0);
                                        for lay in ClusterLayout::ALL {
                                            let active = cl.layout == lay;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(lay.label()).size(12.5).color(if active {
                                                    egui::Color32::from_rgb(10, 12, 16)
                                                } else {
                                                    egui::Color32::from_rgb(203, 213, 225)
                                                }),
                                            )
                                            .fill(if active { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgb(24, 30, 42) })
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2(lw, 26.0));
                                            if ui.add(btn).clicked() {
                                                cl.layout = lay;
                                            }
                                        }
                                    });
                                    if cl.layout == ClusterLayout::Grid {
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new("Columns").size(12.5));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                for cols in [3u8, 2u8] {
                                                    let active = cl.grid_cols == cols;
                                                    let btn = egui::Button::new(
                                                        egui::RichText::new(format!("{cols}")).size(12.0).strong().color(if active {
                                                            egui::Color32::from_rgb(10, 12, 16)
                                                        } else {
                                                            egui::Color32::from_rgb(203, 213, 225)
                                                        }),
                                                    )
                                                    .fill(if active { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgb(24, 30, 42) })
                                                    .corner_radius(6.0)
                                                    .min_size(egui::vec2(34.0, 22.0));
                                                    if ui.add(btn).clicked() {
                                                        cl.grid_cols = cols;
                                                    }
                                                }
                                            });
                                        });
                                    }
                                    if cl.layout != ClusterLayout::Free {
                                        ui.add_space(3.0);
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new("Gap").size(12.5));
                                            ui.add(egui::Slider::new(&mut cl.gap, 2.0..=24.0).suffix("px"));
                                        });
                                    }

                                    ui.add_space(6.0);
                                    // Frame Shape: Rounded | Tech | Circle | None
                                    ui.label(
                                        egui::RichText::new("Frame Shape")
                                            .size(12.5)
                                            .color(egui::Color32::from_rgb(148, 163, 184)),
                                    );
                                    ui.add_space(2.0);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let sw = ((ui.available_width() - 12.0) / 4.0).max(48.0);
                                        for shp in FrameShape::ALL {
                                            let active = cl.shape == shp;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(shp.label()).size(12.0).color(if active {
                                                    egui::Color32::from_rgb(10, 12, 16)
                                                } else {
                                                    egui::Color32::from_rgb(203, 213, 225)
                                                }),
                                            )
                                            .fill(if active { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgb(24, 30, 42) })
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2(sw, 26.0));
                                            if ui.add(btn).clicked() {
                                                cl.shape = shp;
                                                if shp == FrameShape::None {
                                                    cl.show_bg = false;
                                                    cl.show_border = false;
                                                } else if !cl.show_bg && !cl.show_border {
                                                    cl.show_bg = true;
                                                    cl.show_border = true;
                                                }
                                            }
                                        }
                                    });

                                    if cl.shape != FrameShape::None {
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Background").size(13.0));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ios_toggle(ui, &mut cl.show_bg);
                                        });
                                    });
                                    if cl.show_bg {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new("Opacity").size(12.5));
                                            let mut pct = (cl.bg_opacity * 100.0).round();
                                            if ui.add(egui::Slider::new(&mut pct, 10.0..=100.0).suffix("%")).changed() {
                                                cl.bg_opacity = pct / 100.0;
                                            }
                                        });
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(egui::RichText::new("Bg Color").size(12.5));
                                            ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                                            for &rgb in &[
                                                [12u8, 17, 28],
                                                [0, 0, 0],
                                                [24, 34, 54],
                                                [28, 16, 46],
                                                [14, 36, 36],
                                                [46, 18, 28],
                                                [241, 245, 249],
                                            ] {
                                                let act = cl.bg_color == rgb;
                                                let (r, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                                                ui.painter().rect_filled(r, 4.0, egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                                                ui.painter().rect_stroke(
                                                    r,
                                                    4.0,
                                                    egui::Stroke::new(if act { 2.0 } else { 1.0 }, if act { egui::Color32::from_rgb(56, 189, 248) } else { egui::Color32::from_rgba_unmultiplied(255, 255, 255, 60) }),
                                                    egui::StrokeKind::Inside,
                                                );
                                                if resp.clicked() {
                                                    cl.bg_color = rgb;
                                                }
                                            }
                                        });
                                    }

                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Border").size(13.0));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ios_toggle(ui, &mut cl.show_border);
                                        });
                                    });
                                    if cl.shape != FrameShape::Circle {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new("Radius").size(12.5));
                                            ui.add(egui::Slider::new(&mut cl.corner_radius, 0.0..=48.0).suffix("px"));
                                        });
                                    }
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Rotate").size(12.5));
                                        for deg in [0.0_f32, 90.0, 180.0, 270.0] {
                                            let act = (cl.rotation - deg).abs() < 1.0;
                                            if ui.selectable_label(act, format!("{deg:.0}°")).clicked() {
                                                cl.rotation = deg;
                                                cl.clamp_rotated_in_480();
                                            }
                                        }
                                    });
                                    let mut rot_v = cl.rotation;
                                    if ui.add(egui::Slider::new(&mut rot_v, 0.0..=359.0).suffix("°")).changed() {
                                        cl.rotation = snap_angle(rot_v);
                                        cl.clamp_rotated_in_480();
                                    }

                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new("Widgets in Frame (click to edit)")
                                            .size(12.5)
                                            .color(egui::Color32::from_rgb(148, 163, 184)),
                                    );
                                    ui.add_space(3.0);
                                    for it in &cl.items {
                                        let iid = it.id;
                                        let title = it.label_override.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(it.kind.label());
                                        ui.horizontal(|ui| {
                                            let btn = egui::Button::new(
                                                egui::RichText::new(title).size(13.5).color(egui::Color32::from_rgb(226, 232, 240)),
                                            )
                                            .fill(egui::Color32::from_rgb(22, 30, 44))
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2((ui.available_width() - 32.0).max(120.0), 26.0));
                                            if ui.add(btn).clicked() {
                                                sel_iid = Some(iid);
                                            }
                                            let del = egui::Button::new(
                                                egui::RichText::new("×").size(13.0).color(egui::Color32::from_rgb(248, 113, 113)),
                                            )
                                            .fill(egui::Color32::from_rgb(36, 22, 28))
                                            .corner_radius(6.0)
                                            .min_size(egui::vec2(24.0, 26.0));
                                            if ui.add(del).clicked() {
                                                delete_item_pair = Some((cid, iid));
                                            }
                                        });
                                    }
                                });
                            // Fix A: when the selected cluster changes, scroll so the very top of the
                            // Cluster settings box (Background / Bg Color / Border / Radius / Rotate) is visible.
                            if self.last_scrolled_cluster_id != Some(cid) {
                                cluster_box.response.scroll_to_me(Some(egui::Align::TOP));
                                self.last_scrolled_cluster_id = Some(cid);
                            }
                            cl.clamp();
                            // Final pass: keep the rotated bounding box inside 480x480 (cl.clamp() is
                            // rotation-unaware and may push a rotated cluster back out).
                            cl.clamp_rotated_in_480();
                        }
                    }
                }

                if let Some(dcid) = delete_cluster_id {
                    screen.remove_cluster(dcid);
                    sel_cid = None;
                    sel_iid = None;
                }
                if let Some((dcid, diid)) = delete_item_pair {
                    screen.remove_item_from_cluster(dcid, diid);
                    sel_iid = None;
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // 4. ADD WIDGET — unified Clock + all PC sensors, larger 13.5-14px readable font
                ui.label(
                    egui::RichText::new("ADD WIDGET")
                        .size(13.5)
                        .strong()
                        .color(egui::Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(6.0);
                let col_w = ((ui.available_width() - 6.0) * 0.5).floor().max(110.0);
                for row in ClusterItemKind::ALL.chunks(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for &kind in row {
                            let c = kind.default_color();
                            let btn = egui::Button::new(
                                egui::RichText::new(format!("+ {}", kind.label()))
                                    .size(13.5)
                                    .color(egui::Color32::from_rgb(241, 245, 249)),
                            )
                            .fill(egui::Color32::from_rgb(22, 28, 40))
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], 95)))
                            .corner_radius(7.0)
                            .min_size(egui::vec2(col_w, 30.0));
                            if ui.add(btn).clicked() {
                                let cid = match sel_cid.filter(|id| screen.clusters.iter().any(|cl| cl.id == *id)) {
                                    Some(id) => id,
                                    None => {
                                        let new_cid = screen.add_cluster();
                                        sel_cid = Some(new_cid);
                                        new_cid
                                    }
                                };
                                if let Some(new_iid) = screen.add_item_to_cluster(cid, kind) {
                                    sel_cid = Some(cid);
                                    sel_iid = Some(new_iid);
                                }
                            }
                        }
                    });
                    ui.add_space(5.0);
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                // 5. BACKDROP & FONT
                section_label(ui, "BACKDROP & FONT");
                let btn_w = ((ui.available_width() - 8.0) * 0.5).max(116.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let pick_btn = egui::Button::new(
                        egui::RichText::new("Image / GIF").size(13.0).color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(24, 30, 42))
                    .corner_radius(8.0)
                    .min_size(egui::vec2(btn_w, 30.0));
                    if ui.add(pick_btn).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Image / GIF", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
                            .pick_file()
                        {
                            if let Ok(name) = import_background(&path) {
                                screen.background = Some(name);
                            }
                        }
                    }

                    let def_btn = egui::Button::new(
                        egui::RichText::new("Default").size(13.0).color(egui::Color32::from_rgb(203, 213, 225)),
                    )
                    .fill(egui::Color32::from_rgb(24, 30, 42))
                    .corner_radius(8.0)
                    .min_size(egui::vec2(btn_w, 30.0));
                    if ui.add(def_btn).clicked() {
                        screen.background = None;
                    }
                });
                ui.add_space(6.0);
                let cur_font = if screen.clock_font.is_empty() {
                    "Segoe UI".to_string()
                } else {
                    screen.clock_font.clone()
                };
                egui::ComboBox::from_id_salt("v2_font_combo")
                    .width(ui.available_width())
                    .selected_text(cur_font)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(screen.clock_font.is_empty(), "Segoe UI").clicked() {
                            screen.clock_font.clear();
                            screen.date_font.clear();
                        }
                        for (label, id) in &fonts {
                            if ui.selectable_label(screen.clock_font == *id, label).clicked() {
                                screen.clock_font = id.clone();
                                screen.date_font = id.clone();
                            }
                        }
                    });
            });

        self.selected_cluster_id = sel_cid;
        self.selected_item_id = sel_iid;
        if sel_cid.is_none() {
            // Deselected: selecting a cluster again later re-scrolls to the top of its settings.
            self.last_scrolled_cluster_id = None;
        }
    }

    fn studio_tab_mix_v2(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let screen_ids: Vec<u64> = self.config.screens.iter().map(|s| s.id).collect();
        let mut refreshed = 0usize;
        for &sid in &screen_ids {
            if self.ensure_screen_thumb(&ctx, sid) {
                refreshed += 1;
                if refreshed >= 2 {
                    ctx.request_repaint();
                    break;
                }
            }
        }

        let footer_h = if self.config.mix_enabled { 46.0 } else { 0.0 };
        let scroll_h = (ui.available_height() - footer_h - 4.0).max(160.0);

        egui::ScrollArea::vertical()
            .id_salt("v2_mix_scroll")
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // 1. Master Auto-Cycle toggle
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Auto-Cycle")
                            .size(13.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let before = self.config.mix_enabled;
                        ios_toggle(ui, &mut self.config.mix_enabled);
                        if before != self.config.mix_enabled {
                            self.mix_started = Instant::now();
                            self.mix_position = 0;
                            if self.config.mix_enabled {
                                if let Some(&first) = self.mix_ids().first() {
                                    self.displayed_id = first;
                                }
                            }
                        }
                    });
                });

                ui.add_space(12.0);
                // 2. Interval selector: 15s / 30s / 1m / 5m + compact custom slider
                section_label(ui, "INTERVAL");
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let chip_w = ((ui.available_width() - 18.0) / 4.0).floor().max(54.0);
                    for (secs, label) in [(15u32, "15s"), (30, "30s"), (60, "1m"), (300, "5m")] {
                        let active = self.config.mix_interval_secs == secs;
                        let btn = egui::Button::new(
                            egui::RichText::new(label)
                                .size(12.0)
                                .strong()
                                .color(if active {
                                    egui::Color32::from_rgb(10, 12, 16)
                                } else {
                                    egui::Color32::from_rgb(203, 213, 225)
                                }),
                        )
                        .fill(if active {
                            egui::Color32::from_rgb(56, 189, 248)
                        } else {
                            egui::Color32::from_rgb(24, 30, 42)
                        })
                        .corner_radius(7.0)
                        .min_size(egui::vec2(chip_w, 26.0));
                        if ui.add(btn).clicked() {
                            self.config.mix_interval_secs = secs;
                            self.mix_started = Instant::now();
                        }
                    }
                });
                ui.add_space(6.0);
                ui.add(
                    egui::Slider::new(&mut self.config.mix_interval_secs, 5..=300)
                        .suffix("s"),
                );

                ui.add_space(12.0);
                // 3. Playback order: Sequential | Shuffle
                section_label(ui, "ORDER");
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(17, 22, 34))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16)))
                    .corner_radius(9.0)
                    .inner_margin(egui::Margin::same(3))
                    .show(ui, |ui| {
                        let seg_w = ((ui.available_width() - 4.0) * 0.5).floor().max(110.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (is_shuffle, lbl) in [
                                (false, "Sequential"),
                                (true, "Shuffle"),
                            ] {
                                let active = self.config.mix_shuffle == is_shuffle;
                                let btn = egui::Button::new(
                                    egui::RichText::new(lbl)
                                        .size(12.0)
                                        .strong()
                                        .color(if active {
                                            egui::Color32::from_rgb(56, 189, 248)
                                        } else {
                                            egui::Color32::from_rgb(148, 163, 184)
                                        }),
                                )
                                .fill(if active {
                                    egui::Color32::from_rgb(19, 38, 56)
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .corner_radius(7.0)
                                .min_size(egui::vec2(seg_w, 26.0));
                                if ui.add(btn).clicked() {
                                    self.config.mix_shuffle = is_shuffle;
                                }
                            }
                        });
                    });

                ui.add_space(12.0);
                // 4. Screen Playlist Grid (2 columns, real cached thumbnails + order badge)
                section_label(ui, "SCREEN PLAYLIST");
                let mut order_map = std::collections::HashMap::new();
                let mut ord = 1usize;
                for s in &self.config.screens {
                    if s.include_in_mix {
                        order_map.insert(s.id, ord);
                        ord += 1;
                    }
                }
                let avail = ui.available_width().max(240.0);
                let gap = 8.0_f32;
                let card_w = ((avail - gap - 2.0) * 0.5).floor().max(112.0);
                let img_sz = (card_w - 14.0).max(90.0);
                let screen_list: Vec<(usize, u64, String, bool)> = self
                    .config
                    .screens
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (i, s.id, s.name.clone(), s.include_in_mix))
                    .collect();
                let mut toggle_idx: Option<usize> = None;
                let mut add_mix_screen = false;
                let mut items: Vec<Option<(usize, u64, String, bool)>> =
                    screen_list.into_iter().map(Some).collect();
                items.push(None); // Trailing "+ Add Screen" card

                for row in items.chunks(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for item in row {
                            let Some(&(idx, sid, ref name, included)) = item.as_ref() else {
                                // Dashed-border "+ Add Screen" card
                                let card_h = img_sz + 36.0;
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(img_sz + 12.0, card_h),
                                    egui::Sense::click(),
                                );
                                let fill = if resp.hovered() {
                                    egui::Color32::from_rgb(20, 32, 46)
                                } else {
                                    egui::Color32::from_rgb(15, 20, 30)
                                };
                                ui.painter().rect_filled(rect, 10.0, fill);
                                // Draw clean dashed perimeter
                                let dash_col = if resp.hovered() {
                                    egui::Color32::from_rgb(56, 189, 248)
                                } else {
                                    egui::Color32::from_rgba_unmultiplied(148, 163, 184, 110)
                                };
                                let st = egui::Stroke::new(1.5, dash_col);
                                let step = 10.0_f32;
                                let dash = 5.0_f32;
                                let mut x = rect.left() + 8.0;
                                while x < rect.right() - 8.0 {
                                    let x2 = (x + dash).min(rect.right() - 8.0);
                                    ui.painter().line_segment([egui::pos2(x, rect.top() + 1.0), egui::pos2(x2, rect.top() + 1.0)], st);
                                    ui.painter().line_segment([egui::pos2(x, rect.bottom() - 1.0), egui::pos2(x2, rect.bottom() - 1.0)], st);
                                    x += step;
                                }
                                let mut y = rect.top() + 8.0;
                                while y < rect.bottom() - 8.0 {
                                    let y2 = (y + dash).min(rect.bottom() - 8.0);
                                    ui.painter().line_segment([egui::pos2(rect.left() + 1.0, y), egui::pos2(rect.left() + 1.0, y2)], st);
                                    ui.painter().line_segment([egui::pos2(rect.right() - 1.0, y), egui::pos2(rect.right() - 1.0, y2)], st);
                                    y += step;
                                }
                                ui.painter().text(
                                    egui::pos2(rect.center().x, rect.center().y - 10.0),
                                    egui::Align2::CENTER_CENTER,
                                    "+",
                                    egui::FontId::proportional(24.0),
                                    dash_col,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.center().x, rect.center().y + 14.0),
                                    egui::Align2::CENTER_CENTER,
                                    "+ Add Screen",
                                    egui::FontId::proportional(11.5),
                                    if resp.hovered() {
                                        egui::Color32::from_rgb(56, 189, 248)
                                    } else {
                                        egui::Color32::from_rgb(148, 163, 184)
                                    },
                                );
                                if resp.clicked() {
                                    add_mix_screen = true;
                                }
                                continue;
                            };
                            let badge_num = order_map.get(&sid).copied();
                            let stroke = if included {
                                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(56, 189, 248))
                            } else {
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 18))
                            };
                            let fill = if included {
                                egui::Color32::from_rgb(18, 34, 48)
                            } else {
                                egui::Color32::from_rgb(18, 23, 34)
                            };
                            let resp = egui::Frame::NONE
                                .fill(fill)
                                .stroke(stroke)
                                .corner_radius(10.0)
                                .inner_margin(egui::Margin::same(6))
                                .show(ui, |ui| {
                                    ui.set_width(img_sz);
                                    ui.vertical(|ui| {
                                        let (img_rect, _) = ui.allocate_exact_size(egui::vec2(img_sz, img_sz), egui::Sense::hover());
                                        if let Some((_, tex)) = self.screen_thumbs.get(&sid) {
                                            egui::Image::new((tex.id(), egui::vec2(img_sz, img_sz)))
                                                .corner_radius(6.0)
                                                .paint_at(ui, img_rect);
                                        } else {
                                            ui.painter().rect_filled(img_rect, 6.0, egui::Color32::from_rgb(24, 30, 42));
                                        }
                                        // Top-right circular order badge when selected
                                        if let Some(n) = badge_num {
                                            let center = egui::pos2(img_rect.right() - 12.0, img_rect.top() + 12.0);
                                            ui.painter().circle_filled(center, 10.0, egui::Color32::from_rgb(56, 189, 248));
                                            ui.painter().text(
                                                center,
                                                egui::Align2::CENTER_CENTER,
                                                n.to_string(),
                                                egui::FontId::proportional(11.0),
                                                egui::Color32::from_rgb(10, 12, 16),
                                            );
                                        }
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            let mut checked = included;
                                            if ui.checkbox(&mut checked, "").changed() {
                                                toggle_idx = Some(idx);
                                            }
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(name)
                                                        .size(11.5)
                                                        .color(if included {
                                                            egui::Color32::WHITE
                                                        } else {
                                                            egui::Color32::from_rgb(148, 163, 184)
                                                        }),
                                                )
                                                .truncate(),
                                            );
                                        });
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());
                            if resp.clicked() {
                                toggle_idx = Some(idx);
                            }
                        }
                    });
                    ui.add_space(8.0);
                }

                if let Some(idx) = toggle_idx {
                    if let Some(screen) = self.config.screens.get_mut(idx) {
                        screen.include_in_mix = !screen.include_in_mix;
                    }
                }
                if add_mix_screen {
                    let id = self.config.allocate_id();
                    let mut screen = Screen::stats(id);
                    screen.background = None;
                    screen.include_in_mix = true;
                    screen.name = format!("{} {}", "Screen", self.config.screens.len() + 1);
                    self.config.screens.push(screen);
                    self.config.selected_id = id;
                    if !self.config.mix_enabled {
                        self.displayed_id = id;
                    }
                    self.rename_buffer = self.config.screens[self.config.selected_index()].name.clone();
                    self.selected_target = None;
                }
                if self.mix_ids().len() < 2 {
                    ui.label(
                        egui::RichText::new("Select at least 2 screens to cycle")
                        .size(11.0)
                        .color(egui::Color32::from_rgb(100, 116, 139)),
                    );
                }
            });

        // Footer live status bar when Mix is ON
        if self.config.mix_enabled {
            let ids = self.mix_ids();
            let total = ids.len();
            let pos = ids
                .iter()
                .position(|&id| id == self.displayed_id)
                .map(|p| p + 1)
                .unwrap_or(1)
                .min(total.max(1));
            let rem = self.mix_remaining.ceil() as u32;
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let status_txt = if total <= 1 {
                    "Select 2+ screens to cycle".to_string()
                } else {
                    format!(
                        "{pos} / {total} · {} {rem}s",
                        "Next in"
                    )
                };
                ui.label(
                    egui::RichText::new(status_txt)
                        .size(11.5)
                        .color(egui::Color32::from_rgb(148, 163, 184)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let next_btn = egui::Button::new(
                        egui::RichText::new("⏭ Next")
                            .size(11.5)
                            .strong()
                            .color(egui::Color32::from_rgb(56, 189, 248)),
                    )
                    .fill(egui::Color32::from_rgb(19, 38, 56))
                    .corner_radius(7.0)
                    .min_size(egui::vec2(72.0, 24.0));
                    if ui.add_enabled(total > 1, next_btn).clicked() {
                        self.output.mix_skip.fetch_add(1, Ordering::SeqCst);
                    }
                });
            });
        }
    }

    fn studio_tab_device_v2(&mut self, ui: &mut egui::Ui) {
        let old_brightness = self.config.brightness;
        let old_angle = self.config.angle;
        egui::ScrollArea::vertical()
            .id_salt("v2_device_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                section_label(ui, "ROTATION (PHYSICAL LCD)");
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for deg in [0u16, 90, 180, 270] {
                        let active = self.config.angle == deg;
                        let btn = egui::Button::new(
                            egui::RichText::new(format!("{deg}°"))
                                .size(12.5)
                                .strong()
                                .color(if active {
                                    egui::Color32::from_rgb(10, 12, 16)
                                } else {
                                    egui::Color32::from_rgb(203, 213, 225)
                                }),
                        )
                        .fill(if active {
                            egui::Color32::from_rgb(56, 189, 248)
                        } else {
                            egui::Color32::from_rgb(24, 30, 42)
                        })
                        .corner_radius(7.0)
                        .min_size(egui::vec2(60.0, 28.0));
                        if ui.add(btn).clicked() {
                            self.config.angle = deg;
                        }
                    }
                });

                ui.add_space(14.0);
                section_label(ui, "BRIGHTNESS");
                ui.add(egui::Slider::new(&mut self.config.brightness, 0..=100).suffix("%"));
                if old_brightness != self.config.brightness || old_angle != self.config.angle {
                    self.usb
                        .brightness
                        .store(self.config.brightness, Ordering::SeqCst);
                    self.usb.angle.store(self.config.angle, Ordering::SeqCst);
                    self.usb.settings_dirty.store(true, Ordering::SeqCst);
                }



                ui.add_space(14.0);
                // Beginner-friendly FPS Target Picker (Auto vs Pick App)
                section_label(ui, "FPS TARGET");
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgb(17, 22, 34))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16)))
                    .corner_radius(9.0)
                    .inner_margin(egui::Margin::same(3))
                    .show(ui, |ui| {
                        let seg_w = ((ui.available_width() - 4.0) * 0.5).floor().max(110.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let auto_active = !self.fps_pick_mode && self.config.fps_apps.is_empty();
                            let auto_btn = egui::Button::new(
                                egui::RichText::new("Auto")
                                    .size(12.0)
                                    .strong()
                                    .color(if auto_active {
                                        egui::Color32::from_rgb(56, 189, 248)
                                    } else {
                                        egui::Color32::from_rgb(148, 163, 184)
                                    }),
                            )
                            .fill(if auto_active {
                                egui::Color32::from_rgb(19, 38, 56)
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .corner_radius(7.0)
                            .min_size(egui::vec2(seg_w, 26.0));
                            if ui.add(auto_btn).clicked() {
                                self.fps_pick_mode = false;
                                self.config.fps_apps.clear();
                            }

                            let pick_active = !auto_active;
                            let pick_btn = egui::Button::new(
                                egui::RichText::new("Pick App")
                                    .size(12.0)
                                    .strong()
                                    .color(if pick_active {
                                        egui::Color32::from_rgb(56, 189, 248)
                                    } else {
                                        egui::Color32::from_rgb(148, 163, 184)
                                    }),
                            )
                            .fill(if pick_active {
                                egui::Color32::from_rgb(19, 38, 56)
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .corner_radius(7.0)
                            .min_size(egui::vec2(seg_w, 26.0));
                            if ui.add(pick_btn).clicked() {
                                self.fps_pick_mode = true;
                                self.fps_app_choices = fps::windowed_applications();
                            }
                        });
                    });

                ui.add_space(6.0);
                if !self.fps_pick_mode && self.config.fps_apps.is_empty() {
                    ui.label(
                        egui::RichText::new("Auto: automatically detects the game currently being played (foreground window).")
                        .size(11.0)
                        .color(egui::Color32::from_rgb(148, 163, 184)),
                    );
                } else {
                    // Pinned apps bar + Clear chip
                    if !self.config.fps_apps.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                            let mut remove_exe: Option<String> = None;
                            for saved in &self.config.fps_apps {
                                let chip = egui::Button::new(
                                    egui::RichText::new(format!("{saved} ✕"))
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(56, 189, 248)),
                                )
                                .fill(egui::Color32::from_rgb(19, 38, 56))
                                .corner_radius(6.0);
                                if ui.add(chip).clicked() {
                                    remove_exe = Some(saved.clone());
                                }
                            }
                            if let Some(ex) = remove_exe {
                                self.config.fps_apps.retain(|s| !s.eq_ignore_ascii_case(&ex));
                            }
                            let clear_btn = egui::Button::new(
                                egui::RichText::new("✕ Clear")
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(248, 113, 113)),
                            )
                            .fill(egui::Color32::from_rgba_unmultiplied(248, 113, 113, 22))
                            .corner_radius(6.0);
                            if ui.add(clear_btn).clicked() {
                                self.config.fps_apps.clear();
                                self.fps_pick_mode = false;
                            }
                        });
                        ui.add_space(6.0);
                    }

                    // Filter + Refresh row
                    ui.horizontal(|ui| {
                        let filter_w = (ui.available_width() - 36.0).max(120.0);
                        ui.add_sized(
                            egui::vec2(filter_w, 26.0),
                            egui::TextEdit::singleline(&mut self.fps_filter)
                                .hint_text("Filter running apps..."),
                        );
                        let ref_btn = egui::Button::new(
                            egui::RichText::new("↻").size(13.0).color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(24, 30, 42))
                        .corner_radius(7.0)
                        .min_size(egui::vec2(28.0, 26.0));
                        if ui
                            .add(ref_btn)
                            .on_hover_text("Refresh running apps")
                            .clicked()
                        {
                            self.fps_app_choices = fps::windowed_applications();
                        }
                    });
                    ui.add_space(6.0);

                    // Clickable list of running windowed apps/games
                    let filter_lc = self.fps_filter.trim().to_lowercase();
                    egui::Frame::NONE
                        .fill(egui::Color32::from_rgb(15, 20, 30))
                        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 16)))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("v2_fps_apps_list")
                                .max_height(136.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let mut shown = 0usize;
                                    for (exe, title) in self.fps_app_choices.clone() {
                                        if !filter_lc.is_empty()
                                            && !exe.to_lowercase().contains(&filter_lc)
                                            && !title.to_lowercase().contains(&filter_lc)
                                        {
                                            continue;
                                        }
                                        shown += 1;
                                        let pinned = self
                                            .config
                                            .fps_apps
                                            .iter()
                                            .any(|s| s.eq_ignore_ascii_case(&exe));
                                        let display = if title.is_empty() || title.eq_ignore_ascii_case(&exe) {
                                            exe.clone()
                                        } else {
                                            format!("{title} ({exe})")
                                        };
                                        let row_btn = egui::Button::new(
                                            egui::RichText::new(display)
                                                .size(11.5)
                                                .color(if pinned {
                                                    egui::Color32::from_rgb(56, 189, 248)
                                                } else {
                                                    egui::Color32::from_rgb(203, 213, 225)
                                                }),
                                        )
                                        .fill(if pinned {
                                            egui::Color32::from_rgb(19, 38, 56)
                                        } else {
                                            egui::Color32::TRANSPARENT
                                        })
                                        .corner_radius(6.0)
                                        .min_size(egui::vec2(ui.available_width(), 24.0));
                                        if ui.add(row_btn).clicked() {
                                            if pinned {
                                                self.config.fps_apps.retain(|s| !s.eq_ignore_ascii_case(&exe));
                                            } else {
                                                self.config.fps_apps.push(exe);
                                            }
                                        }
                                    }
                                    if shown == 0 {
                                        ui.label(
                                            egui::RichText::new("No matching windowed apps found.")
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(100, 116, 139)),
                                        );
                                    }
                                });
                        });
                    ui.add_space(6.0);
                    let browse_btn = egui::Button::new(
                        egui::RichText::new("+ Browse .exe...")
                            .size(11.5)
                            .color(egui::Color32::from_rgb(148, 163, 184)),
                    )
                    .fill(egui::Color32::from_rgb(24, 30, 42))
                    .corner_radius(7.0);
                    if ui.add(browse_btn).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Applications", &["exe"])
                            .pick_file()
                        {
                            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                                let name = name.to_string();
                                if !self.config.fps_apps.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                                    self.config.fps_apps.push(name);
                                }
                            }
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Tip: Launch the game, pick it above or click + Browse .exe... to save it. If FPS stays --, run CoreLCD as Admin (anti-cheat / older DX9-OpenGL games may block ETW).")
                        .size(10.5)
                        .color(egui::Color32::from_rgb(148, 163, 184)),
                    );
                }

                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Start with Windows")
                            .size(12.5)
                            .color(egui::Color32::from_rgb(226, 232, 240)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut st = self.config.startup;
                        if ios_toggle(ui, &mut st).changed() {
                            self.config.startup = st;
                            let _ = system::set_startup(st);
                        }
                    });
                });
            });
    }

    fn ensure_screen_thumb(&mut self, ctx: &egui::Context, screen_id: u64) -> bool {
        let Some(screen) = self.config.screens.iter().find(|s| s.id == screen_id).cloned() else {
            return false;
        };
        let key = serde_json::to_string(&screen).unwrap_or_default();
        if let Some((cached_key, _)) = self.screen_thumbs.get(&screen_id) {
            if cached_key == &key {
                return false;
            }
        }
        let snap = self.sensors.lock().map(|g| g.clone()).unwrap_or_default();
        let (pixmap, _) = self.renderer.render(&screen, &snap, false, self.started);
        let dst_sz = 160usize;
        let src_w = pixmap.width() as usize;
        let src = pixmap.data();
        let mut rgba = vec![0u8; dst_sz * dst_sz * 4];
        for dy in 0..dst_sz {
            for dx in 0..dst_sz {
                let mut r = 0u32;
                let mut g = 0u32;
                let mut b = 0u32;
                for oy in 0..3 {
                    let sy = dy * 3 + oy;
                    for ox in 0..3 {
                        let sx = dx * 3 + ox;
                        let idx = (sy * src_w + sx) * 4;
                        r += src[idx] as u32;
                        g += src[idx + 1] as u32;
                        b += src[idx + 2] as u32;
                    }
                }
                let out = (dy * dst_sz + dx) * 4;
                rgba[out] = (r / 9) as u8;
                rgba[out + 1] = (g / 9) as u8;
                rgba[out + 2] = (b / 9) as u8;
                rgba[out + 3] = 255;
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([dst_sz, dst_sz], &rgba);
        let tex = ctx.load_texture(
            format!("screen-thumb-{screen_id}"),
            img,
            egui::TextureOptions::LINEAR,
        );
        self.screen_thumbs.insert(screen_id, (key, tex));
        true
    }

    fn ensure_style_thumb(&mut self, ctx: &egui::Context, style: WidgetStyle) {
        if self.style_thumbs.contains_key(&style) {
            return;
        }
        let mut screen = Screen::clock(9999);
        screen.kind = ScreenKind::Stats;
        screen.apply_widget_style(style);
        // Always render style gallery thumbnails with their native default Aurora backdrop
        screen.background = None;

        let mut snap = sensors::Snapshot::default();
        snap.values.insert(Metric::CpuUsage, Some(42.0));
        snap.values.insert(Metric::CpuTemp, Some(52.0));
        snap.values.insert(Metric::CpuFreq, Some(4200.0));
        snap.values.insert(Metric::GpuUsage, Some(36.0));
        snap.values.insert(Metric::GpuTemp, Some(46.0));
        snap.values.insert(Metric::GpuMemoryUsed, Some(3.8));
        snap.values.insert(Metric::RamUsage, Some(38.0));
        snap.values.insert(Metric::RamUsed, Some(9.3));
        snap.values.insert(Metric::CpuFanRpm, Some(923.0));
        snap.values.insert(Metric::Fps, Some(144.0));
        snap.values.insert(Metric::NetDown, Some(12.4));
        snap.values.insert(Metric::NetUp, Some(0.87));

        let (pixmap, _) = self.renderer.render(&screen, &snap, false, self.started);
        let dst_sz = 160usize;
        let src_w = pixmap.width() as usize;
        let src = pixmap.data();
        let mut rgba = vec![0u8; dst_sz * dst_sz * 4];
        for dy in 0..dst_sz {
            for dx in 0..dst_sz {
                let mut r = 0u32;
                let mut g = 0u32;
                let mut b = 0u32;
                for oy in 0..3 {
                    let sy = dy * 3 + oy;
                    for ox in 0..3 {
                        let sx = dx * 3 + ox;
                        let idx = (sy * src_w + sx) * 4;
                        r += src[idx] as u32;
                        g += src[idx + 1] as u32;
                        b += src[idx + 2] as u32;
                    }
                }
                let out = (dy * dst_sz + dx) * 4;
                rgba[out] = (r / 9) as u8;
                rgba[out + 1] = (g / 9) as u8;
                rgba[out + 2] = (b / 9) as u8;
                rgba[out + 3] = 255;
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([dst_sz, dst_sz], &rgba);
        let tex = ctx.load_texture(
            format!("style-thumb-{style:?}"),
            img,
            egui::TextureOptions::LINEAR,
        );
        self.style_thumbs.insert(style, tex);
    }

    fn studio_tab_styles(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for grp in StyleGroup::ALL {
                let active = self.style_group == grp;
                let btn = egui::Button::new(
                    egui::RichText::new(grp.label())
                        .size(11.8)
                        .strong()
                        .color(if active {
                            egui::Color32::from_rgb(10, 12, 16)
                        } else {
                            egui::Color32::from_rgb(203, 213, 225)
                        }),
                )
                .fill(if active {
                    egui::Color32::from_rgb(56, 189, 248)
                } else {
                    egui::Color32::from_rgb(24, 30, 42)
                })
                .corner_radius(99.0);
                if ui.add(btn).clicked() {
                    self.style_group = grp;
                }
            }
        });
        ui.add_space(10.0);

        let sel = self.config.selected_index();
        if self.style_group == StyleGroup::Custom {
            let ctx = ui.ctx().clone();
            let preset_ids: Vec<u64> = self.config.custom_presets.iter().map(|p| p.id).collect();
            let mut generated = 0usize;
            for &pid in &preset_ids {
                if self.ensure_custom_thumb(&ctx, pid) {
                    generated += 1;
                    if generated >= 4 {
                        ctx.request_repaint();
                        break;
                    }
                }
            }
            self.custom_thumbs.retain(|id, _| preset_ids.contains(id));

            let mut apply_preset: Option<u64> = None;
            let mut delete_preset: Option<u64> = None;
            let mut save_now = false;

            egui::ScrollArea::vertical()
                .id_salt("tab_custom_grid")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let avail = ui.available_width().max(320.0);
                    let gap = 10.0;
                    let col_w = ((avail - gap - 4.0) * 0.5).floor().max(144.0);
                    let inner_w = (col_w - 14.0).max(120.0);

                    // Top "+ Save Current" quick action button
                    let save_card = egui::Button::new(
                        egui::RichText::new("+ Save Current Screen to Custom")
                            .size(12.5)
                            .strong()
                            .color(egui::Color32::from_rgb(52, 211, 153)),
                    )
                    .fill(egui::Color32::from_rgb(16, 36, 34))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(52, 211, 153)))
                    .corner_radius(9.0)
                    .min_size(egui::vec2(avail - 4.0, 34.0));
                    if ui.add(save_card).clicked() {
                        save_now = true;
                    }
                    ui.add_space(10.0);

                    if self.config.custom_presets.is_empty() {
                        ui.label(
                            egui::RichText::new("No custom presets saved yet. Design your screen with Frames & Widgets, then click Save Custom.")
                            .size(12.5)
                            .color(egui::Color32::from_rgb(148, 163, 184)),
                        );
                    } else {
                        for row in preset_ids.chunks(2) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for &pid in row {
                                    let name = self
                                        .config
                                        .custom_presets
                                        .iter()
                                        .find(|p| p.id == pid)
                                        .map(|p| p.name.clone())
                                        .unwrap_or_default();
                                    let resp = egui::Frame::NONE
                                        .fill(egui::Color32::from_rgb(18, 23, 34))
                                        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 24)))
                                        .corner_radius(11.0)
                                        .inner_margin(egui::Margin::same(7))
                                        .show(ui, |ui| {
                                            ui.set_width(inner_w);
                                            ui.vertical(|ui| {
                                                if let Some((_, tex)) = self.custom_thumbs.get(&pid) {
                                                    ui.add(egui::Image::new((tex.id(), egui::vec2(inner_w, inner_w))).corner_radius(7.0));
                                                } else {
                                                    let (r, _) = ui.allocate_exact_size(egui::vec2(inner_w, inner_w), egui::Sense::hover());
                                                    ui.painter().rect_filled(r, 7.0, egui::Color32::from_rgb(24, 30, 42));
                                                }
                                                ui.add_space(6.0);
                                                ui.horizontal(|ui| {
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(&name).strong().size(12.0).color(egui::Color32::WHITE),
                                                        )
                                                        .truncate(),
                                                    );
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        let del_btn = egui::Button::new(
                                                            egui::RichText::new("×").size(12.0).color(egui::Color32::from_rgb(248, 113, 113)),
                                                        )
                                                        .fill(egui::Color32::from_rgb(38, 20, 26))
                                                        .corner_radius(5.0)
                                                        .min_size(egui::vec2(20.0, 20.0));
                                                        if ui.add(del_btn).on_hover_text("Delete").clicked() {
                                                            delete_preset = Some(pid);
                                                        }
                                                    });
                                                });
                                            });
                                        })
                                        .response
                                        .interact(egui::Sense::click());
                                    if resp.clicked() {
                                        apply_preset = Some(pid);
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button(egui::RichText::new("Delete Custom Preset").color(egui::Color32::from_rgb(248, 113, 113))).clicked() {
                                            delete_preset = Some(pid);
                                            ui.close_menu();
                                        }
                                    });
                                }
                            });
                            ui.add_space(10.0);
                        }
                    }
                });

            if save_now {
                if let Some(screen) = self.config.screens.get_mut(sel) {
                    screen.ensure_editable_clusters();
                }
                if let Some(screen) = self.config.screens.get(sel).cloned() {
                    let count = self.config.custom_presets.len() + 1;
                    self.config.save_custom_preset(&screen, format!("Custom {count}"));
                    self.selected_cluster_id = screen.clusters.first().map(|c| c.id);
                    self.selected_item_id = None;
                }
            }
            if let Some(pid) = apply_preset {
                if let Some(preset) = self.config.custom_presets.iter().find(|p| p.id == pid).cloned() {
                    if let Some(screen) = self.config.screens.get_mut(sel) {
                        let keep_id = screen.id;
                        let keep_name = screen.name.clone();
                        let keep_mix = screen.include_in_mix;
                        *screen = preset.screen;
                        screen.id = keep_id;
                        screen.name = keep_name;
                        screen.include_in_mix = keep_mix;
                        screen.ensure_editable_clusters();
                        self.selected_cluster_id = screen.clusters.first().map(|c| c.id);
                        self.selected_item_id = None;
                    }
                }
            }
            if let Some(pid) = delete_preset {
                self.config.delete_custom_preset(pid);
                self.custom_thumbs.remove(&pid);
            }
            return;
        }

        let current_style = self
            .config
            .screens
            .get(sel)
            .map(|s| s.widget_style)
            .unwrap_or(WidgetStyle::Classic);
        let styles: Vec<WidgetStyle> = WidgetStyle::ALL
            .iter()
            .copied()
            .filter(|st| self.style_group == StyleGroup::All || st.group() == self.style_group)
            .collect();

        // Lazily render up to 4 thumbnails per frame using each style's native default backdrop
        let ctx = ui.ctx().clone();
        let mut generated = 0usize;
        for st in &styles {
            if !self.style_thumbs.contains_key(st) {
                self.ensure_style_thumb(&ctx, *st);
                generated += 1;
                if generated >= 4 {
                    ctx.request_repaint();
                    break;
                }
            }
        }

        let mut picked: Option<WidgetStyle> = None;
        egui::ScrollArea::vertical()
            .id_salt("tab_styles_grid")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let avail = ui.available_width().max(320.0);
                let gap = 10.0;
                let col_w = ((avail - gap - 4.0) * 0.5).floor().max(144.0);
                let inner_w = (col_w - 14.0).max(120.0);

                for row in styles.chunks(2) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for &st in row {
                            let active = st == current_style;
                            let (c1, c2) = st.swatch_colors();
                            let stroke = if active {
                                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(56, 189, 248))
                            } else {
                                egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20))
                            };
                            let bg = if active {
                                egui::Color32::from_rgb(18, 34, 48)
                            } else {
                                egui::Color32::from_rgb(18, 23, 34)
                            };
                            let frame_resp = egui::Frame::NONE
                                .fill(bg)
                                .stroke(stroke)
                                .corner_radius(11.0)
                                .inner_margin(egui::Margin::same(7))
                                .show(ui, |ui| {
                                    ui.set_width(inner_w);
                                    ui.vertical(|ui| {
                                        if let Some(tex) = self.style_thumbs.get(&st) {
                                            let img = egui::Image::new((tex.id(), egui::vec2(inner_w, inner_w)))
                                                .corner_radius(7.0);
                                            ui.add(img);
                                        } else {
                                            let (rect, _) = ui.allocate_exact_size(egui::vec2(inner_w, inner_w), egui::Sense::hover());
                                            ui.painter().rect_filled(rect, 7.0, egui::Color32::from_rgb(c1[0], c1[1], c1[2]));
                                            ui.painter().rect_filled(
                                                egui::Rect::from_min_max(
                                                    egui::pos2(rect.left(), rect.bottom() - 8.0),
                                                    rect.max,
                                                ),
                                                4.0,
                                                egui::Color32::from_rgb(c2[0], c2[1], c2[2]),
                                            );
                                        }
                                        ui.add_space(6.0);
                                        ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(st.label())
                                                        .strong()
                                                        .size(12.0)
                                                        .color(if active {
                                                            egui::Color32::from_rgb(56, 189, 248)
                                                        } else {
                                                            egui::Color32::WHITE
                                                        }),
                                                )
                                                .truncate(),
                                            );
                                        });
                                    });
                                })
                                .response
                                .interact(egui::Sense::click())
                                .on_hover_text(st.short_desc());
                            if frame_resp.clicked() {
                                picked = Some(st);
                            }
                        }
                    });
                    ui.add_space(10.0);
                }
            });

        if let Some(st) = picked {
            if let Some(screen) = self.config.screens.get_mut(sel) {
                if screen.widget_style != st {
                    screen.background = None;
                }
                screen.kind = ScreenKind::Stats;
                screen.apply_widget_style(st);
                self.selected_cluster_id = None;
                self.selected_item_id = None;
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = UI_CTX.set(ctx.clone());
        self.handle_tray();
        if self.quitting {
            self.begin_clean_exit(ctx);
            return;
        }

        // eframe forces the native window visible after the first frame, even when
        // startup asked for a hidden tray launch. Hide that empty frame on the
        // next pass so logon does not leave a black CoreLCD window on screen.
        if self.tray_boot_hide {
            if self.tray_boot_frames == 0 {
                self.tray_boot_frames = 1;
                ctx.request_repaint();
            } else {
                self.tray_boot_hide = false;
                if !WINDOW_VISIBLE.load(Ordering::SeqCst) {
                    self.hide_window(ctx);
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_window(ctx);
        }
        if ctx.input(|i| i.viewport().minimized) == Some(true) && self.visible {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            self.hide_window(ctx);
        }

        self.render_output();
        self.save_if_changed();

        if self.visible {
            egui::TopBottomPanel::top("studio_top")
                .exact_height(44.0)
                .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(16, 19, 26)).inner_margin(egui::Margin::symmetric(14, 6)))
                .show(ctx, |ui| {
                    self.studio_top_bar(ui);
                });

            egui::SidePanel::left("v2_styles")
                .resizable(false)
                .exact_width(380.0)
                .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(14, 18, 27)).inner_margin(egui::Margin::same(12)))
                .show(ctx, |ui| {
                    self.studio_tab_styles(ui);
                });
            egui::SidePanel::right("v2_right")
                .resizable(false)
                .exact_width(310.0)
                .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(14, 18, 27)).inner_margin(egui::Margin::same(12)))
                .show(ctx, |ui| {
                    self.studio_left_panel(ui);
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(9, 12, 18)).inner_margin(egui::Margin::same(12)))
                .show(ctx, |ui| {
                    self.preview_panel(ui);
                });
            self.fps_app_window(ctx);
        }
        fps::set_fps_apps(&self.config.fps_apps);

        ctx.request_repaint_after(if self.visible {
            Duration::from_millis(100)
        } else {
            Duration::from_millis(250)
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = config::save(&self.config);
        self.usb.stop.store(true, Ordering::SeqCst);
        self.output.stop.store(true, Ordering::SeqCst);
        self.tray.take();
        sensors::shutdown_lhm();
        if !EXIT_STARTED.swap(true, Ordering::SeqCst) {
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                std::process::exit(0);
            });
        }
    }
}
