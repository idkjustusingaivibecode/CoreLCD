pub use crate::config::MetricIcon;
use crate::config::{ClockStyle, Cluster, ClusterItem, ClusterItemKind, FrameShape, WidgetVisual, DateFormat, LabelMode, LabelPos, Metric, Screen, WidgetCardKind, WidgetStyle};
use crate::render::{DragTarget, HitBox};
use crate::sensors::Snapshot;
use chrono::{DateTime, Datelike, Local, Timelike};
use fontdue::Font;
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, RadialGradient, Paint, Path, PathBuilder,
    Pixmap, Point, SpreadMode, Stroke, Transform,
};

const HISTORY_LEN: usize = 28;

// ============================================================================
// 1. Theme Registry (Data-driven tokens for every WidgetStyle)
// ============================================================================

#[derive(Clone, Copy, Debug)]
pub struct ThemeTokens {
    pub is_light: bool,
    pub surface_top: [u8; 4],
    pub surface_bot: [u8; 4],
    pub surface_blur_tint: [u8; 4],
    pub border_rgba: [u8; 4],
    pub border_width: f32,
    pub radius_lg: f32,
    pub radius_sm: f32,
    pub text_primary: [u8; 3],
    pub text_secondary: [u8; 3],
    pub text_muted: [u8; 3],
    pub track_rgba: [u8; 4],
    pub accent_cpu: ([u8; 3], [u8; 3]),
    pub accent_gpu: ([u8; 3], [u8; 3]),
    pub accent_ram: [u8; 3],
    pub accent_fps: [u8; 3],
    pub accent_extra: [u8; 3],
}

impl ThemeTokens {
    pub fn for_style(style: WidgetStyle) -> Self {
        match style {
            WidgetStyle::LightFrosted
            | WidgetStyle::MochiCat
            | WidgetStyle::BunnyMilk
            | WidgetStyle::SunnyChicks
            | WidgetStyle::StrawberryMilk
            | WidgetStyle::SleepyCloud
            | WidgetStyle::BobaTea
            | WidgetStyle::ForestBear => Self {
                is_light: true,
                surface_top: [255, 255, 255, 218],
                surface_bot: [248, 250, 252, 214],
                surface_blur_tint: [255, 255, 255, 206],
                border_rgba: [255, 255, 255, 242],
                border_width: 1.5,
                radius_lg: 22.0,
                radius_sm: 16.0,
                text_primary: [15, 23, 42],      // #0F172A
                text_secondary: [71, 85, 105],   // #475569
                text_muted: [100, 116, 139],     // #64748B
                track_rgba: [15, 23, 42, 26],    // rgba(15,23,42,0.10)
                accent_cpu: ([2, 132, 199], [79, 70, 229]), // #0284C7 -> #4F46E5
                accent_gpu: ([5, 150, 105], [13, 148, 136]), // #059669 -> #0D9488
                accent_ram: [124, 58, 237],      // #7C3AED
                accent_fps: [5, 150, 105],       // #059669
                accent_extra: [2, 132, 199],
            },
            WidgetStyle::AnimeShowcase => Self {
                is_light: true,
                surface_top: [255, 255, 255, 222],
                surface_bot: [253, 242, 248, 218],
                surface_blur_tint: [255, 255, 255, 210],
                border_rgba: [255, 255, 255, 245],
                border_width: 1.5,
                radius_lg: 26.0,
                radius_sm: 18.0,
                text_primary: [49, 46, 129],     // #312E81
                text_secondary: [157, 23, 77],   // #9D174D
                text_muted: [100, 116, 139],
                track_rgba: [49, 46, 129, 24],
                accent_cpu: ([236, 72, 153], [168, 85, 247]),
                accent_gpu: ([56, 189, 248], [99, 102, 241]),
                accent_ram: [168, 85, 247],
                accent_fps: [236, 72, 153],
                accent_extra: [56, 189, 248],
            },
            WidgetStyle::CyberpunkGaming => Self {
                is_light: false,
                surface_top: [12, 15, 22, 228],
                surface_bot: [8, 11, 18, 236],
                surface_blur_tint: [10, 14, 22, 216],
                border_rgba: [250, 204, 21, 120],
                border_width: 1.5,
                radius_lg: 14.0,
                radius_sm: 10.0,
                text_primary: [254, 240, 138],   // #FEF08A
                text_secondary: [226, 232, 240], // #E2E8F0
                text_muted: [148, 163, 184],
                track_rgba: [255, 255, 255, 31],
                accent_cpu: ([250, 204, 21], [245, 158, 11]), // #FACC15
                accent_gpu: ([56, 189, 248], [34, 211, 238]), // #38BDF8
                accent_ram: [192, 132, 252],
                accent_fps: [250, 204, 21],      // #FACC15
                accent_extra: [56, 189, 248],
            },
            WidgetStyle::RetroDigital => Self {
                is_light: false,
                surface_top: [17, 19, 18, 228],
                surface_bot: [13, 15, 14, 234],
                surface_blur_tint: [15, 17, 16, 218],
                border_rgba: [235, 238, 232, 56],
                border_width: 1.5,
                radius_lg: 12.0,
                radius_sm: 10.0,
                text_primary: [254, 243, 199],   // #FEF3C7 warm cream
                text_secondary: [203, 213, 225],
                text_muted: [148, 163, 184],
                track_rgba: [255, 255, 255, 31],
                accent_cpu: ([251, 191, 36], [245, 158, 11]), // #FBBF24
                accent_gpu: ([110, 231, 183], [52, 211, 153]), // #6EE7B7
                accent_ram: [251, 191, 36],
                accent_fps: [110, 231, 183],
                accent_extra: [251, 191, 36],
            },
            WidgetStyle::SpaceGalaxy => Self {
                is_light: false,
                surface_top: [12, 11, 28, 206],
                surface_bot: [8, 8, 22, 218],
                surface_blur_tint: [10, 9, 24, 186],
                border_rgba: [199, 210, 254, 62],
                border_width: 1.5,
                radius_lg: 20.0,
                radius_sm: 14.0,
                text_primary: [255, 255, 255],
                text_secondary: [203, 213, 225],
                text_muted: [148, 163, 184],
                track_rgba: [255, 255, 255, 26],
                accent_cpu: ([56, 189, 248], [99, 102, 241]),
                accent_gpu: ([52, 211, 153], [20, 184, 166]),
                accent_ram: [192, 132, 252],
                accent_fps: [52, 211, 153],
                accent_extra: [56, 189, 248],
            },
            _ => Self {
                is_light: false,
                surface_top: [16, 20, 30, 204],
                surface_bot: [12, 15, 22, 214],
                surface_blur_tint: [13, 16, 24, 178],
                border_rgba: [255, 255, 255, 51],
                border_width: 1.5,
                radius_lg: 20.0,
                radius_sm: 16.0,
                text_primary: [255, 255, 255],
                text_secondary: [203, 213, 225],
                text_muted: [148, 163, 184],
                track_rgba: [255, 255, 255, 31],
                accent_cpu: ([56, 189, 248], [99, 102, 241]),
                accent_gpu: ([52, 211, 153], [20, 184, 166]),
                accent_ram: [192, 132, 252],
                accent_fps: [52, 211, 153],
                accent_extra: [56, 189, 248],
            },
        }
    }
}

// ============================================================================
// 2. Shared Number Formatting Core (Single Source of Truth)
// ============================================================================

/// Formats network/disk throughput stored in MB/s with clean 1000-cutoff scaling:
/// - `< 1 KB/s` -> `("0", "KB/s")` (never `B/s`)
/// - `< 1000 KB/s` -> `("N", "KB/s")` (up to `999 KB/s`)
/// - `< 100 MB/s` -> `("N.N", "MB/s")` (e.g. `1.0 MB/s`, `12.4 MB/s`)
/// - `< 1000 MB/s` -> `("N", "MB/s")` (e.g. `125 MB/s`, `999 MB/s`)
/// - `>= 1000 MB/s` -> `GB/s` (`N.N GB/s` if `< 100`, else `N GB/s`)
pub fn format_speed_mb(mb_per_s: f64) -> (String, String) {
    let mb = mb_per_s.max(0.0);
    let kb = mb * 1024.0;
    if kb < 1.0 {
        return ("0".into(), "KB/s".into());
    }
    if kb < 999.5 {
        return (format!("{:.0}", kb), "KB/s".into());
    }
    let mb_scaled = (kb / 1024.0).max(1.0);
    if mb_scaled < 99.95 {
        return (format!("{:.1}", mb_scaled), "MB/s".into());
    }
    if mb_scaled < 999.5 {
        return (format!("{:.0}", mb_scaled), "MB/s".into());
    }
    let gb = (mb_scaled / 1024.0).max(1.0);
    if gb < 99.95 {
        (format!("{:.1}", gb), "GB/s".into())
    } else {
        (format!("{:.0}", gb), "GB/s".into())
    }
}

pub fn format_fps(value: Option<f64>) -> String {
    match value {
        Some(v) if v >= 1000.0 => "999+".into(),
        Some(v) if v >= 1.0 => format!("{:.0}", v),
        _ => "--".into(),
    }
}

pub fn format_ram_gb(value: Option<f64>) -> (String, &'static str) {
    match value {
        Some(v) if v >= 99.95 => (format!("{:.0}", v), "GB"),
        Some(v) if v >= 0.0 => (format!("{:.1}", v), "GB"),
        _ => ("--".into(), "GB"),
    }
}

pub fn format_temp(value_c: Option<f64>, fahrenheit: bool, compact_degree_only: bool) -> String {
    match value_c {
        Some(c) => {
            let v = if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c };
            if compact_degree_only {
                format!("{:.0}°", v)
            } else if fahrenheit {
                format!("{:.0}°F", v)
            } else {
                format!("{:.0}°C", v)
            }
        }
        None => {
            if compact_degree_only {
                "--°".into()
            } else if fahrenheit {
                "--°F".into()
            } else {
                "--°C".into()
            }
        }
    }
}

/// Returns `(value, unit_without_leading_space)` for any metric.
pub fn format_metric_parts(
    metric: Metric,
    value: Option<f64>,
    fahrenheit: bool,
) -> (String, String) {
    let Some(v) = value else {
        return ("--".into(), default_unit_clean(metric, fahrenheit).into());
    };
    match metric {
        Metric::CpuUsage
        | Metric::GpuUsage
        | Metric::RamUsage
        | Metric::DiskUsage
        | Metric::GpuFan
        | Metric::GpuFan2
        | Metric::GpuMemoryUsage
        | Metric::GpuVideoUsage
        | Metric::GpuBusUsage
        | Metric::CpuFanPercent => (format!("{:.0}", v.clamp(0.0, 100.0)), "%".into()),
        Metric::RamUsed | Metric::GpuMemoryUsed | Metric::CommitCharge => {
            let (num, u) = format_ram_gb(Some(v));
            (num, u.into())
        }
        Metric::GpuMemoryClock | Metric::GpuFreq => (format!("{:.0}", v.max(0.0)), "MHz".into()),
        Metric::GpuFanRpm
        | Metric::GpuFanRpm2
        | Metric::CpuFanRpm
        | Metric::PumpFanRpm
        | Metric::SystemFan1Rpm
        | Metric::SystemFan2Rpm
        | Metric::SystemFan3Rpm
        | Metric::SystemFan4Rpm
        | Metric::SystemFan5Rpm
        | Metric::SystemFan6Rpm => (format!("{:.0}", v.max(0.0)), "RPM".into()),
        Metric::Fps => (format_fps(Some(v)), "FPS".into()),
        Metric::CpuTemp | Metric::GpuTemp | Metric::BoardTemp => {
            let t = if fahrenheit { v * 9.0 / 5.0 + 32.0 } else { v };
            (
                format!("{:.0}", t),
                if fahrenheit { "°F" } else { "°C" }.into(),
            )
        }
        Metric::CpuFreq => (format!("{:.2}", (v / 1000.0).max(0.0)), "GHz".into()),
        Metric::CpuPower | Metric::GpuPower => (format!("{:.0}", v.max(0.0)), "W".into()),
        Metric::DiskRead | Metric::DiskWrite | Metric::NetDown | Metric::NetUp => {
            format_speed_mb(v)
        }
    }
}

pub fn default_unit_clean(metric: Metric, fahrenheit: bool) -> &'static str {
    match metric {
        Metric::CpuUsage
        | Metric::GpuUsage
        | Metric::RamUsage
        | Metric::DiskUsage
        | Metric::GpuFan
        | Metric::GpuFan2
        | Metric::GpuMemoryUsage
        | Metric::GpuVideoUsage
        | Metric::GpuBusUsage
        | Metric::CpuFanPercent => "%",
        Metric::RamUsed | Metric::GpuMemoryUsed | Metric::CommitCharge => "GB",
        Metric::GpuMemoryClock | Metric::GpuFreq => "MHz",
        Metric::GpuFanRpm
        | Metric::GpuFanRpm2
        | Metric::CpuFanRpm
        | Metric::PumpFanRpm
        | Metric::SystemFan1Rpm
        | Metric::SystemFan2Rpm
        | Metric::SystemFan3Rpm
        | Metric::SystemFan4Rpm
        | Metric::SystemFan5Rpm
        | Metric::SystemFan6Rpm => "RPM",
        Metric::Fps => "FPS",
        Metric::CpuTemp | Metric::GpuTemp | Metric::BoardTemp => {
            if fahrenheit { "°F" } else { "°C" }
        }
        Metric::CpuFreq => "GHz",
        Metric::CpuPower | Metric::GpuPower => "W",
        Metric::DiskRead | Metric::DiskWrite | Metric::NetDown | Metric::NetUp => "KB/s",
    }
}

// ============================================================================
// 3. History Ring Buffer (for Minimal Sparkline)
// ============================================================================

#[derive(Clone, Debug)]
pub struct MetricHistory {
    pub cpu: VecDeque<f32>,
    pub gpu: VecDeque<f32>,
    pub ram: VecDeque<f32>,
    pub net_down: VecDeque<f32>,
    last_push: Option<Instant>,
}

impl Default for MetricHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricHistory {
    pub fn new() -> Self {
        Self {
            cpu: VecDeque::with_capacity(HISTORY_LEN),
            gpu: VecDeque::with_capacity(HISTORY_LEN),
            ram: VecDeque::with_capacity(HISTORY_LEN),
            net_down: VecDeque::with_capacity(HISTORY_LEN),
            last_push: None,
        }
    }

    pub fn record(&mut self, sensors: &Snapshot) {
        let now = Instant::now();
        if let Some(last) = self.last_push {
            if now.duration_since(last) < Duration::from_millis(500) {
                return;
            }
        }
        self.last_push = Some(now);
        push_sample(&mut self.cpu, sensors.get(Metric::CpuUsage));
        push_sample(&mut self.gpu, sensors.get(Metric::GpuUsage));
        push_sample(&mut self.ram, sensors.get(Metric::RamUsage));
        if let Some(v) = sensors.get(Metric::NetDown) {
            if self.net_down.len() >= HISTORY_LEN {
                self.net_down.pop_front();
            }
            self.net_down.push_back((v as f32).max(0.0));
        }
    }

    pub fn seed_samples(&mut self, cpu: &[f32], gpu: &[f32], ram: &[f32]) {
        self.cpu = cpu.iter().copied().collect();
        self.gpu = gpu.iter().copied().collect();
        self.ram = ram.iter().copied().collect();
        self.last_push = Some(Instant::now());
    }

    pub fn seed_net_samples(&mut self, net_mb: &[f32]) {
        self.net_down = net_mb.iter().copied().collect();
    }
}

fn push_sample(buf: &mut VecDeque<f32>, value: Option<f64>) {
    if let Some(v) = value {
        if buf.len() >= HISTORY_LEN {
            buf.pop_front();
        }
        buf.push_back((v as f32 / 100.0).clamp(0.0, 1.0));
    }
}

// ============================================================================
// 4. Static Background Cached Light Blur (Zero cost on GIF)
// ============================================================================

pub fn make_blurred_background(src: &Pixmap) -> Pixmap {
    // Downscale 480x480 -> 120x120, 2-pass 3x3 box blur, upscale back to 480x480.
    // Computed once when a static background loads; never called for animated GIFs.
    let sw = src.width() as usize;
    let sh = src.height() as usize;
    let dw = (sw / 4).max(1);
    let dh = (sh / 4).max(1);
    let sp = src.pixels();
    let mut small = vec![[0u8; 3]; dw * dh];
    for y in 0..dh {
        for x in 0..dw {
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            for oy in 0..4 {
                for ox in 0..4 {
                    let sx = (x * 4 + ox).min(sw - 1);
                    let sy = (y * 4 + oy).min(sh - 1);
                    let p = sp[sy * sw + sx];
                    r += p.red() as u32;
                    g += p.green() as u32;
                    b += p.blue() as u32;
                }
            }
            small[y * dw + x] = [(r / 16) as u8, (g / 16) as u8, (b / 16) as u8];
        }
    }
    let mut tmp = vec![[0u8; 3]; dw * dh];
    for _ in 0..2 {
        for y in 0..dh {
            for x in 0..dw {
                let mut r = 0u32;
                let mut g = 0u32;
                let mut b = 0u32;
                let mut cnt = 0u32;
                for dy in -1i32..=1 {
                    let ny = (y as i32 + dy).clamp(0, dh as i32 - 1) as usize;
                    for dx in -1i32..=1 {
                        let nx = (x as i32 + dx).clamp(0, dw as i32 - 1) as usize;
                        let p = small[ny * dw + nx];
                        r += p[0] as u32;
                        g += p[1] as u32;
                        b += p[2] as u32;
                        cnt += 1;
                    }
                }
                tmp[y * dw + x] = [(r / cnt) as u8, (g / cnt) as u8, (b / cnt) as u8];
            }
        }
        std::mem::swap(&mut small, &mut tmp);
    }
    let mut out = Pixmap::new(src.width(), src.height()).unwrap();
    let op = out.pixels_mut();
    for y in 0..sh {
        let fy = (y as f32 + 0.5) * (dh as f32 / sh as f32) - 0.5;
        let y0 = (fy.floor() as i32).clamp(0, dh as i32 - 1) as usize;
        let y1 = (y0 + 1).min(dh - 1);
        let wy = (fy - y0 as f32).clamp(0.0, 1.0);
        for x in 0..sw {
            let fx = (x as f32 + 0.5) * (dw as f32 / sw as f32) - 0.5;
            let x0 = (fx.floor() as i32).clamp(0, dw as i32 - 1) as usize;
            let x1 = (x0 + 1).min(dw - 1);
            let wx = (fx - x0 as f32).clamp(0.0, 1.0);
            let c00 = small[y0 * dw + x0];
            let c10 = small[y0 * dw + x1];
            let c01 = small[y1 * dw + x0];
            let c11 = small[y1 * dw + x1];
            let lerp = |ch: usize| -> u8 {
                let top = c00[ch] as f32 * (1.0 - wx) + c10[ch] as f32 * wx;
                let bot = c01[ch] as f32 * (1.0 - wx) + c11[ch] as f32 * wx;
                (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8
            };
            op[y * sw + x] =
                tiny_skia::PremultipliedColorU8::from_rgba(lerp(0), lerp(1), lerp(2), 255).unwrap();
        }
    }
    out
}

// ============================================================================
// 5. Fontdue Measurement & Auto-Shrink Text Helpers
// ============================================================================

pub fn measure_text(font: &Font, text: &str, size: f32) -> f32 {
    let size = size.round().max(1.0);
    let mut width = 0.0f32;
    let mut prev: Option<char> = None;
    for ch in text.chars() {
        if let Some(p) = prev {
            if let Some(k) = font.horizontal_kern(p, ch, size) {
                width += k;
            }
        }
        width += font.metrics(ch, size).advance_width;
        prev = Some(ch);
    }
    width
}

/// Shrinks `preferred` down to at least `min_size` so `text` fits inside `max_width`.
pub fn fit_font_size(
    font: &Font,
    text: &str,
    preferred: f32,
    min_size: f32,
    max_width: f32,
) -> f32 {
    if max_width <= 4.0 || text.is_empty() {
        return preferred.max(min_size);
    }
    let w = measure_text(font, text, preferred);
    if w <= max_width {
        return preferred;
    }
    let scaled = (preferred * (max_width / w) * 0.98).clamp(min_size, preferred);
    let mut size = scaled;
    while size > min_size && measure_text(font, text, size) > max_width {
        size = (size - 0.75).max(min_size);
    }
    size
}

fn composite_coverage(
    dst: tiny_skia::PremultipliedColorU8,
    color: [u8; 3],
    cov: f32,
) -> tiny_skia::PremultipliedColorU8 {
    let src_a = cov.clamp(0.0, 1.0);
    let out_a = src_a + (dst.alpha() as f32 / 255.0) * (1.0 - src_a);
    if out_a <= 0.001 {
        return tiny_skia::PremultipliedColorU8::TRANSPARENT;
    }
    // Destination channels are already premultiplied.
    let out_r = color[0] as f32 * src_a + dst.red() as f32 * (1.0 - src_a);
    let out_g = color[1] as f32 * src_a + dst.green() as f32 * (1.0 - src_a);
    let out_b = color[2] as f32 * src_a + dst.blue() as f32 * (1.0 - src_a);
    let a = (out_a * 255.0).round().clamp(1.0, 255.0) as u8;
    let r = out_r.round().clamp(0.0, a as f32) as u8;
    let g = out_g.round().clamp(0.0, a as f32) as u8;
    let b = out_b.round().clamp(0.0, a as f32) as u8;
    tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, a)
        .unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT)
}

fn draw_text_crisp(
    pixmap: &mut Pixmap,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: [u8; 3],
) -> f32 {
    let size = size.round().max(1.0);
    let mut cursor = x.round();
    let y = y.round();
    let ascent = font
        .horizontal_line_metrics(size)
        .map(|m| m.ascent)
        .unwrap_or(size * 0.8);
    let baseline = y + ascent;
    let mut prev: Option<char> = None;
    for ch in text.chars() {
        if let Some(p) = prev {
            if let Some(k) = font.horizontal_kern(p, ch, size) {
                cursor += k;
            }
        }
        let (metrics, bitmap) = font.rasterize(ch, size);
        let gx = cursor + metrics.xmin as f32;
        let gy = baseline - metrics.height as f32 - metrics.ymin as f32;
        blit_glyph_crisp(pixmap, &bitmap, metrics.width, metrics.height, gx, gy, color);
        cursor += metrics.advance_width;
        prev = Some(ch);
    }
    cursor - x
}

fn draw_text_right(
    pixmap: &mut Pixmap,
    font: &Font,
    text: &str,
    right_x: f32,
    y: f32,
    size: f32,
    color: [u8; 3],
) -> f32 {
    let w = measure_text(font, text, size);
    draw_text_crisp(pixmap, font, text, right_x - w, y, size, color)
}

fn draw_text_center(
    pixmap: &mut Pixmap,
    font: &Font,
    text: &str,
    center_x: f32,
    y: f32,
    size: f32,
    color: [u8; 3],
) -> f32 {
    let w = measure_text(font, text, size);
    draw_text_crisp(pixmap, font, text, center_x - w * 0.5, y, size, color)
}

fn blit_glyph_crisp(
    pixmap: &mut Pixmap,
    bitmap: &[u8],
    width: usize,
    height: usize,
    gx: f32,
    gy: f32,
    color: [u8; 3],
) {
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let pixels = pixmap.pixels_mut();
    for row in 0..height {
        for col in 0..width {
            let cov = bitmap[row * width + col] as f32 / 255.0;
            if cov <= 0.01 {
                continue;
            }
            let px = gx.round() as i32 + col as i32;
            let py = gy.round() as i32 + row as i32;
            if px < 0 || py < 0 || px >= pw || py >= ph {
                continue;
            }
            let idx = (py * pw + px) as usize;
            pixels[idx] = composite_coverage(pixels[idx], color, cov);
        }
    }
}

