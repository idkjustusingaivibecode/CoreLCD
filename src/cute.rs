//! Offline pure tiny-skia vector scenes and characters for the 8 Cute LCD styles.
//! Drawn strictly with circles, ellipses, rounded rects, and curves (no external images).

use crate::config::WidgetStyle;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, PathBuilder, Pixmap,
    Point, RadialGradient, SpreadMode, Stroke, Transform,
};

fn rgba_paint(r: u8, g: u8, b: u8, a: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(r, g, b, a);
    p.anti_alias = true;
    p
}

fn fill_solid(pm: &mut Pixmap, r: u8, g: u8, b: u8) {
    pm.fill(Color::from_rgba8(r, g, b, 255));
}

fn fill_linear_grad(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    c0: [u8; 3],
    c1: [u8; 3],
) {
    let Some(shader) = LinearGradient::new(
        Point::from_xy(x0, y0),
        Point::from_xy(x1, y1),
        vec![
            GradientStop::new(0.0, Color::from_rgba8(c0[0], c0[1], c0[2], 255)),
            GradientStop::new(1.0, Color::from_rgba8(c1[0], c1[1], c1[2], 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };
    let mut paint = Paint::default();
    paint.shader = shader;
    if let Some(rect) = tiny_skia::Rect::from_xywh(0.0, 0.0, 480.0, 480.0) {
        pm.fill_rect(rect, &paint, Transform::identity(), None);
    }
}

fn fill_radial_grad(
    pm: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    c0: [u8; 3],
    c1: [u8; 3],
) {
    let Some(shader) = RadialGradient::new(
        Point::from_xy(cx, cy),
        Point::from_xy(cx, cy),
        radius,
        vec![
            GradientStop::new(0.0, Color::from_rgba8(c0[0], c0[1], c0[2], 255)),
            GradientStop::new(1.0, Color::from_rgba8(c1[0], c1[1], c1[2], 255)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };
    let mut paint = Paint::default();
    paint.shader = shader;
    if let Some(rect) = tiny_skia::Rect::from_xywh(0.0, 0.0, 480.0, 480.0) {
        pm.fill_rect(rect, &paint, Transform::identity(), None);
    }
}

fn fill_circle(pm: &mut Pixmap, cx: f32, cy: f32, r: f32, c: [u8; 4], tf: Transform) {
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        let paint = rgba_paint(c[0], c[1], c[2], c[3]);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

fn fill_ellipse(pm: &mut Pixmap, cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 4], tf: Transform) {
    if let Some(rect) = tiny_skia::Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0) {
        if let Some(path) = PathBuilder::from_oval(rect) {
            let paint = rgba_paint(c[0], c[1], c[2], c[3]);
            pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
        }
    }
}

fn fill_rrect(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, c: [u8; 4], tf: Transform) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    if r > 0.0 {
        pb.quad_to(x + w, y, x + w, y + r);
    }
    pb.line_to(x + w, y + h - r);
    if r > 0.0 {
        pb.quad_to(x + w, y + h, x + w - r, y + h);
    }
    pb.line_to(x + r, y + h);
    if r > 0.0 {
        pb.quad_to(x, y + h, x, y + h - r);
    }
    pb.line_to(x, y + r);
    if r > 0.0 {
        pb.quad_to(x, y, x + r, y);
    }
    pb.close();
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], c[3]);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

fn fill_triangle(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    c: [u8; 4],
    tf: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    pb.line_to(x2, y2);
    pb.close();
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], c[3]);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

fn stroke_quad(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    cx: f32,
    cy: f32,
    x1: f32,
    y1: f32,
    width: f32,
    c: [u8; 4],
    tf: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.quad_to(cx, cy, x1, y1);
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], c[3]);
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, tf, None);
    }
}

fn stroke_line(
    pm: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    width: f32,
    c: [u8; 4],
    tf: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], c[3]);
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&path, &paint, &stroke, tf, None);
    }
}

