use std::{
    collections::BTreeMap,
    ops::{Add, Div, Mul, Sub},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::island::Island;
#[cfg(target_arch = "wasm32")]
use crate::model::download::SnapshotHistory;
use crate::selection::TownSelection;
#[cfg(not(target_arch = "wasm32"))]
use crate::storage::SavedDB;
use crate::town::Town;
use crate::view::history::HistorySettings;
use crate::view::preferences::{DarkModePref, Preferences};
#[cfg(target_arch = "wasm32")]
use std::sync::Mutex;

pub const ALL_TOWNS_DARK: egui::Color32 = egui::Color32::from_gray(60);
pub const ALL_TOWNS_LIGHT: egui::Color32 = egui::Color32::from_gray(180);
/// island outlines, a muted sea-ish gray that reads on dark and light backgrounds
pub const ISLANDS: egui::Color32 = egui::Color32::from_rgb(88, 112, 128);
/// rock outlines, a muted sandy gray to tell them apart from the resource islands
pub const ROCKS: egui::Color32 = egui::Color32::from_rgb(128, 116, 96);
/// number of top-ranked alliances shown by default and loaded by the preset button
pub const TOP_ALLIANCES_COUNT: usize = 10;
/// distinct colors for auto-created selections (top alliances, picked islands), ordered for
/// strong contrast between adjacent entries and legibility on both dark and light themes
pub const SELECTION_PALETTE: [egui::Color32; TOP_ALLIANCES_COUNT] = [
    egui::Color32::from_rgb(255, 140, 0),
    egui::Color32::from_rgb(0, 200, 255),
    egui::Color32::from_rgb(255, 64, 160),
    egui::Color32::from_rgb(255, 220, 0),
    egui::Color32::from_rgb(160, 100, 255),
    egui::Color32::from_rgb(255, 64, 64),
    egui::Color32::from_rgb(0, 215, 140),
    egui::Color32::from_rgb(75, 130, 255),
    egui::Color32::from_rgb(143, 215, 45),
    egui::Color32::from_rgb(205, 133, 63),
];

fn default_settings_resource_islands() -> DefaultTownGroup {
    DefaultTownGroup {
        enabled: true,
        color: ISLANDS,
    }
}

fn default_settings_rocks() -> DefaultTownGroup {
    DefaultTownGroup {
        enabled: true,
        color: ROCKS,
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct DefaultTownGroup {
    pub enabled: bool,
    pub color: egui::Color32,
}

/// contains all the data required to draw the ui.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Data {
    pub server_id: String,

    #[serde(skip)]
    pub canvas: Option<CanvasData>,

    pub settings_all: DefaultTownGroup,
    pub settings_ghosts: DefaultTownGroup,
    /// outlines and free slots of the 20 slot resource islands, drawn under the towns once
    /// zoomed in. Saved as `settings_islands` before the rocks got their own toggle.
    #[serde(
        default = "default_settings_resource_islands",
        alias = "settings_islands"
    )]
    pub settings_resource_islands: DefaultTownGroup,
    /// like `settings_resource_islands`, for the rocks with fewer slots
    #[serde(default = "default_settings_rocks")]
    pub settings_rocks: DefaultTownGroup,

    pub selections: Vec<TownSelection>,

    #[serde(skip)]
    pub all_towns: Arc<Vec<Town>>,
    #[serde(skip)]
    pub ghost_towns: Arc<Vec<Town>>,
    /// every island with town slots
    #[serde(skip)]
    pub all_islands: Arc<Vec<Island>>,

    #[serde(skip)]
    #[cfg(not(target_arch = "wasm32"))]
    pub saved_db: BTreeMap<String, Vec<SavedDB>>,

    /// time (unix seconds) of the snapshot chosen on the history slider for `server_id`.
    /// `None` means the newest point.
    #[serde(skip)]
    pub history_selected: Option<u64>,

    /// time range and granularity of the history slider
    #[serde(default)]
    pub history_settings: HistorySettings,

    #[serde(skip)]
    #[cfg(target_arch = "wasm32")]
    pub url: Option<String>,

    /// snapshots the reflector has archived, backing the history slider on the web
    #[serde(skip)]
    #[cfg(target_arch = "wasm32")]
    pub remote_history: Option<SnapshotHistory>,

    #[serde(skip)]
    #[cfg(target_arch = "wasm32")]
    pub pending_history: Option<Arc<Mutex<Option<SnapshotHistory>>>>,

    pub preferences: Preferences,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            server_id: String::from("de99"),
            canvas: None,
            all_towns: Arc::new(Vec::new()),
            ghost_towns: Arc::new(Vec::new()),
            all_islands: Arc::new(Vec::new()),
            selections: vec![TownSelection::default()],
            settings_ghosts: DefaultTownGroup {
                enabled: false,
                color: egui::Color32::RED,
            },
            settings_all: DefaultTownGroup {
                enabled: true,
                color: ALL_TOWNS_DARK,
            },
            settings_resource_islands: default_settings_resource_islands(),
            settings_rocks: default_settings_rocks(),
            #[cfg(not(target_arch = "wasm32"))]
            saved_db: BTreeMap::new(),
            history_selected: None,
            history_settings: HistorySettings::default(),
            #[cfg(target_arch = "wasm32")]
            url: None,
            #[cfg(target_arch = "wasm32")]
            remote_history: None,
            #[cfg(target_arch = "wasm32")]
            pending_history: None,
            preferences: Preferences::default(),
        }
    }
}

