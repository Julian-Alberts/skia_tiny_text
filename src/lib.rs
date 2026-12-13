use fontdue::layout::{Layout, TextStyle};
pub use fontdue::{Font, FontSettings};
use tiny_skia::{BlendMode, Color, FilterQuality, Mask, Pixmap};

pub trait PixmapExt {
    fn draw_text(&mut self, text: &str, x: u32, y: u32, px: f32, font: &Font, color: Color);
}

impl PixmapExt for Pixmap {
    fn draw_text(&mut self, text: &str, x: u32, y: u32, px: f32, font: &Font, color: Color) {
        const FONT_INDEX: usize = 0;
        let mut layout = Layout::<()>::new(fontdue::layout::CoordinateSystem::PositiveYDown);
        layout.append(&[font], &TextStyle::new(text, px, FONT_INDEX));
        for glyph in layout.glyphs() {
            let (metric, data) = font.rasterize_config(glyph.key);
            let Some(mut glyph_mask) = Mask::new(metric.width as u32, metric.height as u32) else {
                continue;
            };
            for y in 0..metric.height {
                for x in 0..metric.width {
                    glyph_mask.data_mut()[metric.width * y + x] = data[metric.width * y + x];
                }
            }
            let Some(mut glyph_pixmap) = Pixmap::new(glyph_mask.width(), glyph_mask.height())
            else {
                continue;
            };
            glyph_pixmap.fill(color);
            glyph_pixmap.apply_mask(&glyph_mask);

            self.draw_pixmap(
                glyph.x as i32 + x as i32,
                glyph.y as i32 + y as i32,
                glyph_pixmap.as_ref(),
                &tiny_skia::PixmapPaint {
                    opacity: 1.,
                    blend_mode: BlendMode::default(),
                    quality: FilterQuality::Bilinear,
                },
                Default::default(),
                None,
            );
        }
    }
}
