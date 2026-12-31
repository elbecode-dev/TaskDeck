//! The window frame around the pages: floating panels, the breadcrumb, the
//! device meters in the sidebar and the inspector column on the right.

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, vec2,
};
use tm_core::format;
use tm_core::i18n::{self, K, Lang};
use tm_core::model::{ProcessEntry, ServiceInfo, Snapshot};

use crate::app::{InFlight, ProcessIdentity, Tab, TaskManApp};
use crate::tabs::services;
use crate::theme::{Palette, font_display, font_semibold, font_small};

/// Space between the floating panels and around them.
pub const GAP: i8 = 8;
/// Corner radius of a floating panel.
pub const RADIUS: u8 = 12;
const CARD_RADIUS: f32 = 10.0;
pub const INSPECTOR_W: f32 = 248.0;
/// Narrower windows keep their whole width for the page.
pub const INSPECTOR_MIN_WINDOW_W: f32 = 1420.0;
/// Wider while it shows a service's log, whose lines are long.
const INSPECTOR_LOG_W: f32 = 340.0;
const LOG_LINES: usize = 30;
/// How old the shown log may get before it is read again.
const LOG_REFRESH: Duration = Duration::from_secs(5);

/// Width of the label column of the inspector's facts.
const LABEL_W: f32 = 82.0;
const TOP_N: usize = 5;

/// White at 5 %, the hairline around a card.
const CARD_EDGE: Color32 = Color32::from_rgba_premultiplied(13, 13, 13, 13);

fn mix(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let at = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        at(from.r(), to.r()),
        at(from.g(), to.g()),
        at(from.b(), to.b()),
        at(from.a(), to.a()),
    )
}

/// A rounded rectangle running from `left` to `right`. Its edges are not
/// smoothed, so give it a stroke or keep it small.
pub fn gradient_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    left: Color32,
    right: Color32,
) {
    const STEPS: u32 = 6;
    let radius = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut mesh = egui::Mesh::default();
    let mut vertex = |pos: Pos2| {
        let t = (pos.x - rect.left()) / rect.width().max(1.0);
        mesh.colored_vertex(pos, mix(left, right, t));
    };
    vertex(rect.center());
    let corners = [
        (rect.right() - radius, rect.top() + radius, -90.0f32),
        (rect.right() - radius, rect.bottom() - radius, 0.0),
        (rect.left() + radius, rect.bottom() - radius, 90.0),
        (rect.left() + radius, rect.top() + radius, 180.0),
    ];
    for (x, y, start) in corners {
        for step in 0..=STEPS {
            let angle = (start + 90.0 * step as f32 / STEPS as f32).to_radians();
            vertex(Pos2::new(
                x + radius * angle.cos(),
                y + radius * angle.sin(),
            ));
        }
    }
    let last = mesh.vertices.len() as u32 - 1;
    for i in 1..=last {
        mesh.add_triangle(0, i, if i == last { 1 } else { i + 1 });
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// A selected row: the accent fading out to the right.
pub fn selection_pill(painter: &egui::Painter, rect: Rect, radius: f32, pal: &Palette) {
    gradient_rect(
        painter,
        rect.shrink(0.5),
        radius,
        pal.accent.gamma_multiply(0.28),
        pal.accent.gamma_multiply(0.09),
    );
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, pal.accent.gamma_multiply(0.3)),
        StrokeKind::Inside,
    );
}

fn card(painter: &egui::Painter, rect: Rect, pal: &Palette) {
    painter.rect(
        rect,
        CARD_RADIUS,
        pal.glass,
        Stroke::new(1.0, CARD_EDGE),
        StrokeKind::Inside,
    );
}

/// Colour of a page's icon in the sidebar. The bright dark-theme set would
/// wash out on the light panels, which have their own.
pub fn tab_color(tab: Tab, dark_mode: bool) -> Color32 {
    let (dark, light) = match tab {
        Tab::Processes => ([0x8d, 0x66, 0xff], [0x3b, 0x9b, 0xff]),
        Tab::Performance => ([0x3f, 0xe0, 0xb0], [0x22, 0xc7, 0xb8]),
        Tab::AppHistory => ([0xe0, 0x7b, 0xe0], [0x9b, 0x7b, 0xff]),
        Tab::Startup => ([0xff, 0x9f, 0x0a], [0xff, 0x9a, 0x3d]),
        Tab::Users => ([0xff, 0x64, 0x82], [0xe0, 0x5b, 0xa8]),
        Tab::Details => ([0x4c, 0xc9, 0xf0], [0x53, 0xc4, 0x6b]),
        Tab::Services => ([0xfe, 0xbc, 0x2e], [0xf2, 0xc1, 0x4e]),
    };
    let [r, g, b] = if dark_mode { dark } else { light };
    Color32::from_rgb(r, g, b)
}

