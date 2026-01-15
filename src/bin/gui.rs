use anyhow::{Context, Result, bail};
use display_info::DisplayInfo;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .context("Usage: square-gui <image>")?;

    if !path.exists() {
        bail!("Input file does not exist: {}", path.display());
    }

    let (img_w, img_h) = image::image_dimensions(&path)
        .with_context(|| format!("Failed to read image dimensions: {}", path.display()))?;

    let image = slint::Image::load_from_path(&path)
        .with_context(|| format!("Failed to load image: {}", path.display()))?;

    let ui = AppWindow::new()?;
    ui.window().set_size(compute_window_size(img_w, img_h));
    ui.set_image_native_w(img_w as i32);
    ui.set_image_native_h(img_h as i32);
    ui.set_source(image);
    wire_confirm_cancel(&ui);
    ui.run()?;

    Ok(())
}

fn wire_confirm_cancel(ui: &AppWindow) {
    let confirmed = Rc::new(Cell::new(false));
    let confirmed_handle = Rc::clone(&confirmed);
    let ui_handle = ui.as_weak();

    ui.on_confirm(move || {
        confirmed_handle.set(true);
        if let Some(ui) = ui_handle.upgrade() {
            let _ = ui.window().hide();
        }
    });

    let ui_handle = ui.as_weak();
    ui.on_cancel(move || {
        if let Some(ui) = ui_handle.upgrade() {
            let _ = ui.window().hide();
        }
    });

    ui.window().on_close_requested(move || {
        confirmed.set(false);
        slint::CloseRequestResponse::HideWindow
    });
}

fn compute_window_size(img_w: u32, img_h: u32) -> slint::PhysicalSize {
    let mut target_w = img_w;
    let mut target_h = img_h;

    if let Some((screen_w, screen_h)) = primary_screen_size() {
        let max_w = (screen_w as f32 * 0.8).floor().max(1.0) as u32;
        let max_h = (screen_h as f32 * 0.8).floor().max(1.0) as u32;
        let scale = (max_w as f32 / img_w as f32)
            .min(max_h as f32 / img_h as f32)
            .min(1.0);

        target_w = (img_w as f32 * scale).round().max(1.0) as u32;
        target_h = (img_h as f32 * scale).round().max(1.0) as u32;
    }

    slint::PhysicalSize::new(target_w.max(1), target_h.max(1))
}

fn primary_screen_size() -> Option<(u32, u32)> {
    let displays = DisplayInfo::all().ok()?;
    let display = displays
        .iter()
        .find(|info| info.is_primary)
        .or_else(|| displays.first())?;
    Some((display.width as u32, display.height as u32))
}
