use crate::config::{ClockStyle, DateFormat, Metric, SIZE, Screen, ScreenKind, background_path};
use crate::sensors::Snapshot;
use chrono::{Datelike, Local, Timelike};
use fontdue::{Font, FontSettings};
use image::AnimationDecoder;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::time::{Duration, Instant};
use tiny_skia::{Color, FillRule, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

const W: u32 = SIZE as u32;
const GIF_MEMORY_LIMIT: usize = 48 * 1024 * 1024;

pub struct Fonts {
    regular: Font,
    bold: Font,
}

impl Fonts {
    pub fn load() -> Self {
        let load = |paths: &[&str]| -> Font {
            for path in paths {
                if let Ok(bytes) = std::fs::read(path) {
                    if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                        return font;
                    }
                }
            }
            #[cfg(windows)]
            {
                Font::from_bytes(
                    include_bytes!("C:/Windows/Fonts/segoeui.ttf").as_slice(),
                    FontSettings::default(),
                )
                .expect("font")
            }
            #[cfg(not(windows))]
            {
                panic!("No system font found on non-Windows host")
            }
        };
        Self {
            regular: load(&[
                r"C:\Windows\Fonts\segoeui.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/sand-box/custom/Selawik/selawk.ttf",
                "/usr/share/fonts/noto/NotoSans-Regular.ttf",
                "/usr/share/fonts/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
            ]),
            bold: load(&[
                r"C:\Windows\Fonts\segoeuib.ttf",
                r"C:\Windows\Fonts\segoeui.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/truetype/sand-box/custom/Selawik/selawkb.ttf",
                "/usr/share/fonts/noto/NotoSans-Bold.ttf",
                "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
            ]),
        }
    }
}

struct GifFrame {
    pixmap: Pixmap,
    delay: Duration,
}

enum Background {
    Static {
        pixmap: Pixmap,
        blurred: Pixmap,
    },
    Animated {
        frames: Vec<GifFrame>,
        total: Duration,
    },
}

struct CachedBackground {
    modified: Option<std::time::SystemTime>,
    background: Option<Background>,
    error: Option<String>,
}

pub struct Renderer {
    fonts: Fonts,
    custom_fonts: HashMap<String, Font>,
    backgrounds: HashMap<String, CachedBackground>,
    pub background_errors: HashMap<u64, String>,
    pub history: crate::widgets::MetricHistory,
}