// ============================================================================
// 6. Tiny-Skia Widget Primitives (Cards, Bars, Arcs, Sparklines, Icons)
// ============================================================================

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<Path> {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let k = r * 0.552_284_8;
    let x1 = x + w;
    let y1 = y + h;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x1 - r, y);
    pb.cubic_to(x1 - r + k, y, x1, y + r - k, x1, y + r);
    pb.line_to(x1, y1 - r);
    pb.cubic_to(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1);
    pb.line_to(x + r, y1);
    pb.cubic_to(x + r - k, y1, x, y1 - r + k, x, y1 - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

fn draw_card(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    let Some(path) = rounded_rect_path(x, y, w, h, radius) else {
        return;
    };

    // Optional cached frosted blur on static backgrounds (skipped for animated GIFs).
    if let Some(blurred) = static_blurred {
        let mut mask = tiny_skia::Mask::new(pixmap.width(), pixmap.height()).unwrap();
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let x0 = (x.floor() as i32).clamp(0, pw);
        let y0 = (y.floor() as i32).clamp(0, ph);
        let x1 = ((x + w).ceil() as i32).clamp(0, pw);
        let y1 = ((y + h).ceil() as i32).clamp(0, ph);
        let bp = blurred.pixels();
        let dp = pixmap.pixels_mut();
        let md = mask.data();
        for py in y0..y1 {
            for px in x0..x1 {
                let idx = (py * pw + px) as usize;
                let a = md[idx] as f32 / 255.0;
                if a <= 0.01 {
                    continue;
                }
                let src_p = bp[idx];
                let dst_p = dp[idx];
                let blend = |s: u8, d: u8| -> u8 {
                    (s as f32 * a + d as f32 * (1.0 - a)).round() as u8
                };
                dp[idx] = tiny_skia::PremultipliedColorU8::from_rgba(
                    blend(src_p.red(), dst_p.red()),
                    blend(src_p.green(), dst_p.green()),
                    blend(src_p.blue(), dst_p.blue()),
                    255,
                )
                .unwrap();
            }
        }
        let mut tint = Paint::default();
        tint.anti_alias = true;
        let c = tokens.surface_blur_tint;
        tint.set_color(Color::from_rgba8(c[0], c[1], c[2], c[3]));
        pixmap.fill_path(&path, &tint, FillRule::Winding, Transform::identity(), None);
    } else {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        let top = tokens.surface_top;
        let bot = tokens.surface_bot;
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(x, y),
            Point::from_xy(x, y + h),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(top[0], top[1], top[2], top[3])),
                GradientStop::new(1.0, Color::from_rgba8(bot[0], bot[1], bot[2], bot[3])),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = shader;
        } else {
            paint.set_color(Color::from_rgba8(top[0], top[1], top[2], top[3]));
        }
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    // Crisp 1.5px neutral white highlight stroke (safe under JPEG quality 80).
    let inset = tokens.border_width * 0.5;
    if let Some(border_path) = rounded_rect_path(
        x + inset,
        y + inset,
        (w - tokens.border_width).max(1.0),
        (h - tokens.border_width).max(1.0),
        (radius - inset).max(0.0),
    ) {
        let mut border = Paint::default();
        border.anti_alias = true;
        let bc = tokens.border_rgba;
        border.set_color(Color::from_rgba8(bc[0], bc[1], bc[2], bc[3]));
        let stroke = Stroke {
            width: tokens.border_width,
            ..Default::default()
        };
        pixmap.stroke_path(
            &border_path,
            &border,
            &stroke,
            Transform::identity(),
            None,
        );
    }
}

fn draw_progress_bar(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fraction: Option<f32>,
    c_start: [u8; 3],
    c_end: [u8; 3],
    track_rgba: [u8; 4],
) {
    let r = h * 0.5;
    if let Some(track) = rounded_rect_path(x, y, w, h, r) {
        let mut tp = Paint::default();
        tp.anti_alias = true;
        tp.set_color(Color::from_rgba8(
            track_rgba[0],
            track_rgba[1],
            track_rgba[2],
            track_rgba[3],
        ));
        pixmap.fill_path(&track, &tp, FillRule::Winding, Transform::identity(), None);
    }
    let Some(frac) = fraction else {
        return;
    };
    let f = frac.clamp(0.0, 1.0);
    if f <= 0.005 {
        return;
    }
    let fill_w = (w * f).max(h);
    if let Some(bar) = rounded_rect_path(x, y, fill_w.min(w), h, r) {
        let mut bp = Paint::default();
        bp.anti_alias = true;
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(x, y),
            Point::from_xy(x + w, y),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(c_start[0], c_start[1], c_start[2], 255)),
                GradientStop::new(1.0, Color::from_rgba8(c_end[0], c_end[1], c_end[2], 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            bp.shader = shader;
        } else {
            bp.set_color(Color::from_rgba8(c_start[0], c_start[1], c_start[2], 255));
        }
        pixmap.fill_path(&bar, &bp, FillRule::Winding, Transform::identity(), None);
    }
}

fn arc_path(cx: f32, cy: f32, radius: f32, start_deg: f32, end_deg: f32, steps: usize) -> Option<Path> {
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let deg = start_deg + (end_deg - start_deg) * t;
        let rad = deg.to_radians();
        let px = cx + rad.cos() * radius;
        let py = cy + rad.sin() * radius;
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.finish()
}

fn draw_arc_gauge(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    stroke_w: f32,
    fraction: Option<f32>,
    c_start: [u8; 3],
    c_end: [u8; 3],
    track_rgba: [u8; 4],
) {
    // 240° sweep opening at bottom: 150° -> 390°
    let start_deg = 150.0f32;
    let sweep_deg = 240.0f32;
    let stroke = Stroke {
        width: stroke_w,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    if let Some(track) = arc_path(cx, cy, radius, start_deg, start_deg + sweep_deg, 48) {
        let mut tp = Paint::default();
        tp.anti_alias = true;
        tp.set_color(Color::from_rgba8(
            track_rgba[0],
            track_rgba[1],
            track_rgba[2],
            track_rgba[3],
        ));
        pixmap.stroke_path(&track, &tp, &stroke, Transform::identity(), None);
    }
    let Some(frac) = fraction else {
        return;
    };
    let f = frac.clamp(0.0, 1.0);
    if f <= 0.005 {
        return;
    }
    let end_deg = start_deg + sweep_deg * f;
    let steps = ((48.0 * f).ceil() as usize).max(6);
    if let Some(fg) = arc_path(cx, cy, radius, start_deg, end_deg, steps) {
        let mut fp = Paint::default();
        fp.anti_alias = true;
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(cx - radius, cy + radius * 0.5),
            Point::from_xy(cx + radius, cy - radius * 0.5),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(c_start[0], c_start[1], c_start[2], 255)),
                GradientStop::new(1.0, Color::from_rgba8(c_end[0], c_end[1], c_end[2], 255)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            fp.shader = shader;
        } else {
            fp.set_color(Color::from_rgba8(c_start[0], c_start[1], c_start[2], 255));
        }
        pixmap.stroke_path(&fg, &fp, &stroke, Transform::identity(), None);
    }
}

fn draw_sparkline(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    samples: &VecDeque<f32>,
    color: [u8; 3],
    track_rgba: [u8; 4],
) {
    // Baseline track
    let mut base = PathBuilder::new();
    base.move_to(x, y + h);
    base.line_to(x + w, y + h);
    if let Some(path) = base.finish() {
        let mut tp = Paint::default();
        tp.anti_alias = true;
        tp.set_color(Color::from_rgba8(
            track_rgba[0],
            track_rgba[1],
            track_rgba[2],
            track_rgba[3],
        ));
        let st = Stroke {
            width: 1.5,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &tp, &st, Transform::identity(), None);
    }

    if samples.len() < 2 {
        return;
    }

    let n = samples.len();
    let mut line_pb = PathBuilder::new();
    let mut fill_pb = PathBuilder::new();
    for (i, &val) in samples.iter().enumerate() {
        let px = x + (i as f32 / (n - 1) as f32) * w;
        let py = y + h - val.clamp(0.05, 1.0) * (h - 2.0) - 1.0;
        if i == 0 {
            line_pb.move_to(px, py);
            fill_pb.move_to(px, y + h);
            fill_pb.line_to(px, py);
        } else {
            line_pb.line_to(px, py);
            fill_pb.line_to(px, py);
        }
    }
    fill_pb.line_to(x + w, y + h);
    fill_pb.close();

    if let Some(fill_path) = fill_pb.finish() {
        let mut fp = Paint::default();
        fp.anti_alias = true;
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(x, y),
            Point::from_xy(x, y + h),
            vec![
                GradientStop::new(0.0, Color::from_rgba8(color[0], color[1], color[2], 89)), // 0.35 alpha
                GradientStop::new(1.0, Color::from_rgba8(color[0], color[1], color[2], 0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            fp.shader = shader;
            pixmap.fill_path(&fill_path, &fp, FillRule::Winding, Transform::identity(), None);
        }
    }

    if let Some(line_path) = line_pb.finish() {
        let mut lp = Paint::default();
        lp.anti_alias = true;
        lp.set_color(Color::from_rgba8(color[0], color[1], color[2], 255));
        let st = Stroke {
            width: 2.5,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pixmap.stroke_path(&line_path, &lp, &st, Transform::identity(), None);
    }
}

fn temp_colors(temp_c: Option<f64>) -> ([u8; 3], [u8; 4]) {
    temp_colors_themed(temp_c, false)
}

fn temp_colors_themed(temp_c: Option<f64>, is_light: bool) -> ([u8; 3], [u8; 4]) {
    if is_light {
        match temp_c {
            None => ([100, 116, 139], [15, 23, 42, 18]),
            Some(t) if t >= 85.0 => ([190, 18, 60], [225, 29, 72, 42]),   // #BE123C
            Some(t) if t >= 70.0 => ([180, 83, 9], [245, 158, 11, 42]),   // #B45309
            Some(_) => ([4, 120, 87], [16, 185, 129, 38]),                // #047857
        }
    } else {
        match temp_c {
            None => ([148, 163, 184], [255, 255, 255, 22]),
            Some(t) if t >= 85.0 => ([253, 164, 175], [244, 63, 94, 56]),
            Some(t) if t >= 70.0 => ([253, 230, 138], [253, 230, 138, 41]),
            Some(_) => ([167, 243, 208], [52, 211, 153, 41]),
        }
    }
}

fn draw_temp_pill(
    pixmap: &mut Pixmap,
    font_bold: &Font,
    right_x: f32,
    y: f32,
    temp_c: Option<f64>,
    fahrenheit: bool,
    show_unit: bool,
    is_light: bool,
) {
    let text = if show_unit {
        format_temp(temp_c, fahrenheit, true)
    } else {
        match temp_c {
            Some(c) => {
                let v = if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c };
                format!("{:.0}", v)
            }
            None => "--".into(),
        }
    };
    let (fg, bg) = temp_colors_themed(temp_c, is_light);
    let size = fit_font_size(font_bold, &text, 13.0, 10.5, 42.0);
    let tw = measure_text(font_bold, &text, size);
    let pw = (tw + 14.0).max(48.0);
    let ph = 22.0;
    let px = right_x - pw;
    if let Some(pill) = rounded_rect_path(px, y, pw, ph, 11.0) {
        let mut p = Paint::default();
        p.anti_alias = true;
        p.set_color(Color::from_rgba8(bg[0], bg[1], bg[2], bg[3]));
        pixmap.fill_path(&pill, &p, FillRule::Winding, Transform::identity(), None);
    }
    draw_text_center(pixmap, font_bold, &text, px + pw * 0.5, y + 3.5, size, fg);
}

pub fn icon_for_metric(m: Metric) -> MetricIcon {
    match m {
        Metric::CpuUsage => MetricIcon::Cpu,
        Metric::CpuTemp | Metric::GpuTemp => MetricIcon::Temp,
        Metric::CpuFreq | Metric::GpuFreq | Metric::GpuMemoryClock => MetricIcon::ClockSpeed,
        Metric::CpuPower | Metric::GpuPower => MetricIcon::Power,
        Metric::GpuUsage | Metric::GpuVideoUsage | Metric::GpuBusUsage => MetricIcon::Gpu,
        Metric::GpuMemoryUsed | Metric::GpuMemoryUsage => MetricIcon::Vram,
        Metric::RamUsage | Metric::RamUsed | Metric::CommitCharge => MetricIcon::Ram,
        Metric::Fps => MetricIcon::Fps,
        Metric::NetDown => MetricIcon::NetDown,
        Metric::NetUp => MetricIcon::NetUp,
        Metric::DiskUsage | Metric::DiskRead | Metric::DiskWrite => MetricIcon::Disk,
        Metric::BoardTemp => MetricIcon::Mainboard,
        Metric::PumpFanRpm => MetricIcon::Pump,
        _ => MetricIcon::Fan,
    }
}

pub fn icon_for_cluster_kind(kind: ClusterItemKind) -> MetricIcon {
    match kind {
        ClusterItemKind::Clock => MetricIcon::Time,
        ClusterItemKind::Date => MetricIcon::Date,
        ClusterItemKind::CpuLoad => MetricIcon::Cpu,
        ClusterItemKind::CpuTemp => MetricIcon::Temp,
        ClusterItemKind::GpuLoad => MetricIcon::Gpu,
        ClusterItemKind::GpuTemp => MetricIcon::Temp,
        ClusterItemKind::Vram => MetricIcon::Vram,
        ClusterItemKind::Ram => MetricIcon::Ram,
        ClusterItemKind::Fps => MetricIcon::Fps,
        ClusterItemKind::NetDown => MetricIcon::NetDown,
        ClusterItemKind::NetUp => MetricIcon::NetUp,
        ClusterItemKind::Fan => MetricIcon::Fan,
        ClusterItemKind::Pump => MetricIcon::Pump,
        ClusterItemKind::CpuPower | ClusterItemKind::GpuPower => MetricIcon::Power,
        ClusterItemKind::CpuFreq => MetricIcon::ClockSpeed,
        ClusterItemKind::CustomText => MetricIcon::Cpu,
    }
}

struct ClockParts {
    main: String,
    ampm: Option<&'static str>,
}

fn clock_parts(screen: &Screen, now: &DateTime<Local>) -> ClockParts {
    match screen.clock_style {
        ClockStyle::Digital12 => {
            let hour = match now.hour() % 12 {
                0 => 12,
                h => h,
            };
            let suffix = if now.hour() < 12 { "AM" } else { "PM" };
            let main = if screen.show_seconds {
                format!("{hour:02}:{:02}:{:02}", now.minute(), now.second())
            } else {
                format!("{hour:02}:{:02}", now.minute())
            };
            ClockParts {
                main,
                ampm: Some(suffix),
            }
        }
        _ => {
            let main = if screen.show_seconds {
                format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())
            } else {
                format!("{:02}:{:02}", now.hour(), now.minute())
            };
            ClockParts { main, ampm: None }
        }
    }
}

fn compact_date_line(screen: &Screen, now: &DateTime<Local>) -> Option<String> {
    let wd_short = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
    let wd = wd_short[now.weekday().num_days_from_monday() as usize];
    match screen.date_format {
        DateFormat::None => None,
        DateFormat::DayMonthYear => Some(format!("{:02}/{:02}/{}", now.day(), now.month(), now.year())),
        DateFormat::YearMonthDay => Some(format!("{}-{:02}-{:02}", now.year(), now.month(), now.day())),
        DateFormat::Weekday => Some(format!("{wd} · {:02}/{:02}", now.day(), now.month())),
    }
}

fn two_line_date(screen: &Screen, now: &DateTime<Local>, short_wd: bool) -> Option<(String, String)> {
    if screen.date_format == DateFormat::None {
        return None;
    }
    let wd_full = ["MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY", "SUNDAY"];
    let wd_short = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
    let idx = now.weekday().num_days_from_monday() as usize;
    let l1 = if short_wd { wd_short[idx] } else { wd_full[idx] }.to_string();
    let l2 = if short_wd {
        format!("{:02}/{:02}", now.day(), now.month())
    } else {
        let months_en = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
        let m_idx = (now.month().saturating_sub(1) as usize).min(11);
        format!("{:02} {}", now.day(), months_en[m_idx])
    };
    Some((l1, l2))
}

fn draw_clock_with_ampm(
    pixmap: &mut Pixmap,
    font_bold: &Font,
    parts: &ClockParts,
    x: f32,
    y: f32,
    max_w: f32,
    preferred: f32,
    color_main: [u8; 3],
    color_ampm: [u8; 3],
) {
    if let Some(suffix) = parts.ampm {
        let ampm_ratio = 0.34f32;
        let gap = 5.0f32;
        let mut size = preferred;
        while size > 18.0 {
            let ampm_sz = (size * ampm_ratio).clamp(11.0, 20.0);
            let total = measure_text(font_bold, &parts.main, size)
                + gap
                + measure_text(font_bold, suffix, ampm_sz);
            if total <= max_w {
                break;
            }
            size -= 1.0;
        }
        let ampm_sz = (size * ampm_ratio).clamp(11.0, 20.0);
        let main_w = draw_text_crisp(pixmap, font_bold, &parts.main, x, y, size, color_main);
        // Align AM/PM near baseline of main digits
        let main_asc = font_bold
            .horizontal_line_metrics(size)
            .map(|m| m.ascent)
            .unwrap_or(size * 0.8);
        let sub_asc = font_bold
            .horizontal_line_metrics(ampm_sz)
            .map(|m| m.ascent)
            .unwrap_or(ampm_sz * 0.8);
        draw_text_crisp(
            pixmap,
            font_bold,
            suffix,
            x + main_w + gap,
            y + (main_asc - sub_asc),
            ampm_sz,
            color_ampm,
        );
    } else {
        let size = fit_font_size(font_bold, &parts.main, preferred, 18.0, max_w);
        draw_text_crisp(pixmap, font_bold, &parts.main, x, y, size, color_main);
    }
}

// ============================================================================
// 8. Main Widget Screen Renderer (Dispatches 3 Presets + Extra Mini Pills)
// ============================================================================

pub fn render_widget_screen(
    pixmap: &mut Pixmap,
    screen: &Screen,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    static_blurred: Option<&Pixmap>,
    history: &MetricHistory,
    hits: &mut Vec<HitBox>,
) {
    if screen.widget_style.is_cute() {
        let mut tmp = screen.clone();
        tmp.clusters = tmp.preset_clusters_for_style();
        render_clusters(pixmap, &tmp, sensors, fahrenheit, font_regular, font_bold, history);
        return;
    }
    let tokens = ThemeTokens::for_style(screen.widget_style);
    let now = Local::now();

    for (idx, card) in screen.widget_cards.iter().enumerate() {
        if !card.visible {
            continue;
        }
        let x = card.x as f32;
        let y = card.y as f32;
        let (w, h) = match screen.widget_style {
            WidgetStyle::BentoGlass | WidgetStyle::LightFrosted => render_bento_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::ArcGauges => render_arc_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::MinimalSparkline => render_sparkline_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, history, &now,
            ),
            WidgetStyle::CyberpunkGaming => render_cyberpunk_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::AnimeShowcase => render_anime_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::MetroFull => render_metro_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, &now,
            ),
            WidgetStyle::SpaceGalaxy => render_space_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::MinimalGraphs => render_minimal_graphs_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, history, &now,
            ),
            WidgetStyle::AnalogMinimal => render_analog_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::RetroDigital => render_retro_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::SplitHorizon => render_split_horizon_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::PillFloat => render_pill_float_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::CockpitSpeedo => render_cockpit_speedo_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::TerminalDev => render_terminal_dev_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, &now,
            ),
            WidgetStyle::NeonFrame => render_neon_frame_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::EsportsBar => render_esports_bar_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, &now,
            ),
            WidgetStyle::ThermalRadar => render_thermal_radar_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::CompactTable => render_compact_table_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::FlipClock => render_flip_clock_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::BigTypoPoster => render_big_typo_poster_card(
                pixmap, screen, card.kind, x, y, sensors, fahrenheit,
                font_regular, font_bold, &tokens, static_blurred, &now,
            ),
            WidgetStyle::Classic
            | WidgetStyle::MochiCat
            | WidgetStyle::BunnyMilk
            | WidgetStyle::SunnyChicks
            | WidgetStyle::StrawberryMilk
            | WidgetStyle::SleepyCloud
            | WidgetStyle::MoonKitty
            | WidgetStyle::BobaTea
            | WidgetStyle::ForestBear => continue,
        };
        hits.push(HitBox {
            target: DragTarget::WidgetCard(idx),
            x,
            y,
            w,
            h,
        });
    }
}

