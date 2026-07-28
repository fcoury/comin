//! A ratatui widget that renders the OpenAI Codex Micro macropad in 11
//! terminal lines: six frosted agent keys with RGB status LEDs, the rotary
//! dial, joystick, command keys, and a navigable selection.
//!
//! Embed it with:
//!
//! ```ignore
//! frame.render_stateful_widget(CodexMicroWidget::new(), area, &mut app.device);
//! ```

pub mod device;
pub mod layout;
pub mod widget;

pub use device::{CodexMicro, ControlId, DialLevel, JoyDir, LedState, NavDir};
pub use layout::{DEVICE_HEIGHT, DEVICE_WIDTH};
pub use widget::CodexMicroWidget;
