//! Pure-data model of the Codex Micro device state.
//!
//! No ratatui types live here: the model is renderer-agnostic so it can be
//! embedded in any app (or tested without a terminal).

use crate::layout::{self, KeyGeom};

/// LED status of one frosted Agent Key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LedState {
    /// No chat assigned to this key.
    Off,
    #[default]
    Idle,
    Thinking,
    Done,
    NeedsInput,
    Error,
}

impl LedState {
    /// Cycle to the next state (Off → Idle → Thinking → Done → NeedsInput → Error → Off).
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Idle,
            Self::Idle => Self::Thinking,
            Self::Thinking => Self::Done,
            Self::Done => Self::NeedsInput,
            Self::NeedsInput => Self::Error,
            Self::Error => Self::Off,
        }
    }

    /// How strongly this state should pull the case glow: Error > NeedsInput > Thinking.
    pub fn urgency(self) -> u8 {
        match self {
            Self::Error => 3,
            Self::NeedsInput => 2,
            Self::Thinking => 1,
            _ => 0,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Idle => "idle",
            Self::Thinking => "thinking",
            Self::Done => "done",
            Self::NeedsInput => "needs input",
            Self::Error => "error",
        }
    }
}

/// Reasoning level selected by the rotary dial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialLevel {
    Low,
    #[default]
    Med,
    High,
    XHigh,
}

impl DialLevel {
    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Med,
            Self::Med => Self::High,
            Self::High => Self::XHigh,
            Self::XHigh => Self::Low,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Med => "med",
            Self::High => "high",
            Self::XHigh => "xhigh",
        }
    }
}

/// Joystick position. Discriminant order matches the glyph tables in [`crate::layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JoyDir {
    #[default]
    Neutral,
    Up,
    Right,
    Down,
    Left,
}

impl JoyDir {
    pub fn next(self) -> Self {
        match self {
            Self::Neutral => Self::Up,
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Neutral,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Up => "up",
            Self::Right => "right",
            Self::Down => "down",
            Self::Left => "left",
        }
    }
}

/// Every selectable control on the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlId {
    Dial,
    /// Frosted agent key, index 0..=5.
    Agent(u8),
    Joystick,
    Fast,
    Approve,
    Decline,
    Continue,
    Ptt,
    Send,
}

impl ControlId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dial => "Dial",
            Self::Agent(0) => "Agent 1",
            Self::Agent(1) => "Agent 2",
            Self::Agent(2) => "Agent 3",
            Self::Agent(3) => "Agent 4",
            Self::Agent(4) => "Agent 5",
            Self::Agent(_) => "Agent",
            Self::Joystick => "Joystick",
            Self::Fast => "Fast mode",
            Self::Approve => "Approve",
            Self::Decline => "Decline",
            Self::Continue => "Continue in new chat",
            Self::Ptt => "Push-to-talk",
            Self::Send => "Send",
        }
    }

    /// Momentary keys flash on press instead of holding a toggled state.
    pub fn is_momentary(self) -> bool {
        matches!(
            self,
            Self::Fast | Self::Approve | Self::Decline | Self::Continue | Self::Ptt | Self::Send
        )
    }
}

/// Direction of a selection move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavDir {
    Up,
    Down,
    Left,
    Right,
}

/// Full device state: agent LEDs, dial, joystick, and the UI selection.
#[derive(Debug, Clone)]
pub struct CodexMicro {
    pub agents: [LedState; 6],
    pub dial: DialLevel,
    pub joystick: JoyDir,
    pub selected: ControlId,
    /// Momentary-press latch; the embedding app decides when to clear it
    /// (the model deliberately holds no `Instant`, keeping renders deterministic).
    pub pressed: Option<ControlId>,
    /// Column memory for vertical navigation across ragged rows.
    preferred_col: u8,
}

impl Default for CodexMicro {
    fn default() -> Self {
        Self {
            agents: [LedState::Idle; 6],
            dial: DialLevel::default(),
            joystick: JoyDir::default(),
            selected: ControlId::Dial,
            pressed: None,
            preferred_col: 0,
        }
    }
}

impl CodexMicro {
    /// Move the selection one step in `dir`, clamped at the device edges.
    ///
    /// Horizontal moves update the preferred column; vertical moves keep it, so
    /// e.g. Decline → Down (PTT, which spans two columns) → Up returns to Decline.
    pub fn select_move(&mut self, dir: NavDir) {
        let cur = layout::geom(self.selected);
        match dir {
            NavDir::Left | NavDir::Right => {
                let row: Vec<&KeyGeom> = layout::nav_row(cur.row).collect();
                let idx = row
                    .iter()
                    .position(|g| g.id == self.selected)
                    .expect("selected control present in its nav row");
                let idx = match dir {
                    NavDir::Left => idx.saturating_sub(1),
                    _ => (idx + 1).min(row.len() - 1),
                };
                self.selected = row[idx].id;
                self.preferred_col = row[idx].col_lo;
            }
            NavDir::Up | NavDir::Down => {
                let target = match dir {
                    NavDir::Up => cur.row.saturating_sub(1),
                    _ => (cur.row + 1).min(layout::MAX_NAV_ROW),
                };
                if target == cur.row {
                    return;
                }
                let col = self.preferred_col;
                let best = layout::nav_row(target)
                    .min_by_key(|g| span_distance(g, col))
                    .expect("nav rows are never empty");
                self.selected = best.id;
            }
        }
    }