/// The frame of a floating panel.
pub fn panel_frame(pal: &Palette, outer: egui::Margin, inner: egui::Margin) -> egui::Frame {
    egui::Frame::NONE
        .fill(pal.glass)
        .stroke(Stroke::new(1.0, pal.stroke))
        .corner_radius(CornerRadius::same(RADIUS))
        .outer_margin(outer)
        .inner_margin(inner)
}

/// The gradient everything else floats on. Painted first, under all panels.
pub fn backdrop(ctx: &egui::Context, pal: &Palette) {
    let rect = ctx.content_rect();
    let mut mesh = egui::Mesh::default();
    for (index, color) in pal.backdrop.iter().enumerate() {
        let (column, row) = (index % 3, index / 3);
        mesh.colored_vertex(
            Pos2::new(
                rect.left() + rect.width() * column as f32 * 0.5,
                rect.top() + rect.height() * row as f32 * 0.5,
            ),
            *color,
        );
    }
    for row in 0..2 {
        for column in 0..2 {
            let a = row * 3 + column;
            mesh.add_triangle(a, a + 1, a + 4);
            mesh.add_triangle(a, a + 4, a + 3);
        }
    }
    let painter = ctx.layer_painter(egui::LayerId::background());
    painter.add(egui::Shape::mesh(mesh));
    for light in pal.lights.iter().filter(|light| light.color.a() > 0) {
        painter.add(egui::Shape::mesh(light_mesh(rect, light)));
    }
}

/// An ellipse that fades linearly from its center to nothing.
fn light_mesh(window: Rect, light: &crate::theme::Light) -> egui::Mesh {
    const STEPS: u32 = 64;
    let percent = |v: f32| v / 100.0;
    let center = Pos2::new(
        window.left() + window.width() * percent(f32::from(light.at.0)),
        window.top() + window.height() * percent(f32::from(light.at.1)),
    );
    let radius = vec2(
        window.width() * percent(f32::from(light.radius.0)),
        window.height() * percent(f32::from(light.radius.1)),
    );
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, light.color);
    for step in 0..=STEPS {
        let angle = std::f32::consts::TAU * step as f32 / STEPS as f32;
        mesh.colored_vertex(
            center + vec2(radius.x * angle.cos(), radius.y * angle.sin()),
            Color32::TRANSPARENT,
        );
    }
    for step in 1..=STEPS {
        mesh.add_triangle(0, step, step + 1);
    }
    mesh
}

// ------------------------------------------------------------ window frame

/// Width of the strip along the window edges that resizes it.
const RESIZE_EDGE: f32 = 6.0;

/// Whether the app draws the title bar and the resize edges itself.
pub const OWN_TITLEBAR: bool = cfg!(target_os = "linux");

/// The edge or corner of `screen` that `pos` is on.
pub fn resize_direction(pos: Pos2, screen: Rect) -> Option<egui::ResizeDirection> {
    use egui::ResizeDirection as D;
    let west = pos.x <= screen.left() + RESIZE_EDGE;
    let east = pos.x >= screen.right() - RESIZE_EDGE;
    let north = pos.y <= screen.top() + RESIZE_EDGE;
    let south = pos.y >= screen.bottom() - RESIZE_EDGE;
    Some(match (north, south, west, east) {
        (true, _, true, _) => D::NorthWest,
        (true, _, _, true) => D::NorthEast,
        (_, true, true, _) => D::SouthWest,
        (_, true, _, true) => D::SouthEast,
        (true, ..) => D::North,
        (_, true, ..) => D::South,
        (_, _, true, _) => D::West,
        (_, _, _, true) => D::East,
        _ => return None,
    })
}

fn fills_screen(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)
    })
}

