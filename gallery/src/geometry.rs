use super::*;
use gpui::CursorStyle;

const LEFT: f32 = 10.;
const TOP: f32 = 65.;
const MIN_WIDTH: f32 = 320.;
const MIN_HEIGHT: f32 = 144.;
const TITLE_ACTIONS: f32 = 3. * (40. + 8.);

// The lab sits 32px above the bottom. Leave 12px clear when maximizing.
fn workspace(d: &Desktop) -> (f32, f32) {
    let (w, h) = d.size;
    (
        (w - 2. * LEFT).max(1.),
        (h - d.lab_height - 44. - TOP).max(90.),
    )
}

fn normal_size(i: usize, d: &Desktop) -> (f32, f32) {
    let (max_w, max_h) = workspace(d);
    let (width, height) = d.frames[i].size.unwrap_or_else(|| {
        let target = if i == 5 && d.chart {
            555.
        } else {
            [680., 510., 600., 540., 535., 378., 485.][i]
        };
        let (x, _, _, column, ..) = launcher(NAMES.len() - 1, d);
        // Reserve columns on initial placement. Explicit resize and maximize
        // may still fill the entire workspace.
        let w = (d.size.0 - x - column - 10.).max(MIN_WIDTH).min(target);
        let h = [
            if w < 595. { 610. } else { 534. },
            298.,
            510.,
            540.,
            230.,
            if d.chart { 540. } else { 625. },
            275.,
        ][i];
        (w, h)
    });
    // Fit temporarily when the viewport shrinks. Keep the preferred size for restore.
    (
        width.max(MIN_WIDTH).min(max_w),
        height.max(MIN_HEIGHT).min(max_h),
    )
}

// Mirror arrangeApps in Vitra-motion.html. Fill each column from the top.
pub(super) fn launcher(i: usize, d: &Desktop) -> (f32, f32, f32, f32, f32, bool) {
    let (w, h) = d.size;
    let count = NAMES.len();
    let (left, column) = if w <= 650. { (0., 72.) } else { (13., 86.) };
    let top = 68.;
    let bottom = d.lab_height + 32. + 10.;
    let available_w = (w - left).max(1.);
    let available_h = (h - bottom - top).max(0.);
    let min_pitch = 42. + 6. + 15. + 2. + 12.;
    let mut rows = ((available_h / min_pitch).floor() as usize).clamp(1, count);
    let compact = available_h < min_pitch || count.div_ceil(rows) as f32 * column > available_w;
    if compact {
        let columns = ((available_w / 60.).floor() as usize).max(1);
        rows = rows.max(count.div_ceil(columns)).min(count);
    }
    let width = (available_w / count.div_ceil(rows) as f32)
        .floor()
        .min(column);
    let pitch = (available_h / rows as f32).floor().min(90.);
    let size = if compact {
        (pitch - 6.).min(width - 12.).clamp(1., 42.)
    } else {
        (pitch - 35.).clamp(42., 49.)
    };
    let x = left + (i / rows) as f32 * width;
    let y = top + (i % rows) as f32 * pitch;
    (x, y, size, width, pitch, compact)
}

pub(super) fn initial_position(i: usize, d: &Desktop) -> (f32, f32) {
    let sw = d.size.0;
    let (w, h) = normal_size(i, d);
    if i == 5 && !d.chart {
        return ((sw - w - 18.).max(6.), 68.);
    }
    let (_, available) = workspace(d);
    let n = d.stack.iter().filter(|&&j| j != i && j != 5).count() % 6;
    let dx = [0., 1., -1., 0.55, -0.55, 0.16][n] * (sw * 0.15).min(145.);
    let dy = [0., 1., -1., -0.6, 0.6, -1.35][n] * (available * 0.16).min(90.);
    let right = (sw - w - 6.).max(6.);
    let (last_x, _, _, column, _, _) = launcher(NAMES.len() - 1, d);
    let start = (last_x + column + 4.).min(right);
    let x = ((sw - w) * 0.5 + dx).clamp(start, right);
    (x, TOP + (available - h) * 0.5 + dy)
}

// Allow windows off screen, keeping a draggable title segment clear of the buttons.
fn title_limits(d: &Desktop, width: f32) -> (f32, f32, f32, f32) {
    let (sw, sh) = d.size;
    let grip = (width / 3.).min(68.);
    let left = (TITLE_ACTIONS + grip - width).min(0.);
    let right = (sw - grip).max(0.);
    let top = 45.;
    let bottom = (sh - d.lab_height - 32. - 32.).max(top);
    (left, right, top, bottom)
}

