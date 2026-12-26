# GPUI-CE Local Fork Changelog

- **Upstream Repository:** https://github.com/gpui-ce/gpui-ce.git
- **Upstream Base Commit:** `7b7813b15e17ecb1ab5a83ba68b87697f5f8d3db`
- **Local Fork Path:** `C:\Users\Win\Documents\GitHub\gpui-ce` (branch `main`)

The previous `tessera-patches` branch was removed. Only the minimal, actively used patches remain:

## Applied Patches

1. **Patch A — Deterministic Software Rendering & Scale Factor (`gpui_windows`)**
   - `crates/gpui_windows/src/directx_devices.rs`: `GPUI_FORCE_WARP=1` forces D3D11 WARP software rendering.
   - `crates/gpui_windows/src/window.rs`: `GPUI_FORCE_SCALE_FACTOR=<f32>` overrides initial DPI scale factor.

2. **Patch B — Virtualizable Animation Clock (`gpui`)**
   - `crates/gpui/src/animation_clock.rs`: Zero-cost `Instant::now()` outside `test`/`test-support`; pause/advance/resume virtual clock under `test`/`test-support`.
   - Wired through `style_transitions.rs`, `transition.rs`, `elements/animation.rs`, and exported in `gpui.rs`.

3. **Patch C — Public Semantic Debug Info & Resolved Style (`gpui`)**
   - `crates/gpui/src/window/a11y/debug.rs`, `window/a11y.rs`, `elements/div.rs`, `window.rs`, `gpui.rs`:
     Exposes `A11yNodeDebugInfo`, `ResolvedNodeStyle`, `Window::a11y_node_debug_info`, and `Window::a11y_node_style` under `#[cfg(any(test, feature = "test-support"))]`.

4. **Patch D — Ungated `render_to_image` & `GPUI_LOG_LEAKS_ONLY`**
   - `crates/gpui/src/platform.rs`, `window.rs`, `crates/gpui_windows/src/directx_renderer.rs`, `window.rs`: Makes `render_to_image` available to `debug-bridge` screenshot capture.
   - `crates/gpui/src/app/entity_map.rs`: Supports `GPUI_LOG_LEAKS_ONLY` env var to log leaked handles instead of panicking during shutdown tests.

5. **Patch E — Extended `aria_*` attributes (`gpui`)**
   - `crates/gpui/src/element.rs`, `elements/div.rs`, `gpui.rs`, `window.rs`, `window/a11y.rs`:
     Added `aria_invalid`, `aria_live`, `aria_modal`, etc., and dangling relation tracking (cherry-picked from `6e2f96025d`, actively used by `shadcn-gpui` inputs/dialogs/toasts).

6. **Patch F — Inbound OLE external drag modifiers & `DROPEFFECT` (`gpui`, `gpui_windows`)**
   - `crates/gpui/src/external_drop.rs` (exported in `gpui.rs`): Cross-platform thread-local bridge for `ExternalDropEffect`, `ExternalDropAllowed`, `set_drop_effect`, `drop_allows`, and `dragged_with_right_button`.
   - `crates/gpui_windows/src/window.rs`: `WindowsDragDropHandler_Impl` now dispatches `ModifiersChanged` from OLE `grfKeyState` before each `FileDropEvent`, exposes `allowed_effects` and `right_button`, and resolves `*pdweffect` from the app's answer (defaulting to `DROPEFFECT_COPY` masked by `allowed` when unanswered).