fn draw_heart(pm: &mut Pixmap, x: f32, y: f32, s: f32, c: [u8; 3]) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let mut pb = PathBuilder::new();
    pb.move_to(12.0, 21.0);
    pb.cubic_to(5.0, 15.0, 2.0, 11.0, 2.0, 7.5);
    pb.cubic_to(2.0, 4.2, 4.8, 2.0, 7.8, 2.0);
    pb.cubic_to(9.8, 2.0, 11.3, 3.2, 12.0, 5.0);
    pb.cubic_to(12.7, 3.2, 14.2, 2.0, 16.2, 2.0);
    pb.cubic_to(19.2, 2.0, 22.0, 4.2, 22.0, 7.5);
    pb.cubic_to(22.0, 11.0, 19.0, 15.0, 12.0, 21.0);
    pb.close();
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], 255);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

fn draw_star(pm: &mut Pixmap, x: f32, y: f32, s: f32, c: [u8; 3]) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let pts = [
        (12.0, 2.0),
        (14.6, 9.0),
        (22.0, 9.3),
        (16.2, 14.0),
        (18.2, 21.5),
        (12.0, 17.3),
        (5.8, 21.5),
        (7.8, 14.0),
        (2.0, 9.3),
        (9.4, 9.0),
    ];
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0, pts[0].1);
    for &(px, py) in &pts[1..] {
        pb.line_to(px, py);
    }
    pb.close();
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], 255);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

fn draw_leaf(pm: &mut Pixmap, x: f32, y: f32, s: f32, rot_deg: f32, c: [u8; 3]) {
    let tf = Transform::from_translate(x, y)
        .pre_rotate(rot_deg)
        .pre_scale(s, s);
    let mut pb = PathBuilder::new();
    pb.move_to(0.0, 0.0);
    pb.quad_to(20.0, -22.0, 44.0, 0.0);
    pb.quad_to(20.0, 22.0, 0.0, 0.0);
    pb.close();
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(c[0], c[1], c[2], 255);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

// 1. Mochi Cat
fn draw_cat_black(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let dark = [43, 43, 51, 255];
    let pink = [249, 168, 196, 255];
    let pink_blush = [249, 168, 196, 204];
    let eye_y = [253, 230, 138, 255];
    let pupil = [26, 26, 31, 255];
    let white = [255, 255, 255, 255];

    fill_triangle(pm, 20.0, 70.0, 30.0, 18.0, 62.0, 52.0, dark, tf);
    fill_triangle(pm, 160.0, 70.0, 150.0, 18.0, 118.0, 52.0, dark, tf);
    fill_ellipse(pm, 90.0, 105.0, 82.0, 70.0, dark, tf);
    fill_triangle(pm, 33.0, 40.0, 37.0, 26.0, 52.0, 46.0, pink, tf);
    fill_triangle(pm, 147.0, 40.0, 143.0, 26.0, 128.0, 46.0, pink, tf);
    fill_ellipse(pm, 60.0, 100.0, 15.0, 17.0, eye_y, tf);
    fill_ellipse(pm, 120.0, 100.0, 15.0, 17.0, eye_y, tf);
    fill_ellipse(pm, 62.0, 102.0, 6.0, 10.0, pupil, tf);
    fill_ellipse(pm, 122.0, 102.0, 6.0, 10.0, pupil, tf);
    fill_circle(pm, 65.0, 96.0, 3.0, white, tf);
    fill_circle(pm, 125.0, 96.0, 3.0, white, tf);
    fill_ellipse(pm, 45.0, 128.0, 11.0, 6.0, pink_blush, tf);
    fill_ellipse(pm, 135.0, 128.0, 11.0, 6.0, pink_blush, tf);
    stroke_quad(pm, 84.0, 122.0, 90.0, 128.0, 96.0, 122.0, 3.0, pink, tf);
    fill_ellipse(pm, 45.0, 168.0, 22.0, 14.0, dark, tf);
    fill_ellipse(pm, 135.0, 168.0, 22.0, 14.0, dark, tf);
}

// 2. Bunny Milk
fn draw_bunny(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let white = [255, 255, 255, 255];
    let pink = [251, 182, 206, 255];
    let eye = [63, 63, 70, 255];
    let mouth = [232, 121, 166, 255];

    fill_ellipse(pm, 62.0, 45.0, 17.0, 48.0, white, tf);
    fill_ellipse(pm, 118.0, 45.0, 17.0, 48.0, white, tf);
    fill_ellipse(pm, 62.0, 48.0, 8.0, 34.0, pink, tf);
    fill_ellipse(pm, 118.0, 48.0, 8.0, 34.0, pink, tf);
    fill_ellipse(pm, 90.0, 125.0, 70.0, 56.0, white, tf);
    fill_circle(pm, 66.0, 120.0, 7.0, eye, tf);
    fill_circle(pm, 114.0, 120.0, 7.0, eye, tf);
    fill_circle(pm, 68.0, 117.0, 2.2, white, tf);
    fill_circle(pm, 116.0, 117.0, 2.2, white, tf);
    fill_ellipse(pm, 50.0, 138.0, 10.0, 6.0, pink, tf);
    fill_ellipse(pm, 130.0, 138.0, 10.0, 6.0, pink, tf);
    stroke_quad(pm, 84.0, 134.0, 90.0, 140.0, 96.0, 134.0, 3.0, mouth, tf);
}

// 3. Sunny Chicks
fn draw_chick(pm: &mut Pixmap, x: f32, y: f32, s: f32, body: [u8; 3]) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let amber = [245, 158, 11, 255];
    let eye = [63, 63, 70, 255];
    let beak = [251, 146, 60, 255];
    let blush = [253, 164, 175, 255];

    stroke_quad(pm, 50.0, 8.0, 56.0, 0.0, 60.0, 10.0, 3.0, amber, tf);
    stroke_quad(pm, 60.0, 10.0, 66.0, 2.0, 66.0, 14.0, 3.0, amber, tf);
    fill_ellipse(pm, 55.0, 55.0, 46.0, 42.0, [body[0], body[1], body[2], 255], tf);
    fill_circle(pm, 40.0, 48.0, 5.0, eye, tf);
    fill_circle(pm, 70.0, 48.0, 5.0, eye, tf);
    fill_triangle(pm, 49.0, 58.0, 61.0, 58.0, 55.0, 66.0, beak, tf);
    fill_ellipse(pm, 28.0, 62.0, 7.0, 4.5, blush, tf);
    fill_ellipse(pm, 82.0, 62.0, 7.0, 4.5, blush, tf);
    stroke_line(pm, 40.0, 95.0, 40.0, 103.0, 3.5, beak, tf);
    stroke_line(pm, 70.0, 95.0, 70.0, 103.0, 3.5, beak, tf);
}

