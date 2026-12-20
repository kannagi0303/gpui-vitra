<h1 align="center">
  <img src="./gallery/vitra.svg" alt="" width="88" height="64"><br>
  gpui-vitra
</h1>

<p align="center">
  <a href="#desktop-gallery">Desktop Gallery</a> ·
  <a href="#web-gallery">Web Gallery</a> ·
  <a href="#use-the-library">Use the library</a>
</p>

gpui-vitra is a Rust UI library built with GPUI and GPUI Component. Add controls, glass surfaces, and animated lighting to your desktop app.

## Explore the Gallery

The Gallery runs as a desktop app or in a browser. Both builds share the same [Rust UI](gallery/src/main.rs). Open an app from the left side of the desktop to try it.

| App | What to try |
| --- | --- |
| Buttons | Compare button sizes, icons, and task states. |
| Selection | Try switches, checkboxes, and menus. |
| Fields | Edit text and drag the slider to update the progress bar. |
| Materials | Switch between Panel, Crystal, Frost, and Dusk. |
| Windows | Drag and resize windows. Overlap them to see the glass effect. |
| Lens | Drag a lens over text or icons. Double-click it to adjust the optics. |
| About | View project details and the license. |

Use the top bar to change the theme, surface, accent color, and lighting. Use the bottom bar to compare nine transitions and four playback modes.

### Desktop Gallery

Install stable Rust and the [native dependencies for your platform](.github/workflows/build.yml). Run this command from the repository root.

```sh
cargo run --locked --manifest-path gallery/Cargo.toml
```

The Gallery is a separate app. Adding gpui-vitra to your project does not build the Gallery app.

### Web Gallery

The WebAssembly build requires WebGPU. Use a desktop browser with hardware acceleration enabled. Open the site over HTTPS or on localhost. There is no WebGL fallback.

To run the demo locally, start in the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd gallery/web
trunk serve
```

Open the local URL that Trunk prints. To build the static site, run `trunk build --release` in `gallery/web`. The output goes to `gallery/web/dist/`.

Both Gallery builds read assets and translations from [the HTML prototype](prototypes/) at build time. Keep that folder in your checkout.

## Use the library

Add one dependency to your application's Cargo.toml. This example pins a revision with the shared controls.

```toml
[dependencies]
gpui-vitra = { git = "https://github.com/kannagi0303/gpui-vitra.git", rev = "f9f98ddc26a707ad2523319fd2c56c3a52a58fe3" }
```

Use [Vitra::run](src/lib.rs) to initialize the platform, assets and GPUI Component before opening a window. Wrap the view in a GPUI Component Root. [Gallery startup](gallery/src/main.rs) shows the complete sequence. No application-level Cargo renderer patch is required.

Import `gpui_vitra::controls::Button` explicitly for the Vitra button. The prelude exports GPUI Component's Button for compatibility. [Control examples](gallery/src/samples.rs) also cover Toggle, Checkbox, Select, Progress, input surfaces and slider primitives. Keep input state, actions and data in the application.

## Customize the theme

[Vitra::run](src/lib.rs) installs the default Glass theme with a neutral palette. Use [VitraTheme](src/theme.rs) to change selection metrics and surface style. Use `apply_with` to change light/dark mode or the palette. The optional customization runs after the defaults on each palette change.

```rust
use gpui_vitra::{
    App, rgb,
    component::ThemeMode,
    theme::{Palette, SurfaceStyle, VitraTheme},
};

fn use_light_flat(cx: &mut App) {
    let mut theme = VitraTheme::current(cx);
    theme.surface = SurfaceStyle::Flat;
    theme.selection.checked_opacity = 0.9;
    let palette = Palette {
        accent: Some((74, 144, 226)),
        customize: Some(|t| t.primary = rgb(0x285ec9).into()),
    };
    theme.apply_with(ThemeMode::Light, palette, cx);
}
```

For a surface-only change, edit `VitraTheme::current(cx)` and call `apply(cx)` to retain the palette. Use `Palette::current(cx).panel(dark, aura_strength)` for the window fill. For visual comparisons, match the palette, UI scale and backdrop as well as the surface style. A glass lens samples the scene drawn beneath it in the application window.

## Rendering

The target platform selects its own backend. Glass and Aura Light share [WGSL sources](shaders).

| Target | Backend | Build and rendering notes |
| --- | --- | --- |
| Windows | Direct3D 11 | Build locally with the Windows SDK and FXC. |
| Linux | WGPU | The build workflow renders scenes with Vulkan Lavapipe. |
| macOS | Metal | Scene rendering requires a Metal device. The Gallery wallpaper and transition effects are not yet supported on Metal. |
| Web Gallery | WebGPU | The [web app](gallery/web/Cargo.toml) selects the Vitra WGPU renderer. |

The rendered scenes exercise effects. Check interactive control states separately in the Gallery.

## License

The original code in [gpui-vitra](src), [vitra-glass](crates/vitra-glass) and the [shared WGSL shaders](shaders) is available under the [MIT License](LICENSE-MIT).

The GPUI platform and renderer crates under `crates/gpui_platform_*` and `crates/gpui_renderer_*` retain their Apache-2.0 licenses. Each crate includes its own LICENSE-APACHE file and upstream notices.

The Web Gallery bundles IBM Plex Sans under the [SIL Open Font License 1.1](gallery/web/plex/LICENSE.txt).