/// Resizing by the edges of a window without decorations. Call last in a frame.
pub fn resize_edges(ctx: &egui::Context) {
    if !OWN_TITLEBAR || fills_screen(ctx) {
        return;
    }
    let screen = ctx.content_rect();
    let Some(direction) = ctx
        .input(|i| i.pointer.hover_pos())
        .and_then(|pos| resize_direction(pos, screen))
    else {
        return;
    };
    use egui::{CursorIcon as C, ResizeDirection as D};
    ctx.set_cursor_icon(match direction {
        D::North => C::ResizeNorth,
        D::South => C::ResizeSouth,
        D::East => C::ResizeEast,
        D::West => C::ResizeWest,
        D::NorthEast => C::ResizeNorthEast,
        D::NorthWest => C::ResizeNorthWest,
        D::SouthEast => C::ResizeSouthEast,
        D::SouthWest => C::ResizeSouthWest,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
    }
}

/// Width the three window buttons take at the right of the title bar.
pub const WINDOW_BUTTONS_W: f32 = 92.0;

/// Minimize, maximize and close. Mouse only, like a system title bar's.
pub fn window_buttons(ui: &egui::Ui, bar: Rect) {
    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    let german = i18n::lang() == Lang::De;
    let buttons = [
        (
            Color32::from_rgb(0xfe, 0xbc, 0x2e),
            if german { "Minimieren" } else { "Minimize" },
            egui::ViewportCommand::Minimized(true),
        ),
        (
            Color32::from_rgb(0x28, 0xc8, 0x40),
            match (maximized, german) {
                (false, true) => "Maximieren",
                (false, false) => "Maximize",
                (true, true) => "Wiederherstellen",
                (true, false) => "Restore",
            },
            egui::ViewportCommand::Maximized(!maximized),
        ),
        (
            Color32::from_rgb(0xff, 0x5f, 0x57),
            i18n::tr(K::Close),
            egui::ViewportCommand::Close,
        ),
    ];
    for (index, (color, label, command)) in buttons.into_iter().enumerate() {
        let center = Pos2::new(
            bar.right() - WINDOW_BUTTONS_W + 26.0 + 24.0 * index as f32,
            bar.center().y,
        );
        let response = ui.interact(
            Rect::from_center_size(center, vec2(22.0, 22.0)),
            egui::Id::unique(("tm-window-button", index)),
            Sense::CLICK,
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        if response.hovered() {
            // A halo and the symbol say which button the click will hit; a
            // slightly larger dot alone is not visible.
            let strength = if response.is_pointer_button_down_on() {
                0.55
            } else {
                0.32
            };
            ui.painter()
                .circle_filled(center, 11.0, color.gamma_multiply(strength));
            ui.painter().circle_filled(center, 8.0, color);
            window_button_symbol(ui.painter(), center, index, maximized);
        } else {
            ui.painter().circle_filled(center, 7.0, color);
        }
        if response.on_hover_text(label).clicked() {
            ui.ctx().send_viewport_cmd(command);
        }
    }
}

/// Minimize, maximize/restore or close, drawn inside the hovered button.
fn window_button_symbol(painter: &egui::Painter, center: Pos2, index: usize, maximized: bool) {
    let stroke = Stroke::new(1.5, Color32::from_black_alpha(190));
    let at = |x: f32, y: f32| center + vec2(x, y);
    let line = |a: Pos2, b: Pos2| painter.line_segment([a, b], stroke);
    let frame =
        |rect: Rect| painter.rect_stroke(rect, CornerRadius::same(1), stroke, StrokeKind::Middle);
    match index {
        0 => {
            line(at(-4.0, 0.0), at(4.0, 0.0));
        }
        1 if maximized => {
            frame(Rect::from_min_max(at(-4.0, -1.5), at(1.5, 4.0)));
            line(at(-1.5, -4.0), at(4.0, -4.0));
            line(at(4.0, -4.0), at(4.0, 1.5));
        }
        1 => {
            frame(Rect::from_center_size(center, vec2(7.0, 7.0)));
        }
        _ => {
            line(at(-3.0, -3.0), at(3.0, 3.0));
            line(at(-3.0, 3.0), at(3.0, -3.0));
        }
    }
}

/// "host › page" pill at the left of the top bar, no wider than `max_w`.
pub fn breadcrumb(ui: &egui::Ui, app: &TaskManApp, pal: &Palette, left: f32, y: f32, max_w: f32) {
    let Some(snap) = app.latest_snapshot() else {
        return;
    };
    if max_w < 120.0 {
        return;
    }
    let host = ui.painter().layout_no_wrap(
        snap.system.hostname.clone(),
        FontId::proportional(13.0),
        pal.text_dim,
    );
    let page =
        ui.painter()
            .layout_no_wrap(app.tab.label().to_owned(), font_semibold(13.0), pal.text);
    let width = host.size().x + page.size().x + 46.0;
    if width > max_w {
        return;
    }
    let rect = Rect::from_min_size(Pos2::new(left, y - 16.0), vec2(width, 32.0));
    ui.painter().rect(
        rect,
        10.0,
        pal.glass,
        Stroke::new(1.0, pal.stroke),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + 14.0;
    let host_w = host.size().x;
    ui.painter()
        .galley(Pos2::new(x, y - host.size().y * 0.5), host, pal.text_dim);
    x += host_w + 9.0;
    ui.painter().text(
        Pos2::new(x, y),
        Align2::LEFT_CENTER,
        "›",
        FontId::proportional(15.0),
        pal.text_dim,
    );
    ui.painter()
        .galley(Pos2::new(x + 13.0, y - page.size().y * 0.5), page, pal.text);
}

// ------------------------------------------------------------ devices

struct Device {
    key: String,
    title: String,
    /// `None`: not measured.
    pct: Option<f32>,
    value: String,
    /// What the title leaves out, shown on hover.
    hint: Option<String>,
}

fn pct_text(pct: Option<f32>) -> String {
    pct.map_or_else(|| "—".into(), |p| format!("{p:.0} %"))
}

fn network_title(kind: &str) -> String {
    match kind {
        "Ethernet" => "Ethernet".into(),
        "Wi-Fi" if i18n::lang() == Lang::De => "WLAN".into(),
        "Wi-Fi" => "Wi-Fi".into(),
        _ => i18n::tr(K::ColNetwork).into(),
    }
}

fn devices(snap: &Snapshot) -> Vec<Device> {
    let cpu = snap
        .cpu
        .utilization_pct_available
        .then_some(snap.cpu.utilization_pct);
    let mem = (snap.memory.total_bytes > 0).then_some(
        (snap.memory.used_bytes as f64 / snap.memory.total_bytes.max(1) as f64 * 100.0) as f32,
    );
    let mut out = vec![
        Device {
            key: "cpu".into(),
            title: "CPU".into(),
            pct: cpu,
            value: pct_text(cpu),
            hint: None,
        },
        Device {
            key: "mem".into(),
            title: i18n::tr(K::MemTitle).into(),
            pct: mem,
            value: pct_text(mem),
            hint: None,
        },
    ];
    // Numbered, not by device name: "nvme0n1" does not fit beside the value.
    out.extend(
        snap.disks
            .iter()
            .take(2)
            .enumerate()
            .map(|(index, d)| Device {
                key: d.mount.clone(),
                title: format!("{} {index}", i18n::tr(K::DiskTitle)),
                pct: d.active_pct,
                value: pct_text(d.active_pct),
                hint: None,
            }),
    );
    if let Some(net) = snap
        .networks
        .iter()
        .find(|n| n.oper_up && n.kind != "Loopback" && n.name != "lo")
    {
        let rate = net.recv_bps + net.sent_bps;
        let pct =
            (net.link_bps > 0).then_some((rate * 8.0 / net.link_bps.max(1) as f64 * 100.0) as f32);
        out.push(Device {
            key: net.name.clone(),
            // The kind of link, like the Network column: "enp4s0" says
            // nothing to most people, and stays in the tooltip.
            title: network_title(&net.kind),
            pct,
            value: format::format_rate_short(rate),
            hint: Some(format!("{} ({})", i18n::tr(K::ColNetwork), net.name)),
        });
    }
    if let Some(gpu) = snap.gpus.first() {
        let pct = gpu.util_pct_available.then_some(gpu.util_pct);
        out.push(Device {
            key: format!("gpu{}", gpu.id),
            title: format!("GPU {}", gpu.id),
            pct,
            value: pct_text(pct),
            hint: None,
        });
    }
    out
}

const DEVICE_H: f32 = 38.0;

/// Live meters below the page list. Returns the resource the user clicked.
/// `height` is the room there is; rows that do not fit are left out.
pub fn device_meters(ui: &mut egui::Ui, app: &TaskManApp, pal: &Palette, height: f32) {
    let Some(snap) = app.latest_snapshot() else {
        return;
    };
    // Each row and the heading also take the spacing that follows them.
    let gap = ui.spacing().item_spacing.y;
    let rows = ((height - 30.0 - 3.0 * gap) / (DEVICE_H + gap)).floor();
    if rows < 2.0 {
        return;
    }
    ui.add_space(8.0);
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    ui.painter().text(
        Pos2::new(head.left() + 10.0, head.center().y),
        Align2::LEFT_CENTER,
        match i18n::lang() {
            Lang::De => "Geräte",
            Lang::En => "Devices",
        },
        font_semibold(13.0),
        pal.text_dim,
    );
    // Brighter than the usual secondary text: these are read at a glance.
    let value_color = pal.text.gamma_multiply(0.86);
    for device in devices(&snap).into_iter().take(rows as usize) {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), DEVICE_H), Sense::hover());
        let value = ui
            .painter()
            .layout_no_wrap(device.value, font_small(13.0), value_color);
        let value_w = value.size().x;
        ui.painter().galley(
            Pos2::new(rect.right() - 10.0 - value_w, rect.top() + 4.0),
            value,
            value_color,
        );
        let clip = Rect::from_min_max(
            rect.min,
            Pos2::new(rect.right() - 18.0 - value_w, rect.bottom()),
        );
        ui.painter_at(clip).text(
            Pos2::new(rect.left() + 10.0, rect.top() + 12.0),
            Align2::LEFT_CENTER,
            &device.title,
            FontId::proportional(14.0),
            pal.text,
        );
        let bar = Rect::from_min_size(
            Pos2::new(rect.left() + 10.0, rect.top() + 26.0),
            vec2(rect.width() - 20.0, 4.0),
        );
        meter(ui, bar, device.pct.unwrap_or(0.0) / 100.0, pal);
        // Mouse shortcut only: the Performance page itself is the keyboard path.
        let response = ui.interact(
            rect,
            ui.scope_id().with(("device", &device.key)),
            Sense::CLICK,
        );
        if response.clicked() {
            ui.ctx().data_mut(|data| {
                data.insert_temp(egui::Id::unique("tm-device-clicked"), device.key.clone());
            });
            ui.ctx().request_repaint();
        }
        if let Some(hint) = device.hint {
            response.on_hover_text(hint);
        }
    }
}