// 4. Strawberry Milk
fn draw_strawberry(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let mut pb = PathBuilder::new();
    pb.move_to(40.0, 18.0);
    pb.quad_to(72.0, 16.0, 76.0, 46.0);
    pb.quad_to(76.0, 84.0, 40.0, 96.0);
    pb.quad_to(4.0, 84.0, 4.0, 46.0);
    pb.quad_to(8.0, 16.0, 40.0, 18.0);
    pb.close();
    if let Some(path) = pb.finish() {
        let paint = rgba_paint(244, 63, 94, 255);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }

    let mut leaf = PathBuilder::new();
    leaf.move_to(22.0, 16.0);
    leaf.line_to(40.0, 26.0);
    leaf.line_to(58.0, 16.0);
    leaf.line_to(50.0, 8.0);
    leaf.line_to(40.0, 14.0);
    leaf.line_to(30.0, 8.0);
    leaf.close();
    if let Some(path) = leaf.finish() {
        let paint = rgba_paint(34, 197, 94, 255);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }

    let seed = [253, 230, 138, 255];
    let eye = [63, 63, 70, 255];
    let blush = [253, 164, 175, 255];
    fill_circle(pm, 24.0, 44.0, 2.0, seed, tf);
    fill_circle(pm, 56.0, 44.0, 2.0, seed, tf);
    fill_circle(pm, 40.0, 70.0, 2.0, seed, tf);
    fill_circle(pm, 30.0, 56.0, 3.5, eye, tf);
    fill_circle(pm, 50.0, 56.0, 3.5, eye, tf);
    stroke_quad(pm, 36.0, 63.0, 40.0, 67.0, 44.0, 63.0, 2.4, eye, tf);
    fill_ellipse(pm, 22.0, 64.0, 5.0, 3.0, blush, tf);
    fill_ellipse(pm, 58.0, 64.0, 5.0, 3.0, blush, tf);
}