    /// Activate the selected control. Returns `true` if a momentary key was
    /// pressed — the caller should schedule a [`Self::clear_pressed`].
    pub fn activate_selected(&mut self) -> bool {
        match self.selected {
            ControlId::Dial => {
                self.dial = self.dial.next();
                false
            }
            ControlId::Agent(i) => {
                self.cycle_agent(i as usize);
                false
            }
            ControlId::Joystick => {
                self.joystick = self.joystick.next();
                false
            }
            id => {
                self.pressed = Some(id);
                true
            }
        }
    }

    pub fn clear_pressed(&mut self) {
        self.pressed = None;
    }

    /// Select agent key `idx` (0..=5) directly.
    pub fn select_agent(&mut self, idx: usize) {
        if idx < self.agents.len() {
            self.selected = ControlId::Agent(idx as u8);
            self.preferred_col = layout::geom(self.selected).col_lo;
        }
    }

    /// Cycle the LED of agent key `idx` (0..=5).
    pub fn cycle_agent(&mut self, idx: usize) {
        if let Some(led) = self.agents.get_mut(idx) {
            *led = led.next();
        }
    }

    /// Most urgent agent LED (Error > NeedsInput > Thinking), if any — drives
    /// the case glow color. `None` means the default glow.
    pub fn case_glow(&self) -> Option<LedState> {
        self.agents
            .iter()
            .copied()
            .filter(|led| led.urgency() > 0)
            .max_by_key(|led| led.urgency())
    }

    /// One-line description of the current selection for a status bar.
    pub fn status_line(&self) -> String {
        match self.selected {
            ControlId::Dial => format!("Dial — reasoning: {}", self.dial.name()),
            ControlId::Agent(i) => format!(
                "{} — LED: {}",
                self.selected.name(),
                self.agents[i as usize].name()
            ),
            ControlId::Joystick => format!("Joystick — {}", self.joystick.name()),
            id => id.name().to_string(),
        }
    }
}

/// Distance from `col` to the control's inclusive column span (0 if inside).
fn span_distance(g: &KeyGeom, col: u8) -> u8 {
    if col < g.col_lo {
        g.col_lo - col
    } else {
        col.saturating_sub(g.col_hi)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ControlId::*;
    use NavDir::{Down, Left, Right, Up};

    #[test]
    fn navigation_across_ragged_rows() {
        let mut d = CodexMicro::default();
        assert_eq!(d.selected, Dial);

        d.select_move(Down);
        assert_eq!(d.selected, Agent(2));
        d.select_move(Down);
        assert_eq!(d.selected, Fast);
        d.select_move(Down);
        assert_eq!(d.selected, Ptt); // col 0 → nearest span (1..=2)
        d.select_move(Down);
        assert_eq!(d.selected, Ptt); // clamped, no wrap
        d.select_move(Up);
        assert_eq!(d.selected, Fast); // preferred_col=0 preserved

        d.select_move(Right);
        d.select_move(Right);
        assert_eq!(d.selected, Decline);
        d.select_move(Down);
        assert_eq!(d.selected, Ptt);
        d.select_move(Up);
        assert_eq!(d.selected, Decline); // NOT Approve: column memory

        d.select_move(Down);
        d.select_move(Right);
        assert_eq!(d.selected, Send);
        d.select_move(Up);
        assert_eq!(d.selected, Continue); // col 3 chain up the right edge
        d.select_move(Up);
        assert_eq!(d.selected, Agent(5));
        d.select_move(Up);
        assert_eq!(d.selected, Joystick);
    }

    #[test]
    fn horizontal_clamps_and_column_memory_updates() {
        let mut d = CodexMicro::default();
        d.select_move(Left);
        assert_eq!(d.selected, Dial); // clamped at left edge
        d.select_move(Right);
        assert_eq!(d.selected, Agent(0));
        d.select_move(Down);
        assert_eq!(d.selected, Agent(3)); // preferred_col followed horizontal move
    }

    #[test]
    fn activation_semantics() {
        let mut d = CodexMicro::default();

        // Dial and agents are toggles, not momentary.
        assert!(!d.activate_selected());
        assert_eq!(d.dial, DialLevel::High);

        d.select_agent(0);
        assert!(!d.activate_selected());
        assert_eq!(d.agents[0], LedState::Thinking);
        assert_eq!(d.case_glow(), Some(LedState::Thinking));
        d.cycle_agent(1); // Idle → Thinking
        d.cycle_agent(1); // Thinking → Done
        d.cycle_agent(1); // Done → NeedsInput
        assert_eq!(d.case_glow(), Some(LedState::NeedsInput));

        // Momentary key latches `pressed` until cleared.
        d.selected = ControlId::Approve;
        assert!(d.activate_selected());
        assert_eq!(d.pressed, Some(ControlId::Approve));
        d.clear_pressed();
        assert_eq!(d.pressed, None);
    }
}
