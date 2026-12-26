//! Cross-platform coordination for inbound external OS drag-and-drop.
//!
//! Platform backends (such as `gpui_windows` OLE `IDropTarget`) call the
//! dispatch hooks around `FileDropEvent::{Entered, Pending, Submit, Exited}` so
//! applications can:
//! - read which drop effects the external drag source allows (`Copy`/`Move`/`Link`),
//! - know whether the drag was started with the right mouse button, and
//! - report the winning [`ExternalDropEffect`] (`None` = rejected) back to the
//!   OS cursor and `IDropTargetHelper`.

use std::cell::Cell;

/// Drop effect communicated to the OS during an external drag (`DROPEFFECT_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalDropEffect {
    /// Copy the dragged items (`DROPEFFECT_COPY`).
    Copy,
    /// Move the dragged items (`DROPEFFECT_MOVE`).
    Move,
    /// Create a link/shortcut to the dragged items (`DROPEFFECT_LINK`).
    Link,
}

/// Drop effects permitted by the external drag source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExternalDropAllowed {
    /// Whether copying is permitted.
    pub copy: bool,
    /// Whether moving is permitted.
    pub move_: bool,
    /// Whether linking is permitted.
    pub link: bool,
}

impl ExternalDropAllowed {
    /// Permits copy, move, and link effects.
    pub const ALL: Self = Self {
        copy: true,
        move_: true,
        link: true,
    };

    /// Permits only copy effects.
    pub const COPY_ONLY: Self = Self {
        copy: true,
        move_: false,
        link: false,
    };

    /// Returns `true` if `effect` is allowed by this mask.
    pub const fn allows(self, effect: ExternalDropEffect) -> bool {
        match effect {
            ExternalDropEffect::Copy => self.copy,
            ExternalDropEffect::Move => self.move_,
            ExternalDropEffect::Link => self.link,
        }
    }
}

impl Default for ExternalDropAllowed {
    fn default() -> Self {
        Self::ALL
    }
}

thread_local! {
    /// `None` = unanswered (backend falls back to `COPY` masked by allowed),
    /// `Some(None)` = explicitly rejected (`DROPEFFECT_NONE`),
    /// `Some(Some(effect))` = explicitly requested effect.
    static ANSWER: Cell<Option<Option<ExternalDropEffect>>> = const { Cell::new(None) };
    static ALLOWED: Cell<ExternalDropAllowed> = const { Cell::new(ExternalDropAllowed::ALL) };
    static RIGHT_BUTTON: Cell<bool> = const { Cell::new(false) };
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
}

/// Reports what dropping at the current pointer position will do (`None` = reject).
///
/// Called by the app/runtime inside `on_drag_move::<ExternalPaths>`. The last
/// call during a single dispatch wins. Outside an external drag dispatch this is
/// a no-op that will be cleared before the next dispatch.
pub fn set_drop_effect(effect: Option<ExternalDropEffect>) {
    if ACTIVE.with(Cell::get) {
        ANSWER.with(|cell| cell.set(Some(effect)));
    }
}

/// Returns the drop effects allowed by the external drag source (defaults to `ALL`).
pub fn allowed_effects() -> ExternalDropAllowed {
    ALLOWED.with(Cell::get)
}

/// Returns whether the external drag source allows `effect`.
pub fn drop_allows(effect: ExternalDropEffect) -> bool {
    ALLOWED.with(|cell| cell.get().allows(effect))
}

/// Returns `true` when the active external drag was initiated with the right mouse button.
pub fn dragged_with_right_button() -> bool {
    RIGHT_BUTTON.with(Cell::get)
}

/// Platform backend hook: called immediately before dispatching a `FileDropEvent`.
pub fn begin_external_drag_dispatch(allowed: ExternalDropAllowed, right_button: bool) {
    ACTIVE.with(|cell| cell.set(true));
    ALLOWED.with(|cell| cell.set(allowed));
    RIGHT_BUTTON.with(|cell| cell.set(right_button));
    ANSWER.with(|cell| cell.set(None));
}

/// Platform backend hook: called immediately after dispatching a `FileDropEvent`
/// to retrieve the app's chosen effect (`None` if no target answered).
pub fn finish_external_drag_dispatch() -> Option<Option<ExternalDropEffect>> {
    ACTIVE.with(|cell| cell.set(false));
    ANSWER.with(|cell| cell.replace(None))
}

/// Platform backend hook: resets external drag metadata on `DragLeave` / after `Drop`.
pub fn clear_external_drag() {
    ACTIVE.with(|cell| cell.set(false));
    ANSWER.with(|cell| cell.set(None));
    ALLOWED.with(|cell| cell.set(ExternalDropAllowed::ALL));
    RIGHT_BUTTON.with(|cell| cell.set(false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_drop_dispatch_tracks_allowed_button_and_answer() {
        clear_external_drag();
        assert!(drop_allows(ExternalDropEffect::Move));
        assert!(!dragged_with_right_button());

        // Calls outside dispatch are ignored.
        set_drop_effect(Some(ExternalDropEffect::Link));
        assert_eq!(finish_external_drag_dispatch(), None);

        begin_external_drag_dispatch(ExternalDropAllowed::COPY_ONLY, true);
        assert!(drop_allows(ExternalDropEffect::Copy));
        assert!(!drop_allows(ExternalDropEffect::Move));
        assert!(dragged_with_right_button());

        set_drop_effect(Some(ExternalDropEffect::Copy));
        assert_eq!(
            finish_external_drag_dispatch(),
            Some(Some(ExternalDropEffect::Copy))
        );

        begin_external_drag_dispatch(ExternalDropAllowed::ALL, false);
        set_drop_effect(None);
        assert_eq!(finish_external_drag_dispatch(), Some(None));

        clear_external_drag();
        assert!(!dragged_with_right_button());
        assert_eq!(allowed_effects(), ExternalDropAllowed::ALL);
    }
}
