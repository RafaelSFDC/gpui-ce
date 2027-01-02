# GPUI-CE Local Fork Changelog

- **Upstream Repository:** https://github.com/gpui-ce/gpui-ce.git
- **Upstream Base Commit:** `7b7813b15e17ecb1ab5a83ba68b87697f5f8d3db`
- **Local Fork Path:** `../gpui-ce` (sibling checkout, branch `main`)

The previous `tessera-patches` branch was removed. Only the minimal, actively used patches remain:

## Applied Patches

1. **Patch A — Deterministic Software Rendering & Scale Factor (`gpui_windows`)**
   - `crates/gpui_windows/src/directx_devices.rs`: `GPUI_FORCE_WARP=1` forces D3D11 WARP software rendering.
   - `crates/gpui_windows/src/window.rs`: `GPUI_FORCE_SCALE_FACTOR=<f32>` overrides initial DPI scale factor.

2. **Patch B — Virtualizable Animation Clock (`gpui`)**
   - `crates/gpui/src/animation_clock.rs`: Zero-cost `Instant::now()` outside `test`/`inspect` (implied by `test-support`); pause/advance/resume virtual clock under `test`/`inspect` (see Patch M).
   - Wired through `style_transitions.rs`, `transition.rs`, `elements/animation.rs`, and exported in `gpui.rs`.

3. **Patch C — Public Semantic Debug Info & Resolved Style (`gpui`)**
   - `crates/gpui/src/window/a11y/debug.rs`, `window/a11y.rs`, `elements/div.rs`, `window.rs`, `gpui.rs`:
     Exposes `A11yNodeDebugInfo`, `ResolvedNodeStyle`, `Window::a11y_node_debug_info`, and `Window::a11y_node_style` under `#[cfg(any(test, feature = "inspect"))]` (implied by `test-support`, see Patch M).

4. **Patch D — Ungated `render_to_image` & `GPUI_LOG_LEAKS_ONLY`**
   - `crates/gpui/src/platform.rs`, `window.rs`, `crates/gpui_windows/src/directx_renderer.rs`, `window.rs`: Makes `render_to_image` available to `test-driver` screenshot capture.
   - `crates/gpui/src/app/entity_map.rs`: Supports `GPUI_LOG_LEAKS_ONLY` env var to log leaked handles instead of panicking during shutdown tests.

5. **Patch E — Extended `aria_*` attributes (`gpui`)**
   - `crates/gpui/src/element.rs`, `elements/div.rs`, `gpui.rs`, `window.rs`, `window/a11y.rs`:
     Added `aria_invalid`, `aria_live`, `aria_modal`, etc., and dangling relation tracking (cherry-picked from `6e2f96025d`, actively used by `shadcn-gpui` inputs/dialogs/toasts).

6. **Patch F — Inbound OLE external drag modifiers & `DROPEFFECT` (`gpui`, `gpui_windows`)**
   - `crates/gpui/src/external_drop.rs` (exported in `gpui.rs`): Cross-platform thread-local bridge for `ExternalDropEffect`, `ExternalDropAllowed`, `set_drop_effect`, `drop_allows`, and `dragged_with_right_button`.
   - `crates/gpui_windows/src/window.rs`: `WindowsDragDropHandler_Impl` now dispatches `ModifiersChanged` from OLE `grfKeyState` before each `FileDropEvent`, exposes `allowed_effects` and `right_button`, and resolves `*pdweffect` from the app's answer (defaulting to `DROPEFFECT_COPY` masked by `allowed` when unanswered).

