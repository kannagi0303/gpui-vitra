<h1 align="center">
  <img src="./gallery/vitra.svg" alt="" width="88" height="64"><br>
  gpui-vitra
</h1>

<p align="center">
  <strong><a href="https://kannagi0303.github.io/gpui-vitra/">Live demo</a></strong> ·
  <a href="#desktop-gallery">Desktop Gallery</a> ·
  <a href="#web-gallery">Web Gallery</a> ·
  <a href="#use-the-library">Use the library</a>
</p>

Vitra adds glass, refraction, and pointer lighting to GPUI apps.
It uses GPUI 0.3.0 and GPUI Kit 1.2.0 for controls, input, and focus.

The live demo follows the latest Pages deployment. Build the Gallery locally to try this revision.

## Gallery

Try the same [Rust UI](gallery/src/main.rs) on your desktop or in a browser.

- Open apps on the left to try buttons, switches, and text fields.
- Overlap windows or drag the lens over text to see how glass bends the background.
- Change the theme and lighting at the top. Compare transitions at the bottom.

### Desktop Gallery

Install stable Rust and the [platform dependencies](.github/workflows/build.yml). Run from the repository root.

```sh
cargo run --locked --manifest-path gallery/Cargo.toml
```

### Web Gallery

The WebAssembly demo requires WebGPU and hardware acceleration. Use HTTPS or localhost. WebGL is not supported.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd gallery/web
trunk serve
```

Open the URL Trunk prints. Run `trunk build --release` in `gallery/web` to build the site in `dist/`.

Both builds need the [prototype assets and translations](prototypes/).

## Use the library

To try v0.2.0, check out this revision next to your app and add it to your app's `Cargo.toml`.

```toml
[dependencies]
gpui-vitra = { path = "../gpui-vitra", version = "=0.2.0" }
```

For a Git dependency, replace `path` with `git = "https://github.com/kannagi0303/gpui-vitra.git"` and set `rev` to the commit you tested.

Start your desktop app with [Vitra::run](src/lib.rs). It sets up the renderer, icons, Kit, and theme. Wrap your view in `gpui_vitra::component::Root`. See [Gallery startup](gallery/src/main.rs) and [control examples](gallery/src/samples.rs).

Import `gpui_vitra::controls::Button` for Vitra buttons. The prelude exports GPUI Component’s `Button`.

If your app also depends on `gpui-component`, `gpui-base`, or `gpui-kit-assets`, use 1.2.0 for all three. Keep GPUI at 0.3.0.

## Customize the theme

Vitra starts with a neutral Glass theme. Switch to Flat without changing the palette.

```rust
use gpui_vitra::{App, theme::{SurfaceStyle, VitraTheme}};

fn use_flat(cx: &mut App) {
    let mut theme = VitraTheme::current(cx);
    theme.surface = SurfaceStyle::Flat;
    theme.apply(cx);
}
```

Use [`apply_with`](src/theme.rs) to change the color mode or palette.

## Rendering

Vitra keeps [GPUI platform sources](upstream) separate from its [renderer adapters](crates). The Gallery enables extra effects for its wallpaper and transitions. Apps can use glass and lighting without building the Gallery.

| Platform | Backend | Notes |
| --- | --- | --- |
| Windows | Direct3D 11 | Requires the Windows SDK and FXC for local builds. |
| Linux | WGPU | CI uses Vulkan Lavapipe. |
| macOS | Metal | Gallery wallpaper and transitions are not yet supported. |
| Web Gallery | WebGPU | The [web app](gallery/web/Cargo.toml) uses Vitra’s WGPU renderer. |

## License

- [gpui-vitra](src), [vitra-glass](crates/vitra-glass), and [shaders](shaders) — [MIT](LICENSE-MIT)
- GPUI platform and renderer crates — Apache-2.0. See each [crate](crates) for notices.
- IBM Plex Sans — [SIL Open Font License 1.1](gallery/web/plex/LICENSE.txt)

## A note from the author

When Zed released GPUI, I turned the controls I built for [yt-dlp-gui-v2](https://github.com/kannagi0303/yt-dlp-gui-v2) into the standalone library it uses today.

— [Kannagi](https://github.com/kannagi0303)
