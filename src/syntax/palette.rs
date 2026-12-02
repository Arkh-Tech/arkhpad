use super::Kind;
use crate::themes::Theme;
use eframe::egui::Color32;

pub fn color(theme: Theme, kind: Kind, base: Color32) -> Color32 {
    let index = match kind {
        Kind::Plain => return base,
        Kind::Keyword => 0,
        Kind::String => 1,
        Kind::Number => 2,
        Kind::Comment => 3,
        Kind::Function => 4,
        Kind::Type => 5,
        Kind::Attribute => 6,
    };
    let palette = match theme {
        Theme::Dark => [
            0xc792ea, 0xa5d68c, 0xf2b880, 0x819080, 0x82aaff, 0xe6c07b, 0x80cbc4,
        ],
        Theme::Light => [
            0x8b35a0, 0x28763a, 0xb45309, 0x687868, 0x245bb0, 0x986619, 0x087b77,
        ],
        Theme::CharmDark => [
            0xd8a2eb, 0xa9cfad, 0xe6ba9b, 0x938b9d, 0xadc0f0, 0xdfd0a4, 0x9ccfc8,
        ],
        Theme::CharmLight => [
            0x8c3b96, 0x387443, 0xa1562b, 0x827582, 0x385fa4, 0x846224, 0x246e6a,
        ],
    };
    let rgb = palette[index];
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}