// 5. Sleepy Cloud
fn draw_cloud_face(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let white = [255, 255, 255, 255];
    let slate = [71, 85, 105, 255];
    let blush = [251, 207, 232, 255];

    fill_circle(pm, 70.0, 70.0, 46.0, white, tf);
    fill_circle(pm, 130.0, 52.0, 58.0, white, tf);
    fill_circle(pm, 195.0, 72.0, 44.0, white, tf);
    fill_rrect(pm, 40.0, 70.0, 190.0, 56.0, 28.0, white, tf);
    stroke_quad(pm, 100.0, 88.0, 110.0, 96.0, 120.0, 88.0, 4.0, slate, tf);
    stroke_quad(pm, 150.0, 88.0, 160.0, 96.0, 170.0, 88.0, 4.0, slate, tf);
    fill_ellipse(pm, 92.0, 106.0, 11.0, 6.0, blush, tf);
    fill_ellipse(pm, 178.0, 106.0, 11.0, 6.0, blush, tf);
    stroke_quad(pm, 128.0, 104.0, 135.0, 110.0, 142.0, 104.0, 3.4, slate, tf);
}

// 6. Moon Kitty
fn draw_sleepy_cat_moon(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let moon = [253, 230, 138, 255];
    let sky_cut = [34, 51, 90, 255];
    let kitty = [241, 245, 249, 255];
    let slate = [51, 65, 85, 255];
    let z_col = [199, 210, 254, 255];

    // Crescent moon via outer yellow circle + offset sky-toned cutout
    fill_circle(pm, 92.0, 82.0, 68.0, moon, tf);
    fill_circle(pm, 124.0, 66.0, 56.0, sky_cut, tf);

    // Sleeping white kitty curled on the crescent
    fill_ellipse(pm, 54.0, 128.0, 40.0, 20.0, kitty, tf);
    fill_circle(pm, 30.0, 112.0, 20.0, kitty, tf);
    fill_triangle(pm, 14.0, 98.0, 16.0, 82.0, 28.0, 94.0, kitty, tf);
    fill_triangle(pm, 46.0, 98.0, 44.0, 82.0, 32.0, 94.0, kitty, tf);
    stroke_quad(pm, 21.0, 112.0, 25.0, 116.0, 29.0, 112.0, 2.4, slate, tf);
    stroke_quad(pm, 33.0, 112.0, 37.0, 116.0, 41.0, 112.0, 2.4, slate, tf);
    stroke_quad(pm, 92.0, 132.0, 118.0, 134.0, 112.0, 112.0, 8.0, kitty, tf);

    // Two little vector "z" sleep marks
    for &(zx, zy, zw, zh) in &[(58.0, 74.0, 9.0, 10.0), (72.0, 60.0, 7.0, 8.0)] {
        let mut pb = PathBuilder::new();
        pb.move_to(zx, zy);
        pb.line_to(zx + zw, zy);
        pb.line_to(zx, zy + zh);
        pb.line_to(zx + zw, zy + zh);
        if let Some(path) = pb.finish() {
            let paint = rgba_paint(z_col[0], z_col[1], z_col[2], z_col[3]);
            let stroke = Stroke {
                width: 2.2,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pm.stroke_path(&path, &paint, &stroke, tf, None);
        }
    }
}

// 7. Boba Tea (tea level dynamically rises/falls with CPU %)
fn draw_boba(pm: &mut Pixmap, x: f32, y: f32, s: f32, cpu_pct: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let top = 40.0_f32;
    let bot = 250.0_f32;
    let h = bot - top;
    // Map CPU 0..100% smoothly to 22%..90% tea height so cup is always readable & cute
    let frac = (0.22 + (cpu_pct.clamp(0.0, 100.0) / 100.0) * 0.68).clamp(0.22, 0.90);
    let lvl = bot - h * frac;

    // Pink straw tilted 12 deg around (111, 30)
    let straw_tf = tf.pre_translate(111.0, 30.0).pre_rotate(12.0).pre_translate(-111.0, -30.0);
    fill_rrect(pm, 104.0, -6.0, 14.0, 70.0, 7.0, [244, 114, 182, 255], straw_tf);

    // Translucent cup body
    let mut cup = PathBuilder::new();
    cup.move_to(40.0, 40.0);
    cup.line_to(180.0, 40.0);
    cup.line_to(164.0, 250.0);
    cup.quad_to(110.0, 262.0, 56.0, 250.0);
    cup.close();
    if let Some(path) = cup.finish() {
        let paint = rgba_paint(255, 255, 255, 140);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }

    // Milk tea fill rising/falling with CPU%
    let inset = (lvl - top) / h * 16.0;
    let mut tea = PathBuilder::new();
    tea.move_to(40.0 + inset, lvl);
    tea.line_to(180.0 - inset, lvl);
    tea.line_to(164.0, 250.0);
    tea.quad_to(110.0, 262.0, 56.0, 250.0);
    tea.close();
    if let Some(path) = tea.finish() {
        let paint = rgba_paint(217, 168, 119, 255);
        pm.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }

    // Tapioca pearls
    let pearl = [59, 36, 22, 255];
    for &(px, py) in &[
        (70.0, 232.0),
        (92.0, 236.0),
        (114.0, 230.0),
        (136.0, 236.0),
        (158.0, 232.0),
        (81.0, 214.0),
        (103.0, 218.0),
        (125.0, 214.0),
        (147.0, 218.0),
    ] {
        fill_circle(pm, px, py, 9.0, pearl, tf);
    }

    // Lid
    fill_rrect(pm, 30.0, 30.0, 160.0, 16.0, 8.0, [251, 207, 232, 255], tf);

    // Cute face on cup
    fill_circle(pm, 90.0, 150.0, 5.0, pearl, tf);
    fill_circle(pm, 130.0, 150.0, 5.0, pearl, tf);
    stroke_quad(pm, 103.0, 160.0, 110.0, 166.0, 117.0, 160.0, 3.0, pearl, tf);
    fill_ellipse(pm, 76.0, 162.0, 9.0, 5.0, [249, 168, 196, 255], tf);
    fill_ellipse(pm, 144.0, 162.0, 9.0, 5.0, [249, 168, 196, 255], tf);
}

// 8. Forest Bear
fn draw_bear(pm: &mut Pixmap, x: f32, y: f32, s: f32) {
    let tf = Transform::from_translate(x, y).pre_scale(s, s);
    let fur = [176, 122, 79, 255];
    let snout = [232, 195, 158, 255];
    let dark = [45, 42, 38, 255];
    let white = [255, 255, 255, 255];
    let blush = [244, 166, 166, 217];

    fill_circle(pm, 30.0, 34.0, 24.0, fur, tf);
    fill_circle(pm, 150.0, 34.0, 24.0, fur, tf);
    fill_circle(pm, 30.0, 34.0, 12.0, snout, tf);
    fill_circle(pm, 150.0, 34.0, 12.0, snout, tf);
    fill_ellipse(pm, 90.0, 100.0, 80.0, 72.0, fur, tf);
    fill_ellipse(pm, 90.0, 122.0, 34.0, 26.0, snout, tf);
    fill_circle(pm, 58.0, 92.0, 7.0, dark, tf);
    fill_circle(pm, 122.0, 92.0, 7.0, dark, tf);
    fill_circle(pm, 60.0, 89.0, 2.2, white, tf);
    fill_circle(pm, 124.0, 89.0, 2.2, white, tf);
    fill_ellipse(pm, 90.0, 112.0, 10.0, 7.0, dark, tf);
    stroke_quad(pm, 82.0, 126.0, 90.0, 132.0, 98.0, 126.0, 3.0, dark, tf);
    fill_ellipse(pm, 40.0, 118.0, 11.0, 6.0, blush, tf);
    fill_ellipse(pm, 140.0, 118.0, 11.0, 6.0, blush, tf);
    fill_ellipse(pm, 40.0, 168.0, 24.0, 14.0, fur, tf);
    fill_ellipse(pm, 140.0, 168.0, 24.0, 14.0, fur, tf);
}

/// Draw the full pastel backdrop + offline vector character for any of the 8 Cute styles.
/// Returns true if `style` is a Cute style and was drawn.
pub fn draw_cute_background(pm: &mut Pixmap, style: WidgetStyle, cpu_usage: Option<f32>) -> bool {
    match style {
        WidgetStyle::MochiCat => {
            fill_solid(pm, 255, 244, 228);
            draw_heart(pm, 40.0, 40.0, 1.3, [251, 207, 232]);
            draw_heart(pm, 420.0, 70.0, 0.9, [251, 207, 232]);
            draw_cat_black(pm, 268.0, 246.0, 1.12);
            true
        }
        WidgetStyle::BunnyMilk => {
            fill_linear_grad(pm, 80.0, 0.0, 400.0, 480.0, [255, 228, 236], [255, 201, 217]);
            draw_bunny(pm, 150.0, -34.0, 1.0);
            draw_heart(pm, 36.0, 330.0, 1.1, [255, 255, 255]);
            draw_heart(pm, 412.0, 300.0, 1.3, [255, 255, 255]);
            true
        }
        WidgetStyle::SunnyChicks => {
            fill_linear_grad(pm, 0.0, 0.0, 0.0, 480.0, [255, 249, 219], [255, 239, 163]);
            fill_rrect(pm, 0.0, 392.0, 480.0, 88.0, 0.0, [190, 242, 100, 255], Transform::identity());
            draw_chick(pm, 40.0, 292.0, 1.0, [253, 224, 71]);
            draw_chick(pm, 185.0, 282.0, 1.0, [250, 204, 21]);
            draw_chick(pm, 330.0, 292.0, 1.0, [253, 224, 71]);
            true
        }
        WidgetStyle::StrawberryMilk => {
            fill_solid(pm, 255, 241, 242);
            let awning = [254, 205, 211, 255];
            fill_rrect(pm, 0.0, 0.0, 480.0, 40.0, 0.0, awning, Transform::identity());
            for i in 0..12 {
                fill_circle(pm, (i as f32) * 40.0 + 20.0, 40.0, 20.0, awning, Transform::identity());
            }
            draw_strawberry(pm, 30.0, 330.0, 1.0);
            draw_strawberry(pm, 200.0, 342.0, 0.9);
            draw_strawberry(pm, 370.0, 330.0, 1.0);
            true
        }
        WidgetStyle::SleepyCloud => {
            fill_linear_grad(pm, 0.0, 0.0, 0.0, 480.0, [165, 216, 255], [224, 242, 254]);
            draw_cloud_face(pm, 106.0, 40.0, 1.0);
            let drop_col = [125, 211, 252, 255];
            for &(dx, dy) in &[(150.0, 200.0), (200.0, 214.0), (250.0, 204.0), (300.0, 216.0)] {
                fill_rrect(pm, dx, dy, 8.0, 18.0, 4.0, drop_col, Transform::identity());
            }
            true
        }
        WidgetStyle::MoonKitty => {
            fill_radial_grad(pm, 336.0, 96.0, 420.0, [51, 74, 125], [21, 29, 54]);
            draw_sleepy_cat_moon(pm, 300.0, 30.0, 1.0);
            draw_star(pm, 40.0, 40.0, 0.8, [253, 230, 138]);
            draw_star(pm, 120.0, 110.0, 0.5, [199, 210, 254]);
            draw_star(pm, 250.0, 60.0, 0.6, [253, 230, 138]);
            draw_star(pm, 420.0, 230.0, 0.5, [199, 210, 254]);
            true
        }
        WidgetStyle::BobaTea => {
            fill_solid(pm, 245, 230, 211);
            let bub = [231, 207, 179, 255];
            for &(bx, by, br) in &[(40.0, 420.0, 26.0), (110.0, 450.0, 18.0), (460.0, 40.0, 30.0)] {
                fill_circle(pm, bx, by, br, bub, Transform::identity());
            }
            let cpu = cpu_usage.unwrap_or(50.0);
            draw_boba(pm, 232.0, 150.0, 1.0, cpu);
            true
        }
        WidgetStyle::ForestBear => {
            fill_linear_grad(pm, 0.0, 0.0, 0.0, 480.0, [227, 244, 215], [198, 230, 179]);
            draw_leaf(pm, 30.0, 40.0, 1.4, -20.0, [134, 192, 108]);
            draw_leaf(pm, 400.0, 70.0, 1.1, 30.0, [163, 209, 138]);
            draw_leaf(pm, 60.0, 250.0, 1.0, 10.0, [163, 209, 138]);
            draw_bear(pm, 150.0, 276.0, 1.0);
            true
        }
        _ => false,
    }
}