pub fn available_fonts() -> Vec<(String, String)> {
    let mut fonts = Vec::new();
    if let Ok(entries) = std::fs::read_dir(r"C:\Windows\Fonts") {
        for entry in entries.flatten() {
            let path = entry.path();
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if extension != "ttf" && extension != "otf" {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            fonts.push((name, path.to_string_lossy().into_owned()));
        }
    }
    fonts.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    fonts
}

#[derive(Clone, Debug)]
pub struct HitBox {
    pub target: DragTarget,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragTarget {
    Clock,
    Date,
    Element(usize),
    WidgetCard(usize),
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            fonts: Fonts::load(),
            custom_fonts: HashMap::new(),
            backgrounds: HashMap::new(),
            background_errors: HashMap::new(),
            history: crate::widgets::MetricHistory::new(),
        }
    }

    fn background(
        &mut self,
        name: &str,
        elapsed: Duration,
    ) -> (Option<Pixmap>, Option<Pixmap>, Option<String>) {
        let path = background_path(name);
        let modified = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok());
        let reload = match self.backgrounds.get(name) {
            Some(cached) => cached.modified != modified,
            None => true,
        };
        if reload {
            // Keep only the active screen's background/blur buffer in RAM (20-screen Mix mode safe)
            self.backgrounds.retain(|k, _| k == name);
            let loaded = load_background(&path);
            let (background, error) = match loaded {
                Ok(bg) => (Some(bg), None),
                Err(err) => (None, Some(err)),
            };
            self.backgrounds.insert(
                name.to_string(),
                CachedBackground {
                    modified,
                    background,
                    error,
                },
            );
        }
        let cached = self.backgrounds.get(name).unwrap();
        let (pixmap, blurred) = match &cached.background {
            Some(Background::Static { pixmap, blurred }) => {
                (Some(pixmap.clone()), Some(blurred.clone()))
            }
            Some(Background::Animated { frames, total }) => {
                if frames.is_empty() {
                    (None, None)
                } else {
                    let mut t = if total.is_zero() {
                        Duration::ZERO
                    } else {
                        Duration::from_nanos((elapsed.as_nanos() % total.as_nanos().max(1)) as u64)
                    };
                    let mut chosen = &frames[0].pixmap;
                    for frame in frames {
                        chosen = &frame.pixmap;
                        if t < frame.delay {
                            break;
                        }
                        t = t.saturating_sub(frame.delay);
                    }
                    (Some(chosen.clone()), None)
                }
            }
            None => (None, None),
        };
        (pixmap, blurred, cached.error.clone())
    }

    fn load_custom_font(&mut self, path: &str) {
        if path.is_empty() || self.custom_fonts.contains_key(path) {
            return;
        }
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                self.custom_fonts.insert(path.to_string(), font);
            }
        }
    }

    fn font_for<'a>(&'a self, path: &str, fallback: &'a Font) -> &'a Font {
        if path.is_empty() {
            fallback
        } else {
            self.custom_fonts.get(path).unwrap_or(fallback)
        }
    }

    pub fn background_is_animated(&self, screen: &Screen) -> bool {
        screen.background.as_ref().is_some_and(|name| {
            matches!(
                self.backgrounds.get(name).and_then(|c| c.background.as_ref()),
                Some(Background::Animated { .. })
            )
        })
    }

    pub fn render(
        &mut self,
        screen: &Screen,
        sensors: &Snapshot,
        fahrenheit: bool,
        started: Instant,
    ) -> (Pixmap, Vec<HitBox>) {
        self.history.record(sensors);
        let mut pixmap = default_background(screen.kind);
        if screen.background.is_none() && screen.widget_style.is_widget() {
            crate::widgets::draw_default_theme_background(&mut pixmap, screen.widget_style, sensors.get(Metric::CpuUsage).map(|v| v as f32));
        }
        let mut static_blurred: Option<Pixmap> = None;
        self.background_errors.remove(&screen.id);
        if let Some(name) = &screen.background {
            let (bg, blurred, error) = self.background(name, started.elapsed());
            if let Some(bg) = bg {
                pixmap = bg;
            }
            static_blurred = blurred;
            if let Some(error) = error {
                self.background_errors.insert(screen.id, error);
            }
        }

        self.load_custom_font(&screen.clock_font);
        self.load_custom_font(&screen.date_font);
        for element in &screen.elements {
            self.load_custom_font(&element.font);
        }

        let mut hits = Vec::new();
        if !screen.clusters.is_empty() {
            let reg = self.font_for(&screen.date_font, &self.fonts.regular);
            let bold = self.font_for(&screen.clock_font, &self.fonts.bold);
            crate::widgets::render_clusters(
                &mut pixmap,
                screen,
                sensors,
                fahrenheit,
                reg,
                bold,
                &self.history,
            );
            return (pixmap, hits);
        }
        let show_elements = screen.kind == ScreenKind::Stats
            || (screen.kind == ScreenKind::Clock && screen.clock_style == ClockStyle::WithStats);
        if show_elements && screen.widget_style.is_widget() {
            let reg = self.font_for(&screen.date_font, &self.fonts.regular);
            let bold = self.font_for(&screen.clock_font, &self.fonts.bold);
            crate::widgets::render_widget_screen(
                &mut pixmap,
                screen,
                sensors,
                fahrenheit,
                reg,
                bold,
                static_blurred.as_ref(),
                &self.history,
                &mut hits,
            );
            return (pixmap, hits);
        }

        if screen.kind == ScreenKind::Clock || screen.show_clock {
            self.draw_clock(&mut pixmap, screen, &mut hits);
        }
        if show_elements {
            for (index, element) in screen.elements.iter().enumerate() {
                if !element.visible || element.name_hides_element() {
                    continue;
                }
                let (value, unit) = format_metric(element.metric, sensors.get(element.metric), fahrenheit);
                let mut y = element.y as f32;
                let mut top = y;
                let mut width: f32 = 0.0;
                if element.show_label {
                    let label_size = (element.size * 0.42).clamp(12.0, 32.0);
                    let label_font = self.font_for(&element.font, &self.fonts.regular);
                    let w = draw_text(
                        &mut pixmap,
                        label_font,
                        element.display_label(),
                        element.x as f32,
                        y,
                        label_size,
                        element.label_color.unwrap_or([190, 200, 215]),
                    );
                    width = width.max(w);
                    y += label_size * 1.15;
                }
                let hide_dup_fps = element.metric == Metric::Fps
                    && element.show_label
                    && element.display_label().eq_ignore_ascii_case("FPS");
                let text = if element.show_unit && !hide_dup_fps {
                    format!("{value}{unit}")
                } else {
                    value
                };
                let value_font = self.font_for(&element.font, &self.fonts.bold);
                let w = draw_text(
                    &mut pixmap,
                    value_font,
                    &text,
                    element.x as f32,
                    y,
                    element.size,
                    element.color,
                );
                width = width.max(w);
                let bottom = y + element.size * 1.2;
                if top > bottom {
                    top = bottom;
                }
                hits.push(HitBox {
                    target: DragTarget::Element(index),
                    x: element.x as f32,
                    y: top,
                    w: width.max(20.0),
                    h: (bottom - top).max(20.0),
                });
            }
        }
        (pixmap, hits)
    }

    fn draw_clock(&self, pixmap: &mut Pixmap, screen: &Screen, hits: &mut Vec<HitBox>) {
        let now = Local::now();
        if screen.clock_style == ClockStyle::Analog {
            draw_analog(pixmap, screen, &now);
            hits.push(HitBox {
                target: DragTarget::Clock,
                x: (screen.clock_x - 10) as f32,
                y: (screen.clock_y - 10) as f32,
                w: screen.clock_size * 2.6 + 20.0,
                h: screen.clock_size * 2.6 + 20.0,
            });
        } else {
            let text = match screen.clock_style {
                ClockStyle::Digital12 => {
                    let hour = match now.hour() % 12 {
                        0 => 12,
                        h => h,
                    };
                    let suffix = if now.hour() < 12 { "AM" } else { "PM" };
                    if screen.show_seconds {
                        format!("{hour:02}:{:02}:{:02} {suffix}", now.minute(), now.second())
                    } else {
                        format!("{hour:02}:{:02} {suffix}", now.minute())
                    }
                }
                _ => {
                    if screen.show_seconds {
                        format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())
                    } else {
                        format!("{:02}:{:02}", now.hour(), now.minute())
                    }
                }
            };
            let clock_font = self.font_for(&screen.clock_font, &self.fonts.bold);
            let width = draw_text(
                pixmap,
                clock_font,
                &text,
                screen.clock_x as f32,
                screen.clock_y as f32,
                screen.clock_size,
                screen.clock_color,
            );
            hits.push(HitBox {
                target: DragTarget::Clock,
                x: screen.clock_x as f32,
                y: screen.clock_y as f32,
                w: width.max(20.0),
                h: screen.clock_size * 1.2,
            });
        }

        if screen.date_format != DateFormat::None {
            let weekdays = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
            let weekday = weekdays[now.weekday().num_days_from_monday() as usize];
            let text = match screen.date_format {
                DateFormat::DayMonthYear => {
                    format!("{:02}/{:02}/{}", now.day(), now.month(), now.year())
                }
                DateFormat::YearMonthDay => {
                    format!("{}-{:02}-{:02}", now.year(), now.month(), now.day())
                }
                DateFormat::Weekday => format!(
                    "{weekday}, {:02}/{:02}/{}",
                    now.day(),
                    now.month(),
                    now.year()
                ),
                DateFormat::None => String::new(),
            };
            let date_y = if screen.clock_style == ClockStyle::Analog
                && screen.date_x == 112
                && screen.date_y == 285
            {
                (screen.clock_y as f32 + screen.clock_size * 2.6 + 18.0).min(440.0)
            } else {
                screen.date_y as f32
            };
            let date_font = self.font_for(&screen.date_font, &self.fonts.regular);
            let width = draw_text(
                pixmap,
                date_font,
                &text,
                screen.date_x as f32,
                date_y,
                screen.date_size,
                screen.date_color.unwrap_or([215, 222, 235]),
            );
            hits.push(HitBox {
                target: DragTarget::Date,
                x: screen.date_x as f32,
                y: date_y,
                w: width.max(20.0),
                h: screen.date_size * 1.2,
            });
        }
    }
}