7. **Patch G — Wave 1 Downstream Ergonomics (`gpui`, `gpui_windows`)**
   - `crates/gpui/src/assets.rs`: Added `RenderImage::from_bgra` and `RenderImage::from_rgba` (with bounds-checked R↔B swap).
   - `crates/gpui/src/platform.rs`: Added `ImageFormat::guess` (magic bytes + SVG fallback), `Image::from_bytes_auto`, `AtlasKey::PolychromeSvg`, `WindowOptions`/`WindowParams` fields `no_activate` and `always_on_top`, and `PlatformWindow::{is_visible, is_minimized, set_bounds, set_no_activate, set_click_through, set_always_on_top}` defaults.
   - `crates/gpui/src/svg_renderer.rs`, `crates/gpui/src/window.rs`, `crates/gpui/src/elements/svg.rs`: Added `svg().preserve_colors(true)` backed by `SvgRenderer::render_polychrome` and `Window::paint_polychrome_svg`.
   - `crates/gpui/src/window.rs`: Exposed `Window::{is_visible, is_minimized, set_bounds, set_no_activate, set_click_through, set_always_on_top}` and `#[cfg(target_os = "windows")] Window::hwnd`.
   - `crates/gpui/src/prelude.rs`: Re-exported `ColorExt`.
   - `crates/gpui_windows/src/platform.rs`: Enabled `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2` on non-headless startup.
   - `crates/gpui_windows/src/window.rs`: Applied `no_activate` / `always_on_top` styles on creation and implemented re-entrancy-safe `is_visible`, `is_minimized`, `set_bounds`, `set_no_activate`, `set_click_through`, and `set_always_on_top`.
   - `crates/gpui_windows/src/events.rs`: Handled `WM_NCRBUTTONUP` on `HTCAPTION` by opening the native Windows system menu asynchronously via `GetSystemMenu` + `TrackPopupMenu`.

8. **Patch H — Wave 5 Polish (`gpui`)**
   - `crates/gpui/src/elements/uniform_list.rs`: Added `UniformListScrollHandle::{offset, max_offset, base_handle}`, ungated `logical_scroll_top_index`, and cleared stale `last_item_size` when `item_count == 0`.
   - `crates/gpui/src/external_drop.rs`: Documented all public variants/fields/methods to eliminate the remaining `missing_docs` warnings.

9. **Patch I — Agent Observability & Settlement Hooks (`gpui`)**
   - `crates/gpui/src/window/a11y/debug.rs`, `window/a11y.rs`, `elements/div.rs`, `window.rs`, `gpui.rs`:
     Added `ResolvedNodeLayout`, `Window::a11y_node_layout`, `HitboxId::as_u64`, `Frame::hitbox_a11y_nodes`, `HitTestPointResult`, and `Window::hit_test_point` under `#[cfg(any(test, feature = "inspect"))]` (implied by `test-support`, see Patch M).
   - `crates/gpui/src/window.rs`, `gpui.rs`:
     Added `WindowSettlement`, `Window::settlement`, and `Window::is_settled` for deterministic frame quiescence waits.

10. **Patch J — Accurate `window_decorations()` on Windows (`gpui_windows`)**
    - `crates/gpui_windows/src/window.rs`: Overrode `PlatformWindow::window_decorations()` to return `Decorations::Client { tiling: Tiling::default() }` when `self.hide_title_bar` is true (instead of falling back to the default `Decorations::Server`).

11. **Patch K — Real Clip-Rect `visible_bounds` on `ResolvedNodeLayout` (`gpui`)**
    - `crates/gpui/src/window/a11y/debug.rs`, `crates/gpui/src/elements/div.rs`: Recorded `visible_bounds: Option<Bounds<Pixels>>` by intersecting element bounds with `window.content_mask().bounds` during prepaint so semantic audits see true scroll/clip visibility even through un-roled `div().overflow_x_scroll()` containers.

12. **Patch L — Ignore Ambient OS Hover in `GPUI_FORCE_WARP=1` (`gpui_windows`)**
    - `crates/gpui_windows/src/events.rs`: Skips ambient OS `WM_MOUSEMOVE` / `WM_NCMOUSEMOVE` events when `GPUI_FORCE_WARP=1` so offscreen pixel determinism is immune to where the host cursor is parked (synthetic `test-driver` `act` events remain unaffected).

13. **Patch M — Lightweight `inspect` Feature Split (`gpui`)**
    - `crates/gpui/Cargo.toml`: Added `inspect = []` and made `test-support` imply `inspect`. Moved lightweight runtime inspection hooks (`animation_clock`, `a11y_node_debug_info`, `a11y_node_style`, `a11y_node_layout`, `hit_test_point`, `hitbox_a11y_nodes`) from `feature = "test-support"` to `feature = "inspect"` so `test-driver` no longer drags `proptest`, `leak-detection`, or the test harness into downstream builds.

14. **Patch N — Only `MouseButton::Left` Release Ends Active Drag (`gpui`)**
    - `crates/gpui/src/window.rs` & `crates/gpui/src/elements/div.rs`: `active_drag` starts exclusively on `MouseButton::Left` (`elements/div.rs`), so both `window.rs` (`active_drag` clearing) and `div.rs` (`drop_listeners` dispatch) now require `event.button == MouseButton::Left`. Releasing `Right`/`Middle` mid-drag no longer prematurely cancels or drops the drag (WPT `pointerevents`).

