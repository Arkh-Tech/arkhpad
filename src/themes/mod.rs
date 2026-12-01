use eframe::egui::{self, Color32, Visuals};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    Light,
    #[default]
    Dark,
    Dracula,
}

impl Theme {
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::Dracula];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Arkh Light",
            Self::Dark => "Arkh Dark",
            Self::Dracula => "Dracula",
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let (mut v, panel, editor, text, accent, hover, border, selection) = match self {
            Self::Light => (
                Visuals::light(),
                [245, 245, 245],
                [255, 255, 255],
                [23, 23, 23],
                [21, 128, 61],
                [230, 240, 233],
                [222, 222, 222],
                [220, 252, 231],
            ),
            Self::Dark => (
                Visuals::dark(),
                [24, 24, 24],
                [16, 16, 16],
                [229, 229, 229],
                [34, 197, 94],
                [32, 45, 36],
                [38, 38, 38],
                [22, 59, 37],
            ),
            Self::Dracula => (
                Visuals::dark(),
                [33, 34, 44],
                [40, 42, 54],
                [248, 248, 242],
                [189, 147, 249],
                [68, 71, 90],
                [68, 71, 90],
                [68, 71, 90],
            ),
        };
        let c = |rgb: [u8; 3]| Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        v.panel_fill = c(panel);
        v.window_fill = c(panel);
        v.extreme_bg_color = c(editor);
        v.text_edit_bg_color = Some(c(editor));
        v.override_text_color = Some(c(text));
        v.hyperlink_color = c(accent);
        v.selection.bg_fill = c(selection);
        v.selection.stroke.color = c(accent);
        v.widgets.noninteractive.bg_stroke.color = c(border);
        v.widgets.inactive.bg_fill = c(panel);
        v.widgets.inactive.weak_bg_fill = c(panel);
        v.widgets.hovered.bg_fill = c(hover);
        v.widgets.hovered.weak_bg_fill = c(hover);
        v.widgets.active.bg_fill = c(hover);
        v.widgets.active.weak_bg_fill = c(hover);
        // Keep the text neutral while using the institutional accent for focus.
        v.widgets.hovered.bg_stroke.color = c(accent);
        v.widgets.active.bg_stroke.color = c(accent);
        v.button_frame = false;
        ctx.set_visuals(v);
    }
}