impl Data {
    pub fn apply_darkmode(&mut self, ctx: &egui::Context, mode: DarkModePref) {
        // update preferences
        self.preferences.darkmode = mode;

        // and apply it,
        // but only change the town color if the user didn't set a non-default color
        match mode {
            DarkModePref::FollowSystem => {
                /* do nothing. This is integrated into eframe and uses winit to get the
                system theme, we can't clone that logic here without involving winit
                ourselves. Considering we basically save _everything_ across app restarts
                I don't think it's too big of an ask to have the user restart the app.  */
            }
            DarkModePref::Dark => {
                ctx.set_visuals(egui::Visuals::dark());
                if self.settings_all.color == ALL_TOWNS_LIGHT {
                    self.settings_all.color = ALL_TOWNS_DARK;
                }
            }
            DarkModePref::Light => {
                ctx.set_visuals(egui::Visuals::light());
                if self.settings_all.color == ALL_TOWNS_DARK {
                    self.settings_all.color = ALL_TOWNS_LIGHT;
                }
            }
        }
    }
}

#[allow(clippy::module_name_repetitions)]
#[derive(Debug, Clone)]
pub struct CanvasData {
    /// distance from top left of canvas to top left of grepolis coordinates
    pub world_offset_px: egui::Vec2,
    pub zoom: f32,
}

impl CanvasData {
    pub fn new(top_left: egui::Vec2) -> Self {
        Self {
            world_offset_px: top_left,
            zoom: 1.0,
        }
    }

    pub fn world_to_screen<T>(&self, world: T) -> T
    where
        T: Mul<f32, Output = T>,
        T: Sub<egui::Vec2, Output = T>,
    {
        self.scale_world_to_screen(world - self.world_offset_px)
    }

    pub fn screen_to_world<T>(&self, screen: T) -> T
    where
        T: Div<f32, Output = T>,
        T: Add<egui::Vec2, Output = T>,
    {
        self.scale_screen_to_world(screen) + self.world_offset_px
    }

    pub fn scale_screen_to_world<T>(&self, screen: T) -> T
    where
        T: Div<f32, Output = T>,
    {
        screen / self.zoom
    }

    pub fn scale_world_to_screen<T>(&self, world: T) -> T
    where
        T: Mul<f32, Output = T>,
    {
        world * self.zoom
    }
}

#[allow(clippy::struct_field_names)]
pub struct ViewPortFilter {
    world_l: f32,
    world_r: f32,
    world_b: f32,
    world_t: f32,
}

impl ViewPortFilter {
    pub fn new(canvas: &CanvasData, screen_rect: egui::Rect) -> Self {
        let top_left = canvas.screen_to_world(screen_rect.left_top().to_vec2());
        let bot_right = canvas.screen_to_world(screen_rect.right_bottom().to_vec2());
        Self {
            world_l: top_left.x,
            world_r: bot_right.x,
            world_t: top_left.y,
            world_b: bot_right.y,
        }
    }

    pub fn town_in_viewport(&self, town: &Town) -> bool {
        self.world_l < town.x
            && town.x < self.world_r
            && self.world_t < town.y
            && town.y < self.world_b
    }

    /// whether any of the island (at most 8 world units across) can be in the viewport
    pub fn island_in_viewport(&self, island: &Island) -> bool {
        let (x, y) = (f32::from(island.x), f32::from(island.y));
        self.world_l < x + 8.0 && x < self.world_r && self.world_t < y + 8.0 && y < self.world_b
    }

    pub fn x_in_viewport(&self, x: f32) -> bool {
        self.world_l < x && x < self.world_r
    }

    pub fn y_in_viewport(&self, y: f32) -> bool {
        self.world_t < y && y < self.world_b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_island_settings_load_as_resource_islands() {
        let mut value = serde_json::to_value(Data::default()).unwrap();
        let fields = value.as_object_mut().unwrap();
        let mut islands = fields.remove("settings_resource_islands").unwrap();
        islands["enabled"] = serde_json::Value::Bool(false);
        fields.insert(String::from("settings_islands"), islands);
        fields.remove("settings_rocks");

        let data: Data = serde_json::from_value(value).unwrap();
        assert!(!data.settings_resource_islands.enabled);
        assert!(data.settings_rocks.enabled);
        assert_eq!(data.settings_rocks.color, ROCKS);
    }
}