/// The device clicked in the sidebar during the last frame, if any.
pub fn take_clicked_device(ctx: &egui::Context) -> Option<String> {
    ctx.data_mut(|data| data.remove_temp::<String>(egui::Id::unique("tm-device-clicked")))
}

fn meter(ui: &egui::Ui, rect: Rect, fraction: f32, pal: &Palette) {
    ui.painter()
        .rect_filled(rect, 2.0, pal.text.gamma_multiply(0.10));
    let width = rect.width() * fraction.clamp(0.0, 1.0);
    if width > 0.5 {
        let filled = Rect::from_min_size(rect.min, vec2(width.max(4.0), rect.height()));
        gradient_rect(ui.painter(), filled, 2.0, pal.accent, pal.accent_alt);
    }
}

// ------------------------------------------------------------ inspector

/// What the selection adds up to in one snapshot.
#[derive(Default, Clone)]
struct Totals {
    name: String,
    exe_path: Option<String>,
    /// What to ask the icon cache for.
    icon: Option<String>,
    user: Option<String>,
    pid: u32,
    processes: usize,
    threads: Option<u32>,
}

struct Consumer {
    name: String,
    cpu: f32,
}

/// Per-snapshot data of the inspector, so that a repaint between two samples
/// computes nothing.
#[derive(Default)]
pub struct Inspector {
    key: Option<(u64, Vec<ProcessIdentity>, Tab)>,
    selected: Option<Totals>,
    top: Vec<Consumer>,
    /// The journal of the selected service, read off the UI thread.
    log: Arc<Mutex<Option<ServiceLog>>>,
    log_fetch: InFlight,
}