// ============================================================================
// Preset 1: Bento Glass
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_bento_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (244.0, 118.0);
            draw_card(pixmap, x, y, w, h, tokens.radius_lg, tokens, static_blurred);
            let parts = clock_parts(screen, now);
            let pref = if screen.show_seconds { 42.0 } else { 60.0 };
            let time_y = if screen.date_format == DateFormat::None {
                y + 28.0
            } else if screen.show_seconds {
                y + 24.0
            } else {
                y + 14.0
            };
            draw_clock_with_ampm(
                pixmap,
                font_bold,
                &parts,
                x + 18.0,
                time_y,
                w - 36.0,
                pref,
                tokens.text_primary,
                tokens.text_secondary,
            );
            if let Some(date) = compact_date_line(screen, now) {
                let dsz = fit_font_size(font_reg, &date, 13.0, 10.0, w - 36.0);
                draw_text_crisp(
                    pixmap,
                    font_reg,
                    &date,
                    x + 18.0,
                    y + h - 28.0,
                    dsz,
                    tokens.text_secondary,
                );
            }
            (w, h)
        }
        WidgetCardKind::Fps => {
            let (w, h) = (192.0, 54.0);
            let val = format_fps(sensors.get(Metric::Fps));
            let is_empty = val == "--";
            // Never duplicate "FPS" when label is already shown.
            let unit = if screen.label_mode == LabelMode::IconOnly && screen.widget_show_units && !is_empty {
                Some("FPS")
            } else {
                None
            };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Fps,
                tokens.accent_fps,
                "FPS",
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Ram => {
            let (w, h) = (192.0, 54.0);
            let (val, unit_str) = format_ram_gb(sensors.get(Metric::RamUsed));
            let is_empty = val == "--";
            let unit = if screen.widget_show_units { Some(unit_str) } else { None };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Ram,
                tokens.accent_ram,
                "RAM",
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (218.0, 128.0);
            let sub = sensors
                .get(Metric::CpuFreq)
                .map(|mhz| format!("{:.1} GHz", mhz / 1000.0))
                .or_else(|| {
                    sensors
                        .get(Metric::CpuFanRpm)
                        .map(|rpm| format!("{:.0} RPM", rpm))
                });
            draw_bento_hardware_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Cpu,
                "CPU",
                screen.label_mode,
                sensors.get(Metric::CpuUsage),
                sensors.get(Metric::CpuTemp),
                sub.as_deref(),
                tokens.accent_cpu,
                fahrenheit,
                screen.widget_show_units,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (218.0, 128.0);
            let sub = sensors
                .get(Metric::GpuMemoryUsed)
                .map(|gb| {
                    let (n, u) = format_ram_gb(Some(gb));
                    format!("{n} {u}")
                })
                .or_else(|| {
                    sensors
                        .get(Metric::GpuPower)
                        .map(|w_val| format!("{:.0} W", w_val))
                });
            draw_bento_hardware_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Gpu,
                "GPU",
                screen.label_mode,
                sensors.get(Metric::GpuUsage),
                sensors.get(Metric::GpuTemp),
                sub.as_deref(),
                tokens.accent_gpu,
                fahrenheit,
                screen.widget_show_units,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Metric(metric) => {
            let (w, h) = (192.0, 54.0);
            let (val, unit_str) = format_metric_parts(metric, sensors.get(metric), fahrenheit);
            let is_empty = val == "--";
            let unit = if screen.widget_show_units && !(metric == Metric::Fps && screen.label_mode != LabelMode::IconOnly) {
                Some(unit_str.as_str())
            } else {
                None
            };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                icon_for_metric(metric),
                tokens.accent_extra,
                metric.compact_label(),
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_bento_hardware_card(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    icon: MetricIcon,
    label: &str,
    label_mode: LabelMode,
    usage: Option<f64>,
    temp_c: Option<f64>,
    sub_text: Option<&str>,
    accent: ([u8; 3], [u8; 3]),
    fahrenheit: bool,
    show_units: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    draw_card(pixmap, x, y, w, h, tokens.radius_lg, tokens, static_blurred);

    // Top row: Unified Icon/Text label (left), Temp Pill (right)
    draw_metric_label(
        pixmap,
        font_bold,
        icon,
        label,
        label_mode,
        x + 16.0,
        y + 17.0,
        12.5,
        accent.0,
        tokens.text_secondary,
    );
    draw_temp_pill(pixmap, font_bold, x + w - 14.0, y + 13.0, temp_c, fahrenheit, show_units, tokens.is_light);

    // Middle row: Usage % (left), Optional sub info (right)
    let (val_str, is_empty) = match usage {
        Some(v) => (format!("{:.0}", v.clamp(0.0, 100.0)), false),
        None => ("--".into(), true),
    };
    let val_color = if is_empty {
        tokens.text_muted
    } else {
        tokens.text_primary
    };
    let right_reserved = if sub_text.is_some() { 76.0 } else { 16.0 };
    let max_val_w = (w - 32.0 - right_reserved).max(70.0);
    let val_sz = fit_font_size(font_bold, &val_str, 36.0, 22.0, max_val_w);
    let val_w = draw_text_crisp(pixmap, font_bold, &val_str, x + 16.0, y + 52.0, val_sz, val_color);
    if show_units {
        let main_asc = font_bold
            .horizontal_line_metrics(val_sz)
            .map(|m| m.ascent)
            .unwrap_or(val_sz * 0.8);
        let pct_sz = (val_sz * 0.48).clamp(13.0, 17.0);
        let sub_asc = font_reg
            .horizontal_line_metrics(pct_sz)
            .map(|m| m.ascent)
            .unwrap_or(pct_sz * 0.8);
        draw_text_crisp(
            pixmap,
            font_reg,
            "%",
            x + 16.0 + val_w + 2.0,
            y + 52.0 + (main_asc - sub_asc),
            pct_sz,
            tokens.text_muted,
        );
    }

    if let Some(sub) = sub_text {
        let sub_max_w = (w - 32.0 - val_w - 26.0).clamp(40.0, 86.0);
        let sub_sz = fit_font_size(font_reg, sub, 12.0, 9.5, sub_max_w);
        draw_text_right(
            pixmap,
            font_reg,
            sub,
            x + w - 16.0,
            y + 73.0,
            sub_sz,
            tokens.text_muted,
        );
    }

    // Bottom: 7px rounded progress bar
    draw_progress_bar(
        pixmap,
        x + 16.0,
        y + h - 20.0,
        w - 32.0,
        7.0,
        usage.map(|u| (u / 100.0) as f32),
        accent.0,
        accent.1,
        tokens.track_rgba,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_mini_pill(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    icon: MetricIcon,
    icon_color: [u8; 3],
    label: &str,
    label_mode: LabelMode,
    value: &str,
    unit: Option<&str>,
    is_empty: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    draw_card(pixmap, x, y, w, h, tokens.radius_sm, tokens, static_blurred);

    let lbl_sz = 12.0;
    let lbl_y = y + (h - lbl_sz) * 0.5 - 1.0;
    let effective_mode = if w < 150.0 && label_mode == LabelMode::IconAndText {
        LabelMode::IconOnly
    } else {
        label_mode
    };
    let adv = draw_metric_label(
        pixmap,
        font_bold,
        icon,
        label,
        effective_mode,
        x + 14.0,
        lbl_y,
        lbl_sz,
        icon_color,
        tokens.text_secondary,
    );
    let left_used = 14.0 + adv + 4.0;

    let val_color = if is_empty {
        tokens.text_muted
    } else {
        tokens.text_primary
    };
    let right_x = x + w - 14.0;
    let avail_w = (w - left_used - 14.0).max(40.0);

    if let Some(u) = unit {
        let unit_sz = 11.5;
        let unit_w = measure_text(font_reg, u, unit_sz) + 3.0;
        let val_sz = fit_font_size(font_bold, value, 21.0, 12.0, (avail_w - unit_w).max(24.0));
        let val_y = y + (h - val_sz) * 0.5 - 1.5;
        let val_asc = font_bold
            .horizontal_line_metrics(val_sz)
            .map(|m| m.ascent)
            .unwrap_or(val_sz * 0.8);
        let u_asc = font_reg
            .horizontal_line_metrics(unit_sz)
            .map(|m| m.ascent)
            .unwrap_or(unit_sz * 0.8);
        let uw = draw_text_right(
            pixmap,
            font_reg,
            u,
            right_x,
            val_y + (val_asc - u_asc),
            unit_sz,
            tokens.text_muted,
        );
        draw_text_right(
            pixmap,
            font_bold,
            value,
            right_x - uw - 3.0,
            val_y,
            val_sz,
            val_color,
        );
    } else {
        let val_sz = fit_font_size(font_bold, value, 22.0, 13.0, avail_w);
        let val_y = y + (h - val_sz) * 0.5 - 1.5;
        draw_text_right(pixmap, font_bold, value, right_x, val_y, val_sz, val_color);
    }
}

// ============================================================================
// Preset 2: Arc Gauges (with Tester's fixes: 148x170 Arcs, 132x50 right pills)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_arc_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (448.0, 80.0);
            draw_card(pixmap, x, y, w, h, tokens.radius_lg, tokens, static_blurred);
            let parts = clock_parts(screen, now);
            let pref = if screen.show_seconds { 42.0 } else { 54.0 };
            draw_clock_with_ampm(
                pixmap,
                font_bold,
                &parts,
                x + 20.0,
                y + if screen.show_seconds { 16.0 } else { 11.0 },
                250.0,
                pref,
                [255, 255, 255],
                tokens.text_secondary,
            );
            if let Some((l1, l2)) = two_line_date(screen, now, false) {
                let s1 = fit_font_size(font_bold, &l1, 14.0, 11.0, 150.0);
                let s2 = fit_font_size(font_reg, &l2, 12.0, 10.0, 150.0);
                draw_text_right(pixmap, font_bold, &l1, x + w - 20.0, y + 20.0, s1, [255, 255, 255]);
                draw_text_right(pixmap, font_reg, &l2, x + w - 20.0, y + 41.0, s2, tokens.text_secondary);
            }
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (148.0, 170.0);
            draw_arc_hardware_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Cpu,
                "CPU",
                screen.label_mode,
                sensors.get(Metric::CpuUsage),
                sensors.get(Metric::CpuTemp),
                tokens.accent_cpu,
                fahrenheit,
                screen.widget_show_units,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (148.0, 170.0);
            draw_arc_hardware_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Gpu,
                "GPU",
                screen.label_mode,
                sensors.get(Metric::GpuUsage),
                sensors.get(Metric::GpuTemp),
                tokens.accent_gpu,
                fahrenheit,
                screen.widget_show_units,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Ram => {
            // Narrow 132x50 right pill: icon + value + unit (no verbose text label so 64.0 GB never clips)
            let (w, h) = (132.0, 50.0);
            let (val, unit_str) = format_ram_gb(sensors.get(Metric::RamUsed));
            let is_empty = val == "--";
            let unit = if screen.widget_show_units { Some(unit_str) } else { None };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Ram,
                tokens.accent_ram,
                "RAM",
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Fps => {
            let (w, h) = (132.0, 50.0);
            let val = format_fps(sensors.get(Metric::Fps));
            let is_empty = val == "--";
            let unit = if screen.widget_show_units && !is_empty { Some("FPS") } else { None };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Fps,
                tokens.accent_fps,
                "FPS",
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Metric(metric) => {
            let (w, h) = (132.0, 50.0);
            let (val, unit_str) = format_metric_parts(metric, sensors.get(metric), fahrenheit);
            let is_empty = val == "--";
            let unit = if screen.widget_show_units { Some(unit_str.as_str()) } else { None };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                icon_for_metric(metric),
                tokens.accent_extra,
                metric.compact_label(),
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_arc_hardware_card(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    icon: MetricIcon,
    label: &str,
    label_mode: LabelMode,
    usage: Option<f64>,
    temp_c: Option<f64>,
    accent: ([u8; 3], [u8; 3]),
    fahrenheit: bool,
    show_units: bool,
    _font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    draw_card(pixmap, x, y, w, h, tokens.radius_lg, tokens, static_blurred);

    let cx = x + w * 0.5;
    let cy = y + 74.0;
    let radius = 50.0;
    draw_arc_gauge(
        pixmap,
        cx,
        cy,
        radius,
        11.0,
        usage.map(|u| (u / 100.0) as f32),
        accent.0,
        accent.1,
        tokens.track_rgba,
    );

    let (val_str, is_empty) = match usage {
        Some(v) => {
            if show_units {
                (format!("{:.0}%", v.clamp(0.0, 100.0)), false)
            } else {
                (format!("{:.0}", v.clamp(0.0, 100.0)), false)
            }
        }
        None => ("--".into(), true),
    };
    let val_color = if is_empty {
        tokens.text_muted
    } else {
        [255, 255, 255]
    };
    let val_sz = fit_font_size(font_bold, &val_str, 28.0, 18.0, 74.0);
    draw_text_center(pixmap, font_bold, &val_str, cx, cy - val_sz * 0.62, val_sz, val_color);

    draw_metric_label_centered(pixmap, font_bold, icon, label, label_mode, cx, cy + 16.0, 11.5, accent.0, tokens.text_secondary);

    let temp_str = if show_units {
        format_temp(temp_c, fahrenheit, false)
    } else {
        format_temp(temp_c, fahrenheit, true)
    };
    let (temp_fg, _) = temp_colors(temp_c);
    let t_sz = fit_font_size(font_bold, &temp_str, 14.0, 11.0, w - 24.0);
    draw_text_center(pixmap, font_bold, &temp_str, cx, y + h - 29.0, t_sz, temp_fg);
}

// ============================================================================
// Preset 3: Minimal Sparkline
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_sparkline_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    history: &MetricHistory,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (218.0, 76.0);
            draw_card(pixmap, x, y, w, h, 18.0, tokens, static_blurred);
            let parts = clock_parts(screen, now);
            let has_date = screen.date_format != DateFormat::None;
            let max_time_w = if has_date { 142.0 } else { w - 30.0 };
            let pref = if screen.show_seconds { 32.0 } else { 46.0 };
            draw_clock_with_ampm(
                pixmap,
                font_bold,
                &parts,
                x + 15.0,
                y + if screen.show_seconds { 20.0 } else { 13.0 },
                max_time_w,
                pref,
                [255, 255, 255],
                tokens.text_secondary,
            );
            if let Some((l1, l2)) = two_line_date(screen, now, true) {
                draw_text_right(pixmap, font_bold, &l1, x + w - 14.0, y + 20.0, 12.0, [255, 255, 255]);
                draw_text_right(pixmap, font_reg, &l2, x + w - 14.0, y + 38.0, 11.5, tokens.text_secondary);
            }
            (w, h)
        }
        WidgetCardKind::Fps => {
            let (w, h) = (124.0, 46.0);
            draw_card(pixmap, x, y, w, h, tokens.radius_sm, tokens, static_blurred);
            let val = format_fps(sensors.get(Metric::Fps));
            let is_empty = val == "--";
            let dot_color = if is_empty {
                tokens.text_muted
            } else {
                tokens.accent_fps
            };
            if let Some(dot) = PathBuilder::from_circle(x + 16.0, y + h * 0.5, 4.0) {
                let mut dp = Paint::default();
                dp.anti_alias = true;
                dp.set_color(Color::from_rgba8(dot_color[0], dot_color[1], dot_color[2], 255));
                pixmap.fill_path(&dot, &dp, FillRule::Winding, Transform::identity(), None);
            }
            let val_color = if is_empty {
                tokens.text_muted
            } else {
                [255, 255, 255]
            };
            let show_fps_tag = (screen.label_mode != LabelMode::IconOnly || screen.widget_show_units) && !is_empty;
            let right_x = x + w - 12.0;
            if show_fps_tag {
                let tag_w = draw_text_right(pixmap, font_reg, "FPS", right_x, y + 17.5, 11.0, tokens.text_muted);
                let vsz = fit_font_size(font_bold, &val, 20.0, 13.0, (w - 38.0 - tag_w).max(30.0));
                draw_text_right(pixmap, font_bold, &val, right_x - tag_w - 4.0, y + 11.0, vsz, val_color);
            } else {
                let vsz = fit_font_size(font_bold, &val, 20.0, 13.0, w - 36.0);
                draw_text_right(pixmap, font_bold, &val, right_x, y + 11.0, vsz, val_color);
            }
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (144.0, 116.0);
            let main_val = match sensors.get(Metric::CpuUsage) {
                Some(v) => {
                    if screen.widget_show_units {
                        format!("{:.0}%", v.clamp(0.0, 100.0))
                    } else {
                        format!("{:.0}", v.clamp(0.0, 100.0))
                    }
                }
                None => "--".into(),
            };
            let top_right = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true);
            let (tr_col, _) = temp_colors(sensors.get(Metric::CpuTemp));
            draw_sparkline_dock_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Cpu,
                "CPU",
                screen.label_mode,
                &top_right,
                tr_col,
                &main_val,
                sensors.get(Metric::CpuUsage).is_none(),
                &history.cpu,
                tokens.accent_cpu.0,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (144.0, 116.0);
            let main_val = match sensors.get(Metric::GpuUsage) {
                Some(v) => {
                    if screen.widget_show_units {
                        format!("{:.0}%", v.clamp(0.0, 100.0))
                    } else {
                        format!("{:.0}", v.clamp(0.0, 100.0))
                    }
                }
                None => "--".into(),
            };
            let top_right = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, true);
            let (tr_col, _) = temp_colors(sensors.get(Metric::GpuTemp));
            draw_sparkline_dock_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Gpu,
                "GPU",
                screen.label_mode,
                &top_right,
                tr_col,
                &main_val,
                sensors.get(Metric::GpuUsage).is_none(),
                &history.gpu,
                tokens.accent_gpu.0,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Ram => {
            let (w, h) = (144.0, 116.0);
            let (num, unit) = format_ram_gb(sensors.get(Metric::RamUsed));
            let is_empty = num == "--";
            let main_val = if screen.widget_show_units && !is_empty {
                format!("{num} {unit}")
            } else {
                num
            };
            let top_right = match sensors.get(Metric::RamUsage) {
                Some(v) => format!("{:.0}%", v.clamp(0.0, 100.0)),
                None => "--%".into(),
            };
            draw_sparkline_dock_card(
                pixmap,
                x,
                y,
                w,
                h,
                MetricIcon::Ram,
                "RAM",
                screen.label_mode,
                &top_right,
                tokens.text_secondary,
                &main_val,
                is_empty,
                &history.ram,
                tokens.accent_ram,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        WidgetCardKind::Metric(metric) => {
            let (w, h) = (192.0, 54.0);
            let (val, unit_str) = format_metric_parts(metric, sensors.get(metric), fahrenheit);
            let is_empty = val == "--";
            let unit = if screen.widget_show_units && !(metric == Metric::Fps && screen.label_mode != LabelMode::IconOnly) {
                Some(unit_str.as_str())
            } else {
                None
            };
            draw_mini_pill(
                pixmap,
                x,
                y,
                w,
                h,
                icon_for_metric(metric),
                tokens.accent_extra,
                metric.compact_label(),
                screen.label_mode,
                &val,
                unit,
                is_empty,
                font_reg,
                font_bold,
                tokens,
                static_blurred,
            );
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_sparkline_dock_card(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    icon: MetricIcon,
    label: &str,
    label_mode: LabelMode,
    top_right: &str,
    top_right_color: [u8; 3],
    main_val: &str,
    is_empty: bool,
    samples: &VecDeque<f32>,
    accent: [u8; 3],
    _font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    draw_card(pixmap, x, y, w, h, 18.0, tokens, static_blurred);

    // Top row: Unified Icon/Text label (left), Temp / % (right)
    draw_metric_label(
        pixmap,
        font_bold,
        icon,
        label,
        label_mode,
        x + 12.0,
        y + 13.0,
        11.5,
        accent,
        tokens.text_secondary,
    );
    let tr_sz = fit_font_size(font_bold, top_right, 12.0, 10.0, 44.0);
    draw_text_right(
        pixmap,
        font_bold,
        top_right,
        x + w - 12.0,
        y + 12.5,
        tr_sz,
        top_right_color,
    );

    // Main value with auto-shrink so "64.0 GB" NEVER truncates inside 144px card!
    let val_color = if is_empty {
        tokens.text_muted
    } else {
        [255, 255, 255]
    };
    let val_sz = fit_font_size(font_bold, main_val, 26.0, 16.0, w - 24.0);
    draw_text_crisp(pixmap, font_bold, main_val, x + 12.0, y + 36.0, val_sz, val_color);

    // Sparkline at bottom (26px tall)
    draw_sparkline(
        pixmap,
        x + 12.0,
        y + h - 36.0,
        w - 24.0,
        26.0,
        samples,
        accent,
        tokens.track_rgba,
    );
}


// ============================================================================
// 9. Extra Shape Primitives (Chamfer, SegmentedBar, DotMatrix, Circle, Icons)
// ============================================================================

fn chamfer_rect_path(x: f32, y: f32, w: f32, h: f32, cut: f32) -> Option<Path> {
    let c = cut.min(w * 0.4).min(h * 0.4);
    let mut pb = PathBuilder::new();
    pb.move_to(x + c, y);
    pb.line_to(x + w, y);
    pb.line_to(x + w, y + h - c);
    pb.line_to(x + w - c, y + h);
    pb.line_to(x, y + h);
    pb.line_to(x, y + c);
    pb.close();
    pb.finish()
}

fn draw_chamfer_card(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    cut: f32,
    bg_rgba: [u8; 4],
    border_rgba: [u8; 4],
    left_accent: Option<[u8; 3]>,
) {
    let Some(path) = chamfer_rect_path(x, y, w, h, cut) else {
        return;
    };
    let mut fill = Paint::default();
    fill.anti_alias = true;
    fill.set_color(Color::from_rgba8(bg_rgba[0], bg_rgba[1], bg_rgba[2], bg_rgba[3]));
    pixmap.fill_path(&path, &fill, FillRule::Winding, Transform::identity(), None);

    if let Some(accent) = left_accent {
        if let Some(bar) = rounded_rect_path(x, y + cut, 4.0, (h - cut - 10.0).max(8.0), 1.5) {
            let mut ap = Paint::default();
            ap.anti_alias = true;
            ap.set_color(Color::from_rgba8(accent[0], accent[1], accent[2], 255));
            pixmap.fill_path(&bar, &ap, FillRule::Winding, Transform::identity(), None);
        }
    }

    let mut sp = Paint::default();
    sp.anti_alias = true;
    sp.set_color(Color::from_rgba8(border_rgba[0], border_rgba[1], border_rgba[2], border_rgba[3]));
    let stroke = Stroke {
        width: 1.5,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &sp, &stroke, Transform::identity(), None);
}

fn draw_segmented_bar(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    segments: usize,
    frac: f32,
    active_rgb: [u8; 3],
    empty_rgba: [u8; 4],
) {
    let gap = 4.0f32;
    let seg_w = ((w - gap * (segments as f32 - 1.0)) / segments as f32).max(2.0);
    let filled = ((frac.clamp(0.0, 1.0) * segments as f32).round() as usize).min(segments);
    let mut p = Paint::default();
    p.anti_alias = true;
    for i in 0..segments {
        let sx = x + i as f32 * (seg_w + gap);
        if let Some(r) = rounded_rect_path(sx, y, seg_w, h, 1.5) {
            if i < filled {
                p.set_color(Color::from_rgba8(active_rgb[0], active_rgb[1], active_rgb[2], 255));
            } else {
                p.set_color(Color::from_rgba8(empty_rgba[0], empty_rgba[1], empty_rgba[2], empty_rgba[3]));
            }
            pixmap.fill_path(&r, &p, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn draw_dot_matrix_bar(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    dots: usize,
    diameter: f32,
    gap: f32,
    frac: f32,
    active_rgb: [u8; 3],
    empty_rgba: [u8; 4],
) {
    let r = diameter * 0.5;
    let filled = ((frac.clamp(0.0, 1.0) * dots as f32).round() as usize).min(dots);
    let mut p = Paint::default();
    p.anti_alias = true;
    for i in 0..dots {
        let cx = x + r + i as f32 * (diameter + gap);
        let cy = y + r;
        if let Some(c) = PathBuilder::from_circle(cx, cy, r) {
            if i < filled {
                p.set_color(Color::from_rgba8(active_rgb[0], active_rgb[1], active_rgb[2], 255));
            } else {
                p.set_color(Color::from_rgba8(empty_rgba[0], empty_rgba[1], empty_rgba[2], empty_rgba[3]));
            }
            pixmap.fill_path(&c, &p, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn draw_flat_tile(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    bg_rgba: [u8; 4],
) {
    if let Some(path) = rounded_rect_path(x, y, w, h, radius) {
        let mut fill = Paint::default();
        fill.anti_alias = true;
        fill.set_color(Color::from_rgba8(bg_rgba[0], bg_rgba[1], bg_rgba[2], bg_rgba[3]));
        pixmap.fill_path(&path, &fill, FillRule::Winding, Transform::identity(), None);

        let mut sp = Paint::default();
        sp.anti_alias = true;
        sp.set_color(Color::from_rgba8(255, 255, 255, 42));
        let stroke = Stroke { width: 1.5, ..Stroke::default() };
        pixmap.stroke_path(&path, &sp, &stroke, Transform::identity(), None);
    }
}

fn draw_circle_card(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    bg_rgba: [u8; 4],
    border_rgba: [u8; 4],
) {
    let Some(path) = PathBuilder::from_circle(cx, cy, radius) else {
        return;
    };
    let mut fill = Paint::default();
    fill.anti_alias = true;
    fill.set_color(Color::from_rgba8(bg_rgba[0], bg_rgba[1], bg_rgba[2], bg_rgba[3]));
    pixmap.fill_path(&path, &fill, FillRule::Winding, Transform::identity(), None);

    let mut sp = Paint::default();
    sp.anti_alias = true;
    sp.set_color(Color::from_rgba8(border_rgba[0], border_rgba[1], border_rgba[2], border_rgba[3]));
    let stroke = Stroke { width: 1.5, ..Stroke::default() };
    pixmap.stroke_path(&path, &sp, &stroke, Transform::identity(), None);
}

fn draw_concentric_ring(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    stroke_w: f32,
    frac: f32,
    rgb: [u8; 3],
    track_rgba: [u8; 4],
) {
    // Full track ring
    if let Some(track) = arc_path(cx, cy, radius, -90.0, 270.0, 72) {
        let mut tp = Paint::default();
        tp.anti_alias = true;
        tp.set_color(Color::from_rgba8(track_rgba[0], track_rgba[1], track_rgba[2], track_rgba[3]));
        let stroke = Stroke {
            width: stroke_w,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&track, &tp, &stroke, Transform::identity(), None);
    }

    let f = frac.clamp(0.0, 1.0);
    if f > 0.01 {
        let sweep = (f * 355.0).max(8.0);
        let end_deg = -90.0 + sweep;
        if let Some(active) = arc_path(cx, cy, radius, -90.0, end_deg, 64) {
            let mut ap = Paint::default();
            ap.anti_alias = true;
            ap.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], 255));
            let stroke = Stroke {
                width: stroke_w,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&active, &ap, &stroke, Transform::identity(), None);
        }
        // Bright planet dot at end of arc
        let rad = end_deg.to_radians();
        let dx = cx + radius * rad.cos();
        let dy = cy + radius * rad.sin();
        if let Some(dot) = PathBuilder::from_circle(dx, dy, stroke_w * 0.42) {
            let mut dp = Paint::default();
            dp.anti_alias = true;
            dp.set_color(Color::from_rgba8(255, 255, 255, 245));
            pixmap.fill_path(&dot, &dp, FillRule::Winding, Transform::identity(), None);
        }
    }
}

// ============================================================================
// Preset 4: Cyberpunk / Gaming
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_cyberpunk_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Fps => {
            let (w, h) = (232.0, 142.0);
            draw_chamfer_card(
                pixmap, x, y, w, h, 14.0,
                [12, 15, 22, 228],
                [250, 204, 21, 140],
                Some([250, 204, 21]),
            );
            draw_metric_label(pixmap, font_bold, MetricIcon::Fps, "FPS", screen.label_mode, x + 16.0, y + 12.0, 12.0, [250, 204, 21], [250, 204, 21]);
            // Mini clock top-right
            let ck = clock_parts(screen, now);
            let mini_clock = if let Some(ap) = ck.ampm {
                format!("{} {}", ck.main, ap)
            } else {
                ck.main
            };
            let cksz = fit_font_size(font_bold, &mini_clock, 13.5, 11.5, 118.0);
            draw_text_right(pixmap, font_bold, &mini_clock, x + w - 14.0, y + 11.0, cksz, [203, 213, 225]);

            let fps_txt = format_fps(sensors.get(Metric::Fps));
            let fsz = fit_font_size(font_bold, &fps_txt, 74.0, 34.0, w - 32.0);
            draw_text_crisp(pixmap, font_bold, &fps_txt, x + 18.0, y + 40.0, fsz, [254, 240, 138]);
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (204.0, 142.0);
            draw_chamfer_card(
                pixmap, x, y, w, h, 14.0,
                [12, 16, 26, 228],
                [56, 189, 248, 145],
                None,
            );
            // Fixed per Tester: label is GPU LOAD (never CPU LOAD!)
            draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 16.0, y + 12.0, 12.0, [56, 189, 248], [56, 189, 248]);
            let temp_txt = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, false);
            let (tfg, _) = temp_colors(sensors.get(Metric::GpuTemp));
            draw_text_right(pixmap, font_bold, &temp_txt, x + w - 14.0, y + 12.0, 13.0, tfg);

            let gpu_pct = sensors.get(Metric::GpuUsage);
            let val_txt = match gpu_pct {
                Some(v) => format!("{:.0}", v.clamp(0.0, 100.0)),
                None => "--".into(),
            };
            let vsz = fit_font_size(font_bold, &val_txt, 36.0, 24.0, 70.0);
            let vw = draw_text_crisp(pixmap, font_bold, &val_txt, x + 14.0, y + 46.0, vsz, [255, 255, 255]);
            if screen.widget_show_units && gpu_pct.is_some() {
                draw_text_crisp(pixmap, font_reg, "%", x + 16.0 + vw, y + 58.0, 14.5, [148, 163, 184]);
            }
            let vram = match sensors.get(Metric::GpuMemoryUsed) {
                Some(v) => format!("VRAM {:.1}G", v.max(0.0)),
                None => "VRAM --".into(),
            };
            let vramsz = fit_font_size(font_bold, &vram, 11.5, 9.5, 84.0);
            draw_text_right(pixmap, font_bold, &vram, x + w - 12.0, y + 64.0, vramsz, [203, 213, 225]);

            let frac = gpu_pct.map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            draw_segmented_bar(
                pixmap, x + 16.0, y + h - 26.0, w - 32.0, 10.0, 10, frac,
                [56, 189, 248], [255, 255, 255, 32],
            );
            (w, h)
        }
        WidgetCardKind::GamingFooter => {
            let (w, h) = (448.0, 56.0);
            draw_chamfer_card(
                pixmap, x, y, w, h, 12.0,
                [12, 15, 22, 228],
                [226, 232, 240, 72],
                None,
            );
            // Left half: CPU temp + %
            let cpu_t = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true);
            let cpu_u = match sensors.get(Metric::CpuUsage) {
                Some(v) => format!("{:.0}%", v.clamp(0.0, 100.0)),
                None => "--".into(),
            };
            draw_text_crisp(pixmap, font_bold, "CPU", x + 18.0, y + 20.0, 13.0, [250, 204, 21]);
            draw_text_crisp(pixmap, font_bold, &cpu_t, x + 58.0, y + 14.0, 24.0, [255, 255, 255]);
            draw_text_crisp(pixmap, font_reg, &cpu_u, x + 126.0, y + 20.0, 14.0, [203, 213, 225]);

            // Center divider
            if let Some(div) = rounded_rect_path(x + w * 0.5, y + 12.0, 1.5, h - 24.0, 0.5) {
                let mut dp = Paint::default();
                dp.set_color(Color::from_rgba8(255, 255, 255, 45));
                pixmap.fill_path(&div, &dp, FillRule::Winding, Transform::identity(), None);
            }

            // Right half: FAN RPM
            let (fan_v, fan_u) = format_metric_parts(Metric::CpuFanRpm, sensors.get(Metric::CpuFanRpm), fahrenheit);
            draw_text_crisp(pixmap, font_bold, "FAN", x + w * 0.5 + 22.0, y + 20.0, 13.0, [56, 189, 248]);
            let fan_full = if screen.widget_show_units && !fan_u.is_empty() && fan_v != "--" {
                format!("{fan_v} {fan_u}")
            } else {
                fan_v
            };
            let fansz = fit_font_size(font_bold, &fan_full, 22.0, 14.0, w * 0.5 - 82.0);
            draw_text_right(pixmap, font_bold, &fan_full, x + w - 18.0, y + 15.0, fansz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            draw_metric_mini_pill(pixmap, x, y, 188.0, 48.0, m, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_reg, font_bold, tokens, static_blurred);
            (188.0, 48.0)
        }
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// Preset 5: Anime / Showcase (~80% open wallpaper / GIF)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_anime_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::ThermalChip => {
            let (w, h) = (150.0, 34.0);
            draw_card(pixmap, x, y, w, h, 17.0, tokens, static_blurred);
            let ct = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true);
            let gt = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, true);
            let left = format!("CPU {ct}");
            let right = format!("GPU {gt}");
            let lsz = fit_font_size(font_bold, &left, 12.0, 9.5, 62.0);
            let rsz = fit_font_size(font_bold, &right, 12.0, 9.5, 62.0);
            draw_text_crisp(pixmap, font_bold, &left, x + 12.0, y + 10.0, lsz, [157, 23, 77]);
            draw_text_center(pixmap, font_bold, "·", x + w * 0.5, y + 9.0, 13.0, [148, 163, 184]);
            draw_text_right(pixmap, font_bold, &right, x + w - 12.0, y + 10.0, rsz, [2, 132, 199]);
            (w, h)
        }
        WidgetCardKind::Clock => {
            let (w, h) = (214.0, 118.0);
            draw_card(pixmap, x, y, w, h, 26.0, tokens, static_blurred);
            let parts = clock_parts(screen, now);
            draw_clock_with_ampm(
                pixmap, font_bold, &parts, x + 18.0, y + 16.0, w - 36.0, 60.0,
                tokens.text_primary, [100, 116, 139],
            );
            if let Some(date) = compact_date_line(screen, now) {
                let dsz = fit_font_size(font_bold, &date, 12.5, 10.0, w - 52.0);
                let dw = measure_text(font_bold, &date, dsz);
                let pw = (dw + 20.0).min(w - 32.0);
                if let Some(pill) = rounded_rect_path(x + 18.0, y + h - 34.0, pw, 22.0, 11.0) {
                    let mut pp = Paint::default();
                    pp.anti_alias = true;
                    pp.set_color(Color::from_rgba8(252, 231, 243, 240)); // soft pastel pink
                    pixmap.fill_path(&pill, &pp, FillRule::Winding, Transform::identity(), None);
                }
                draw_text_crisp(pixmap, font_bold, &date, x + 28.0, y + h - 29.5, dsz, [157, 23, 77]);
            }
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            draw_metric_mini_pill(pixmap, x, y, 184.0, 46.0, m, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_reg, font_bold, tokens, static_blurred);
            (184.0, 46.0)
        }
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// Preset 6: Metro / Full Monitor (4x4 High-Contrast Flat Tiles)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_metro_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    _tokens: &ThemeTokens,
    now: &DateTime<Local>,
) -> (f32, f32) {
    let r = 6.0;
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (227.0, 111.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [30, 41, 59, 232]); // #1E293B
            if let Some(date) = compact_date_line(screen, now) {
                let dsz = fit_font_size(font_bold, &date, 12.0, 10.0, w - 28.0);
                draw_text_crisp(pixmap, font_bold, &date, x + 14.0, y + 12.0, dsz, [148, 163, 184]);
            }
            let parts = clock_parts(screen, now);
            draw_clock_with_ampm(
                pixmap, font_bold, &parts, x + 14.0, y + 40.0, w - 28.0, 54.0,
                [255, 255, 255], [203, 213, 225],
            );
            (w, h)
        }
        WidgetCardKind::Fps => {
            let (w, h) = (111.0, 111.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [5, 150, 105, 234]); // #059669
            draw_metric_label(pixmap, font_bold, MetricIcon::Fps, "FPS", screen.label_mode, x + 12.0, y + 12.0, 12.0, [209, 250, 229], [209, 250, 229]);
            let fps = format_fps(sensors.get(Metric::Fps));
            let fsz = fit_font_size(font_bold, &fps, 38.0, 22.0, w - 22.0);
            draw_text_crisp(pixmap, font_bold, &fps, x + 12.0, y + 54.0, fsz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Metric(Metric::BoardTemp) => {
            let (w, h) = (110.0, 111.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [217, 119, 6, 234]); // #D97706
            draw_metric_label(pixmap, font_bold, MetricIcon::Mainboard, "BOARD", screen.label_mode, x + 12.0, y + 12.0, 12.0, [254, 243, 199], [254, 243, 199]);
            let t = if sensors.get(Metric::BoardTemp).is_some() { format_temp(sensors.get(Metric::BoardTemp), fahrenheit, true) } else { "--".into() };
            let tsz = fit_font_size(font_bold, &t, 38.0, 22.0, w - 22.0);
            draw_text_crisp(pixmap, font_bold, &t, x + 12.0, y + 54.0, tsz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (227.0, 227.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [2, 132, 199, 234]); // #0284C7
            draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 16.0, y + 14.0, 14.0, [224, 242, 254], [224, 242, 254]);
            let t = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, false);
            draw_text_right(pixmap, font_bold, &t, x + w - 16.0, y + 14.0, 15.0, [255, 255, 255]);
            let pct = sensors.get(Metric::CpuUsage);
            let val = pct.map(|v| format!("{:.0}", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            let vsz = fit_font_size(font_bold, &val, 64.0, 34.0, w - 58.0);
            let vw = draw_text_crisp(pixmap, font_bold, &val, x + 16.0, y + 76.0, vsz, [255, 255, 255]);
            if screen.widget_show_units && pct.is_some() {
                draw_text_crisp(pixmap, font_reg, "%", x + 20.0 + vw, y + 106.0, 22.0, [224, 242, 254]);
            }
            let freq = sensors.get(Metric::CpuFreq).map(|f| if f >= 100.0 { format!("{:.1} GHz", f / 1000.0) } else { format!("{f:.1} GHz") }).unwrap_or_else(|| "--".into());
            let pwr = sensors.get(Metric::CpuPower).map(|p| format!("{p:.0}W")).unwrap_or_else(|| "--".into());
            let sub = format!("{freq} · {pwr}");
            let ssz = fit_font_size(font_reg, &sub, 14.0, 11.0, w - 32.0);
            draw_text_crisp(pixmap, font_reg, &sub, x + 16.0, y + 154.0, ssz, [224, 242, 254]);
            draw_progress_bar(pixmap, x + 16.0, y + h - 22.0, w - 32.0, 8.0, pct.map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)), [255, 255, 255], [224, 242, 254], [255, 255, 255, 58]);
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (227.0, 227.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [13, 148, 136, 234]); // #0D9488
            draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 16.0, y + 14.0, 14.0, [204, 251, 241], [204, 251, 241]);
            let t = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, false);
            draw_text_right(pixmap, font_bold, &t, x + w - 16.0, y + 14.0, 15.0, [255, 255, 255]);
            let pct = sensors.get(Metric::GpuUsage);
            let val = pct.map(|v| format!("{:.0}", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            let vsz = fit_font_size(font_bold, &val, 64.0, 34.0, w - 58.0);
            let vw = draw_text_crisp(pixmap, font_bold, &val, x + 16.0, y + 76.0, vsz, [255, 255, 255]);
            if screen.widget_show_units && pct.is_some() {
                draw_text_crisp(pixmap, font_reg, "%", x + 20.0 + vw, y + 106.0, 22.0, [204, 251, 241]);
            }
            let vram = sensors.get(Metric::GpuMemoryUsed).map(|v| format!("VRAM {v:.1} GB")).unwrap_or_else(|| "VRAM --".into());
            let ssz = fit_font_size(font_reg, &vram, 14.0, 11.0, w - 32.0);
            draw_text_crisp(pixmap, font_reg, &vram, x + 16.0, y + 154.0, ssz, [204, 251, 241]);
            draw_progress_bar(pixmap, x + 16.0, y + h - 22.0, w - 32.0, 8.0, pct.map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)), [255, 255, 255], [204, 251, 241], [255, 255, 255, 58]);
            (w, h)
        }
        WidgetCardKind::Ram => {
            let (w, h) = (111.0, 110.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [124, 58, 237, 234]); // #7C3AED
            draw_metric_label(pixmap, font_bold, MetricIcon::Ram, "RAM", screen.label_mode, x + 12.0, y + 12.0, 12.0, [237, 233, 254], [237, 233, 254]);
            let (rv, ru) = format_ram_gb(sensors.get(Metric::RamUsed));
            let rsz = fit_font_size(font_bold, &rv, 30.0, 20.0, w - 22.0);
            draw_text_crisp(pixmap, font_bold, &rv, x + 12.0, y + 52.0, rsz, [255, 255, 255]);
            if screen.widget_show_units && !ru.is_empty() {
                draw_text_crisp(pixmap, font_reg, ru, x + 12.0, y + 84.0, 12.0, [237, 233, 254]);
            }
            (w, h)
        }
        WidgetCardKind::Network => {
            let (w, h) = (227.0, 110.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [37, 99, 235, 234]); // #2563EB
            draw_metric_label(pixmap, font_bold, MetricIcon::Network, "NETWORK", screen.label_mode, x + 14.0, y + 12.0, 12.0, [219, 234, 254], [219, 234, 254]);
            let (dv, du) = match sensors.get(Metric::NetDown) {
                Some(v) => format_speed_mb(v),
                None => ("--".into(), String::new()),
            };
            let (uv, uu) = match sensors.get(Metric::NetUp) {
                Some(v) => format_speed_mb(v),
                None => ("--".into(), String::new()),
            };
            let down_txt = if screen.widget_show_units && !du.is_empty() { format!("↓ {dv} {du}") } else { format!("↓ {dv}") };
            let up_txt = if screen.widget_show_units && !uu.is_empty() { format!("↑ {uv} {uu}") } else { format!("↑ {uv}") };
            let dsz = fit_font_size(font_bold, &down_txt, 19.0, 13.0, w - 28.0);
            let usz = fit_font_size(font_bold, &up_txt, 17.0, 12.0, w - 28.0);
            draw_text_crisp(pixmap, font_bold, &down_txt, x + 14.0, y + 42.0, dsz, [255, 255, 255]);
            draw_text_crisp(pixmap, font_bold, &up_txt, x + 14.0, y + 72.0, usz, [219, 234, 254]);
            (w, h)
        }
        WidgetCardKind::Metric(Metric::CpuFanRpm) => {
            let (w, h) = (110.0, 110.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [71, 85, 105, 234]); // #475569
            draw_metric_label(pixmap, font_bold, MetricIcon::Fan, "FAN", screen.label_mode, x + 12.0, y + 12.0, 12.0, [226, 232, 240], [226, 232, 240]);
            let (fv, fu) = format_metric_parts(Metric::CpuFanRpm, sensors.get(Metric::CpuFanRpm), fahrenheit);
            let fsz = fit_font_size(font_bold, &fv, 30.0, 18.0, w - 22.0);
            draw_text_crisp(pixmap, font_bold, &fv, x + 12.0, y + 52.0, fsz, [255, 255, 255]);
            if screen.widget_show_units && !fu.is_empty() && fv != "--" {
                draw_text_crisp(pixmap, font_reg, &fu, x + 12.0, y + 84.0, 12.0, [203, 213, 225]);
            }
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            let (w, h) = (110.0, 110.0);
            draw_flat_tile(pixmap, x, y, w, h, r, [51, 65, 85, 234]);
            let (v, u) = format_metric_parts(m, sensors.get(m), fahrenheit);
            draw_text_crisp(pixmap, font_bold, m.short_label(), x + 10.0, y + 12.0, 11.5, [203, 213, 225]);
            let vsz = fit_font_size(font_bold, &v, 28.0, 16.0, w - 20.0);
            draw_text_crisp(pixmap, font_bold, &v, x + 10.0, y + 50.0, vsz, [255, 255, 255]);
            if screen.widget_show_units && !u.is_empty() && v != "--" {
                draw_text_crisp(pixmap, font_reg, &u, x + 10.0, y + 82.0, 11.5, [203, 213, 225]);
            }
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// Preset 7: Space / Galaxy (Concentric Orbital Rings + 3 Bottom Legend Pills)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_space_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::OrbitalCore => {
            let r = 176.0f32;
            let cx = x + r;
            let cy = y + r;
            draw_circle_card(pixmap, cx, cy, r, [10, 9, 24, 198], [199, 210, 254, 68]);

            let cpu_f = sensors.get(Metric::CpuUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            let gpu_f = sensors.get(Metric::GpuUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            let ram_f = sensors.get(Metric::RamUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);

            draw_concentric_ring(pixmap, cx, cy, 148.0, 11.0, cpu_f, [56, 189, 248], [255, 255, 255, 26]);
            draw_concentric_ring(pixmap, cx, cy, 126.0, 11.0, gpu_f, [52, 211, 153], [255, 255, 255, 26]);
            draw_concentric_ring(pixmap, cx, cy, 104.0, 11.0, ram_f, [192, 132, 252], [255, 255, 255, 26]);

            // Centered clock + date
            let parts = clock_parts(screen, now);
            let time_str = if let Some(ap) = parts.ampm {
                format!("{} {}", parts.main, ap)
            } else {
                parts.main
            };
            let tsz = fit_font_size(font_bold, &time_str, 48.0, 24.0, 164.0);
            draw_text_center(pixmap, font_bold, &time_str, cx, cy - tsz * 0.62, tsz, [255, 255, 255]);
            if let Some(date) = compact_date_line(screen, now) {
                let dsz = fit_font_size(font_reg, &date, 13.0, 10.0, 152.0);
                draw_text_center(pixmap, font_reg, &date, cx, cy + 20.0, dsz, [203, 213, 225]);
            }
            (r * 2.0, r * 2.0)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (144.0, 50.0);
            draw_card(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
            draw_metric_label_centered(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + w * 0.5, y + 6.0, 11.0, [56, 189, 248], [56, 189, 248]);
            let pct = sensors.get(Metric::CpuUsage).map(|v| format!("{:.0}%", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            let tmp = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true);
            let line = format!("{pct}  {tmp}");
            let lsz = fit_font_size(font_bold, &line, 16.0, 12.0, w - 16.0);
            draw_text_center(pixmap, font_bold, &line, x + w * 0.5, y + 24.0, lsz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (144.0, 50.0);
            draw_card(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
            draw_metric_label_centered(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + w * 0.5, y + 6.0, 11.0, [52, 211, 153], [52, 211, 153]);
            let pct = sensors.get(Metric::GpuUsage).map(|v| format!("{:.0}%", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            let tmp = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, true);
            let line = format!("{pct}  {tmp}");
            let lsz = fit_font_size(font_bold, &line, 16.0, 12.0, w - 16.0);
            draw_text_center(pixmap, font_bold, &line, x + w * 0.5, y + 24.0, lsz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Ram => {
            let (w, h) = (144.0, 50.0);
            draw_card(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
            draw_metric_label_centered(pixmap, font_bold, MetricIcon::Ram, "RAM", screen.label_mode, x + w * 0.5, y + 6.0, 11.0, [192, 132, 252], [192, 132, 252]);
            let (rv, ru) = format_ram_gb(sensors.get(Metric::RamUsed));
            let line = if screen.widget_show_units && !ru.is_empty() { format!("{rv} {ru}") } else { rv };
            let lsz = fit_font_size(font_bold, &line, 16.0, 12.0, w - 16.0);
            draw_text_center(pixmap, font_bold, &line, x + w * 0.5, y + 24.0, lsz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            draw_metric_mini_pill(pixmap, x, y, 184.0, 48.0, m, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_reg, font_bold, tokens, static_blurred);
            (184.0, 48.0)
        }
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// Preset 9: Minimal / Live Graphs (Left 188px Vertical Sidebar, 60% Right Open)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_minimal_graphs_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    history: &MetricHistory,
    now: &DateTime<Local>,
) -> (f32, f32) {
    let w = 188.0f32;
    match kind {
        WidgetCardKind::Clock => {
            let h = 52.0;
            draw_card(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
            let parts = clock_parts(screen, now);
            draw_clock_with_ampm(
                pixmap, font_bold, &parts, x + 12.0, y + 12.0, 114.0, 26.0,
                [255, 255, 255], [148, 163, 184],
            );
            let dm = format!("{:02}/{:02}", now.day(), now.month());
            draw_text_right(pixmap, font_reg, &dm, x + w - 12.0, y + 18.0, 13.0, [148, 163, 184]);
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let h = 126.0;
            draw_card(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 12.0, y + 12.0, 12.5, [56, 189, 248], [56, 189, 248]);
            let pct = sensors.get(Metric::CpuUsage).map(|v| format!("{:.0}%", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            draw_text_right(pixmap, font_bold, &pct, x + w - 12.0, y + 10.0, 20.0, [255, 255, 255]);
            let t = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true);
            draw_text_crisp(pixmap, font_reg, &t, x + 12.0, y + 32.0, 12.0, [148, 163, 184]);
            let empty_pts = std::collections::VecDeque::new();
            let cpu_pts = if sensors.get(Metric::CpuUsage).is_some() { &history.cpu } else { &empty_pts };
            draw_sparkline(pixmap, x + 10.0, y + 56.0, w - 20.0, 56.0, cpu_pts, [56, 189, 248], tokens.track_rgba);
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let h = 126.0;
            draw_card(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 12.0, y + 12.0, 12.5, [52, 211, 153], [52, 211, 153]);
            let pct = sensors.get(Metric::GpuUsage).map(|v| format!("{:.0}%", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            draw_text_right(pixmap, font_bold, &pct, x + w - 12.0, y + 10.0, 20.0, [255, 255, 255]);
            let t = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, true);
            draw_text_crisp(pixmap, font_reg, &t, x + 12.0, y + 32.0, 12.0, [148, 163, 184]);
            let empty_pts = std::collections::VecDeque::new();
            let gpu_pts = if sensors.get(Metric::GpuUsage).is_some() { &history.gpu } else { &empty_pts };
            draw_sparkline(pixmap, x + 10.0, y + 56.0, w - 20.0, 56.0, gpu_pts, [52, 211, 153], tokens.track_rgba);
            (w, h)
        }
        WidgetCardKind::Network => {
            let h = 124.0;
            draw_card(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::NetDown, "NET ↓", screen.label_mode, x + 12.0, y + 12.0, 12.5, [251, 191, 36], [251, 191, 36]);
            let (dv, du) = match sensors.get(Metric::NetDown) {
                Some(v) => format_speed_mb(v),
                None => ("--".into(), String::new()),
            };
            let full = if screen.widget_show_units && !du.is_empty() { format!("{dv} {du}") } else { dv };
            let fsz = fit_font_size(font_bold, &full, 17.0, 11.5, w - 68.0);
            draw_text_right(pixmap, font_bold, &full, x + w - 12.0, y + 11.0, fsz, [255, 255, 255]);
            // Auto-scale net_down samples against recent peak
            let peak = history.net_down.iter().copied().fold(1.0f32, f32::max);
            let norm: VecDeque<f32> = history.net_down.iter().map(|v| (v / peak).clamp(0.0, 1.0)).collect();
            let empty_pts = std::collections::VecDeque::new();
            let net_pts = if sensors.get(Metric::NetDown).is_some() { &norm } else { &empty_pts };
            draw_sparkline(pixmap, x + 10.0, y + 54.0, w - 20.0, 56.0, net_pts, [251, 191, 36], tokens.track_rgba);
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            draw_metric_mini_pill(pixmap, x, y, w, 46.0, m, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_reg, font_bold, tokens, static_blurred);
            (w, 46.0)
        }
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// Preset 10: Analog Minimal (Centered Analog Dial + 2x2 Compact Bottom Pills)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_analog_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let r = 118.0f32;
            let cx = x + r;
            let cy = y + r;
            draw_circle_card(pixmap, cx, cy, r, [12, 15, 23, 214], [255, 255, 255, 58]);

            // 12 hour ticks
            for i in 0..12 {
                let ang = (i as f32 * 30.0 - 90.0).to_radians();
                let major = i % 3 == 0;
                let outer = r - 12.0;
                let inner = outer - if major { 12.0 } else { 9.0 };
                let mut pb = PathBuilder::new();
                pb.move_to(cx + inner * ang.cos(), cy + inner * ang.sin());
                pb.line_to(cx + outer * ang.cos(), cy + outer * ang.sin());
                if let Some(p) = pb.finish() {
                    let mut tp = Paint::default();
                    tp.anti_alias = true;
                    tp.set_color(if major {
                        Color::from_rgba8(255, 255, 255, 245)
                    } else {
                        Color::from_rgba8(255, 255, 255, 92)
                    });
                    let stroke = Stroke {
                        width: if major { 3.5 } else { 2.5 },
                        line_cap: LineCap::Round,
                        ..Stroke::default()
                    };
                    pixmap.stroke_path(&p, &tp, &stroke, Transform::identity(), None);
                }
            }

            // Date neatly below center
            if let Some(date) = compact_date_line(screen, now) {
                let dsz = fit_font_size(font_bold, &date, 13.0, 10.0, 132.0);
                draw_text_center(pixmap, font_bold, &date, cx, cy + 40.0, dsz, [203, 213, 225]);
            }

            // Hour & minute hands
            let h_ang = (((now.hour() % 12) as f32 + now.minute() as f32 / 60.0) * 30.0 - 90.0).to_radians();
            let m_ang = ((now.minute() as f32 + now.second() as f32 / 60.0) * 6.0 - 90.0).to_radians();

            for (ang, len, width, rgb) in [
                (h_ang, 54.0f32, 6.5f32, [255u8, 255, 255]),
                (m_ang, 76.0f32, 4.5f32, [56u8, 189, 248]),
            ] {
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy);
                pb.line_to(cx + len * ang.cos(), cy + len * ang.sin());
                if let Some(p) = pb.finish() {
                    let mut hp = Paint::default();
                    hp.anti_alias = true;
                    hp.set_color(Color::from_rgba8(rgb[0], rgb[1], rgb[2], 255));
                    let stroke = Stroke {
                        width,
                        line_cap: LineCap::Round,
                        ..Stroke::default()
                    };
                    pixmap.stroke_path(&p, &hp, &stroke, Transform::identity(), None);
                }
            }
            if screen.show_seconds {
                let s_ang = (now.second() as f32 * 6.0 - 90.0).to_radians();
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy);
                pb.line_to(cx + 84.0 * s_ang.cos(), cy + 84.0 * s_ang.sin());
                if let Some(p) = pb.finish() {
                    let mut sp = Paint::default();
                    sp.anti_alias = true;
                    sp.set_color(Color::from_rgba8(253, 230, 138, 255));
                    let stroke = Stroke { width: 2.0, line_cap: LineCap::Round, ..Stroke::default() };
                    pixmap.stroke_path(&p, &sp, &stroke, Transform::identity(), None);
                }
            }
            if let Some(pin) = PathBuilder::from_circle(cx, cy, 5.5) {
                let mut pp = Paint::default();
                pp.anti_alias = true;
                pp.set_color(Color::from_rgba8(255, 255, 255, 255));
                pixmap.fill_path(&pin, &pp, FillRule::Winding, Transform::identity(), None);
            }
            (r * 2.0, r * 2.0)
        }
        WidgetCardKind::Cpu | WidgetCardKind::Gpu | WidgetCardKind::Ram | WidgetCardKind::Fps => {
            let (w, h) = (219.0, 48.0);
            draw_card(pixmap, x, y, w, h, 18.0, tokens, static_blurred);
            let (lbl, accent, val) = match kind {
                WidgetCardKind::Cpu => {
                    let p = sensors.get(Metric::CpuUsage).map(|v| format!("{:.0}%", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
                    let t = format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true);
                    ("CPU", [56u8, 189, 248], format!("{p}  {t}"))
                }
                WidgetCardKind::Gpu => {
                    let p = sensors.get(Metric::GpuUsage).map(|v| format!("{:.0}%", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
                    let t = format_temp(sensors.get(Metric::GpuTemp), fahrenheit, true);
                    ("GPU", [52u8, 211, 153], format!("{p}  {t}"))
                }
                WidgetCardKind::Ram => {
                    let (rv, ru) = format_ram_gb(sensors.get(Metric::RamUsed));
                    let s = if screen.widget_show_units && !ru.is_empty() { format!("{rv} {ru}") } else { rv };
                    ("RAM", [192u8, 132, 252], s)
                }
                WidgetCardKind::Fps => ("FPS", [52u8, 211, 153], format_fps(sensors.get(Metric::Fps))),
                _ => unreachable!(),
            };
            let m_icon = match kind {
                WidgetCardKind::Cpu => MetricIcon::Cpu,
                WidgetCardKind::Gpu => MetricIcon::Gpu,
                WidgetCardKind::Ram => MetricIcon::Ram,
                _ => MetricIcon::Fps,
            };
            draw_metric_label(pixmap, font_bold, m_icon, lbl, screen.label_mode, x + 16.0, y + 16.5, 13.0, accent, accent);
            let vsz = fit_font_size(font_bold, &val, 20.0, 13.0, w - 76.0);
            draw_text_right(pixmap, font_bold, &val, x + w - 16.0, y + 13.0, vsz, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            draw_metric_mini_pill(pixmap, x, y, 219.0, 48.0, m, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_reg, font_bold, tokens, static_blurred);
            (219.0, 48.0)
        }
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// Preset 11: Retro Digital (Warm Cream #FEF3C7 + 10-Dot Matrix Meters)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn render_retro_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (448.0, 98.0);
            draw_card(pixmap, x, y, w, h, 12.0, tokens, static_blurred);
            let parts = clock_parts(screen, now);
            draw_clock_with_ampm(
                pixmap, font_bold, &parts, x + 18.0, y + 18.0, 268.0, 58.0,
                [254, 243, 199], [251, 191, 36],
            );
            // Right amber date tag
            if let Some(date) = compact_date_line(screen, now) {
                let dsz = fit_font_size(font_bold, &date, 12.0, 9.5, 134.0);
                let dw = measure_text(font_bold, &date, dsz);
                let pw = (dw + 16.0).min(144.0);
                let px = x + w - 16.0 - pw;
                if let Some(tag) = rounded_rect_path(px, y + 16.0, pw, 22.0, 5.0) {
                    let mut tp = Paint::default();
                    tp.anti_alias = true;
                    tp.set_color(Color::from_rgba8(251, 191, 36, 255));
                    pixmap.fill_path(&tag, &tp, FillRule::Winding, Transform::identity(), None);
                }
                draw_text_center(pixmap, font_bold, &date, px + pw * 0.5, y + 20.5, dsz, [17, 19, 18]);
            }
            // FPS line under date tag
            let fps_txt = format!("FPS  {}", format_fps(sensors.get(Metric::Fps)));
            draw_text_right(pixmap, font_bold, &fps_txt, x + w - 16.0, y + 54.0, 18.0, [110, 231, 183]);
            (w, h)
        }
        WidgetCardKind::Cpu | WidgetCardKind::Gpu => {
            let (w, h) = (219.0, 112.0);
            draw_card(pixmap, x, y, w, h, 12.0, tokens, static_blurred);
            let is_cpu = matches!(kind, WidgetCardKind::Cpu);
            let (lbl, dot_rgb, pct, temp) = if is_cpu {
                ("CPU", [251u8, 191, 36], sensors.get(Metric::CpuUsage), sensors.get(Metric::CpuTemp))
            } else {
                ("GPU", [110u8, 231, 183], sensors.get(Metric::GpuUsage), sensors.get(Metric::GpuTemp))
            };
            let m_icon = if lbl == "CPU" { MetricIcon::Cpu } else { MetricIcon::Gpu };
            draw_metric_label(pixmap, font_bold, m_icon, lbl, screen.label_mode, x + 16.0, y + 12.0, 12.5, dot_rgb, [203, 213, 225]);
            let t_txt = format_temp(temp, fahrenheit, false);
            draw_text_right(pixmap, font_bold, &t_txt, x + w - 16.0, y + 12.0, 13.0, dot_rgb);

            let val_s = pct.map(|v| format!("{:.0}", v.clamp(0.0, 100.0))).unwrap_or_else(|| "--".into());
            let vsz = fit_font_size(font_bold, &val_s, 40.0, 24.0, 120.0);
            let vw = draw_text_crisp(pixmap, font_bold, &val_s, x + 16.0, y + 36.0, vsz, [254, 243, 199]);
            if screen.widget_show_units && pct.is_some() {
                draw_text_crisp(pixmap, font_reg, "%", x + 18.0 + vw, y + 54.0, 15.0, [148, 163, 184]);
            }

            let frac = pct.map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            draw_dot_matrix_bar(pixmap, x + 16.0, y + h - 22.0, 10, 11.0, 5.0, frac, dot_rgb, [255, 255, 255, 34]);
            (w, h)
        }
        WidgetCardKind::RetroFooter => {
            let (w, h) = (448.0, 46.0);
            draw_card(pixmap, x, y, w, h, 10.0, tokens, static_blurred);
            let (rv, ru) = format_ram_gb(sensors.get(Metric::RamUsed));
            let ram_s = if screen.widget_show_units && !ru.is_empty() { format!("{rv} {ru}") } else { rv };
            draw_text_crisp(pixmap, font_bold, "RAM", x + 16.0, y + 16.0, 12.5, [148, 163, 184]);
            draw_text_crisp(pixmap, font_bold, &ram_s, x + 56.0, y + 14.0, 16.0, [254, 243, 199]);

            if let Some(div) = rounded_rect_path(x + w * 0.5, y + 11.0, 1.5, h - 22.0, 0.5) {
                let mut dp = Paint::default();
                dp.set_color(Color::from_rgba8(255, 255, 255, 45));
                pixmap.fill_path(&div, &dp, FillRule::Winding, Transform::identity(), None);
            }

            let (dv, du) = match sensors.get(Metric::NetDown) {
                Some(v) => format_speed_mb(v),
                None => ("--".into(), String::new()),
            };
            let net_s = if screen.widget_show_units && !du.is_empty() { format!("{dv} {du}") } else { dv };
            draw_text_crisp(pixmap, font_bold, "NET ↓", x + w * 0.5 + 18.0, y + 16.0, 12.5, [148, 163, 184]);
            let nsz = fit_font_size(font_bold, &net_s, 16.0, 12.0, w * 0.5 - 86.0);
            draw_text_right(pixmap, font_bold, &net_s, x + w - 16.0, y + 14.0, nsz, [110, 231, 183]);
            (w, h)
        }
        WidgetCardKind::Metric(m) => {
            draw_metric_mini_pill(pixmap, x, y, 219.0, 46.0, m, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_reg, font_bold, tokens, static_blurred);
            (219.0, 46.0)
        }
        _ => (0.0, 0.0),
    }
}


#[allow(clippy::too_many_arguments)]
fn draw_metric_mini_pill(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    m: Metric,
    sensors: &Snapshot,
    fahrenheit: bool,
    label_mode: LabelMode,
    show_units: bool,
    font_reg: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    let val = sensors.get(m);
    let (v, u) = format_metric_parts(m, val, fahrenheit);
    let unit_opt = if show_units && !u.is_empty() && val.is_some() {
        Some(u.as_str())
    } else {
        None
    };
    draw_mini_pill(
        pixmap, x, y, w, h,
        icon_for_metric(m), tokens.accent_extra,
        m.short_label(), label_mode, &v, unit_opt, val.is_none(),
        font_reg, font_bold, tokens, static_blurred,
    );
}


fn draw_radial_glow(pixmap: &mut Pixmap, cx: f32, cy: f32, radius: f32, rgb: [u8; 3], alpha: f32) {
    let a_center = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    let a_mid = (alpha.clamp(0.0, 1.0) * 0.42 * 255.0).round() as u8;
    let Some(shader) = RadialGradient::new(
        Point::from_xy(cx, cy),
        Point::from_xy(cx, cy),
        radius,
        vec![
            GradientStop::new(0.0, Color::from_rgba8(rgb[0], rgb[1], rgb[2], a_center)),
            GradientStop::new(0.55, Color::from_rgba8(rgb[0], rgb[1], rgb[2], a_mid)),
            GradientStop::new(1.0, Color::from_rgba8(rgb[0], rgb[1], rgb[2], 0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };
    let mut paint = Paint::default();
    paint.shader = shader;
    if let Some(rect) = rounded_rect_path(0.0, 0.0, 480.0, 480.0, 0.0) {
        pixmap.fill_path(&rect, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn draw_subtle_tech_grid(pixmap: &mut Pixmap, step: f32, alpha: u8) {
    let mut pb = PathBuilder::new();
    let mut pos = step;
    while pos < 480.0 {
        pb.move_to(pos, 0.0);
        pb.line_to(pos, 480.0);
        pb.move_to(0.0, pos);
        pb.line_to(480.0, pos);
        pos += step;
    }
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color_rgba8(255, 255, 255, alpha);
        let stroke = Stroke { width: 1.0, ..Stroke::default() };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_space_stars(pixmap: &mut Pixmap) {
    // 40 deterministic seeded stars (no flicker across frames)
    let mut seed: u32 = 0x5A17_9C31;
    let mut next_f = || -> f32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) & 0x00FF_FFFF) as f32 / 16_777_215.0
    };
    for _ in 0..42 {
        let x = 10.0 + next_f() * 460.0;
        let y = 10.0 + next_f() * 460.0;
        let r = 0.8 + next_f() * 1.1;
        let a = ((0.25 + next_f() * 0.55) * 255.0) as u8;
        if let Some(circle) = PathBuilder::from_circle(x, y, r) {
            let mut paint = Paint::default();
            paint.set_color_rgba8(235, 245, 255, a);
            paint.anti_alias = true;
            pixmap.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
        }
    }
}

fn draw_soft_vignette(pixmap: &mut Pixmap, strength: f32) {
    let a = (strength.clamp(0.0, 1.0) * 255.0) as u8;
    let Some(shader) = RadialGradient::new(
        Point::from_xy(240.0, 240.0),
        Point::from_xy(240.0, 240.0),
        345.0,
        vec![
            GradientStop::new(0.0, Color::from_rgba8(0, 0, 0, 0)),
            GradientStop::new(0.68, Color::from_rgba8(0, 0, 0, 0)),
            GradientStop::new(1.0, Color::from_rgba8(4, 6, 12, a)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };
    let mut paint = Paint::default();
    paint.shader = shader;
    if let Some(rect) = rounded_rect_path(0.0, 0.0, 480.0, 480.0, 0.0) {
        pixmap.fill_path(&rect, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

pub fn draw_default_theme_background(pixmap: &mut Pixmap, style: WidgetStyle, cpu_usage: Option<f32>) {
    if crate::cute::draw_cute_background(pixmap, style, cpu_usage) {
        return;
    }
    // Layer 1: 3-stop diagonal linear gradient (m4-backdrop-upgrade.md)
    let (c0, c1, c2): ([u8; 3], [u8; 3], [u8; 3]) = match style {
        WidgetStyle::LightFrosted | WidgetStyle::AnimeShowcase => ([224, 242, 254], [245, 243, 255], [252, 231, 243]),
        WidgetStyle::SplitHorizon | WidgetStyle::PillFloat | WidgetStyle::EsportsBar => ([14, 165, 233], [253, 224, 71], [236, 72, 153]),
        WidgetStyle::BigTypoPoster => ([245, 158, 11], [236, 72, 153], [79, 70, 229]),
        WidgetStyle::SpaceGalaxy => ([7, 5, 26], [30, 27, 75], [9, 21, 43]),
        WidgetStyle::CyberpunkGaming | WidgetStyle::NeonFrame => ([6, 10, 20], [13, 27, 42], [9, 13, 26]),
        WidgetStyle::CockpitSpeedo => ([12, 10, 13], [43, 10, 16], [9, 9, 11]),
        WidgetStyle::ThermalRadar => ([4, 31, 34], [11, 23, 42], [19, 17, 43]),
        WidgetStyle::TerminalDev | WidgetStyle::CompactTable | WidgetStyle::FlipClock | WidgetStyle::RetroDigital | WidgetStyle::AnalogMinimal => {
            ([9, 12, 18], [17, 22, 34], [8, 10, 15])
        }
        WidgetStyle::MetroFull => ([10, 15, 28], [15, 23, 42], [10, 14, 26]),
        _ => ([7, 11, 24], [15, 27, 51], [11, 16, 32]),
    };

    let mut paint = Paint::default();
    paint.shader = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(480.0, 480.0),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(c0[0], c0[1], c0[2], 255)),
            GradientStop::new(0.5, Color::from_rgba8(c1[0], c1[1], c1[2], 255)),
            GradientStop::new(1.0, Color::from_rgba8(c2[0], c2[1], c2[2], 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap();
    if let Some(rect) = rounded_rect_path(0.0, 0.0, 480.0, 480.0, 0.0) {
        pixmap.fill_path(&rect, &paint, FillRule::Winding, Transform::identity(), None);
    }

    // Layer 2 & 3: Aurora / Nebula / Sunset Radial Glows + group accents
    match style {
        WidgetStyle::LightFrosted | WidgetStyle::AnimeShowcase => {
            draw_radial_glow(pixmap, 120.0, 100.0, 260.0, [125, 211, 252], 0.42);
            draw_radial_glow(pixmap, 380.0, 360.0, 260.0, [249, 168, 212], 0.45);
            draw_radial_glow(pixmap, 250.0, 240.0, 180.0, [254, 240, 138], 0.30);
        }
        WidgetStyle::SplitHorizon | WidgetStyle::PillFloat | WidgetStyle::EsportsBar => {
            draw_radial_glow(pixmap, 255.0, 215.0, 165.0, [255, 251, 235], 0.55);
            draw_radial_glow(pixmap, 80.0, 380.0, 220.0, [56, 189, 248], 0.30);
        }
        WidgetStyle::BigTypoPoster => {
            draw_radial_glow(pixmap, 330.0, 170.0, 185.0, [253, 230, 138], 0.48);
            draw_radial_glow(pixmap, 90.0, 410.0, 230.0, [99, 102, 241], 0.38);
        }
        WidgetStyle::SpaceGalaxy => {
            draw_radial_glow(pixmap, 240.0, 210.0, 230.0, [168, 85, 247], 0.38);
            draw_radial_glow(pixmap, 380.0, 100.0, 200.0, [56, 189, 248], 0.32);
            draw_space_stars(pixmap);
        }
        WidgetStyle::CyberpunkGaming | WidgetStyle::NeonFrame => {
            draw_radial_glow(pixmap, 90.0, 90.0, 230.0, [6, 182, 212], 0.26);
            draw_radial_glow(pixmap, 400.0, 390.0, 240.0, [250, 204, 21], 0.16);
            draw_subtle_tech_grid(pixmap, 32.0, 13);
            draw_soft_vignette(pixmap, 0.45);
        }
        WidgetStyle::CockpitSpeedo => {
            draw_radial_glow(pixmap, 240.0, 130.0, 240.0, [239, 68, 68], 0.26);
            draw_radial_glow(pixmap, 240.0, 420.0, 220.0, [245, 158, 11], 0.14);
            draw_subtle_tech_grid(pixmap, 32.0, 10);
            draw_soft_vignette(pixmap, 0.50);
        }
        WidgetStyle::ThermalRadar => {
            draw_radial_glow(pixmap, 120.0, 120.0, 240.0, [20, 184, 166], 0.28);
            draw_radial_glow(pixmap, 370.0, 380.0, 230.0, [56, 189, 248], 0.22);
        }
        WidgetStyle::TerminalDev => {
            draw_radial_glow(pixmap, 240.0, 180.0, 280.0, [16, 185, 129], 0.15);
            draw_subtle_tech_grid(pixmap, 32.0, 10);
            draw_soft_vignette(pixmap, 0.45);
        }
        WidgetStyle::RetroDigital => {
            draw_radial_glow(pixmap, 240.0, 180.0, 280.0, [245, 158, 11], 0.14);
            draw_soft_vignette(pixmap, 0.45);
        }
        WidgetStyle::CompactTable | WidgetStyle::FlipClock | WidgetStyle::AnalogMinimal => {
            draw_radial_glow(pixmap, 240.0, 180.0, 280.0, [56, 189, 248], 0.14);
            draw_soft_vignette(pixmap, 0.42);
        }
        _ => {
            draw_radial_glow(pixmap, 110.0, 90.0, 240.0, [56, 189, 248], 0.28);
            draw_radial_glow(pixmap, 390.0, 390.0, 260.0, [99, 102, 241], 0.26);
        }
    }
}


// ============================================================================
// UNIFIED 17-ICON VECTOR ENGINE (viewBox 24x24, stroke 2.2px, JPEG 80 safe)
// ============================================================================

fn stroke_line(pixmap: &mut Pixmap, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: [u8; 3]) {
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color_rgba8(color[0], color[1], color[2], 255);
        paint.anti_alias = true;
        let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn stroke_rrect(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, width: f32, color: [u8; 3]) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(color[0], color[1], color[2], 255);
        paint.anti_alias = true;
        let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn fill_rrect_rgba(pixmap: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, rgba: [u8; 4]) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]);
        paint.anti_alias = true;
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn stroke_circle(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, width: f32, color: [u8; 3]) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(color[0], color[1], color[2], 255);
        paint.anti_alias = true;
        let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn fill_circle_rgba(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, rgba: [u8; 4]) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]);
        paint.anti_alias = true;
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

pub fn draw_metric_icon(
    pixmap: &mut Pixmap,
    icon: MetricIcon,
    x: f32,
    y: f32,
    size: f32,
    color: [u8; 3],
) {
    let sc = size / 24.0;
    let sw = (2.2 * sc).max(1.5);
    let px = |vx: f32| x + vx * sc;
    let py = |vy: f32| y + vy * sc;

    match icon {
        MetricIcon::Cpu => {
            stroke_rrect(pixmap, px(6.0), py(6.0), 12.0 * sc, 12.0 * sc, 2.0 * sc, sw, color);
            fill_rrect_rgba(pixmap, px(9.5), py(9.5), 5.0 * sc, 5.0 * sc, 1.0 * sc, [color[0], color[1], color[2], 235]);
            for &(x1, y1, x2, y2) in &[
                (9.0, 2.0, 9.0, 6.0), (15.0, 2.0, 15.0, 6.0),
                (9.0, 18.0, 9.0, 22.0), (15.0, 18.0, 15.0, 22.0),
                (2.0, 9.0, 6.0, 9.0), (2.0, 15.0, 6.0, 15.0),
                (18.0, 9.0, 22.0, 9.0), (18.0, 15.0, 22.0, 15.0),
            ] {
                stroke_line(pixmap, px(x1), py(y1), px(x2), py(y2), sw, color);
            }
        }
        MetricIcon::Gpu => {
            stroke_rrect(pixmap, px(3.0), py(6.0), 18.0 * sc, 11.5 * sc, 2.2 * sc, sw, color);
            stroke_circle(pixmap, px(9.2), py(11.75), 2.7 * sc, sw, color);
            stroke_circle(pixmap, px(15.6), py(11.75), 2.7 * sc, sw, color);
            stroke_line(pixmap, px(3.0), py(4.0), px(3.0), py(19.5), sw, color);
            stroke_line(pixmap, px(7.5), py(17.5), px(7.5), py(20.0), sw, color);
            stroke_line(pixmap, px(11.5), py(17.5), px(11.5), py(20.0), sw, color);
        }
        MetricIcon::Vram => {
            stroke_rrect(pixmap, px(5.0), py(4.5), 14.0 * sc, 11.5 * sc, 2.0 * sc, sw, color);
            fill_rrect_rgba(pixmap, px(8.2), py(7.8), 7.6 * sc, 4.8 * sc, 1.0 * sc, [color[0], color[1], color[2], 180]);
            for &cx in &[7.5, 10.5, 13.5, 16.5] {
                stroke_line(pixmap, px(cx), py(16.0), px(cx), py(20.5), sw, color);
            }
        }
        MetricIcon::Ram => {
            stroke_rrect(pixmap, px(2.5), py(7.0), 19.0 * sc, 9.5 * sc, 1.8 * sc, sw, color);
            for &cx in &[6.5, 12.0, 17.5] {
                fill_rrect_rgba(pixmap, px(cx - 1.5), py(9.5), 3.0 * sc, 4.5 * sc, 0.8 * sc, [color[0], color[1], color[2], 220]);
            }
            for &cx in &[5.0, 8.8, 15.2, 19.0] {
                stroke_line(pixmap, px(cx), py(16.5), px(cx), py(19.8), sw, color);
            }
        }
        MetricIcon::Temp => {
            stroke_rrect(pixmap, px(10.0), py(3.2), 4.0 * sc, 11.2 * sc, 2.0 * sc, sw, color);
            stroke_circle(pixmap, px(12.0), py(17.2), 3.6 * sc, sw, color);
            fill_circle_rgba(pixmap, px(12.0), py(17.2), 1.9 * sc, [color[0], color[1], color[2], 255]);
            stroke_line(pixmap, px(12.0), py(10.0), px(12.0), py(15.2), (sw * 0.85).max(1.3), color);
        }
        MetricIcon::Power => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(13.2), py(2.2));
            pb.line_to(px(5.5), py(13.0));
            pb.line_to(px(11.6), py(13.0));
            pb.line_to(px(10.6), py(21.8));
            pb.line_to(px(18.5), py(11.0));
            pb.line_to(px(12.4), py(11.0));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 70);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
        MetricIcon::ClockSpeed => {
            let mut pb = PathBuilder::new();
            let steps = 18;
            for i in 0..=steps {
                let a = (160.0_f32 + 220.0 * (i as f32 / steps as f32)).to_radians();
                let vx = px(12.0 + 8.5 * a.cos());
                let vy = py(13.5 + 8.5 * a.sin());
                if i == 0 { pb.move_to(vx, vy); } else { pb.line_to(vx, vy); }
            }
            if let Some(path) = pb.finish() {
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
            fill_circle_rgba(pixmap, px(12.0), py(14.0), 2.0 * sc, [color[0], color[1], color[2], 255]);
            stroke_line(pixmap, px(12.0), py(14.0), px(17.5), py(8.5), sw, color);
        }
        MetricIcon::Fps => {
            stroke_rrect(pixmap, px(2.8), py(4.8), 18.4 * sc, 14.4 * sc, 2.6 * sc, sw, color);
            let mut pb = PathBuilder::new();
            pb.move_to(px(9.8), py(8.6));
            pb.line_to(px(16.2), py(12.0));
            pb.line_to(px(9.8), py(15.4));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 235);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
            }
        }
        MetricIcon::Fan => {
            fill_circle_rgba(pixmap, px(12.0), py(12.0), 2.3 * sc, [color[0], color[1], color[2], 255]);
            for i in 0..4 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_2;
                let a2 = a + 0.55;
                let mut pb = PathBuilder::new();
                pb.move_to(px(12.0 + 2.5 * a.cos()), py(12.0 + 2.5 * a.sin()));
                pb.quad_to(
                    px(12.0 + 9.2 * a2.cos()),
                    py(12.0 + 9.2 * a2.sin()),
                    px(12.0 + 8.6 * (a + 0.95).cos()),
                    py(12.0 + 8.6 * (a + 0.95).sin()),
                );
                if let Some(path) = pb.finish() {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(color[0], color[1], color[2], 255);
                    paint.anti_alias = true;
                    let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
        MetricIcon::Pump => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(12.0), py(3.2));
            pb.quad_to(px(18.5), py(10.5), px(18.0), py(15.2));
            pb.quad_to(px(17.5), py(20.5), px(12.0), py(20.5));
            pb.quad_to(px(6.5), py(20.5), px(6.0), py(15.2));
            pb.quad_to(px(5.5), py(10.5), px(12.0), py(3.2));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 55);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
            stroke_circle(pixmap, px(12.0), py(14.8), 2.2 * sc, (sw * 0.85).max(1.2), color);
        }
        MetricIcon::NetDown => {
            stroke_line(pixmap, px(12.0), py(3.8), px(12.0), py(15.2), sw, color);
            stroke_line(pixmap, px(7.5), py(10.8), px(12.0), py(15.4), sw, color);
            stroke_line(pixmap, px(16.5), py(10.8), px(12.0), py(15.4), sw, color);
            stroke_line(pixmap, px(5.0), py(19.2), px(19.0), py(19.2), sw, color);
        }
        MetricIcon::NetUp => {
            stroke_line(pixmap, px(12.0), py(15.8), px(12.0), py(4.5), sw, color);
            stroke_line(pixmap, px(7.5), py(9.0), px(12.0), py(4.4), sw, color);
            stroke_line(pixmap, px(16.5), py(9.0), px(12.0), py(4.4), sw, color);
            stroke_line(pixmap, px(5.0), py(19.5), px(19.0), py(19.5), sw, color);
        }
        MetricIcon::Network => {
            stroke_line(pixmap, px(7.8), py(19.0), px(7.8), py(5.0), sw, color);
            stroke_line(pixmap, px(4.2), py(8.6), px(7.8), py(5.0), sw, color);
            stroke_line(pixmap, px(11.4), py(8.6), px(7.8), py(5.0), sw, color);
            stroke_line(pixmap, px(16.2), py(5.0), px(16.2), py(19.0), sw, color);
            stroke_line(pixmap, px(12.6), py(15.4), px(16.2), py(19.0), sw, color);
            stroke_line(pixmap, px(19.8), py(15.4), px(16.2), py(19.0), sw, color);
        }
        MetricIcon::Mainboard => {
            stroke_rrect(pixmap, px(3.5), py(3.5), 17.0 * sc, 17.0 * sc, 2.2 * sc, sw, color);
            stroke_rrect(pixmap, px(6.8), py(6.8), 5.6 * sc, 5.6 * sc, 1.0 * sc, sw, color);
            stroke_line(pixmap, px(15.2), py(6.8), px(15.2), py(12.8), sw, color);
            stroke_line(pixmap, px(17.8), py(6.8), px(17.8), py(12.8), sw, color);
            stroke_line(pixmap, px(6.8), py(16.2), px(17.2), py(16.2), sw, color);
        }
        MetricIcon::Disk => {
            stroke_rrect(pixmap, px(3.8), py(5.2), 16.4 * sc, 13.6 * sc, 2.4 * sc, sw, color);
            stroke_line(pixmap, px(3.8), py(14.0), px(20.2), py(14.0), sw, color);
            fill_circle_rgba(pixmap, px(16.8), py(16.4), 1.3 * sc, [color[0], color[1], color[2], 255]);
        }
        MetricIcon::Time => {
            stroke_circle(pixmap, px(12.0), py(12.0), 8.8 * sc, sw, color);
            stroke_line(pixmap, px(12.0), py(12.0), px(12.0), py(6.8), sw, color);
            stroke_line(pixmap, px(12.0), py(12.0), px(15.8), py(14.2), sw, color);
        }
        MetricIcon::Date => {
            stroke_rrect(pixmap, px(3.8), py(5.2), 16.4 * sc, 15.0 * sc, 2.2 * sc, sw, color);
            stroke_line(pixmap, px(3.8), py(10.0), px(20.2), py(10.0), sw, color);
            stroke_line(pixmap, px(8.2), py(3.0), px(8.2), py(6.4), sw, color);
            stroke_line(pixmap, px(15.8), py(3.0), px(15.8), py(6.4), sw, color);
            fill_rrect_rgba(pixmap, px(7.4), py(12.8), 3.0 * sc, 3.0 * sc, 0.6 * sc, [color[0], color[1], color[2], 235]);
        }
        MetricIcon::Flame => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(12.5), py(2.8));
            pb.quad_to(px(19.0), py(9.5), px(17.8), py(15.5));
            pb.quad_to(px(16.8), py(20.8), px(12.0), py(20.8));
            pb.quad_to(px(7.0), py(20.8), px(6.2), py(15.5));
            pb.quad_to(px(5.6), py(11.0), px(9.5), py(7.8));
            pb.quad_to(px(10.0), py(10.8), px(11.8), py(10.5));
            pb.quad_to(px(12.2), py(6.5), px(12.5), py(2.8));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 65);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
        MetricIcon::Snowflake => {
            for i in 0..3 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_3;
                stroke_line(
                    pixmap,
                    px(12.0 - 8.5 * a.cos()), py(12.0 - 8.5 * a.sin()),
                    px(12.0 + 8.5 * a.cos()), py(12.0 + 8.5 * a.sin()),
                    sw, color,
                );
            }
            stroke_circle(pixmap, px(12.0), py(12.0), 2.5 * sc, sw, color);
        }
        MetricIcon::Gamepad => {
            stroke_rrect(pixmap, px(2.8), py(7.0), 18.4 * sc, 10.5 * sc, 4.5 * sc, sw, color);
            stroke_line(pixmap, px(7.5), py(10.2), px(7.5), py(14.2), sw, color);
            stroke_line(pixmap, px(5.5), py(12.2), px(9.5), py(12.2), sw, color);
            fill_circle_rgba(pixmap, px(15.2), py(11.0), 1.3 * sc, [color[0], color[1], color[2], 255]);
            fill_circle_rgba(pixmap, px(17.5), py(13.2), 1.3 * sc, [color[0], color[1], color[2], 255]);
        }
        MetricIcon::Heart => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(12.0), py(20.0));
            pb.quad_to(px(3.2), py(13.8), px(3.8), py(8.5));
            pb.quad_to(px(4.5), py(4.2), px(8.5), py(4.5));
            pb.quad_to(px(10.8), py(4.8), px(12.0), py(7.2));
            pb.quad_to(px(13.2), py(4.8), px(15.5), py(4.5));
            pb.quad_to(px(19.5), py(4.2), px(20.2), py(8.5));
            pb.quad_to(px(20.8), py(13.8), px(12.0), py(20.0));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 65);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
        MetricIcon::Star => {
            let mut pb = PathBuilder::new();
            for i in 0..10 {
                let r = if i % 2 == 0 { 9.0 } else { 4.0 };
                let a = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
                let vx = px(12.0 + r * a.cos());
                let vy = py(12.5 + r * a.sin());
                if i == 0 { pb.move_to(vx, vy); } else { pb.line_to(vx, vy); }
            }
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 65);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
        MetricIcon::Pulse => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(2.5), py(12.5));
            pb.line_to(px(7.0), py(12.5));
            pb.line_to(px(9.5), py(5.5));
            pb.line_to(px(13.5), py(18.5));
            pb.line_to(px(16.2), py(10.5));
            pb.line_to(px(18.0), py(12.5));
            pb.line_to(px(21.5), py(12.5));
            if let Some(path) = pb.finish() {
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
        MetricIcon::Sparkle => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(12.0), py(2.8));
            pb.quad_to(px(12.5), py(11.5), px(21.2), py(12.0));
            pb.quad_to(px(12.5), py(12.5), px(12.0), py(21.2));
            pb.quad_to(px(11.5), py(12.5), px(2.8), py(12.0));
            pb.quad_to(px(11.5), py(11.5), px(12.0), py(2.8));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 70);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
        MetricIcon::Shield => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(12.0), py(3.0));
            pb.line_to(px(19.5), py(6.2));
            pb.line_to(px(19.0), py(13.0));
            pb.quad_to(px(18.0), py(18.2), px(12.0), py(21.0));
            pb.quad_to(px(6.0), py(18.2), px(5.0), py(13.0));
            pb.line_to(px(4.5), py(6.2));
            pb.close();
            if let Some(path) = pb.finish() {
                let mut fill_p = Paint::default();
                fill_p.set_color_rgba8(color[0], color[1], color[2], 60);
                fill_p.anti_alias = true;
                pixmap.fill_path(&path, &fill_p, FillRule::Winding, Transform::identity(), None);
                let mut st_p = Paint::default();
                st_p.set_color_rgba8(color[0], color[1], color[2], 255);
                st_p.anti_alias = true;
                let stroke = Stroke { width: sw, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
                pixmap.stroke_path(&path, &st_p, &stroke, Transform::identity(), None);
            }
        }
    }
}

pub fn render_icon_rgba(icon: MetricIcon, size: u32, color: [u8; 3]) -> Vec<u8> {
    let sz = size.clamp(16, 64);
    let Some(mut pm) = Pixmap::new(sz, sz) else {
        return vec![0; (sz * sz * 4) as usize];
    };
    draw_metric_icon(&mut pm, icon, 2.0, 2.0, (sz - 4) as f32, color);
    pm.pixels()
        .iter()
        .flat_map(|p| {
            let a = p.alpha();
            if a == 0 {
                [0, 0, 0, 0]
            } else {
                // Unpremultiply tiny-skia premultiplied RGBA for egui
                let af = a as f32 / 255.0;
                [
                    ((p.red() as f32 / af).min(255.0)) as u8,
                    ((p.green() as f32 / af).min(255.0)) as u8,
                    ((p.blue() as f32 / af).min(255.0)) as u8,
                    a,
                ]
            }
        })
        .collect()
}

pub fn draw_metric_label(
    pixmap: &mut Pixmap,
    font: &Font,
    icon: MetricIcon,
    text: &str,
    mode: LabelMode,
    x: f32,
    y: f32,
    text_size: f32,
    icon_color: [u8; 3],
    text_color: [u8; 3],
) -> f32 {
    let icon_sz = (text_size + 3.0).clamp(13.0, 22.0);
    match mode {
        LabelMode::IconOnly => {
            draw_metric_icon(pixmap, icon, x, y - 2.0, icon_sz, icon_color);
            icon_sz + 5.0
        }
        LabelMode::IconAndText => {
            draw_metric_icon(pixmap, icon, x, y - 2.0, icon_sz, icon_color);
            n2_text(pixmap, font, text, text_size, x + icon_sz + 5.0, y, text_color);
            let tw = measure_text(font, text, text_size);
            icon_sz + 5.0 + tw + 5.0
        }
        LabelMode::TextOnly => {
            n2_text(pixmap, font, text, text_size, x, y, text_color);
            measure_text(font, text, text_size) + 5.0
        }
    }
}

pub fn draw_metric_label_centered(
    pixmap: &mut Pixmap,
    font: &Font,
    icon: MetricIcon,
    text: &str,
    mode: LabelMode,
    cx: f32,
    y: f32,
    text_size: f32,
    icon_color: [u8; 3],
    text_color: [u8; 3],
) {
    let icon_sz = (text_size + 3.0).clamp(13.0, 22.0);
    let total_w = match mode {
        LabelMode::IconOnly => icon_sz,
        LabelMode::IconAndText => icon_sz + 5.0 + measure_text(font, text, text_size),
        LabelMode::TextOnly => measure_text(font, text, text_size),
    };
    draw_metric_label(pixmap, font, icon, text, mode, cx - total_w * 0.5, y, text_size, icon_color, text_color);
}

// ============================================================================

fn n2_text(pixmap: &mut Pixmap, font: &Font, text: &str, size: f32, x: f32, y: f32, color: [u8; 3]) -> f32 {
    draw_text_crisp(pixmap, font, text, x, y, size, color)
}

fn n2_text_fit(
    pixmap: &mut Pixmap,
    font: &Font,
    text: &str,
    max_size: f32,
    min_size: f32,
    max_w: f32,
    x: f32,
    y: f32,
    color: [u8; 3],
) -> f32 {
    let sz = fit_font_size(font, text, max_size, min_size, max_w);
    draw_text_crisp(pixmap, font, text, x, y, sz, color);
    sz
}

fn n2_glass(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) {
    draw_card(pixmap, x, y, w, h, r, tokens, static_blurred);
}

fn n2_arc(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, width: f32, start_deg: f32, end_deg: f32, rgba: [u8; 4]) {
    if let Some(path) = arc_path(cx, cy, r, start_deg, end_deg, 48) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn n2_clock(screen: &Screen, now: &DateTime<Local>) -> (String, String) {
    let cp = clock_parts(screen, now);
    (cp.main, cp.ampm.unwrap_or_default().to_string())
}

fn n2_date(screen: &Screen, now: &DateTime<Local>) -> Option<String> {
    compact_date_line(screen, now)
}

fn n2_temp(v: Option<f64>, fahrenheit: bool) -> String {
    format_temp(v, fahrenheit, true)
}

fn n2_net(v: Option<f64>) -> String {
    match v {
        Some(mb) => {
            let (num, unit) = format_speed_mb(mb);
            format!("{num} {unit}")
        }
        None => "--".into(),
    }
}

fn n2_tcol(temp_c: Option<f64>, fallback: [u8; 3]) -> [u8; 3] {
    match temp_c {
        Some(t) if t >= 85.0 => [248, 113, 113],
        Some(t) if t >= 70.0 => [251, 191, 36],
        _ => fallback,
    }
}

fn n2_extra_pill(
    pixmap: &mut Pixmap,
    screen: &Screen,
    metric: Metric,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
) -> (f32, f32) {
    draw_metric_mini_pill(pixmap, x, y, 218.0, 52.0, metric, sensors, fahrenheit, screen.label_mode, screen.widget_show_units, font_regular, font_bold, tokens, static_blurred);
    (218.0, 52.0)
}

// WAVE 2 — 10 NEW DISTINCT OFFLINE STYLES (#11 -> #20)
// ============================================================================

fn render_split_horizon_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (448.0, 134.0);
            n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            let (time_s, ampm) = n2_clock(screen, now);
            let full_t = if ampm.is_empty() { time_s } else { format!("{time_s} {ampm}") };
            let used_sz = n2_text_fit(pixmap, font_bold, &full_t, 68.0, 42.0, w - 36.0, x + 22.0, y + 18.0, [255, 255, 255]);
            let _ = used_sz;
            if let Some(d) = n2_date(screen, now) {
                n2_text(pixmap, font_regular, &d, 17.0, x + 24.0, y + 98.0, tokens.text_muted);
            }
            (w, h)
        }
        WidgetCardKind::SplitBars => {
            let (w, h) = (448.0, 138.0);
            n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            let cpu = sensors.get(Metric::CpuUsage);
            let cpu_t = sensors.get(Metric::CpuTemp);
            let gpu = sensors.get(Metric::GpuUsage);
            let gpu_t = sensors.get(Metric::GpuTemp);
            let ram_gb = sensors.get(Metric::RamUsed);
            let ram_pct = sensors.get(Metric::RamUsage);

            let rows: [(MetricIcon, &str, Option<f32>, String, [u8; 3], [u8; 3]); 3] = [
                (
                    MetricIcon::Cpu,
                    "CPU",
                    cpu.map(|v| ((v as f32) / 100.0).clamp(0.0, 1.0)),
                    format!("{}  {}", cpu.map(|v| format!("{:.0}%", v)).unwrap_or_else(|| "--".into()), n2_temp(cpu_t, fahrenheit)),
                    [56, 189, 248],
                    [129, 140, 248],
                ),
                (
                    MetricIcon::Gpu,
                    "GPU",
                    gpu.map(|v| ((v as f32) / 100.0).clamp(0.0, 1.0)),
                    format!("{}  {}", gpu.map(|v| format!("{:.0}%", v)).unwrap_or_else(|| "--".into()), n2_temp(gpu_t, fahrenheit)),
                    [52, 211, 153],
                    [16, 185, 129],
                ),
                (
                    MetricIcon::Ram,
                    "RAM",
                    ram_pct.map(|v| ((v as f32) / 100.0).clamp(0.0, 1.0)),
                    ram_gb.map(|v| format!("{v:.1} GB")).unwrap_or_else(|| "--".into()),
                    [192, 132, 252],
                    [168, 85, 247],
                ),
            ];
            for (i, (icon, lbl, frac, val, c1, c2)) in rows.iter().enumerate() {
                let ry = y + 18.0 + (i as f32) * 38.0;
                draw_metric_label(pixmap, font_bold, *icon, lbl, screen.label_mode, x + 16.0, ry + 4.0, 14.0, *c1, [255, 255, 255]);
                draw_progress_bar(pixmap, x + 94.0, ry + 8.0, 206.0, 10.0, *frac, *c1, *c2, tokens.track_rgba);
                let vw = measure_text(font_bold, val, 15.0);
                n2_text(pixmap, font_bold, val, 15.0, (x + w - 16.0 - vw).max(x + 306.0), ry + 3.0, [255, 255, 255]);
            }
            (w, h)
        }
        WidgetCardKind::Metric(m) => n2_extra_pill(pixmap, screen, m, x, y, sensors, fahrenheit, font_regular, font_bold, tokens, static_blurred),
        _ => (0.0, 0.0),
    }
}

fn render_pill_float_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (238.0, 62.0);
            n2_glass(pixmap, x, y, w, h, 31.0, tokens, static_blurred);
            let (time_s, _) = n2_clock(screen, now);
            n2_text_fit(pixmap, font_bold, &time_s, 30.0, 22.0, 118.0, x + 20.0, y + 14.0, [255, 255, 255]);
            if !screen.show_seconds {
                if let Some(d) = n2_date(screen, now) {
                    let short_d = d.split('·').last().unwrap_or(&d).trim();
                    n2_text(pixmap, font_regular, short_d, 13.0, x + 158.0, y + 24.0, tokens.text_muted);
                }
            }
            (w, h)
        }
        WidgetCardKind::Fps => {
            let (w, h) = (142.0, 62.0);
            n2_glass(pixmap, x, y, w, h, 31.0, tokens, static_blurred);
            let adv = draw_metric_label(pixmap, font_bold, MetricIcon::Fps, "FPS", screen.label_mode, x + 18.0, y + 21.0, 13.0, [250, 204, 21], [250, 204, 21]);
            let val = format_fps(sensors.get(Metric::Fps));
            n2_text_fit(pixmap, font_bold, &val, 26.0, 18.0, w - adv - 24.0, x + 18.0 + adv, y + 16.0, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (214.0, 60.0);
            n2_glass(pixmap, x, y, w, h, 30.0, tokens, static_blurred);
            let adv = draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 18.0, y + 20.0, 13.0, [56, 189, 248], [56, 189, 248]);
            let pct = sensors.get(Metric::CpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
            let tmp = n2_temp(sensors.get(Metric::CpuTemp), fahrenheit);
            let txt = format!("{pct}  {tmp}");
            n2_text_fit(pixmap, font_bold, &txt, 20.0, 14.0, w - adv - 24.0, x + 18.0 + adv, y + 18.0, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (214.0, 60.0);
            n2_glass(pixmap, x, y, w, h, 30.0, tokens, static_blurred);
            let adv = draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 18.0, y + 20.0, 13.0, [52, 211, 153], [52, 211, 153]);
            let pct = sensors.get(Metric::GpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
            let tmp = n2_temp(sensors.get(Metric::GpuTemp), fahrenheit);
            let txt = format!("{pct}  {tmp}");
            n2_text_fit(pixmap, font_bold, &txt, 20.0, 14.0, w - adv - 24.0, x + 18.0 + adv, y + 18.0, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::Metric(m) => n2_extra_pill(pixmap, screen, m, x, y, sensors, fahrenheit, font_regular, font_bold, tokens, static_blurred),
        _ => (0.0, 0.0),
    }
}

fn render_cockpit_speedo_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Fps => {
            let (w, h) = (210.0, 92.0);
            n2_glass(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Fps, "FPS", screen.label_mode, x + 18.0, y + 12.0, 13.0, [250, 204, 21], [250, 204, 21]);
            let val = format_fps(sensors.get(Metric::Fps));
            let vw = measure_text(font_bold, &val, 46.0);
            n2_text_fit(pixmap, font_bold, &val, 46.0, 30.0, w - 24.0, x + ((w - vw) * 0.5).max(12.0), y + 32.0, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::CockpitGauges => {
            let (w, h) = (448.0, 252.0);
            n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            let gauges: [(f32, MetricIcon, &str, Option<f64>, Option<f64>, [u8; 3]); 2] = [
                (x + 118.0, MetricIcon::Cpu, "CPU", sensors.get(Metric::CpuUsage), sensors.get(Metric::CpuTemp), [56, 189, 248]),
                (x + 330.0, MetricIcon::Gpu, "GPU", sensors.get(Metric::GpuUsage), sensors.get(Metric::GpuTemp), [52, 211, 153]),
            ];
            for (cx, icon, lbl, pct, tmp, col) in gauges {
                let cy = y + 146.0;
                let r = 76.0;
                // 180-degree tachometer arc (left 180° -> right 360°)
                n2_arc(pixmap, cx, cy, r, 14.0, 180.0, 360.0, [255, 255, 255, 38]);
                if let Some(p) = pct {
                    let sweep = ((p as f32).clamp(0.0, 100.0) / 100.0) * 180.0;
                    if sweep > 1.0 {
                        n2_arc(pixmap, cx, cy, r, 14.0, 180.0, 180.0 + sweep, [col[0], col[1], col[2], 255]);
                    }
                }
                let val_s = pct.map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
                let vw = measure_text(font_bold, &val_s, 36.0);
                n2_text(pixmap, font_bold, &val_s, 36.0, cx - vw * 0.5, cy - 36.0, [255, 255, 255]);
                let tmp_s = n2_temp(tmp, fahrenheit);
                let tw = measure_text(font_bold, &tmp_s, 17.0);
                let tcol = n2_tcol(tmp, tokens.text_muted);
                n2_text(pixmap, font_bold, &tmp_s, 17.0, cx - tw * 0.5, cy + 12.0, tcol);
                draw_metric_label(pixmap, font_bold, icon, lbl, screen.label_mode, cx - 28.0, cy + 44.0, 14.0, col, tokens.text_muted);
            }
            (w, h)
        }
        WidgetCardKind::GamingFooter => {
            let (w, h) = (448.0, 64.0);
            n2_glass(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
            let fan = sensors.get(Metric::CpuFanRpm).map(|v| format!("{v:.0} RPM")).unwrap_or_else(|| "--".into());
            let vram = sensors.get(Metric::GpuMemoryUsed).map(|v| format!("{v:.1} GB")).unwrap_or_else(|| "--".into());
            let (time_s, _) = n2_clock(screen, now);
            draw_metric_icon(pixmap, MetricIcon::Fan, x + 16.0, y + 21.0, 18.0, [96, 165, 250]);
            n2_text(pixmap, font_bold, &fan, 16.0, x + 40.0, y + 21.0, [255, 255, 255]);
            draw_metric_icon(pixmap, MetricIcon::Ram, x + 178.0, y + 21.0, 18.0, [192, 132, 252]);
            n2_text(pixmap, font_bold, &vram, 16.0, x + 202.0, y + 21.0, [255, 255, 255]);
            let tw = measure_text(font_bold, &time_s, 18.0);
            n2_text(pixmap, font_bold, &time_s, 18.0, x + w - 18.0 - tw, y + 20.0, tokens.text_muted);
            (w, h)
        }
        WidgetCardKind::Metric(m) => n2_extra_pill(pixmap, screen, m, x, y, sensors, fahrenheit, font_regular, font_bold, tokens, static_blurred),
        _ => (0.0, 0.0),
    }
}

fn render_terminal_dev_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    _tokens: &ThemeTokens,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    if !matches!(kind, WidgetCardKind::TerminalPanel) {
        return (0.0, 0.0);
    }
    let (w, h) = (452.0, 452.0);
    fill_rrect_rgba(pixmap, x, y, w, h, 4.0, [7, 12, 10, 224]);
    stroke_rrect(pixmap, x, y, w, h, 4.0, 1.5, [52, 211, 153]);
    let (time_s, _) = n2_clock(screen, now);
    n2_text(pixmap, font_bold, &format!("> corelcd --live  |  {time_s}"), 17.0, x + 16.0, y + 18.0, [52, 211, 153]);
    stroke_line(pixmap, x + 14.0, y + 48.0, x + w - 14.0, y + 48.0, 1.2, [34, 84, 61]);

    let make_bar = |pct: Option<f64>| -> String {
        let filled = pct.map(|v| ((v.clamp(0.0, 100.0) / 10.0).round() as usize).min(10)).unwrap_or(0);
        format!("[{}{}]", "#".repeat(filled), "-".repeat(10 - filled))
    };

    let cpu = sensors.get(Metric::CpuUsage);
    let gpu = sensors.get(Metric::GpuUsage);
    let ram_p = sensors.get(Metric::RamUsage);
    let ram_g = sensors.get(Metric::RamUsed);
    let down = n2_net(sensors.get(Metric::NetDown));
    let up = n2_net(sensors.get(Metric::NetUp));
    let fan = sensors.get(Metric::CpuFanRpm).map(|v| format!("{v:.0} RPM")).unwrap_or_else(|| "--".into());
    let fps = format_fps(sensors.get(Metric::Fps));

    let lines = [
        ("CPU", format!("{} {:>3} {}", make_bar(cpu), cpu.map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into()), n2_temp(sensors.get(Metric::CpuTemp), fahrenheit)), [56, 189, 248]),
        ("GPU", format!("{} {:>3} {}", make_bar(gpu), gpu.map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into()), n2_temp(sensors.get(Metric::GpuTemp), fahrenheit)), [52, 211, 153]),
        ("RAM", format!("{} {}", make_bar(ram_p), ram_g.map(|v| format!("{v:.1} GB")).unwrap_or_else(|| "--".into())), [192, 132, 252]),
        ("NET", format!("DN {down}  |  UP {up}"), [96, 165, 250]),
        ("FAN", format!("{fan}   |   FPS {fps}"), [250, 204, 21]),
    ];

    for (i, (k, val, col)) in lines.iter().enumerate() {
        let ry = y + 72.0 + (i as f32) * 66.0;
        n2_text(pixmap, font_bold, &format!("$ {k}"), 16.0, x + 18.0, ry, *col);
        n2_text_fit(pixmap, font_regular, val, 18.0, 13.0, w - 36.0, x + 18.0, ry + 24.0, [226, 232, 240]);
    }
    n2_text(pixmap, font_regular, "status: OK | offline | 480x480", 13.0, x + 18.0, y + h - 30.0, [100, 116, 139]);
    (w, h)
}

fn render_neon_frame_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    // Draw 4 neon L-brackets once on Clock card
    if matches!(kind, WidgetCardKind::Clock) {
        let c = [56, 189, 248];
        let len = 40.0;
        let sw = 4.0;
        for &(cx, cy, dx, dy) in &[
            (18.0, 18.0, 1.0, 1.0),
            (462.0, 18.0, -1.0, 1.0),
            (18.0, 462.0, 1.0, -1.0),
            (462.0, 462.0, -1.0, -1.0),
        ] {
            stroke_line(pixmap, cx, cy, cx + dx * len, cy, sw, c);
            stroke_line(pixmap, cx, cy, cx, cy + dy * len, sw, c);
        }
        let (w, h) = (320.0, 110.0);
        n2_glass(pixmap, x, y, w, h, 14.0, tokens, static_blurred);
        let (time_s, ampm) = n2_clock(screen, now);
        let full = if ampm.is_empty() { time_s } else { format!("{time_s} {ampm}") };
        let tw = measure_text(font_bold, &full, 60.0);
        n2_text_fit(pixmap, font_bold, &full, 60.0, 38.0, w - 24.0, x + ((w - tw) * 0.5).max(12.0), y + 14.0, [255, 255, 255]);
        if let Some(d) = n2_date(screen, now) {
            let dw = measure_text(font_regular, &d, 15.0);
            n2_text(pixmap, font_regular, &d, 15.0, x + ((w - dw) * 0.5).max(12.0), y + 80.0, [148, 163, 184]);
        }
        return (w, h);
    }

    let (w, h) = (134.0, 96.0);
    match kind {
        WidgetCardKind::Cpu => {
            n2_glass(pixmap, x, y, w, h, 12.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 12.0, y + 12.0, 13.0, [56, 189, 248], [56, 189, 248]);
            let pct = sensors.get(Metric::CpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
            n2_text_fit(pixmap, font_bold, &pct, 30.0, 20.0, w - 24.0, x + 12.0, y + 36.0, [255, 255, 255]);
            n2_text(pixmap, font_bold, &n2_temp(sensors.get(Metric::CpuTemp), fahrenheit), 14.0, x + 12.0, y + 70.0, n2_tcol(sensors.get(Metric::CpuTemp), [148, 163, 184]));
            (w, h)
        }
        WidgetCardKind::Fps => {
            n2_glass(pixmap, x, y, w, h, 12.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Fps, "FPS", screen.label_mode, x + 12.0, y + 12.0, 13.0, [250, 204, 21], [250, 204, 21]);
            let val = format_fps(sensors.get(Metric::Fps));
            n2_text_fit(pixmap, font_bold, &val, 34.0, 22.0, w - 24.0, x + 12.0, y + 40.0, [250, 204, 21]);
            (w, h)
        }
        WidgetCardKind::Gpu => {
            n2_glass(pixmap, x, y, w, h, 12.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 12.0, y + 12.0, 13.0, [52, 211, 153], [52, 211, 153]);
            let pct = sensors.get(Metric::GpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
            n2_text_fit(pixmap, font_bold, &pct, 30.0, 20.0, w - 24.0, x + 12.0, y + 36.0, [255, 255, 255]);
            n2_text(pixmap, font_bold, &n2_temp(sensors.get(Metric::GpuTemp), fahrenheit), 14.0, x + 12.0, y + 70.0, n2_tcol(sensors.get(Metric::GpuTemp), [148, 163, 184]));
            (w, h)
        }
        WidgetCardKind::Metric(m) => n2_extra_pill(pixmap, screen, m, x, y, sensors, fahrenheit, font_regular, font_bold, tokens, static_blurred),
        _ => (0.0, 0.0),
    }
}

fn render_esports_bar_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    _font_regular: &Font,
    font_bold: &Font,
    _tokens: &ThemeTokens,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::EsportsTop => {
            let (w, h) = (480.0, 44.0);
            fill_rrect_rgba(pixmap, x, y, w, h, 0.0, [10, 14, 22, 210]);
            stroke_line(pixmap, x, y + h - 1.0, x + w, y + h - 1.0, 1.5, [56, 189, 248]);
            let (time_s, _) = n2_clock(screen, now);
            n2_text(pixmap, font_bold, &time_s, 18.0, x + 16.0, y + 12.0, [255, 255, 255]);
            let fps = format_fps(sensors.get(Metric::Fps));
            let adv = draw_metric_label(pixmap, font_bold, MetricIcon::Fps, "FPS", screen.label_mode, x + 152.0, y + 14.0, 13.0, [250, 204, 21], [250, 204, 21]);
            n2_text(pixmap, font_bold, &fps, 18.0, x + 152.0 + adv, y + 12.0, [250, 204, 21]);
            let down = n2_net(sensors.get(Metric::NetDown));
            draw_metric_icon(pixmap, MetricIcon::Network, x + 318.0, y + 13.0, 17.0, [96, 165, 250]);
            n2_text(pixmap, font_bold, &down, 15.0, x + 340.0, y + 14.0, [203, 213, 225]);
            (w, h)
        }
        WidgetCardKind::EsportsBottom => {
            let (w, h) = (480.0, 48.0);
            fill_rrect_rgba(pixmap, x, y, w, h, 0.0, [10, 14, 22, 216]);
            stroke_line(pixmap, x, y + 1.0, x + w, y + 1.0, 1.5, [52, 211, 153]);
            let cpu = format!("{} {}", sensors.get(Metric::CpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into()), n2_temp(sensors.get(Metric::CpuTemp), fahrenheit));
            let gpu = format!("{} {}", sensors.get(Metric::GpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into()), n2_temp(sensors.get(Metric::GpuTemp), fahrenheit));
            let ram = sensors.get(Metric::RamUsed).map(|v| format!("{v:.1}G")).unwrap_or_else(|| "--".into());
            let a1 = draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 14.0, y + 15.0, 13.0, [56, 189, 248], [56, 189, 248]);
            n2_text(pixmap, font_bold, &cpu, 16.0, x + 14.0 + a1, y + 14.0, [255, 255, 255]);
            let a2 = draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 186.0, y + 15.0, 13.0, [52, 211, 153], [52, 211, 153]);
            n2_text(pixmap, font_bold, &gpu, 16.0, x + 186.0 + a2, y + 14.0, [255, 255, 255]);
            let a3 = draw_metric_label(pixmap, font_bold, MetricIcon::Ram, "RAM", screen.label_mode, x + 360.0, y + 15.0, 13.0, [192, 132, 252], [192, 132, 252]);
            n2_text(pixmap, font_bold, &ram, 16.0, x + 360.0 + a3, y + 14.0, [255, 255, 255]);
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

fn render_thermal_radar_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    _font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (448.0, 32.0);
            draw_metric_icon(pixmap, MetricIcon::Temp, x + 4.0, y + 6.0, 18.0, [251, 191, 36]);
            n2_text(pixmap, font_bold, "THERMAL MONITOR", 15.0, x + 28.0, y + 8.0, [226, 232, 240]);
            let (time_s, _) = n2_clock(screen, now);
            let tw = measure_text(font_bold, &time_s, 17.0);
            n2_text(pixmap, font_bold, &time_s, 17.0, x + w - tw - 4.0, y + 6.0, [255, 255, 255]);
            (w, h)
        }
        WidgetCardKind::ThermalGrid => {
            let (w, h) = (448.0, 412.0);
            let cw = 218.0;
            let ch = 200.0;
            let gap = 12.0;
            let cells: [(f32, f32, MetricIcon, &str, String, Option<f64>, [u8; 3]); 4] = [
                (x, y, MetricIcon::Cpu, "CPU TEMP", n2_temp(sensors.get(Metric::CpuTemp), fahrenheit), sensors.get(Metric::CpuTemp), [56, 189, 248]),
                (x + cw + gap, y, MetricIcon::Gpu, "GPU TEMP", n2_temp(sensors.get(Metric::GpuTemp), fahrenheit), sensors.get(Metric::GpuTemp), [52, 211, 153]),
                (x, y + ch + gap, MetricIcon::Mainboard, "BOARD", n2_temp(sensors.get(Metric::BoardTemp), fahrenheit), sensors.get(Metric::BoardTemp), [192, 132, 252]),
                (x + cw + gap, y + ch + gap, MetricIcon::Fan, "CASE FAN", sensors.get(Metric::CpuFanRpm).map(|v| format!("{v:.0}")).unwrap_or_else(|| "--".into()), None, [96, 165, 250]),
            ];
            for (idx, (cx, cy, icon, lbl, val, temp_opt, base_col)) in cells.iter().enumerate() {
                n2_glass(pixmap, *cx, *cy, cw, ch, 16.0, tokens, static_blurred);
                let border_c = n2_tcol(*temp_opt, *base_col);
                stroke_rrect(pixmap, *cx, *cy, cw, ch, 16.0, 1.8, border_c);
                draw_metric_label(pixmap, font_bold, *icon, lbl, screen.label_mode, *cx + 16.0, *cy + 18.0, 14.0, *base_col, [203, 213, 225]);
                n2_text_fit(pixmap, font_bold, val, 56.0, 34.0, cw - 32.0, *cx + 16.0, *cy + 78.0, border_c);
                if idx == 3 {
                    n2_text(pixmap, font_bold, "RPM", 15.0, *cx + 18.0, *cy + 150.0, [148, 163, 184]);
                } else {
                    let sub = match temp_opt {
                        Some(t) if *t >= 85.0 => "HOT",
                        Some(t) if *t >= 70.0 => "WARM",
                        Some(_) => "NORMAL",
                        None => "NO SENSOR",
                    };
                    n2_text(pixmap, font_bold, sub, 13.0, *cx + 18.0, *cy + 154.0, border_c);
                }
            }
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

fn render_compact_table_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    if !matches!(kind, WidgetCardKind::CompactTable) {
        return (0.0, 0.0);
    }
    let (w, h) = (448.0, 448.0);
    n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
    let (time_s, _) = n2_clock(screen, now);
    n2_text(pixmap, font_bold, "SYSTEM SPEC", 15.0, x + 18.0, y + 18.0, [148, 163, 184]);
    let tw = measure_text(font_bold, &time_s, 22.0);
    n2_text(pixmap, font_bold, &time_s, 22.0, x + w - 18.0 - tw, y + 14.0, [255, 255, 255]);

    let rows: [(MetricIcon, &str, String, [u8; 3]); 7] = [
        (MetricIcon::Cpu, "CPU", format!("{}   {}", sensors.get(Metric::CpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into()), n2_temp(sensors.get(Metric::CpuTemp), fahrenheit)), [56, 189, 248]),
        (MetricIcon::Gpu, "GPU", format!("{}   {}", sensors.get(Metric::GpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into()), n2_temp(sensors.get(Metric::GpuTemp), fahrenheit)), [52, 211, 153]),
        (MetricIcon::Disk, "VRAM", sensors.get(Metric::GpuMemoryUsed).map(|v| format!("{v:.1} GB")).unwrap_or_else(|| "--".into()), [52, 211, 153]),
        (MetricIcon::Ram, "RAM", sensors.get(Metric::RamUsed).map(|v| format!("{v:.1} GB")).unwrap_or_else(|| "--".into()), [192, 132, 252]),
        (MetricIcon::Network, "NET", format!("↓ {}  ↑ {}", n2_net(sensors.get(Metric::NetDown)), n2_net(sensors.get(Metric::NetUp))), [96, 165, 250]),
        (MetricIcon::Mainboard, "BOARD / FAN", format!("{}   {}", n2_temp(sensors.get(Metric::BoardTemp), fahrenheit), sensors.get(Metric::CpuFanRpm).map(|v| format!("{v:.0} RPM")).unwrap_or_else(|| "--".into())), [148, 163, 184]),
        (MetricIcon::Fps, "FPS", format_fps(sensors.get(Metric::Fps)), [250, 204, 21]),
    ];

    for (i, (icon, lbl, val, col)) in rows.iter().enumerate() {
        let ry = y + 54.0 + (i as f32) * 54.0;
        stroke_line(pixmap, x + 16.0, ry, x + w - 16.0, ry, 1.0, [51, 65, 85]);
        draw_metric_label(pixmap, font_bold, *icon, lbl, screen.label_mode, x + 18.0, ry + 18.0, 14.0, *col, [203, 213, 225]);
        let vw = measure_text(font_bold, val, 17.0);
        let vx = (x + w - 18.0 - vw).max(x + 170.0);
        n2_text_fit(pixmap, font_bold, val, 17.0, 13.0, w - 190.0, vx, ry + 16.0, [255, 255, 255]);
    }
    let _ = font_regular;
    (w, h)
}

fn render_flip_clock_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::Clock => {
            let (w, h) = (448.0, 36.0);
            if let Some(d) = n2_date(screen, now) {
                let dw = measure_text(font_regular, &d, 19.0);
                n2_text(pixmap, font_regular, &d, 19.0, x + ((w - dw) * 0.5).max(8.0), y + 6.0, [203, 213, 225]);
            }
            (w, h)
        }
        WidgetCardKind::FlipDigits => {
            let (w, h) = (432.0, 224.0);
            let card_w = 206.0;
            let (time_s, _) = n2_clock(screen, now);
            let parts: Vec<&str> = time_s.split(':').collect();
            let hh = parts.first().copied().unwrap_or("00");
            let mm = parts.get(1).copied().unwrap_or("00");
            for (i, digits) in [hh, mm].iter().enumerate() {
                let cx = x + (i as f32) * (card_w + 20.0);
                fill_rrect_rgba(pixmap, cx, y, card_w, h, 18.0, [28, 32, 41, 250]);
                fill_rrect_rgba(pixmap, cx + 1.0, y + 1.0, card_w - 2.0, h * 0.5 - 2.0, 17.0, [255, 255, 255, 10]);
                stroke_rrect(pixmap, cx, y, card_w, h, 18.0, 1.4, [66, 74, 92]);
                let dw = measure_text(font_bold, digits, 130.0);
                n2_text(pixmap, font_bold, digits, 130.0, cx + ((card_w - dw) * 0.5).max(10.0), y + 36.0, [255, 255, 255]);
                // Horizontal mechanical flip split line + subtle hinge notches
                fill_rrect_rgba(pixmap, cx + 1.0, y + h * 0.5 - 1.5, card_w - 2.0, 3.0, 0.0, [8, 10, 14, 248]);
                fill_rrect_rgba(pixmap, cx + 2.0, y + h * 0.5 - 8.0, 5.0, 16.0, 2.0, [15, 18, 24, 255]);
                fill_rrect_rgba(pixmap, cx + card_w - 7.0, y + h * 0.5 - 8.0, 5.0, 16.0, 2.0, [15, 18, 24, 255]);
            }
            (w, h)
        }
        WidgetCardKind::RetroFooter => {
            let (w, h) = (432.0, 56.0);
            n2_glass(pixmap, x, y, w, h, 28.0, tokens, static_blurred);
            let cpu = n2_temp(sensors.get(Metric::CpuTemp), fahrenheit);
            let gpu = n2_temp(sensors.get(Metric::GpuTemp), fahrenheit);
            let ram = sensors.get(Metric::RamUsed).map(|v| format!("{v:.1} GB")).unwrap_or_else(|| "--".into());
            let a1 = draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 24.0, y + 19.0, 14.0, [56, 189, 248], [56, 189, 248]);
            n2_text(pixmap, font_bold, &cpu, 17.0, x + 24.0 + a1, y + 17.0, [255, 255, 255]);
            let a2 = draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 166.0, y + 19.0, 14.0, [52, 211, 153], [52, 211, 153]);
            n2_text(pixmap, font_bold, &gpu, 17.0, x + 166.0 + a2, y + 17.0, [255, 255, 255]);
            let a3 = draw_metric_label(pixmap, font_bold, MetricIcon::Ram, "RAM", screen.label_mode, x + 306.0, y + 19.0, 14.0, [192, 132, 252], [192, 132, 252]);
            n2_text(pixmap, font_bold, &ram, 17.0, x + 306.0 + a3, y + 17.0, [255, 255, 255]);
            (w, h)
        }
        _ => (0.0, 0.0),
    }
}

fn render_big_typo_poster_card(
    pixmap: &mut Pixmap,
    screen: &Screen,
    kind: WidgetCardKind,
    x: f32,
    y: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    tokens: &ThemeTokens,
    static_blurred: Option<&Pixmap>,
    now: &chrono::DateTime<Local>,
) -> (f32, f32) {
    match kind {
        WidgetCardKind::PosterClock => {
            let (w, h) = (240.0, 326.0);
            let (time_s, _) = n2_clock(screen, now);
            let parts: Vec<&str> = time_s.split(':').collect();
            let hh = parts.first().copied().unwrap_or("00");
            let mm = parts.get(1).copied().unwrap_or("00");
            // Shadow + huge stacked HH / MM
            n2_text(pixmap, font_bold, hh, 146.0, x + 6.0, y + 6.0, [15, 23, 42]);
            n2_text(pixmap, font_bold, hh, 146.0, x + 2.0, y + 2.0, [255, 255, 255]);
            n2_text(pixmap, font_bold, mm, 146.0, x + 6.0, y + 158.0, [15, 23, 42]);
            n2_text(pixmap, font_bold, mm, 146.0, x + 2.0, y + 154.0, [253, 230, 138]);
            (w, h)
        }
        WidgetCardKind::Clock => {
            let (w, h) = (166.0, 96.0);
            n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            if let Some(d) = n2_date(screen, now) {
                let mut parts = d.split('·');
                let p1 = parts.next().unwrap_or("").trim();
                let p2 = parts.next().unwrap_or("").trim();
                n2_text_fit(pixmap, font_bold, p1, 18.0, 14.0, w - 24.0, x + 14.0, y + 22.0, [253, 230, 138]);
                n2_text_fit(pixmap, font_bold, p2, 22.0, 15.0, w - 24.0, x + 14.0, y + 52.0, [255, 255, 255]);
            }
            (w, h)
        }
        WidgetCardKind::Cpu => {
            let (w, h) = (166.0, 98.0);
            n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Cpu, "CPU", screen.label_mode, x + 14.0, y + 14.0, 13.0, [56, 189, 248], [56, 189, 248]);
            let pct = sensors.get(Metric::CpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
            n2_text_fit(pixmap, font_bold, &pct, 32.0, 22.0, w - 24.0, x + 14.0, y + 38.0, [255, 255, 255]);
            n2_text(pixmap, font_bold, &n2_temp(sensors.get(Metric::CpuTemp), fahrenheit), 14.0, x + 14.0, y + 74.0, n2_tcol(sensors.get(Metric::CpuTemp), [203, 213, 225]));
            (w, h)
        }
        WidgetCardKind::Gpu => {
            let (w, h) = (166.0, 98.0);
            n2_glass(pixmap, x, y, w, h, 16.0, tokens, static_blurred);
            draw_metric_label(pixmap, font_bold, MetricIcon::Gpu, "GPU", screen.label_mode, x + 14.0, y + 14.0, 13.0, [52, 211, 153], [52, 211, 153]);
            let pct = sensors.get(Metric::GpuUsage).map(|v| format!("{v:.0}%")).unwrap_or_else(|| "--".into());
            n2_text_fit(pixmap, font_bold, &pct, 32.0, 22.0, w - 24.0, x + 14.0, y + 38.0, [255, 255, 255]);
            n2_text(pixmap, font_bold, &n2_temp(sensors.get(Metric::GpuTemp), fahrenheit), 14.0, x + 14.0, y + 74.0, n2_tcol(sensors.get(Metric::GpuTemp), [203, 213, 225]));
            (w, h)
        }
        WidgetCardKind::Metric(m) => n2_extra_pill(pixmap, screen, m, x, y, sensors, fahrenheit, font_regular, font_bold, tokens, static_blurred),
        _ => (0.0, 0.0),
    }
}

// ============================================================================
// MODULAR CLUSTER / GROUP CANVAS RENDERER (v1.0.0)
// ============================================================================

fn cluster_kind_value_str(
    kind: ClusterItemKind,
    show_unit: bool,
    custom_text: &str,
    screen: &Screen,
    sensors: &Snapshot,
    fahrenheit: bool,
    now: &DateTime<Local>,
) -> String {
    let u = show_unit;
    match kind {
        ClusterItemKind::Clock => {
            let ck = clock_parts(screen, now);
            if let Some(ap) = ck.ampm { format!("{} {}", ck.main, ap) } else { ck.main }
        }
        ClusterItemKind::Date => compact_date_line(screen, now)
            .unwrap_or_else(|| now.format("%a %d/%m").to_string()),
        ClusterItemKind::CpuLoad => match sensors.get(Metric::CpuUsage) {
            Some(v) => if u { format!("{:.0}%", v.clamp(0.0, 100.0)) } else { format!("{:.0}", v.clamp(0.0, 100.0)) },
            None => "--".into(),
        },
        ClusterItemKind::CpuTemp => format_temp(sensors.get(Metric::CpuTemp), fahrenheit, !u),
        ClusterItemKind::GpuLoad => match sensors.get(Metric::GpuUsage) {
            Some(v) => if u { format!("{:.0}%", v.clamp(0.0, 100.0)) } else { format!("{:.0}", v.clamp(0.0, 100.0)) },
            None => "--".into(),
        },
        ClusterItemKind::GpuTemp => format_temp(sensors.get(Metric::GpuTemp), fahrenheit, !u),
        ClusterItemKind::Vram => match sensors.get(Metric::GpuMemoryUsed) {
            Some(v) => if u { format!("{:.1} GB", v.max(0.0)) } else { format!("{:.1}", v.max(0.0)) },
            None => "--".into(),
        },
        ClusterItemKind::Ram => {
            let (rv, ru) = format_ram_gb(sensors.get(Metric::RamUsed));
            if u && !ru.is_empty() { format!("{rv} {ru}") } else { rv }
        }
        ClusterItemKind::Fps => {
            let f = format_fps(sensors.get(Metric::Fps));
            if u && f != "--" { format!("{f} FPS") } else { f }
        }
        ClusterItemKind::NetDown => match sensors.get(Metric::NetDown) {
            Some(v) => {
                let (nv, nu) = format_speed_mb(v);
                if u { format!("{nv} {nu}") } else { nv }
            }
            None => "--".into(),
        },
        ClusterItemKind::NetUp => match sensors.get(Metric::NetUp) {
            Some(v) => {
                let (nv, nu) = format_speed_mb(v);
                if u { format!("{nv} {nu}") } else { nv }
            }
            None => "--".into(),
        },
        ClusterItemKind::Fan => match sensors.get(Metric::CpuFanRpm).or_else(|| sensors.get(Metric::GpuFanRpm)) {
            Some(v) => if u { format!("{:.0} RPM", v.max(0.0)) } else { format!("{:.0}", v.max(0.0)) },
            None => "--".into(),
        },
        ClusterItemKind::Pump => match sensors.get(Metric::PumpFanRpm) {
            Some(v) => if u { format!("{:.0} RPM", v.max(0.0)) } else { format!("{:.0}", v.max(0.0)) },
            None => "--".into(),
        },
        ClusterItemKind::CpuPower => match sensors.get(Metric::CpuPower) {
            Some(v) => if u { format!("{:.0}W", v.max(0.0)) } else { format!("{:.0}", v.max(0.0)) },
            None => "--".into(),
        },
        ClusterItemKind::GpuPower => match sensors.get(Metric::GpuPower) {
            Some(v) => if u { format!("{:.0}W", v.max(0.0)) } else { format!("{:.0}", v.max(0.0)) },
            None => "--".into(),
        },
        ClusterItemKind::CpuFreq => match sensors.get(Metric::CpuFreq) {
            Some(v) => if u { format!("{:.2} GHz", (v / 1000.0).max(0.0)) } else { format!("{:.2}", (v / 1000.0).max(0.0)) },
            None => "--".into(),
        },
        ClusterItemKind::CustomText => {
            if custom_text.is_empty() { "CoreLCD".into() } else { custom_text.to_string() }
        }
    }
}

fn cluster_item_value(
    item: &ClusterItem,
    screen: &Screen,
    sensors: &Snapshot,
    fahrenheit: bool,
    now: &DateTime<Local>,
) -> String {
    let primary = cluster_kind_value_str(item.kind, item.show_unit, &item.custom_text, screen, sensors, fahrenheit, now);
    if let Some(sec) = item.secondary_kind {
        let secondary = match sec {
            ClusterItemKind::CpuTemp => format_temp(sensors.get(Metric::CpuTemp), fahrenheit, true),
            ClusterItemKind::GpuTemp => format_temp(sensors.get(Metric::GpuTemp), fahrenheit, true),
            _ => cluster_kind_value_str(sec, item.show_unit, "", screen, sensors, fahrenheit, now),
        };
        format!("{primary}  {secondary}")
    } else {
        primary
    }
}

fn cluster_kind_fraction(kind: ClusterItemKind, sensors: &Snapshot) -> f32 {
    match kind {
        ClusterItemKind::CpuLoad => sensors.get(Metric::CpuUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::CpuTemp => sensors.get(Metric::CpuTemp).map(|v| ((v as f32 - 20.0) / 80.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::GpuLoad => sensors.get(Metric::GpuUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::GpuTemp => sensors.get(Metric::GpuTemp).map(|v| ((v as f32 - 20.0) / 80.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::Vram => sensors.get(Metric::GpuMemoryUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::Ram => sensors.get(Metric::RamUsage).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::Fps => sensors.get(Metric::Fps).map(|v| (v as f32 / 240.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::NetDown => sensors.get(Metric::NetDown).map(|v| (v as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::NetUp => sensors.get(Metric::NetUp).map(|v| (v as f32 / 50.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::Fan => sensors.get(Metric::CpuFanRpm).or_else(|| sensors.get(Metric::GpuFanRpm)).map(|v| (v as f32 / 2500.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::Pump => sensors.get(Metric::PumpFanRpm).map(|v| (v as f32 / 3500.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::CpuPower => sensors.get(Metric::CpuPower).map(|v| (v as f32 / 200.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::GpuPower => sensors.get(Metric::GpuPower).map(|v| (v as f32 / 400.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        ClusterItemKind::CpuFreq => sensors.get(Metric::CpuFreq).map(|v| (v as f32 / 6000.0).clamp(0.0, 1.0)).unwrap_or(0.0),
        _ => 0.0,
    }
}

fn cluster_kind_history_deque(kind: ClusterItemKind, history: &MetricHistory) -> &VecDeque<f32> {
    match kind {
        ClusterItemKind::CpuLoad | ClusterItemKind::CpuTemp | ClusterItemKind::CpuPower | ClusterItemKind::CpuFreq => &history.cpu,
        ClusterItemKind::GpuLoad | ClusterItemKind::GpuTemp | ClusterItemKind::Vram | ClusterItemKind::GpuPower => &history.gpu,
        ClusterItemKind::NetDown | ClusterItemKind::NetUp => &history.net_down,
        _ => &history.ram,
    }
}

fn draw_cluster_analog_clock(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    now: &DateTime<Local>,
    accent: [u8; 3],
    is_light: bool,
) {
    let tick_col = if is_light { [71, 85, 105] } else { [203, 213, 225] };
    let hand_col = if is_light { [15, 23, 42] } else { [255, 255, 255] };
    stroke_circle(pm, cx, cy, r - 2.0, (r * 0.025).clamp(1.2, 3.0), tick_col);

    for i in 0..12 {
        let ang = (i as f32) * 30.0 * std::f32::consts::PI / 180.0 - std::f32::consts::FRAC_PI_2;
        let major = i % 3 == 0;
        let r_out = r - 6.0;
        let r_in = r - if major { (r * 0.16).clamp(8.0, 18.0) } else { (r * 0.09).clamp(4.0, 10.0) };
        stroke_line(
            pm,
            cx + ang.cos() * r_in,
            cy + ang.sin() * r_in,
            cx + ang.cos() * r_out,
            cy + ang.sin() * r_out,
            if major { 2.4 } else { 1.3 },
            if major { hand_col } else { tick_col },
        );
    }

    let h = (now.hour() % 12) as f32 + now.minute() as f32 / 60.0;
    let m = now.minute() as f32 + now.second() as f32 / 60.0;
    let s = now.second() as f32;

    let h_ang = (h / 12.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    let m_ang = (m / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    let s_ang = (s / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;

    stroke_line(pm, cx, cy, cx + h_ang.cos() * (r * 0.50), cy + h_ang.sin() * (r * 0.50), (r * 0.055).clamp(2.5, 6.0), hand_col);
    stroke_line(pm, cx, cy, cx + m_ang.cos() * (r * 0.72), cy + m_ang.sin() * (r * 0.72), (r * 0.036).clamp(1.8, 4.0), hand_col);
    stroke_line(pm, cx, cy, cx + s_ang.cos() * (r * 0.80), cy + s_ang.sin() * (r * 0.80), 1.5, accent);
    fill_circle_rgba(pm, cx, cy, (r * 0.055).clamp(3.0, 6.0), [accent[0], accent[1], accent[2], 255]);
}

fn draw_cluster_radar(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_bold: &Font,
    accent: [u8; 3],
    is_light: bool,
) {
    let ring_col = if is_light { [100, 116, 139] } else { [56, 189, 248] };
    for mult in [0.33_f32, 0.66, 0.96] {
        stroke_circle(pm, cx, cy, r * mult, 1.2, ring_col);
    }
    stroke_line(pm, cx - r * 0.96, cy, cx + r * 0.96, cy, 1.0, ring_col);
    stroke_line(pm, cx, cy - r * 0.96, cx, cy + r * 0.96, 1.0, ring_col);

    let nodes = [
        ("CPU", sensors.get(Metric::CpuTemp), -0.45_f32, -0.35_f32, [56u8, 189, 248]),
        ("GPU", sensors.get(Metric::GpuTemp), 0.42_f32, -0.25_f32, [52u8, 211, 153]),
        ("SYS", sensors.get(Metric::BoardTemp), 0.05_f32, 0.45_f32, accent),
    ];
    for (tag, val, dx, dy, col) in nodes {
        let nx = cx + dx * r;
        let ny = cy + dy * r;
        fill_circle_rgba(pm, nx, ny, (r * 0.16).clamp(8.0, 22.0), [col[0], col[1], col[2], 58]);
        fill_circle_rgba(pm, nx, ny, (r * 0.06).clamp(4.0, 8.0), [col[0], col[1], col[2], 255]);
        let txt = format!("{tag} {}", format_temp(val, fahrenheit, true));
        let tsz = (r * 0.13).clamp(9.0, 13.0);
        draw_text_center(pm, font_bold, &txt, nx, ny + (r * 0.08).clamp(5.0, 10.0), tsz, if is_light { [15, 23, 42] } else { [248, 250, 252] });
    }
}

fn draw_cluster_flip_clock(
    pm: &mut Pixmap,
    w: f32,
    h: f32,
    screen: &Screen,
    now: &DateTime<Local>,
    font_bold: &Font,
    accent: [u8; 3],
) {
    let ck = clock_parts(screen, now);
    let mut split = ck.main.split(':');
    let hh = split.next().unwrap_or("00");
    let mm = split.next().unwrap_or("00");
    let gap = (w * 0.04).clamp(6.0, 18.0);
    let tile_w = ((w - gap - 8.0) * 0.5).max(32.0);
    let tile_h = (h - 8.0).max(32.0);
    let rad = (tile_h * 0.12).clamp(6.0, 18.0);
    let tx1 = 4.0;
    let tx2 = 4.0 + tile_w + gap;
    let ty = 4.0;

    for (tx, digits) in [(tx1, hh), (tx2, mm)] {
        fill_rrect_rgba(pm, tx, ty, tile_w, tile_h, rad, [20, 24, 34, 245]);
        stroke_rrect(pm, tx, ty, tile_w, tile_h, rad, 1.5, [71, 85, 105]);
        let dsz = fit_font_size(font_bold, digits, (tile_h * 0.68).clamp(18.0, 110.0), 14.0, tile_w - 14.0);
        let dy = ty + (tile_h - dsz) * 0.5;
        draw_text_center(pm, font_bold, digits, tx + tile_w * 0.5, dy, dsz, accent);
        stroke_line(pm, tx + 2.0, ty + tile_h * 0.5, tx + tile_w - 2.0, ty + tile_h * 0.5, 2.0, [8, 10, 15]);
    }
    if let Some(ap) = ck.ampm {
        let asz = (tile_h * 0.12).clamp(9.0, 14.0);
        draw_text_crisp(pm, font_bold, &ap, tx1 + 8.0, ty + 6.0, asz, [148, 163, 184]);
    }
}

fn render_single_cluster_item(
    cluster_pm: &mut Pixmap,
    item: &ClusterItem,
    rx: f32,
    ry: f32,
    iw: f32,
    ih: f32,
    is_light: bool,
    screen: &Screen,
    sensors: &Snapshot,
    fahrenheit: bool,
    now: &DateTime<Local>,
    font_reg: &Font,
    font_bold: &Font,
    history: &MetricHistory,
) {
    let sc = item.scale.clamp(0.5, 2.5);
    let pw = (iw.ceil() as u32).clamp(20, 480);
    let ph = (ih.ceil() as u32).clamp(18, 480);
    let Some(mut ipm) = Pixmap::new(pw, ph) else { return; };

    let accent = item.color.unwrap_or_else(|| item.kind.default_color());
    let mode = item.label_mode.unwrap_or(screen.label_mode);
    let icon = item.icon_override.unwrap_or_else(|| icon_for_cluster_kind(item.kind));
    let label_text: &str = match &item.label_override {
        Some(custom) if !custom.trim().is_empty() => custom.trim(),
        _ => item.kind.short_tag(),
    };
    let val_str = cluster_item_value(item, screen, sensors, fahrenheit, now);
    let val_col = if is_light { [15, 23, 42] } else { [248, 250, 252] };
    let lbl_col = if is_light { [71, 85, 105] } else { [203, 213, 225] };
    let track_rgba = if is_light { [15, 23, 42, 30] } else { [255, 255, 255, 28] };

    match item.visual {
        WidgetVisual::Rings => {
            let side = iw.min(ih);
            let cx = iw * 0.5;
            let cy = ih * 0.5;
            let r_outer = (side * 0.46).max(16.0);
            let stroke_w = (side * 0.036).clamp(4.0, 12.0);
            let step = stroke_w * 2.0;
            let ring_cols = [
                item.ring_kinds[0].default_color(),
                item.ring_kinds[1].default_color(),
                item.ring_kinds[2].default_color(),
            ];
            for idx in 0..3 {
                let rad = (r_outer - (idx as f32) * step).max(6.0);
                let frac = cluster_kind_fraction(item.ring_kinds[idx], sensors);
                draw_concentric_ring(&mut ipm, cx, cy, rad, stroke_w, frac, ring_cols[idx], track_rgba);
            }
        }
        WidgetVisual::AnalogClock => {
            let side = iw.min(ih);
            let r = (side * 0.47).max(14.0);
            draw_cluster_analog_clock(&mut ipm, iw * 0.5, ih * 0.5, r, now, accent, is_light);
        }
        WidgetVisual::FlipClock => {
            draw_cluster_flip_clock(&mut ipm, iw, ih, screen, now, font_bold, if is_light { [248, 250, 252] } else { accent });
        }
        WidgetVisual::Radar => {
            let side = iw.min(ih);
            let r = (side * 0.45).max(18.0);
            draw_cluster_radar(&mut ipm, iw * 0.5, ih * 0.5, r, sensors, fahrenheit, font_bold, accent, is_light);
        }
        WidgetVisual::Arc => {
            let side = iw.min(ih);
            let r = (side * 0.39).max(14.0);
            let cx = iw * 0.5;
            let cy = ih * 0.52;
            let sw = (side * 0.075).clamp(4.0, 11.0);
            let frac = cluster_kind_fraction(item.kind, sensors);
            draw_arc_gauge(&mut ipm, cx, cy, r, sw, Some(frac), accent, accent, track_rgba);
            let lbl_sz = (side * 0.095).clamp(9.0, 14.0);
            draw_metric_label_centered(&mut ipm, font_bold, icon, label_text, mode, cx, (cy - r * 0.55).max(2.0), lbl_sz, accent, lbl_col);
            let vsz = fit_font_size(font_bold, &val_str, (side * 0.19).clamp(11.0, 26.0), 9.0, r * 1.55);
            draw_text_center(&mut ipm, font_bold, &val_str, cx, cy - vsz * 0.35, vsz, val_col);
        }
        WidgetVisual::Bar | WidgetVisual::SegmentedBar => {
            let lbl_sz = (ih * 0.22).clamp(10.0, 15.0);
            let val_sz = fit_font_size(font_bold, &val_str, (ih * 0.34).clamp(12.0, 26.0), 10.0, iw - 10.0);
            let bar_h = (ih * 0.16).clamp(6.0, 12.0);
            let bar_y = (ih - bar_h - 4.0).max(lbl_sz + val_sz + 4.0).min(ih - bar_h - 2.0);
            if ih < 46.0 {
                // Compact single-row header + bar
                let adv = draw_metric_label(&mut ipm, font_bold, icon, label_text, mode, 4.0, 2.0, lbl_sz, accent, lbl_col);
                let vs = fit_font_size(font_bold, &val_str, lbl_sz + 2.0, 10.0, (iw - adv - 8.0).max(24.0));
                draw_text_right(&mut ipm, font_bold, &val_str, iw - 4.0, 2.0, vs, val_col);
            } else {
                draw_metric_label(&mut ipm, font_bold, icon, label_text, mode, 4.0, 3.0, lbl_sz, accent, lbl_col);
                draw_text_crisp(&mut ipm, font_bold, &val_str, 4.0, lbl_sz + 6.0, val_sz, val_col);
            }
            let frac = cluster_kind_fraction(item.kind, sensors);
            if item.visual == WidgetVisual::Bar {
                draw_progress_bar(&mut ipm, 4.0, bar_y, (iw - 8.0).max(16.0), bar_h, Some(frac), accent, accent, track_rgba);
            } else {
                draw_segmented_bar(&mut ipm, 4.0, bar_y, (iw - 8.0).max(16.0), bar_h, 12, frac, accent, track_rgba);
            }
        }
        WidgetVisual::Sparkline => {
            let lbl_sz = (ih * 0.16).clamp(10.0, 14.0);
            draw_metric_label(&mut ipm, font_bold, icon, label_text, mode, 4.0, 2.0, lbl_sz, accent, lbl_col);
            let vsz = fit_font_size(font_bold, &val_str, (ih * 0.24).clamp(12.0, 22.0), 10.0, iw - 8.0);
            draw_text_crisp(&mut ipm, font_bold, &val_str, 4.0, lbl_sz + 5.0, vsz, val_col);
            let sy = (lbl_sz + vsz + 10.0).min(ih * 0.55);
            let sh = (ih - sy - 4.0).max(16.0);
            let pts = cluster_kind_history_deque(item.kind, history);
            draw_sparkline(&mut ipm, 4.0, sy, (iw - 8.0).max(16.0), sh, pts, accent, track_rgba);
        }
        WidgetVisual::Value => {
            if matches!(item.kind, ClusterItemKind::Clock | ClusterItemKind::Date | ClusterItemKind::CustomText) {
                let base_max = if item.kind == ClusterItemKind::Clock {
                    (ih * 0.78).min(58.0 * sc).max(16.0)
                } else {
                    (ih * 0.65).min(22.0 * sc).max(11.0)
                };
                let min_sz = (10.0 * sc).clamp(9.0, 14.0);
                let txt_col = item.color.unwrap_or(val_col);
                let has_override = item.label_override.as_ref().is_some_and(|s| !s.trim().is_empty())
                    || item.icon_override.is_some();
                if has_override {
                    let lbl_sz = (12.0 * sc).clamp(10.0, 20.0);
                    draw_metric_label_centered(&mut ipm, font_bold, icon, label_text, mode, iw * 0.5, 2.0, lbl_sz, accent, lbl_col);
                    let vsz = fit_font_size(font_bold, &val_str, (base_max * 0.72).max(13.0), min_sz, iw - 8.0);
                    draw_text_center(&mut ipm, font_bold, &val_str, iw * 0.5, lbl_sz + 6.0, vsz, txt_col);
                } else {
                    let font_use = if item.kind == ClusterItemKind::Date { font_reg } else { font_bold };
                    let vsz = fit_font_size(font_use, &val_str, base_max, min_sz, iw - 8.0).round();
                    let vy = ((ih - vsz) * 0.5).max(1.0);
                    draw_text_center(&mut ipm, font_use, &val_str, iw * 0.5, vy, vsz, txt_col);
                }
            } else {
                let lbl_sz = (ih * 0.27).clamp(10.0, 15.0 * sc.min(1.5));
                let val_max = (ih * 0.46).clamp(12.0, 34.0 * sc.min(1.6));
                let val_min = 10.0;

                match item.label_pos {
                    LabelPos::Top => {
                        draw_metric_label_centered(&mut ipm, font_bold, icon, label_text, mode, iw * 0.5, 2.0, lbl_sz, accent, lbl_col);
                        let vsz = fit_font_size(font_bold, &val_str, val_max, val_min, iw - 8.0).round();
                        let vy = (lbl_sz + 5.0).min((ih - vsz - 1.0).max(2.0));
                        draw_text_center(&mut ipm, font_bold, &val_str, iw * 0.5, vy, vsz, val_col);
                    }
                    LabelPos::Bottom => {
                        let vsz = fit_font_size(font_bold, &val_str, val_max, val_min, iw - 8.0);
                        draw_text_center(&mut ipm, font_bold, &val_str, iw * 0.5, 2.0, vsz, val_col);
                        draw_metric_label_centered(&mut ipm, font_bold, icon, label_text, mode, iw * 0.5, (vsz + 4.0).min((ih - lbl_sz - 1.0).max(2.0)), lbl_sz, accent, lbl_col);
                    }
                    LabelPos::Left => {
                        let ly = ((ih - lbl_sz) * 0.5).max(2.0);
                        let adv = draw_metric_label(&mut ipm, font_bold, icon, label_text, mode, 4.0, ly, lbl_sz, accent, lbl_col);
                        let avail_w = (iw - adv - 8.0).max(20.0);
                        let vsz = fit_font_size(font_bold, &val_str, val_max * 0.9, val_min, avail_w).round();
                        let vy = ((ih - vsz) * 0.5).max(2.0);
                        draw_text_right(&mut ipm, font_bold, &val_str, iw - 4.0, vy, vsz, val_col);
                    }
                    LabelPos::Right => {
                        let icon_sz = (lbl_sz + 3.0).clamp(12.0, 20.0);
                        let lbl_w = match mode {
                            LabelMode::IconOnly => icon_sz + 5.0,
                            LabelMode::IconAndText => icon_sz + 5.0 + measure_text(font_bold, label_text, lbl_sz) + 5.0,
                            LabelMode::TextOnly => measure_text(font_bold, label_text, lbl_sz) + 5.0,
                        };
                        let avail_w = (iw - lbl_w - 8.0).max(20.0);
                        let vsz = fit_font_size(font_bold, &val_str, val_max * 0.9, val_min, avail_w);
                        let vy = ((ih - vsz) * 0.5).max(2.0);
                        let vw = draw_text_crisp(&mut ipm, font_bold, &val_str, 4.0, vy, vsz, val_col);
                        let ly = ((ih - lbl_sz) * 0.5).max(2.0);
                        draw_metric_label(&mut ipm, font_bold, icon, label_text, mode, 4.0 + vw + 6.0, ly, lbl_sz, accent, lbl_col);
                    }
                }
            }
        }
    }

    let cx = rx + iw * 0.5;
    let cy = ry + ih * 0.5;
    let transform = if item.rotation.abs() > 0.05 {
        Transform::from_translate(rx, ry).post_rotate_at(item.rotation, cx, cy)
    } else {
        Transform::from_translate(rx.round(), ry.round())
    };
    let mut paint = tiny_skia::PixmapPaint::default();
    // Nearest keeps glyph edges sharp when the item is axis-aligned.
    paint.quality = if item.rotation.abs() > 0.05 {
        tiny_skia::FilterQuality::Bilinear
    } else {
        tiny_skia::FilterQuality::Nearest
    };
    cluster_pm.draw_pixmap(0, 0, ipm.as_ref(), &paint, transform, None);
}

pub fn render_clusters(
    pixmap: &mut Pixmap,
    screen: &Screen,
    sensors: &Snapshot,
    fahrenheit: bool,
    font_regular: &Font,
    font_bold: &Font,
    history: &MetricHistory,
) {
    let now = Local::now();
    for cluster in &screen.clusters {
        render_one_cluster(pixmap, cluster, screen, sensors, fahrenheit, &now, font_regular, font_bold, history);
    }
}

fn render_one_cluster(
    pixmap: &mut Pixmap,
    cluster: &Cluster,
    screen: &Screen,
    sensors: &Snapshot,
    fahrenheit: bool,
    now: &DateTime<Local>,
    font_regular: &Font,
    font_bold: &Font,
    history: &MetricHistory,
) {
    let cw = (cluster.w.ceil() as u32).clamp(32, 480);
    let ch = (cluster.h.ceil() as u32).clamp(24, 480);
    let Some(mut cpm) = Pixmap::new(cw, ch) else { return; };

    let bg = cluster.bg_color;
    let a = (cluster.bg_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
    let bcol = cluster.border_color.unwrap_or([255, 255, 255]);
    let ba: u8 = if cluster.border_color.is_some() { 115 } else { 72 };

    match cluster.shape {
        FrameShape::None => {}
        FrameShape::Rounded => {
            let r = cluster.corner_radius.clamp(0.0, (cluster.w.min(cluster.h) * 0.5).min(48.0));
            if cluster.show_bg {
                fill_rrect_rgba(&mut cpm, 0.5, 0.5, cluster.w - 1.0, cluster.h - 1.0, r, [bg[0], bg[1], bg[2], a]);
            }
            if cluster.show_border {
                if let Some(path) = rounded_rect_path(1.0, 1.0, cluster.w - 2.0, cluster.h - 2.0, r) {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(bcol[0], bcol[1], bcol[2], ba);
                    paint.anti_alias = true;
                    let stroke = Stroke { width: 1.5, ..Stroke::default() };
                    cpm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
        FrameShape::Tech => {
            let cut = (cluster.w.min(cluster.h) * 0.16).clamp(8.0, 18.0);
            if let Some(path) = chamfer_rect_path(0.5, 0.5, cluster.w - 1.0, cluster.h - 1.0, cut) {
                if cluster.show_bg {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(bg[0], bg[1], bg[2], a);
                    paint.anti_alias = true;
                    cpm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                }
                if cluster.show_border {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(bcol[0], bcol[1], bcol[2], ba.max(110));
                    paint.anti_alias = true;
                    let stroke = Stroke { width: 1.5, ..Stroke::default() };
                    cpm.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                }
            }
        }
        FrameShape::Circle => {
            let r = (cluster.w.min(cluster.h) * 0.5 - 1.0).max(12.0);
            let cx = cluster.w * 0.5;
            let cy = cluster.h * 0.5;
            let fill_rgba = if cluster.show_bg { [bg[0], bg[1], bg[2], a] } else { [0, 0, 0, 0] };
            let border_rgba = if cluster.show_border { [bcol[0], bcol[1], bcol[2], ba] } else { [0, 0, 0, 0] };
            draw_circle_card(&mut cpm, cx, cy, r, fill_rgba, border_rgba);
        }
    }

    let is_light = if cluster.shape != FrameShape::None && cluster.show_bg && cluster.bg_opacity >= 0.35 {
        let lum = 0.299 * (bg[0] as f32) + 0.587 * (bg[1] as f32) + 0.114 * (bg[2] as f32);
        lum > 170.0
    } else {
        ThemeTokens::for_style(screen.widget_style).is_light
    };

    let rects = cluster.item_rects();
    // Draw background graphic visuals (Rings / Radar) first so overlays like Clock sit cleanly on top
    for pass in 0..2 {
        for &(id, rx, ry, rw, rh) in &rects {
            if let Some(item) = cluster.items.iter().find(|x| x.id == id) {
                let is_bg_visual = matches!(item.visual, WidgetVisual::Rings | WidgetVisual::Radar);
                if (pass == 0 && is_bg_visual) || (pass == 1 && !is_bg_visual) {
                    render_single_cluster_item(
                        &mut cpm, item, rx, ry, rw, rh, is_light,
                        screen, sensors, fahrenheit, now, font_regular, font_bold, history,
                    );
                }
            }
        }
    }

    let cx = cluster.x + cluster.w * 0.5;
    let cy = cluster.y + cluster.h * 0.5;
    let transform = if cluster.rotation.abs() > 0.05 {
        Transform::from_translate(cluster.x, cluster.y).post_rotate_at(cluster.rotation, cx, cy)
    } else {
        Transform::from_translate(cluster.x.round(), cluster.y.round())
    };
    let mut paint = tiny_skia::PixmapPaint::default();
    paint.quality = if cluster.rotation.abs() > 0.05 {
        tiny_skia::FilterQuality::Bilinear
    } else {
        tiny_skia::FilterQuality::Nearest
    };
    pixmap.draw_pixmap(0, 0, cpm.as_ref(), &paint, transform, None);
}
