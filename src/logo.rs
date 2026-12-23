use eframe::egui;
use image::{imageops, ImageFormat};

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

fn logo() -> image::RgbaImage {
    image::load_from_memory_with_format(LOGO_PNG, ImageFormat::Png)
        .expect("embedded KemoLight logo must be a valid PNG")
        .into_rgba8()
}

pub fn app_icon(size: u32) -> egui::IconData {
    let size = size.max(1);
    let logo = logo();
    let pixels = imageops::resize(&logo, size, size, imageops::FilterType::Lanczos3);
    egui::IconData {
        rgba: pixels.into_raw(),
        width: size,
        height: size,
    }
}

#[cfg(feature = "tray")]
pub(crate) fn tray_icon(size: u32) -> image::RgbaImage {
    let logo = logo();
    // Remove 10 px of orange padding per side at the original 256 px resolution.
    let inset = logo.width() * 10 / 256;
    let side = logo.width() - 2 * inset;
    let crop = imageops::crop_imm(&logo, inset, inset, side, side);
    let mut icon = imageops::resize(&*crop, size, size, imageops::FilterType::Lanczos3);

    // Fade across one pixel at the rounded edge for smooth corners at tray sizes.
    let radius = size as f32 * 0.25;
    for (x, y, pixel) in icon.enumerate_pixels_mut() {
        let offset = |v: u32| (radius - v.min(size - 1 - v) as f32 - 0.5).max(0.0);
        let coverage = (radius + 0.5 - offset(x).hypot(offset(y))).clamp(0.0, 1.0);
        pixel[3] = (pixel[3] as f32 * coverage).round() as u8;
    }
    icon
}

#[cfg(all(target_os = "linux", feature = "tray"))]
pub fn tray_icon_argb(size: i32) -> ksni::Icon {
    let size = size.max(1);
    let mut data = tray_icon(size as u32).into_raw();
    // StatusNotifierItem expects bytes in ARGB order.
    for pixel in data.as_chunks_mut::<4>().0 {
        pixel.rotate_right(1);
    }
    ksni::Icon {
        width: size,
        height: size,
        data,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_icon_has_rgba_pixels() {
        let icon = app_icon(32);
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.rgba.len(), 32 * 32 * 4);
        assert!(icon
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] > 0));
    }

    #[cfg(feature = "tray")]
    #[test]
    fn tray_icon_rounds_corners_and_enlarges_mark() {
        for size in [16, 32] {
            let icon = tray_icon(size);
            for x in [0, size - 1] {
                for y in [0, size - 1] {
                    assert_eq!(icon[(x, y)][3], 0);
                }
            }
            assert_eq!(icon[(size / 2, 0)][3], 255);
            assert!(icon.pixels().any(|p| (1..255).contains(&p[3])));
            let white_pixels = |rgba: &[u8]| {
                rgba.as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[1] > 180 && p[3] == 255)
                    .count()
            };
            assert!(white_pixels(&icon) > white_pixels(&app_icon(size).rgba));
        }
    }

    #[cfg(all(target_os = "linux", feature = "tray"))]
    #[test]
    fn tray_icon_uses_argb_byte_order() {
        let rgba = tray_icon(32).into_raw();
        let tray_icon = tray_icon_argb(32);
        assert_eq!((tray_icon.width, tray_icon.height), (32, 32));
        let expected: Vec<_> = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|&[r, g, b, a]| [a, r, g, b])
            .collect();
        assert_eq!(tray_icon.data, expected);
    }
}
