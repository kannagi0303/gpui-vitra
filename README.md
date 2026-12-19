# gpui-vitra

Desktop controls, glass surfaces and animated lighting for Rust applications built with GPUI and GPUI Component.

## Run the Gallery

From the repository root with stable Rust and the native dependencies for your platform installed, run

```sh
cargo run --locked --manifest-path gallery/Cargo.toml
```

The Gallery is a separate application. Depending on the library does not build the Gallery. See [the desktop build workflow](.github/workflows/build.yml) for Linux packages and macOS Metal toolchain setup.

| Page | What to try |
| --- | --- |
| Buttons & selection | Compare button sizes, disabled and busy states. Change the selection and inspect the preview. |
| Fields & progress | Compare editable, read-only and disabled fields. Drag the slider to update progress. |
| Materials | Compare the 11 glass surfaces against the untreated reference pattern. |

Switch Light/Dark and Flat/Glass independently. Choose an accent or leave it off. Enable Aura Light to inspect refraction over a moving background. Use Tab to inspect focus, then hover and press to compare feedback.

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

| Target | Backend | Verification |
| --- | --- | --- |
| Windows | Direct3D 11 | Local build and interactive Gallery checks |
| Linux | WGPU | Library and Gallery build, scene rendering via Vulkan Lavapipe |
| macOS | Metal | Library and Gallery build, scene rendering when a Metal device is available |

The rendered scenes exercise effects. Check interactive control states separately in the Gallery.

## License

The original code in [gpui-vitra](src), [vitra-glass](crates/vitra-glass) and the [shared WGSL shaders](shaders) is available under the [MIT License](LICENSE-MIT).

The GPUI platform and renderer crates under `crates/gpui_platform_*` and `crates/gpui_renderer_*` retain their Apache-2.0 licenses. Each crate includes its own LICENSE-APACHE file and upstream notices.