fn default_background(kind: ScreenKind) -> Pixmap {
    let mut pixmap = Pixmap::new(W, W).unwrap();
    let pixels = pixmap.pixels_mut();
    for y in 0..W {
        for x in 0..W {
            let t = (x + y) as f32 / (2.0 * W as f32);
            let (r, g, b) = if kind == ScreenKind::Clock {
                (
                    (12.0 + 18.0 * t) as u8,
                    (18.0 + 24.0 * t) as u8,
                    (38.0 + 42.0 * t) as u8,
                )
            } else {
                (
                    (10.0 + 12.0 * t) as u8,
                    (24.0 + 30.0 * t) as u8,
                    (32.0 + 28.0 * t) as u8,
                )
            };
            pixels[(y * W + x) as usize] =
                tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255).unwrap();
        }
    }
    pixmap
}

fn fit_cover(img: image::RgbaImage) -> Pixmap {
    let resized = image::imageops::resize(&img, W, W, image::imageops::FilterType::Triangle);
    let mut pixmap = Pixmap::new(W, W).unwrap();
    let source = image::DynamicImage::ImageRgba8(img);
    let (sw, sh) = (source.width(), source.height());
    let scale = (W as f32 / sw.max(1) as f32).max(W as f32 / sh.max(1) as f32);
    let nw = ((sw as f32 * scale).round() as u32).max(1);
    let nh = ((sh as f32 * scale).round() as u32).max(1);
    let scaled = image::imageops::resize(source.as_rgba8().unwrap(), nw, nh, image::imageops::FilterType::Triangle);
    let ox = (nw.saturating_sub(W)) / 2;
    let oy = (nh.saturating_sub(H_OR(nh))) / 2;
    let _ = (resized, oy);
    for y in 0..W {
        for x in 0..W {
            let sx = (x + ox).min(nw - 1);
            let sy = (y + (nh.saturating_sub(W)) / 2).min(nh - 1);
            let p = scaled.get_pixel(sx, sy).0;
            let a = p[3] as u32;
            let r = (p[0] as u32 * a / 255) as u8;
            let g = (p[1] as u32 * a / 255) as u8;
            let b = (p[2] as u32 * a / 255) as u8;
            // Composite transparent pixels over black.
            pixmap.pixels_mut()[(y * W + x) as usize] =
                tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255).unwrap();
        }
    }
    pixmap
}

