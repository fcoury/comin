//! ratatui renderer for the Codex Micro device art.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::StatefulWidget;

use crate::device::{CodexMicro, ControlId, DialLevel, LedState};
use crate::layout::{
    self, GlyphSet, KeyKind, ASCII_GLYPHS, DEVICE_HEIGHT, DEVICE_WIDTH, DIAL_LABEL, JOY_LABEL,
    KEYS, SENSOR_POS, UNICODE_GLYPHS,
};

// Palette — the single place colors live. Truecolor only: `Color::Rgb` is not
// downconverted on 256-color terminals (layout stays intact, colors shift).
// Swap this block for a `Color::Indexed` theme if that ever matters.
const CASE_GLOW_DEFAULT: Color = Color::Rgb(0, 170, 120); // product green
const GLOW_THINKING: Color = Color::Rgb(90, 150, 255);
const GLOW_NEEDS_INPUT: Color = Color::Rgb(255, 180, 60);
const GLOW_ERROR: Color = Color::Rgb(255, 90, 90);
const ACCENT: Color = Color::Rgb(80, 220, 255); // selection (not amber: avoids NeedsInput clash)
const KEY_BORDER: Color = Color::Rgb(140, 140, 150);
const LABEL: Color = Color::Rgb(120, 120, 130);
const ICON: Color = Color::Rgb(210, 210, 215);
const LED_IDLE: Color = Color::Rgb(230, 230, 230);
const LED_DONE: Color = Color::Rgb(80, 220, 120);
const LED_OFF: Color = Color::Rgb(90, 90, 95);

fn led_color(state: LedState) -> Color {
    match state {
        LedState::Off => LED_OFF,
        LedState::Idle => LED_IDLE,
        LedState::Thinking => GLOW_THINKING,
        LedState::Done => LED_DONE,
        LedState::NeedsInput => GLOW_NEEDS_INPUT,
        LedState::Error => GLOW_ERROR,
    }
}

/// Dial glyph brightness ramps with the reasoning level.
fn dial_color(level: DialLevel) -> Color {
    match level {
        DialLevel::Low => Color::Rgb(150, 150, 155),
        DialLevel::Med => Color::Rgb(185, 185, 190),
        DialLevel::High => Color::Rgb(220, 220, 225),
        DialLevel::XHigh => Color::Rgb(255, 255, 255),
    }
}

fn glow_color(state: &CodexMicro) -> Color {
    match state.case_glow() {
        Some(LedState::Error) => GLOW_ERROR,
        Some(LedState::NeedsInput) => GLOW_NEEDS_INPUT,
        Some(LedState::Thinking) => GLOW_THINKING,
        _ => CASE_GLOW_DEFAULT,
    }
}

/// Renders a [`CodexMicro`] as an 11-line, 27-column device. Render-only
/// options live here; long-lived state stays in the `CodexMicro` passed to
/// [`StatefulWidget::render`].
#[derive(Debug, Clone, Copy, Default)]
pub struct CodexMicroWidget {
    ascii: bool,
}

impl CodexMicroWidget {
    pub fn new() -> Self {
        Self::default()
    }

    /// Use the pure-ASCII icon set (box-drawing borders stay Unicode).
    pub fn ascii(mut self, on: bool) -> Self {
        self.ascii = on;
        self
    }

    fn glyphs(&self) -> &'static GlyphSet {
        if self.ascii {
            &ASCII_GLYPHS
        } else {
            &UNICODE_GLYPHS
        }
    }
}

