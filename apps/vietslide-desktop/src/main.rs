#[cfg(all(not(target_arch = "wasm32"), feature = "screen"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("VietSlide")
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([960.0, 600.0])
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native(
        "VietSlide",
        options,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
                fonts.font_data.insert(
                    "vietslide-ui".into(),
                    std::sync::Arc::new(egui::FontData::from_owned(bytes)),
                );
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "vietslide-ui".into());
            }
            let mut registry = render::font::FontRegistry::new_empty();
            for file in [
                "segoeui.ttf",
                "segoeuib.ttf",
                "arial.ttf",
                "arialbd.ttf",
                "calibri.ttf",
                "calibrib.ttf",
                "times.ttf",
                "timesbd.ttf",
            ] {
                let path = std::path::Path::new("C:/Windows/Fonts").join(file);
                if path.exists() {
                    let _ =
                        registry.register_font_file(path, "Local system font; not redistributed");
                }
            }
            for record in registry.records() {
                let name = format!("{}:{}", record.family, record.weight >= 600);
                fonts.font_data.insert(
                    name.clone(),
                    std::sync::Arc::new(egui::FontData::from_owned(record.bytes.as_ref().clone())),
                );
                fonts
                    .families
                    .insert(egui::FontFamily::Name(name.clone().into()), vec![name]);
            }
            cc.egui_ctx.set_fonts(fonts);
            cc.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(vietslide_desktop::app::VietSlideApp::default()))
        }),
    )
}

#[cfg(any(target_arch = "wasm32", not(feature = "screen")))]
fn main() {
    let _version = vietslide_desktop::core_smoke_schema_version();
}