#[allow(non_snake_case)]
fn H_OR(v: u32) -> u32 {
    v
}

fn load_background(path: &Path) -> Result<Background, String> {
    if !path.exists() {
        return Err(format!(
            "Background image {} not found. Using default backdrop.",
            path.display()
        ));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "gif" {
        let file = File::open(path).map_err(|e| format!("{}: {e}", "Unable to read background image"))?;
        let decoder = image::codecs::gif::GifDecoder::new(BufReader::new(file))
            .map_err(|e| format!("{}: {e}. {}", "Corrupted GIF image", "Using default backdrop."))?;
        let mut frames = Vec::new();
        let mut bytes = 0usize;
        for frame in decoder.into_frames() {
            let frame = frame.map_err(|e| format!("{}: {e}. {}", "Corrupted GIF image", "Using default backdrop."))?;
            let (numerator, denominator) = frame.delay().numer_denom_ms();
            let ms = if denominator == 0 {
                100
            } else {
                (numerator / denominator).max(20)
            };
            let pixmap = fit_cover(frame.into_buffer());
            bytes += (W * W * 4) as usize;
            frames.push(GifFrame {
                pixmap,
                delay: Duration::from_millis(ms as u64),
            });
            if bytes >= GIF_MEMORY_LIMIT {
                break;
            }
        }
        if frames.is_empty() {
            return Err("GIF image contains no frames. Using default backdrop.".into());
        }
        let total = frames.iter().map(|f| f.delay).sum();
        return Ok(Background::Animated { frames, total });
    }
    let image = image::open(path)
        .map_err(|e| format!("{}: {e}. {}", "Unable to read background image", "Using default backdrop."))?;
    let pixmap = fit_cover(image.to_rgba8());
    let blurred = crate::widgets::make_blurred_background(&pixmap);
    Ok(Background::Static { pixmap, blurred })
}

pub fn format_metric(metric: Metric, value: Option<f64>, fahrenheit: bool) -> (String, String) {
    let (val, unit) = crate::widgets::format_metric_parts(metric, value, fahrenheit);
    let spaced = match unit.as_str() {
        "%" | "°C" | "°F" => unit,
        "" => String::new(),
        other => format!(" {other}"),
    };
    (val, spaced)
}

fn draw_text(
    pixmap: &mut Pixmap,
    font: &Font,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: [u8; 3],
) -> f32 {
    let mut cursor = x;
    let ascent = font
        .horizontal_line_metrics(size)
        .map(|m| m.ascent)
        .unwrap_or(size * 0.8);
    let baseline = y + ascent;
    for ch in text.chars() {
        let (metrics, bitmap) = font.rasterize(ch, size);
        let gx = cursor + metrics.xmin as f32;
        let gy = baseline - metrics.height as f32 - metrics.ymin as f32;
        blit_glyph(pixmap, &bitmap, metrics.width, metrics.height, gx, gy, color, true);
        blit_glyph(pixmap, &bitmap, metrics.width, metrics.height, gx, gy, color, false);
        cursor += metrics.advance_width;
    }
    cursor - x
}

fn blit_glyph(
    pixmap: &mut Pixmap,
    bitmap: &[u8],
    width: usize,
    height: usize,
    gx: f32,
    gy: f32,
    color: [u8; 3],
    shadow: bool,
) {
    let (ox, oy, color, strength) = if shadow {
        (2.0, 2.0, [0u8, 0, 0], 0.65)
    } else {
        (0.0, 0.0, color, 1.0)
    };
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let pixels = pixmap.pixels_mut();
    for row in 0..height {
        for col in 0..width {
            let coverage = bitmap[row * width + col] as f32 / 255.0 * strength;
            if coverage <= 0.01 {
                continue;
            }
            let px = (gx + ox).round() as i32 + col as i32;
            let py = (gy + oy).round() as i32 + row as i32;
            if px < 0 || py < 0 || px >= pw || py >= ph {
                continue;
            }
            let idx = (py * pw + px) as usize;
            let dst = pixels[idx];
            let src_a = coverage.clamp(0.0, 1.0);
            let out_a = src_a + (dst.alpha() as f32 / 255.0) * (1.0 - src_a);
            let out_r = color[0] as f32 * src_a + dst.red() as f32 * (1.0 - src_a);
            let out_g = color[1] as f32 * src_a + dst.green() as f32 * (1.0 - src_a);
            let out_b = color[2] as f32 * src_a + dst.blue() as f32 * (1.0 - src_a);
            let a = (out_a * 255.0).round().clamp(1.0, 255.0) as u8;
            pixels[idx] = tiny_skia::PremultipliedColorU8::from_rgba(
                out_r.round().clamp(0.0, a as f32) as u8,
                out_g.round().clamp(0.0, a as f32) as u8,
                out_b.round().clamp(0.0, a as f32) as u8,
                a,
            )
            .unwrap();
        }
    }
}

fn draw_analog(pixmap: &mut Pixmap, screen: &Screen, now: &chrono::DateTime<Local>) {
    let radius = screen.clock_size * 1.3;
    let cx = screen.clock_x as f32 + radius;
    let cy = screen.clock_y as f32 + radius;

    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(255, 255, 255, 35));
    paint.anti_alias = true;
    if let Some(circle) = PathBuilder::from_circle(cx, cy, radius) {
        pixmap.fill_path(&circle, &paint, FillRule::Winding, Transform::identity(), None);
    }
    let mut ring = Paint::default();
    ring.set_color(Color::from_rgba8(screen.clock_color[0], screen.clock_color[1], screen.clock_color[2], 220));
    ring.anti_alias = true;
    let stroke = Stroke {
        width: 4.0,
        ..Default::default()
    };
    if let Some(circle) = PathBuilder::from_circle(cx, cy, radius) {
        pixmap.stroke_path(&circle, &ring, &stroke, Transform::identity(), None);
    }

    for tick in 0..60 {
        let angle = tick as f32 * std::f32::consts::TAU / 60.0 - std::f32::consts::FRAC_PI_2;
        let inner = if tick % 5 == 0 { radius * 0.84 } else { radius * 0.91 };
        let mut pb = PathBuilder::new();
        pb.move_to(cx + angle.cos() * inner, cy + angle.sin() * inner);
        pb.line_to(cx + angle.cos() * radius * 0.96, cy + angle.sin() * radius * 0.96);
        if let Some(path) = pb.finish() {
            let s = Stroke {
                width: if tick % 5 == 0 { 4.0 } else { 1.5 },
                line_cap: LineCap::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &ring, &s, Transform::identity(), None);
        }
    }

    let seconds = now.second() as f32 + now.nanosecond() as f32 / 1_000_000_000.0;
    let minutes = now.minute() as f32 + seconds / 60.0;
    let hours = (now.hour() % 12) as f32 + minutes / 60.0;
    let hands = [
        (hours * 30.0, radius * 0.52, 8.0, screen.clock_color),
        (minutes * 6.0, radius * 0.76, 5.0, screen.clock_color),
        (seconds * 6.0, radius * 0.84, 2.0, [255, 90, 90]),
    ];
    if screen.show_seconds || true {
        for (index, (degrees, length, width, color)) in hands.iter().enumerate() {
            if index == 2 && !screen.show_seconds {
                continue;
            }
            let angle = degrees.to_radians() - std::f32::consts::FRAC_PI_2;
            let mut pb = PathBuilder::new();
            pb.move_to(cx - angle.cos() * radius * 0.12, cy - angle.sin() * radius * 0.12);
            pb.line_to(cx + angle.cos() * length, cy + angle.sin() * length);
            if let Some(path) = pb.finish() {
                let mut p = Paint::default();
                p.set_color(Color::from_rgba8(color[0], color[1], color[2], 255));
                p.anti_alias = true;
                let s = Stroke {
                    width: *width,
                    line_cap: LineCap::Round,
                    ..Default::default()
                };
                pixmap.stroke_path(&path, &p, &s, Transform::identity(), None);
            }
        }
    }
    let mut center = Paint::default();
    center.set_color(Color::from_rgba8(255, 255, 255, 255));
    if let Some(circle) = PathBuilder::from_circle(cx, cy, 6.0) {
        pixmap.fill_path(&circle, &center, FillRule::Winding, Transform::identity(), None);
    }
}