15. **Patch O — Button-Aware `captured_hitbox` Auto-Release (`gpui`)**
    - `crates/gpui/src/window.rs`: Track `captured_button` and `last_mouse_down_button` alongside `captured_hitbox`, add `capture_pointer_for_button`, and clear `captured_hitbox` on `MouseUpEvent` only when `captured_button.is_none_or(|b| b == mouse_up.button)`. Releasing an unrelated mouse button (e.g. `Right` during a `Left` drag/slider capture) no longer prematurely drops pointer capture.

16. **Patch P — Non-Panicking `TestPlatform` System Open / URL Scheme Stubs (`gpui`)**
    - `crates/gpui/src/platform/test/platform.rs`: Replaced `unimplemented!()` in `TestPlatform::register_url_scheme` (now `Task::ready(Ok(()))`) and `TestPlatform::open_with_system` (now a no-op) so in-process `#[gpui::test]` tests exercising file/URL open paths do not panic.

17. **Patch Q — Register `div` Keyboard Listeners Before Mouse Listeners (`gpui`)**
    - `crates/gpui/src/elements/div.rs`: Moved `self.paint_keyboard_listeners(window, cx)` before `self.paint_mouse_listeners(...)` inside `paint_content`. Because `dispatch_key_down_up_event` iterates listeners on the same node in FIFO order, previously `pending_keyboard_down` ran *before* the element's own `.on_key_down(...)`, so calling `cx.stop_propagation()` or `window.prevent_default()` on `Space`/`Enter` could not prevent `KeyUp` from synthesizing a duplicate `ClickEvent::Keyboard`. Guarded by `key_down_stop_propagation_prevents_keyup_keyboard_click`.

18. **Patch R — Decouple `gpui_ce_render` Build Script from `gpui` (`gpui_render`)**
    - `crates/gpui_render/src/shaders/interface_core.rs`, `interface.rs`, `build.rs`, `Cargo.toml`: Split the pure shader pipeline/binding definitions (`interface_core.rs`) from the runtime `gpui::*` ABI impls (`interface.rs`) so `build.rs` no longer depends on `gpui-ce`. Eliminates double-compiling `gpui-ce` and its entire dependency tree (host + target) and breaks critical-path serialization.

19. **Patch S — Target-OS-Scoped Native Shaders on Windows (`gpui_render`)**
    - `crates/gpui_render/Cargo.toml`, `build.rs`: On Windows builds, skip Naga `glsl-out` / `msl-out` codegen and avoid embedding 4.71 MB of unused `.glsl` and `.metal` shader sources into Windows binaries while preserving full DX11 HLSL/DXBC and WGSL artifacts.

20. **Patch T — Gate `windows-061` Behind `screen-capture` (`gpui`, `gpui_windows`)**
    - `crates/gpui/Cargo.toml`, `src/platform.rs`, `src/elements/surface.rs`, `crates/gpui_windows/Cargo.toml`, `src/directx_renderer.rs`: Made `windows-061` optional under `feature = "screen-capture"` so apps that do not use Windows Graphics Capture do not compile a second copy of `windows`/`windows-core` (0.61 + 0.62).

21. **Patch U — Lightweight `image-common-formats` Feature (`gpui`, `gpui_windows`, `gpui_platform`)**
    - `crates/gpui/Cargo.toml`, `crates/gpui_windows/Cargo.toml`, `crates/gpui_platform/Cargo.toml`: Added `image-common-formats` (`png`, `jpeg`, `gif`, `webp`, `bmp`, `ico`, `tiff`) and stopped `gpui_windows`/`gpui_platform` from forcibly re-enabling `gpui/default` so downstream workspaces can opt out of `ravif`/`rav1e`/`exr`.

22. **Patch V — Break `TestPlatform::active_window` Rc Cycle on `TestAppContext::quit` (`gpui`)**
    - `crates/gpui/src/app/test_context.rs`: `TestAppContext::quit()` now clears `self.test_platform.active_window` after `App::shutdown()`, breaking the `App -> TestPlatform -> active_window -> TestWindowState callbacks -> App` reference cycle that previously leaked per-test state.