impl StatefulWidget for CodexMicroWidget {
    type State = CodexMicro;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut CodexMicro) {
        if area.width < DEVICE_WIDTH || area.height < DEVICE_HEIGHT {
            return;
        }
        let (ox, oy) = (area.x, area.y);
        let g = self.glyphs();

        // 1. Clear the device rect so the widget is safe over dirty buffers.
        let blank = " ".repeat(DEVICE_WIDTH as usize);
        for y in 0..DEVICE_HEIGHT {
            buf.set_string(ox, oy + y, &blank, Style::reset());
        }

        // 2. Case frame, tinted by the most urgent agent LED (the RGB edge glow).
        let glow = Style::new().fg(glow_color(state));
        let horiz = "─".repeat((DEVICE_WIDTH - 2) as usize);
        buf.set_string(ox, oy, format!("╭{horiz}╮"), glow);
        for y in 1..DEVICE_HEIGHT - 1 {
            buf.set_string(ox, oy + y, "│", glow);
            buf.set_string(ox + DEVICE_WIDTH - 1, oy + y, "│", glow);
        }
        buf.set_string(ox, oy + DEVICE_HEIGHT - 1, format!("╰{horiz}╯"), glow);

        // 3. Keycap boxes (open-bottom except the last row).
        let border = Style::new().fg(KEY_BORDER);
        for key in &KEYS {
            if key.kind == KeyKind::Naked {
                continue;
            }
            draw_box(
                buf,
                ox + key.x,
                oy + key.y,
                key.w,
                key.kind == KeyKind::CapClosed,
                false,
                border,
            );
        }

        // 4. Naked controls, labels, touch sensor.
        let label = Style::new().fg(LABEL);
        let dial = layout::geom(ControlId::Dial);
        buf.set_string(
            ox + dial.icon_x,
            oy + dial.icon_y(),
            g.dial,
            Style::new().fg(dial_color(state.dial)),
        );
        buf.set_string(ox + DIAL_LABEL.1, oy + DIAL_LABEL.2, DIAL_LABEL.0, label);
        let joy = layout::geom(ControlId::Joystick);
        buf.set_string(
            ox + joy.icon_x,
            oy + joy.icon_y(),
            g.joy[state.joystick as usize],
            Style::new().fg(ICON),
        );
        buf.set_string(ox + JOY_LABEL.1, oy + JOY_LABEL.2, JOY_LABEL.0, label);
        buf.set_string(ox + SENSOR_POS.0, oy + SENSOR_POS.1, g.sensor, label);

        // 5. Icons / LEDs into the keycap interiors.
        let icon = Style::new().fg(ICON);
        for key in &KEYS {
            let (x, y) = (ox + key.icon_x, oy + key.icon_y());
            match key.id {
                ControlId::Agent(i) => {
                    let led = state.agents[i as usize];
                    let glyph = if led == LedState::Off { g.led_off } else { g.led_on };
                    buf.set_string(x, y, glyph, Style::new().fg(led_color(led)));
                }
                ControlId::Fast => buf.set_string(x, y, g.fast, icon),
                ControlId::Approve => buf.set_string(x, y, g.approve, icon),
                ControlId::Decline => buf.set_string(x, y, g.decline, icon),
                ControlId::Continue => buf.set_string(x, y, g.cont, icon),
                ControlId::Ptt => buf.set_string(x, y, g.ptt, icon),
                ControlId::Send => buf.set_string(x, y, g.send, icon),
                ControlId::Dial | ControlId::Joystick => {} // drawn above
            }
        }

        // 6. Selection overlay — drawn last so its cells win. For keycaps the
        // heavy border overwrites the shared separator line above the key.
        let sel = layout::geom(state.selected);
        let accent = Style::new().fg(ACCENT);
        match sel.kind {
            KeyKind::Naked => {
                // Style-only recolor (symbols untouched, so the default-state
                // render is exactly the approved art).
                let r = Rect::new(ox + sel.x, oy + sel.y, sel.w, 2);
                buf.set_style(r, accent.add_modifier(Modifier::BOLD));
            }
            KeyKind::Cap | KeyKind::CapClosed => {
                draw_box(
                    buf,
                    ox + sel.x,
                    oy + sel.y,
                    sel.w,
                    sel.kind == KeyKind::CapClosed,
                    true,
                    accent,
                );
                let iw = if sel.id == ControlId::Ptt { 3 } else { 1 };
                let r = Rect::new(ox + sel.icon_x, oy + sel.icon_y(), iw, 1);
                buf.set_style(r, Style::new().add_modifier(Modifier::BOLD));
            }
        }

        // 7. Momentary-press flash: reverse video over the key interior.
        if let Some(id) = state.pressed {
            let k = layout::geom(id);
            let r = Rect::new(ox + k.x + 1, oy + k.icon_y(), k.w - 2, 1);
            buf.set_style(r, Style::new().add_modifier(Modifier::REVERSED));
        }
    }
}