/// Safe JPEG payload ceiling for a single WinUSB bulk transfer to the LCD-395.
pub const JPEG_MAX_BYTES: usize = 45 * 1024;

fn encode_jpeg_at(rgb: &[u8], quality: u8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut out, quality);
    // 4:4:4 keeps colored glyph edges from bleeding into the backdrop.
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1);
    encoder
        .encode(rgb, W as u16, W as u16, jpeg_encoder::ColorType::Rgb)
        .map_err(|e| format!("{}: {e}", "JPEG encoding failed"))?;
    Ok(out)
}

/// Encode a sharp 4:4:4 JPEG. Start high and step down only if the LCD 45 KB cap is exceeded.
pub fn encode_jpeg(pixmap: &Pixmap) -> Result<Vec<u8>, String> {
    let mut rgb = Vec::with_capacity((W * W * 3) as usize);
    for pixel in pixmap.pixels() {
        // Pixmap channels are premultiplied; LCD frames are opaque, but un-premultiply
        // so partially covered edge pixels keep their true color.
        let a = pixel.alpha();
        if a == 0 {
            rgb.extend_from_slice(&[0, 0, 0]);
        } else if a == 255 {
            rgb.extend_from_slice(&[pixel.red(), pixel.green(), pixel.blue()]);
        } else {
            let un = |c: u8| ((c as u16 * 255) / a as u16).min(255) as u8;
            rgb.extend_from_slice(&[un(pixel.red()), un(pixel.green()), un(pixel.blue())]);
        }
    }
    let mut out = encode_jpeg_at(&rgb, 92)?;
    if out.len() > JPEG_MAX_BYTES {
        for quality in [88u8, 84, 80, 74, 68, 60, 52, 44, 36] {
            out = encode_jpeg_at(&rgb, quality)?;
            if out.len() <= JPEG_MAX_BYTES {
                break;
            }
        }
    }
    Ok(out)
}

pub fn rotate_pixmap(pixmap: &Pixmap, angle: u16) -> Pixmap {
    if angle == 0 {
        return pixmap.clone();
    }
    let mut out = Pixmap::new(W, W).unwrap();
    for y in 0..W {
        for x in 0..W {
            let (sx, sy) = match angle {
                90 => (y, W - 1 - x),
                180 => (W - 1 - x, W - 1 - y),
                270 => (W - 1 - y, x),
                _ => (x, y),
            };
            out.pixels_mut()[(y * W + x) as usize] = pixmap.pixels()[(sy * W + sx) as usize];
        }
    }
    out
}

pub fn save_png(pixmap: &Pixmap, path: &Path) -> Result<(), String> {
    let mut rgba = Vec::with_capacity((W * W * 4) as usize);
    for p in pixmap.pixels() {
        rgba.extend_from_slice(&[p.red(), p.green(), p.blue(), 255]);
    }
    image::save_buffer(path, &rgba, W, W, image::ColorType::Rgba8).map_err(|e| e.to_string())
}