pub(super) fn rect(i: usize, d: &Desktop) -> (f32, f32, f32, f32) {
    let frame = &d.frames[i];
    if frame.max {
        let (w, h) = workspace(d);
        return (LEFT, TOP, w, h);
    }
    let (w, h) = normal_size(i, d);
    let (x, y) = frame.pos.unwrap_or_else(|| initial_position(i, d));
    let (left, right, top, bottom) = title_limits(d, w);
    (x.clamp(left, right), y.clamp(top, bottom), w, h)
}

#[derive(Clone, Copy)]
pub(super) struct Resize {
    index: usize,
    direction: (i8, i8),
    pointer: (f32, f32),
    bounds: (f32, f32, f32, f32),
}

pub(super) fn drag(d: &mut Desktop, x: f32, y: f32) {
    let Some(Resize {
        index,
        direction,
        pointer,
        bounds: (left, top, w, h),
    }) = d.resize
    else {
        return;
    };
    let (max_w, max_h) = workspace(d);
    let (min_x, max_x, min_y, max_y) = title_limits(d, w);
    let (dx, dy) = (x - pointer.0, y - pointer.1);
    let (right, bottom) = (left + w, top + h);
    // Anchor the opposite edge to its original position, even after hitting a limit.
    // An already off-screen edge may come back in, without jumping on pointer down.
    let (x, width) = match direction.0 {
        -1 => {
            let min = MIN_WIDTH.max(right - max_x).min(w);
            let width = (w - dx).clamp(min, right.max(w).min(max_w));
            (right - width, width)
        }
        1 => {
            let min = MIN_WIDTH.max(w + min_x - left).min(w);
            (
                left,
                (w + dx).clamp(min, (d.size.0 - left).max(w).min(max_w)),
            )
        }
        _ => (left, w),
    };
    let (y, height) = match direction.1 {
        -1 => {
            let min = MIN_HEIGHT.max(bottom - max_y).min(h);
            let height = (h - dy).clamp(min, (bottom - min_y).max(h).min(max_h));
            (bottom - height, height)
        }
        1 => {
            let limit = (max_y + 32. - top).max(h).min(max_h);
            (top, (h + dy).clamp(MIN_HEIGHT.min(h), limit))
        }
        _ => (top, h),
    };
    let frame = &mut d.frames[index];
    frame.pos = Some((x, y));
    frame.size = Some((width, height));
}

fn cursor((x, y): (i8, i8)) -> CursorStyle {
    match (x, y) {
        (0, _) => CursorStyle::ResizeUpDown,
        (_, 0) => CursorStyle::ResizeLeftRight,
        // gpui_platform_web 0.3 maps the two diagonal cursor names in reverse.
        _ if (x == y) != cfg!(target_arch = "wasm32") => CursorStyle::ResizeUpLeftDownRight,
        _ => CursorStyle::ResizeUpRightDownLeft,
    }
}

pub(super) fn handles(i: usize, d: &Desktop, cx: &Context<Gallery>) -> Div {
    let mut layer = div().absolute().inset_0();
    if d.frames[i].max || d.frames[i].closing.is_some() {
        return layer;
    }
    let bounds @ (x, y, w, h) = rect(i, d);
    if let Some(active) = d.resize.filter(|active| active.index == i) {
        // Keep the same cursor when the pointer moves beyond the size limit.
        return xy(-x, -y)
            .w(px(d.size.0))
            .h(px(d.size.1))
            .occlude()
            .cursor(cursor(active.direction));
    }
    // Only the four edges and four corners participate in hit testing.
    let corner = 10_f32.min(w * 0.5).min(h * 0.5);
    let span = |side: i8, length: f32, inset: f32| match side {
        -1 => (-4., inset + 4.),
        1 => (length - inset, inset + 4.),
        _ => (corner, (length - 2. * corner).max(0.)),
    };
    for sx in -1..=1 {
        for sy in -1..=1 {
            if (sx, sy) == (0, 0) {
                continue;
            }
            let inset = if sx != 0 && sy != 0 { corner } else { 3. };
            let (left, width) = span(sx, w, inset);
            let (top, height) = span(sy, h, inset);
            layer = layer.child(
                xy(left, top)
                    .w(px(width))
                    .h(px(height))
                    .occlude()
                    .cursor(cursor((sx, sy)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |g, e: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            let d = &mut g.desk;
                            d.dismiss();
                            d.frames[i].opening.finish();
                            d.bring(i);
                            d.focus_next = true;
                            d.drag = None;
                            d.adjusting = None;
                            d.resize = Some(Resize {
                                index: i,
                                direction: (sx, sy),
                                pointer: (f32::from(e.position.x), f32::from(e.position.y)),
                                bounds,
                            });
                            cx.notify()
                        }),
                    ),
            );
        }
    }
    layer
}
