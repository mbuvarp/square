use anyhow::{Context, Result, bail};
use display_info::DisplayInfo;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

slint::include_modules!();

#[derive(Debug, Clone, Copy)]
pub struct CropSelection {
    pub x: u32,
    pub y: u32,
    pub size: u32,
    pub replace_original: bool,
}

pub fn run_interactive_crop(
    path: &Path,
    replace_default: bool,
    replace_enabled: bool,
) -> Result<Option<CropSelection>> {
    if !path.exists() {
        bail!("Input file does not exist: {}", path.display());
    }

    let (img_w, img_h) = image::image_dimensions(path)
        .with_context(|| format!("Failed to read image dimensions: {}", path.display()))?;

    let image = slint::Image::load_from_path(path)
        .with_context(|| format!("Failed to load image: {}", path.display()))?;

    let ui = AppWindow::new()?;
    ui.window().set_size(compute_window_size(img_w, img_h));
    ui.set_image_native_w(img_w as i32);
    ui.set_image_native_h(img_h as i32);
    ui.set_replace_original(replace_default);
    ui.set_replace_enabled(replace_enabled);
    ui.set_source(image);

    let selection = Rc::new(RefCell::new(None));
    wire_confirm_cancel(&ui, Rc::clone(&selection), img_w, img_h);
    ui.run()?;

    Ok(selection.borrow().clone())
}

fn wire_confirm_cancel(
    ui: &AppWindow,
    selection: Rc<RefCell<Option<CropSelection>>>,
    img_w: u32,
    img_h: u32,
) {
    let ui_handle = ui.as_weak();
    let selection_on_confirm = Rc::clone(&selection);

    ui.on_confirm(move || {
        if let Some(ui) = ui_handle.upgrade() {
            if let Some(mut result) = compute_crop_selection(&ui, img_w, img_h) {
                result.replace_original = ui.get_replace_original();
                *selection_on_confirm.borrow_mut() = Some(result);
            }
        }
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

    let selection_on_close = Rc::clone(&selection);
    ui.window().on_close_requested(move || {
        selection_on_close.borrow_mut().take();
        slint::CloseRequestResponse::HideWindow
    });
}

fn compute_crop_selection(ui: &AppWindow, img_w: u32, img_h: u32) -> Option<CropSelection> {
    let scale = ui.get_image_scale();
    if scale <= 0.0 {
        return None;
    }

    let crop_x = ui.get_crop_x();
    let crop_y = ui.get_crop_y();
    let crop_size = ui.get_crop_size();
    let image_x = ui.get_image_x();
    let image_y = ui.get_image_y();

    let local_x = (crop_x - image_x) / scale;
    let local_y = (crop_y - image_y) / scale;
    let local_size = crop_size / scale;

    let mut x = local_x.round();
    let mut y = local_y.round();
    let mut size = local_size.round().max(1.0);

    let img_w_f = img_w as f32;
    let img_h_f = img_h as f32;

    let max_size = (img_w_f - x).min(img_h_f - y);
    let max_size = max_size.max(1.0);
    size = size.min(max_size).floor();

    let max_x = (img_w_f - size).max(0.0);
    let max_y = (img_h_f - size).max(0.0);
    x = x.clamp(0.0, max_x);
    y = y.clamp(0.0, max_y);

    Some(CropSelection {
        x: x as u32,
        y: y as u32,
        size: size as u32,
        replace_original: false,
    })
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
