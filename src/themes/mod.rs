use eframe::egui::{self, Color32, Visuals};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    Light,
    #[default]
    Dark,
    CharmLight,
    CharmDark,
}

impl Theme {
    pub const ALL: [Self; 4] = [Self::Light, Self::Dark, Self::CharmLight, Self::CharmDark];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Arkh Light",
            Self::Dark => "Arkh Dark",
            Self::CharmLight => "Charm Light",
            Self::CharmDark => "Charm Dark",
        }
    }

    pub fn accent_color(self) -> Color32 {
        match self {
            Self::Light => Color32::from_rgb(21, 128, 61),
            Self::Dark => Color32::from_rgb(34, 197, 94),
            Self::CharmLight => Color32::from_rgb(130, 68, 95),
            Self::CharmDark => Color32::from_rgb(217, 154, 185),
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let accent = self.accent_color();
        let (mut v, panel, editor, text, hover, border, selection) = match self {
            Self::Light => (
                Visuals::light(),
                [245, 245, 245],
                [255, 255, 255],
                [23, 23, 23],
                [230, 240, 233],
                [222, 222, 222],
                [220, 252, 231],
            ),
            Self::Dark => (
                Visuals::dark(),
                [24, 24, 24],
                [16, 16, 16],
                [229, 229, 229],
                [32, 45, 36],
                [38, 38, 38],
                [22, 59, 37],
            ),
            Self::CharmLight => (
                Visuals::light(),
                [243, 232, 239],
                [255, 249, 250],
                [48, 40, 48],
                [233, 217, 230],
                [214, 194, 206],
                [238, 212, 227],
            ),
            Self::CharmDark => (
                Visuals::dark(),
                [37, 30, 40],
                [25, 21, 27],
                [237, 228, 236],
                [56, 42, 59],
                [60, 47, 64],
                [80, 51, 71],
            ),
        };
        let c = |rgb: [u8; 3]| Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        v.panel_fill = c(panel);
        v.window_fill = c(panel);
        v.extreme_bg_color = c(editor);
        v.text_edit_bg_color = Some(c(editor));
        v.override_text_color = Some(c(text));
        v.hyperlink_color = accent;
        v.selection.bg_fill = c(selection);
        v.selection.stroke.color = accent;
        v.widgets.noninteractive.bg_stroke.color = c(border);
        // Checkboxes need a visible outline even without hover or focus.
        v.widgets.inactive.bg_fill = c(editor);
        v.widgets.inactive.bg_stroke = egui::Stroke::new(
            1.0,
            match self {
                Self::Light | Self::Dark => Color32::from_rgb(115, 115, 115),
                Self::CharmLight => Color32::from_rgb(146, 116, 135),
                Self::CharmDark => Color32::from_rgb(170, 150, 167),
            },
        );
        v.widgets.inactive.weak_bg_fill = c(panel);
        v.widgets.hovered.bg_fill = c(hover);
        v.widgets.hovered.weak_bg_fill = c(hover);
        v.widgets.active.bg_fill = c(hover);
        v.widgets.active.weak_bg_fill = c(hover);
        // Keep the text neutral while using the institutional accent for focus.
        v.widgets.hovered.bg_stroke.color = accent;
        v.widgets.active.bg_stroke.color = accent;
        v.button_frame = false;
        ctx.set_visuals(v);
    }
}