/// One keycap box. `heavy` is the selection style; `closed` adds a bottom border.
fn draw_box(buf: &mut Buffer, x: u16, y: u16, w: u16, closed: bool, heavy: bool, style: Style) {
    let (tl, tr, bl, br, h, v) = if heavy {
        ("┏", "┓", "┗", "┛", "━", "┃")
    } else {
        ("╭", "╮", "╰", "╯", "─", "│")
    };
    let horiz = h.repeat((w - 2) as usize);
    buf.set_string(x, y, format!("{tl}{horiz}{tr}"), style);
    buf.set_string(x, y + 1, v, style);
    buf.set_string(x + w - 1, y + 1, v, style);
    if closed {
        buf.set_string(x, y + 2, format!("{bl}{horiz}{br}"), style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render into a buffer and return the symbols only — styles are
    /// deliberately excluded so recoloring never breaks the art tests.
    fn render_lines(state: &mut CodexMicro, widget: CodexMicroWidget) -> Vec<String> {
        let area = Rect::new(0, 0, DEVICE_WIDTH, DEVICE_HEIGHT);
        let mut buf = Buffer::empty(area);
        widget.render(area, &mut buf, state);
        (0..DEVICE_HEIGHT)
            .map(|y| (0..DEVICE_WIDTH).map(|x| buf[(x, y)].symbol()).collect())
            .collect()
    }

    #[test]
    fn renders_approved_art() {
        // Default state: agents Idle, joystick neutral, selection on the dial
        // (a Naked control → style-only highlight), so the symbols are exactly
        // the approved art.
        let lines = render_lines(&mut CodexMicro::default(), CodexMicroWidget::new());
        let expected = [
            "╭─────────────────────────╮",
            "│  (◉)  ╭───╮ ╭───╮  {✛}  │",
            "│ dial  │ ◍ │ │ ◍ │  joy  │",
            "│ ╭───╮ ╭───╮ ╭───╮ ╭───╮ │",
            "│ │ ◍ │ │ ◍ │ │ ◍ │ │ ◍ │ │",
            "│ ╭───╮ ╭───╮ ╭───╮ ╭───╮ │",
            "│ │ ↯ │ │ ✓ │ │ ✗ │ │ ⇗ │ │",
            "│       ╭─────────╮ ╭───╮ │",
            "│   ⏺   │   PTT   │ │ » │ │",
            "│       ╰─────────╯ ╰───╯ │",
            "╰─────────────────────────╯",
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn off_led_renders_hollow() {
        let mut state = CodexMicro::default();
        state.agents[0] = LedState::Off;
        let lines = render_lines(&mut state, CodexMicroWidget::new());
        assert_eq!(lines[2], "│ dial  │ ○ │ │ ◍ │  joy  │");
    }

    #[test]
    fn selection_heavy_border_replaces_shared_separator() {
        let mut state = CodexMicro::default();
        state.selected = ControlId::Approve; // row 2 col 1: x=8, y=5
        let lines = render_lines(&mut state, CodexMicroWidget::new());
        assert_eq!(lines[5], "│ ╭───╮ ┏━━━┓ ╭───╮ ╭───╮ │");
        assert_eq!(lines[6], "│ │ ↯ │ ┃ ✓ ┃ │ ✗ │ │ ⇗ │ │");
        // The row above is untouched.
        assert_eq!(lines[4], "│ │ ◍ │ │ ◍ │ │ ◍ │ │ ◍ │ │");
    }

    #[test]
    fn closed_key_selection_draws_full_heavy_box() {
        let mut state = CodexMicro::default();
        state.selected = ControlId::Send;
        let lines = render_lines(&mut state, CodexMicroWidget::new());
        assert_eq!(lines[7], "│       ╭─────────╮ ┏━━━┓ │");
        assert_eq!(lines[8], "│   ⏺   │   PTT   │ ┃ » ┃ │");
        assert_eq!(lines[9], "│       ╰─────────╯ ┗━━━┛ │");
    }

    #[test]
    fn ascii_mode_same_geometry() {
        let lines = render_lines(&mut CodexMicro::default(), CodexMicroWidget::new().ascii(true));
        assert_eq!(lines[1], "│  (*)  ╭───╮ ╭───╮  {+}  │");
        assert_eq!(lines[6], "│ │ ! │ │ + │ │ x │ │ ^ │ │");
        // Every line still exactly DEVICE_WIDTH cells of width-1 symbols.
        assert!(lines.iter().all(|l| l.chars().count() == DEVICE_WIDTH as usize));
    }

    #[test]
    fn small_area_renders_nothing() {
        let area = Rect::new(0, 0, 10, 5);
        let mut buf = Buffer::empty(area);
        CodexMicroWidget::new().render(area, &mut buf, &mut CodexMicro::default());
        assert_eq!(buf, Buffer::empty(area));
    }
}
