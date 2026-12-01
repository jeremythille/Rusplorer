use egui::Color32;

pub(crate) struct Palette {
    pub(crate) background: Color32,
    pub(crate) surface: Color32,
    pub(crate) surface_raised: Color32,
    pub(crate) border: Color32,
    pub(crate) border_hover: Color32,
    pub(crate) text: Color32,
    pub(crate) muted: Color32,
    pub(crate) dim: Color32,
    pub(crate) accent: Color32,
    pub(crate) accent_tint: Color32,
    pub(crate) amber: Color32,
    pub(crate) cyan: Color32,
    pub(crate) violet: Color32,
    pub(crate) red: Color32,
    pub(crate) selected_row: Color32,
    pub(crate) folder_background: Color32,
    pub(crate) folder_text: Color32,
    pub(crate) green: Color32,
}

pub(crate) fn palette(dark_mode: bool) -> Palette {
    if dark_mode {
        Palette {
            background: Color32::from_rgb(9, 13, 22),
            surface: Color32::from_rgb(17, 24, 39),
            surface_raised: Color32::from_rgb(31, 41, 61),
            border: Color32::from_rgb(37, 48, 68),
            border_hover: Color32::from_rgb(65, 81, 112),
            text: Color32::from_rgb(226, 232, 240),
            muted: Color32::from_rgb(148, 163, 184),
            dim: Color32::from_rgb(100, 116, 139),
            accent: Color32::from_rgb(99, 102, 241),
            accent_tint: Color32::from_rgb(42, 43, 91),
            amber: Color32::from_rgb(251, 191, 36),
            cyan: Color32::from_rgb(34, 211, 238),
            violet: Color32::from_rgb(167, 139, 250),
            red: Color32::from_rgb(248, 113, 113),
            selected_row: Color32::from_rgb(42, 47, 82),
            folder_background: Color32::from_rgb(255, 232, 170),
            folder_text: Color32::from_rgb(92, 54, 22),
            green: Color32::from_rgb(52, 211, 153),
        }
    } else {
        Palette {
            background: Color32::from_rgb(248, 250, 252),
            surface: Color32::WHITE,
            surface_raised: Color32::from_rgb(226, 232, 240),
            border: Color32::from_rgb(203, 213, 225),
            border_hover: Color32::from_rgb(148, 163, 184),
            text: Color32::from_rgb(30, 41, 59),
            muted: Color32::from_rgb(100, 116, 139),
            dim: Color32::from_rgb(148, 163, 184),
            accent: Color32::from_rgb(79, 70, 229),
            accent_tint: Color32::from_rgb(224, 231, 255),
            amber: Color32::from_rgb(180, 83, 9),
            cyan: Color32::from_rgb(3, 105, 161),
            violet: Color32::from_rgb(109, 40, 217),
            red: Color32::from_rgb(220, 38, 38),
            selected_row: Color32::from_rgb(219, 234, 254),
            folder_background: Color32::from_rgb(255, 232, 170),
            folder_text: Color32::from_rgb(92, 54, 22),
            green: Color32::from_rgb(22, 101, 52),
        }
    }
}