struct ServiceLog {
    unit: String,
    lines: Result<Arc<[String]>, String>,
    read_at: Instant,
}

fn totals(snap: &Snapshot, pids: &HashSet<u32>, primary: u32) -> Option<Totals> {
    let first = snap.process(primary)?;
    let mut out = Totals {
        name: first.display.clone(),
        exe_path: first.exe_path.as_ref().map(|p| p.display().to_string()),
        icon: first
            .hosted_program()
            .map(str::to_string)
            .or_else(|| first.exe_path.as_ref().map(|p| p.display().to_string())),
        user: first.user.clone(),
        pid: primary,
        ..Totals::default()
    };
    for p in snap.processes.iter().filter(|p| pids.contains(&p.pid)) {
        add(&mut out, p);
    }
    Some(out)
}

fn add(out: &mut Totals, p: &ProcessEntry) {
    out.processes += 1;
    if let Some(threads) = p.threads {
        out.threads = Some(out.threads.unwrap_or(0) + threads);
    }
}

fn top_consumers(snap: &Snapshot) -> Vec<Consumer> {
    let mut busy: Vec<&ProcessEntry> = snap
        .processes
        .iter()
        .filter(|p| p.cpu_pct.is_some())
        .collect();
    busy.sort_by(|a, b| {
        b.cpu_pct
            .unwrap_or(0.0)
            .total_cmp(&a.cpu_pct.unwrap_or(0.0))
            .then(a.pid.cmp(&b.pid))
    });
    busy.into_iter()
        .take(TOP_N)
        .map(|p| Consumer {
            name: p.display.clone(),
            cpu: p.cpu_pct.unwrap_or(0.0),
        })
        .collect()
}

