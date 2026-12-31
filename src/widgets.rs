//! The few custom-drawn controls of the app.

use crate::theme;
use eframe::egui::{
    Align2, Color32, CursorIcon, Id, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo, pos2, vec2,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Normal,
    Selected,
    /// The main action, in the accent colour.
    Primary,
    /// A secondary action, in the display font.
    Secondary,
    Tab,
    TabSelected,
}

fn clickable(ui: &Ui, rect: Rect, name: &str, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, Id::unique(name), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

fn lighten(color: Color32, response: &Response) -> Color32 {
    let amount = if response.is_pointer_button_down_on() {
        0.14
    } else if response.hovered() && response.enabled() {
        0.07
    } else {
        0.0
    };
    color.lerp_to_gamma(Color32::WHITE, amount)
}

pub fn pill(ui: &Ui, rect: Rect, text: &str, look: Look, enabled: bool) -> Response {
    let response = clickable(ui, rect, text, enabled);
    let fill = match look {
        Look::Primary => theme::ACCENT,
        Look::Selected | Look::TabSelected => theme::SURFACE_ACTIVE,
        Look::Tab => Color32::TRANSPARENT,
        Look::Normal | Look::Secondary => theme::SURFACE,
    };
    let fill = if enabled && look != Look::Tab {
        lighten(fill, &response)
    } else {
        fill
    };
    let border = if response.has_focus() {
        Stroke::new(1.5, theme::TEXT)
    } else if look == Look::Selected {
        Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.55))
    } else {
        Stroke::NONE
    };
    let color = match look {
        _ if !enabled => theme::TEXT_DISABLED,
        Look::Primary => theme::ON_ACCENT,
        Look::Selected | Look::TabSelected => theme::TEXT,
        _ if response.hovered() => theme::TEXT,
        _ => theme::TEXT_DIM,
    };
    let font = match look {
        Look::Primary | Look::Secondary => theme::display(14.0),
        _ => theme::body(12.5),
    };
    ui.painter()
        .rect(rect, rect.height() / 2.0, fill, border, StrokeKind::Inside);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, color);
    response
}

/// Label on the left, on/off switch on the right. Returns `true` when changed.
pub fn switch(ui: &Ui, rect: Rect, label: &str, on: &mut bool) -> bool {
    let response = ui
        .interact(rect, Id::unique(label), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *on, label));
    let clicked = response.clicked();
    if clicked {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let track = Rect::from_center_size(rect.right_center() - vec2(18.0, 0.0), vec2(36.0, 20.0));
    let border = if response.has_focus() {
        Stroke::new(1.5, theme::TEXT)
    } else {
        Stroke::NONE
    };
    let painter = ui.painter();
    painter.text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        label,
        theme::body(13.5),
        theme::TEXT,
    );
    let fill = theme::TRACK.lerp_to_gamma(theme::ACCENT, t);
    painter.rect(track, 10.0, fill, border, StrokeKind::Outside);
    let knob = pos2(track.left() + 10.0 + 16.0 * t, track.center().y);
    painter.circle_filled(knob, 7.0, theme::TEXT);
    clicked
}

pub enum Icon {
    Sliders,
    Pin,
    Close,
}

pub fn icon_button(ui: &Ui, center: Pos2, icon: Icon, name: &str, active: bool) -> Response {
    let rect = Rect::from_center_size(center, Vec2::splat(28.0));
    let response = clickable(ui, rect, name, true);
    let color = if active {
        theme::ACCENT
    } else if response.hovered() || response.has_focus() {
        theme::TEXT
    } else {
        theme::TEXT_DIM
    };
    let stroke = Stroke::new(1.6, color);
    let p = ui.painter();
    let line = |a: Vec2, b: Vec2| {
        p.line_segment([center + a, center + b], stroke);
    };
    match icon {
        Icon::Sliders => {
            const RADIUS: f32 = 2.6;
            for (y, knob) in [(-4.5, 3.0), (4.5, -3.0)] {
                line(vec2(-8.0, y), vec2(knob - RADIUS, y));
                p.circle_stroke(center + vec2(knob, y), RADIUS, stroke);
                line(vec2(knob + RADIUS, y), vec2(8.0, y));
            }
        }
        Icon::Pin => {
            line(vec2(-4.0, -7.0), vec2(4.0, -7.0));
            line(vec2(-2.5, -7.0), vec2(-2.5, -1.0));
            line(vec2(2.5, -7.0), vec2(2.5, -1.0));
            line(vec2(-2.5, -1.0), vec2(-5.0, 1.8));
            line(vec2(2.5, -1.0), vec2(5.0, 1.8));
            line(vec2(-5.0, 1.8), vec2(5.0, 1.8));
            line(vec2(0.0, 1.8), vec2(0.0, 8.0));
        }
        Icon::Close => {
            line(vec2(-5.0, -5.0), vec2(5.0, 5.0));
            line(vec2(5.0, -5.0), vec2(-5.0, 5.0));
        }
    }
    response.on_hover_text(name)
}
