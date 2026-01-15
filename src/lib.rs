/// Computes a centered square crop.
///
/// # Examples
///
/// ```
/// assert_eq!(square::center_crop(1200, 800), (200, 0, 800));
/// assert_eq!(square::center_crop(800, 1200), (0, 200, 800));
/// assert_eq!(square::center_crop(1201, 800), (200, 0, 800)); // odd diff floors
/// ```
pub fn center_crop(w: u32, h: u32) -> (u32, u32, u32) {
    if w > h {
        let diff = w - h;
        (diff / 2, 0, h)
    } else {
        let diff = h - w;
        (0, diff / 2, w)
    }
}

pub mod gui;