fn refresh(app: &mut TaskManApp) {
    let Some(snap) = app.latest_snapshot() else {
        return;
    };
    let selection = app.selection.all().to_vec();
    let key = (snap.timestamp_ms, selection, app.tab);
    if app.inspector.key.as_ref() == Some(&key) {
        return;
    }
    let primary = app.selection.primary().map(|p| p.pid);
    // Only the process pages have a selection the user can see.
    let selected = primary
        .filter(|_| matches!(app.tab, Tab::Processes | Tab::Details))
        .and_then(|primary| {
            // A collapsed Processes row stands for its whole group.
            let pids: HashSet<u32> = if app.tab == Tab::Processes {
                crate::tabs::processes::termination_targets_for_selection(app)
                    .into_iter()
                    .map(|(identity, _)| identity.pid)
                    .collect()
            } else {
                key.1.iter().map(|p| p.pid).collect()
            };
            totals(&snap, &pids, primary)
        });
    let inspector = &mut app.inspector;
    inspector.selected = selected;
    inspector.top = top_consumers(&snap);
    inspector.key = Some(key);
}

pub fn inspector_panel(app: &mut TaskManApp, ui_root: &mut egui::Ui, pal: &Palette) {
    if ui_root.ctx().content_rect().width() < INSPECTOR_MIN_WINDOW_W {
        return;
    }
    refresh(app);
    let service = selected_service(app);
    let width = if service.is_some() {
        INSPECTOR_LOG_W
    } else {
        INSPECTOR_W
    };
    let outer = egui::Margin {
        left: 0,
        right: GAP,
        top: 0,
        bottom: GAP,
    };
    // A panel per width: egui remembers a panel's size under its id.
    let id = egui::Id::unique(("inspector", service.is_some()));
    egui::Panel::right(id)
        .resizable(false)
        .show_separator_line(false)
        .exact_size(width)
        .frame(panel_frame(pal, outer, egui::Margin::same(14)))
        .show(ui_root, |ui| {
            if let Some(service) = &service {
                service_card(app, ui, pal, service);
                return;
            }
            if let Some(selected) = app.inspector.selected.clone() {
                selection_card(app, ui, pal, &selected);
            } else {
                system_card(app, ui, pal);
            }
            consumers(ui, pal, &app.inspector.top);
        });
}

/// The service picked on the Services page.
fn selected_service(app: &TaskManApp) -> Option<ServiceInfo> {
    if app.tab != Tab::Services {
        return None;
    }
    let name = app.services_selected_name.as_deref()?;
    let guard = tm_core::sync::lock(&app.shared.services_cache);
    guard
        .as_ref()?
        .items
        .iter()
        .find(|s| s.name == name)
        .cloned()
}

/// Read the journal of `unit` in the background when the one at hand is for
/// another unit or has grown old.
fn fetch_log(app: &TaskManApp, ctx: &egui::Context, unit: &str) {
    let fresh = tm_core::sync::lock(&app.inspector.log)
        .as_ref()
        .is_some_and(|log| log.unit == unit && log.read_at.elapsed() < LOG_REFRESH);
    let Some(executor) = app.shared.executor.as_ref() else {
        return;
    };
    if fresh || !app.inspector.log_fetch.begin() {
        return;
    }
    let actions = app.actions.clone();
    let slot = app.inspector.log.clone();
    let done = app.inspector.log_fetch.flag();
    let unit = unit.to_owned();
    let wake = ctx.clone();
    let job = move || {
        let lines = actions
            .service_log(&unit, LOG_LINES)
            .map(Arc::from)
            .map_err(|error| error.to_string());
        *tm_core::sync::lock(&slot) = Some(ServiceLog {
            unit,
            lines,
            read_at: Instant::now(),
        });
        done.store(false, Ordering::Relaxed);
        wake.request_repaint();
    };
    if !executor.run_quiet(|| {}, job) {
        app.inspector.log_fetch.end();
    }
}

