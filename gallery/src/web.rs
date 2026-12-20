use gpui_platform_web::{CanvasFontFallback, WebBackendPreference, WebPlatform};
use gpui_vitra::{App, Application, component, theme::VitraTheme};
use std::{borrow::Cow, rc::Rc};
use wasm_bindgen::prelude::*;

// Serve the Gallery icons from the binary, including the first frame.
gpui_kit_assets::icon_assets!(
    GalleryIcons,
    [
        Search,
        Check,
        ChevronDown,
        ChevronUp,
        ChevronRight,
        ChevronLeft,
        X,
        CircleX,
        Loader,
        LoaderCircle,
        Minus,
        Plus,
        Eye,
        EyeOff
    ]
);

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = vitraReady)]
    pub fn ready();
    #[wasm_bindgen(js_name = vitraFailed)]
    pub fn failed(message: &str);
}

pub fn run(start: impl FnOnce(&mut App) + 'static) -> Result<(), String> {
    std::panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or("Unexpected Gallery error");
        failed(message);
        console_error_panic_hook::hook(info);
    }));
    gpui_platform_web::init_logging();
    // Plex covers Latin text. Rasterize missing CJK glyphs with the browser's
    // local fonts before uploading them to the WebGPU glyph atlas.
    let platform = WebPlatform::new_with_backend_and_font_fallback(
        false,
        WebBackendPreference::WebGpu,
        CanvasFontFallback::EmojiAndCjk,
    );
    Application::with_platform(Rc::new(platform))
        .with_assets(GalleryIcons)
        .run(move |cx| {
            // WebPlatform resolves .SystemUIFont to IBM Plex Sans before canvas fallback.
            let fonts = vec![
                Cow::Borrowed(&include_bytes!("../web/plex/IBMPlexSans-Regular.ttf")[..]),
                Cow::Borrowed(&include_bytes!("../web/plex/IBMPlexSans-Medium.ttf")[..]),
                Cow::Borrowed(&include_bytes!("../web/plex/IBMPlexSans-SemiBold.ttf")[..]),
                Cow::Borrowed(&include_bytes!("../web/plex/IBMPlexSans-Bold.ttf")[..]),
            ];
            if let Err(err) = cx.text_system().add_fonts(fonts) {
                failed(&format!("Could not load IBM Plex Sans: {err}"));
                return;
            }
            component::init(cx);
            VitraTheme::default().apply(cx);
            start(cx);
        });
    Ok(())
}
