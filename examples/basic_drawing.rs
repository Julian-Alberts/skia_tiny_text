use fontdue::Font;
use tiny_skia::{Color, Paint, Pixmap, Rect};
use tiny_skia_text::PixmapExt;

const FONT_DATA: &[u8] = include_bytes!(env!["EXAMPLE_FONT"]);

fn main() {
    let mut pixmap = Pixmap::new(200, 100).unwrap();
    pixmap.fill(Color::from_rgba8(255, 255, 255, 255));
    pixmap.fill_rect(
        Rect::from_xywh(10., 10., 180., 80.).unwrap(),
        &Paint::default(),
        Default::default(),
        None,
    );

    pixmap.draw_text(
        "Hello",
        15,
        15,
        10.,
        &Font::from_bytes(FONT_DATA, Default::default()).unwrap(),
        Color::from_rgba8(255, 0, 0, 255),
    );
    pixmap.save_png("example.png").unwrap()
}