fn service_card(app: &TaskManApp, ui: &mut egui::Ui, pal: &Palette, service: &ServiceInfo) {
    fetch_log(app, ui.ctx(), &service.name);
    title(ui, pal, &service.name, &service.display_name);
    line(
        ui,
        pal,
        i18n::tr(K::ColStatus),
        services::status_label(app.lang(), service.status),
    );
    let startup = services::startup_label(app.lang(), &service.startup_type);
    line(
        ui,
        pal,
        i18n::tr(K::ColStartupType),
        if startup.is_empty() { "—" } else { startup },
    );
    let pid = service.pid.map_or_else(|| "—".into(), |p| p.to_string());
    line(ui, pal, i18n::tr(K::ColPid), &pid);
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(i18n::tr(K::ServiceLog))
            .font(font_semibold(12.5))
            .color(pal.text_dim),
    );
    let lines = tm_core::sync::lock(&app.inspector.log)
        .as_ref()
        .filter(|log| log.unit == service.name)
        .map(|log| log.lines.clone());
    let note = |ui: &mut egui::Ui, text: &str| {
        ui.label(
            egui::RichText::new(text)
                .font(font_small(12.0))
                .color(pal.text_dim),
        );
    };
    match lines {
        None => note(ui, i18n::tr(K::GatheringData)),
        Some(Err(error)) => note(ui, &error),
        Some(Ok(lines)) if lines.is_empty() => note(ui, i18n::tr(K::ServiceLogEmpty)),
        Some(Ok(lines)) => {
            egui::ScrollArea::vertical()
                .id_salt(("service-log", &service.name))
                .auto_shrink(false)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for entry in lines.iter() {
                        let lower = entry.to_ascii_lowercase();
                        let alarming = lower.contains("fail") || lower.contains("error");
                        ui.label(
                            egui::RichText::new(entry)
                                .font(font_small(11.0))
                                .color(if alarming { pal.heat_high } else { pal.text }),
                        );
                        ui.add_space(3.0);
                    }
                });
        }
    }
}

/// One fact: its label, and the value in a column of its own right beside it.
fn line(ui: &mut egui::Ui, pal: &Palette, label: &str, value: &str) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 21.0), Sense::hover());
    let name = ui.painter().text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font_small(12.5),
        pal.text_dim,
    );
    let left = (rect.left() + LABEL_W).max(name.right() + 8.0);
    let room = rect.right() - left;
    let font = font_semibold(12.5);
    let width = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), pal.text)
            .size()
            .x
    };
    let shown = keep_end(value, room, width);
    ui.painter().text(
        Pos2::new(left, rect.center().y),
        Align2::LEFT_CENTER,
        &shown,
        font.clone(),
        pal.text,
    );
    if shown != value {
        response.on_hover_text(value);
    }
}

/// `value`, or as much of its end as fits into `room` behind an ellipsis: the
/// end of a path names the file.
fn keep_end(value: &str, room: f32, width: impl Fn(&str) -> f32) -> std::borrow::Cow<'_, str> {
    if width(value) <= room {
        return value.into();
    }
    let starts: Vec<usize> = value.char_indices().map(|(at, _)| at).skip(1).collect();
    let cut = |at: usize| format!("…{}", &value[at..]);
    // The first start whose tail fits; tails only get narrower from here on.
    let first = starts.partition_point(|&at| width(&cut(at)) > room);
    starts
        .get(first)
        .map_or_else(|| "…".into(), |&at| cut(at).into())
}

fn title(ui: &mut egui::Ui, pal: &Palette, text: &str, sub: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font_display(19.0))).truncate());
    ui.add(
        egui::Label::new(
            egui::RichText::new(sub)
                .color(pal.text_dim)
                .font(font_small(12.0)),
        )
        .truncate(),
    );
    ui.add_space(8.0);
}

fn selection_card(app: &mut TaskManApp, ui: &mut egui::Ui, pal: &Palette, t: &Totals) {
    let icon = app
        .shared
        .icons
        .icon_or_default(ui.ctx(), &app.actions, t.icon.as_deref());
    let (tile, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.0), Sense::hover());
    card(ui.painter(), tile, pal);
    if let Some(icon) = icon {
        ui.painter().image(
            icon.id(),
            Rect::from_center_size(tile.center(), vec2(48.0, 48.0)),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        ui.painter().text(
            tile.center(),
            Align2::CENTER_CENTER,
            t.name.chars().take(1).collect::<String>().to_uppercase(),
            font_display(34.0),
            pal.accent,
        );
    }
    ui.add_space(8.0);
    let processes = match i18n::lang() {
        Lang::De if t.processes == 1 => "1 Prozess".to_owned(),
        Lang::De => format!("{} Prozesse", t.processes),
        Lang::En if t.processes == 1 => "1 process".to_owned(),
        Lang::En => format!("{} processes", t.processes),
    };
    title(ui, pal, &t.name, &format!("{processes} · PID {}", t.pid));

    let end = egui::Button::new(
        egui::RichText::new(i18n::tr(K::EndTask))
            .font(font_semibold(13.0))
            .color(pal.text),
    )
    .fill(pal.accent.gamma_multiply(0.28))
    .stroke(Stroke::new(1.0, pal.accent.gamma_multiply(0.55)))
    .corner_radius(6.0)
    .min_size(vec2(ui.available_width(), 32.0));
    if ui
        .add_sized(vec2(ui.available_width(), 32.0), end)
        .clicked()
    {
        app.end_selected(ui.ctx());
    }
    ui.add_space(8.0);
    line(
        ui,
        pal,
        i18n::tr(K::TabUsers),
        t.user.as_deref().unwrap_or("—"),
    );
    line(
        ui,
        pal,
        i18n::tr(K::Threads),
        &t.threads.map_or_else(|| "—".into(), |n| n.to_string()),
    );
    line(
        ui,
        pal,
        match i18n::lang() {
            Lang::De => "Pfad",
            Lang::En => "Path",
        },
        t.exe_path.as_deref().unwrap_or("—"),
    );
}