23. **Patch W — Compact `WindowProfiler` Histograms & Bounded Profiler Ring Buffers (`gpui`)**
    - `crates/gpui/src/profiler.rs`, `crates/gpui/src/profiler/journal.rs`: Replaced unbounded `Histogram::new(3)` in `WindowProfiler::new` with auto-resizing `Histogram::new_with_bounds(1, ..., 2)` (~12 KiB each), and reduced fixed profiler ring buffers (`MAX_TASK_TIMINGS` 16 MiB → 512 KiB, `MAX_FRAME_TIMINGS` 16 MiB → 512 KiB, `MAX_JOURNAL_ENTRIES` 4 MiB → 256 KiB), cutting per-thread/per-window profiler RAM from ~36+ MiB to ~1.3 MiB in both live `debug-profiler` apps and workspace tests.

24. **Patch X — Hidden/Headless Window Bounds, Non-Activating Resize, Logical Active State, & Frame Pumping on Windows (`gpui_windows`)**
    - `crates/gpui_windows/src/window.rs`: When `params.show == false`, apply `placement.rcNormalPosition` via `SetWindowPos(..., SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW)` so hidden/headless windows start at the requested viewport bounds instead of `CW_USEDEFAULT`; pass `SWP_NOZORDER | SWP_NOACTIVATE` in `WindowsWindow::resize` so programmatic resizes never steal OS focus or disturb Z-order; report `is_active() == true` for hidden `SHADCN_HEADLESS=1` windows so titlebar/focus/caret visuals match an active desktop window bit-for-bit without stealing OS focus.
    - `crates/gpui_windows/src/events.rs`, `platform.rs`: Added `WM_GPUI_HIDDEN_UPDATE_WINDOW` (`draw_window(handle, false)`) posted by the vsync thread for hidden windows when `GPUI_FORCE_WARP` or `SHADCN_HEADLESS` is set, giving headless windows the same dirty-only frame cadence as visible windows without popping up on screen.

25. **Patch Y — Deterministic `FrameStats` Inspection (`gpui`)**
    - `crates/gpui/src/window.rs`, `gpui.rs`: Added `FrameStats` (`quads`, `shadows`, `paths`, `underlines`, `monochrome_sprites`, `subpixel_sprites`, `polychrome_sprites`, `surfaces`, `backdrop_filters`, `hitboxes`) and `Window::frame_stats(&self)` under `#[cfg(any(test, feature = "inspect"))]` for machine-independent P0 rendering complexity assertions.

26. **Patch Z — Coalesced Headless/WARP VSync Queue (`gpui_windows`)**
    - `crates/gpui_windows/src/events.rs`, `platform.rs`: Coalesced `WM_GPUI_HIDDEN_UPDATE_WINDOW` per `HWND` (matching `RDW_INVALIDATE` -> `WM_PAINT` semantics) and capped headless/WARP vsync polling to 60Hz so software rasterization never piles up unbounded draw messages or pins all CPU cores at 100%.

27. **Patch AA — Enable AccessKit Provenance (`NodeDebugInfo`) Under `feature = "inspect"` (`gpui`)**
    - `crates/gpui/src/element.rs`, `view.rs`, `window/a11y.rs`, `window/a11y/debug.rs`: Widened `NodeDebugInfo` (`element_id`, `view`, `source_location`) capture from `cfg(debug_assertions)` to `cfg(any(debug_assertions, test, feature = "inspect"))` so `Window::a11y_node_debug_info` returns full provenance even in `--release --features inspect` builds while remaining zero-cost in plain release builds.

28. **Patch AB — Propagate `image_cache` During `ImageCacheElement::prepaint` (`gpui`)**
    - `crates/gpui/src/elements/image_cache.rs`: Wrapped `ImageCacheElement::prepaint` in `window.with_image_cache(Some(image_cache), ...)` (matching `request_layout` and `paint`). Previously, virtualized lists (`uniform_list`, `list`, `VirtualList`, `VirtualGrid`) rendered items inside `prepaint()` with an empty `image_cache_stack`, bypassing bounded `ImageCache` implementations like `LruImageCache` and leaking full-resolution decoded images into the unbounded `ImgResourceLoader` asset cache forever. Guarded by `image_cache_element_propagates_cache_during_uniform_list_prepaint`.

## Additional Fork Fixes

- `262a3347fb` — Use `WS_POPUP` for `WindowKind::PopUp` and refresh display on work-area/DPI changes (`gpui_windows/src/{events,window}.rs`).
- `79af7d47aa` — Scope `GroupHitboxes` per window `Frame` instead of an `App` global (`gpui/src/{elements/div,window}.rs`).
- `a3768fb60d` — Reject zero dimensions in `RenderImage::from_bgra` and `from_rgba` (follow-up guard for Patch G).