fn system_card(app: &TaskManApp, ui: &mut egui::Ui, pal: &Palette) {
    let Some(snap) = app.latest_snapshot() else {
        return;
    };
    title(
        ui,
        pal,
        &snap.system.hostname,
        &format!("{} {}", snap.system.os_name, snap.system.os_version),
    );
    line(
        ui,
        pal,
        match i18n::lang() {
            Lang::De => "Prozesse",
            Lang::En => "Processes",
        },
        &snap.system.process_count.to_string(),
    );
    line(
        ui,
        pal,
        i18n::tr(K::Threads),
        &snap.system.thread_count.to_string(),
    );
    line(
        ui,
        pal,
        match i18n::lang() {
            Lang::De => "Betriebszeit",
            Lang::En => "Up time",
        },
        &snap
            .system
            .uptime_s
            .map_or_else(|| "—".into(), format::format_uptime),
    );
}

fn consumers(ui: &mut egui::Ui, pal: &Palette, top: &[Consumer]) {
    let rows = ((ui.available_height() - 30.0) / 30.0).floor();
    if rows < 2.0 || top.is_empty() {
        return;
    }
    ui.add_space(12.0);
    ui.label(
        egui::RichText::new(match i18n::lang() {
            Lang::De => "Top-Verbraucher (CPU)",
            Lang::En => "Top consumers (CPU)",
        })
        .font(font_semibold(12.5)),
    );
    let max = top.iter().map(|c| c.cpu).fold(1.0f32, f32::max);
    for consumer in top.iter().take(rows as usize) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::hover());
        let value = ui.painter().text(
            Pos2::new(rect.right(), rect.top() + 8.0),
            Align2::RIGHT_CENTER,
            format!("{} %", format::num_fixed(f64::from(consumer.cpu), 1)),
            font_semibold(11.5),
            pal.text,
        );
        let clip = Rect::from_min_max(rect.min, Pos2::new(value.left() - 8.0, rect.bottom()));
        ui.painter_at(clip).text(
            Pos2::new(rect.left(), rect.top() + 8.0),
            Align2::LEFT_CENTER,
            &consumer.name,
            FontId::proportional(12.0),
            pal.text,
        );
        let bar = Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() + 19.0),
            vec2(rect.width(), 3.0),
        );
        meter(ui, bar, consumer.cpu / max, pal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(pid: u32, cpu: Option<f32>, threads: u32) -> ProcessEntry {
        let mut p = tm_core::mock::snapshot(1).processes.swap_remove(0);
        p.pid = pid;
        p.cpu_pct = cpu;
        p.threads = Some(threads);
        p
    }

    #[test]
    fn only_the_rim_of_the_window_resizes_it() {
        use egui::ResizeDirection as D;
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let at = |x, y| resize_direction(Pos2::new(x, y), screen);
        assert!(matches!(at(2.0, 2.0), Some(D::NorthWest)));
        assert!(matches!(at(799.0, 599.0), Some(D::SouthEast)));
        assert!(matches!(at(400.0, 1.0), Some(D::North)));
        assert!(matches!(at(1.0, 300.0), Some(D::West)));
        assert!(at(20.0, 20.0).is_none());
    }

    #[test]
    fn a_long_path_keeps_its_end() {
        let width = |text: &str| text.chars().count() as f32;
        assert_eq!(keep_end("/usr/bin/fish", 20.0, width), "/usr/bin/fish");
        assert_eq!(keep_end("/usr/bin/fish", 6.0, width), "…/fish");
    }

    #[test]
    fn a_selected_group_adds_up_and_the_busiest_come_first() {
        let snap = Snapshot {
            processes: vec![
                process(1, Some(2.0), 1),
                process(2, Some(5.0), 2),
                process(3, None, 4),
            ],
            ..Snapshot::default()
        };
        let group = totals(&snap, &HashSet::from([1, 3]), 1).expect("pid 1 exists");
        assert_eq!((group.processes, group.threads), (2, Some(5)));
        assert!(totals(&snap, &HashSet::from([9]), 9).is_none());
        let top: Vec<f32> = top_consumers(&snap).iter().map(|c| c.cpu).collect();
        assert_eq!(top, [5.0, 2.0]);
    }
}
