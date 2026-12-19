//! Per-profile touch layouts. Coordinates are normalized; sizes are fractions
//! of surface height, so a button stays square on wide phones and tablets.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    #[default]
    Crosshair,
    Tap,
    Dpad,
}
impl Mode {
    pub const ALL: [Self; 3] = [Self::Crosshair, Self::Tap, Self::Dpad];
    pub fn label(self) -> &'static str {
        match self {
            Self::Crosshair => "Joystick & aim crosshair",
            Self::Tap => "Joystick & tap to interact",
            Self::Dpad => "D-Pad & tap to interact",
        }
    }
    pub const SCHEMES: [(Self, bool, &str); 4] = [
        (Self::Crosshair, false, "Joystick & aim crosshair"),
        (Self::Tap, false, "Joystick & tap to interact"),
        (Self::Dpad, false, "D-Pad & tap to interact"),
        (Self::Dpad, true, "D-Pad & aim crosshair"),
    ];
    pub fn index(self) -> usize {
        match self {
            Self::Crosshair => 0,
            Self::Tap => 1,
            Self::Dpad => 2,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Move,
    Sprint,
    Jump,
    Sneak,
    Attack,
    Use,
    Chat,
    Pause,
    Settings,
    Inventory,
    Debug,
    Perspective,
    Offhand,
    Shield,
}
impl Control {
    pub const ALL: [Self; 14] = [
        Self::Move,
        Self::Sprint,
        Self::Jump,
        Self::Sneak,
        Self::Attack,
        Self::Use,
        Self::Chat,
        Self::Pause,
        Self::Settings,
        Self::Inventory,
        Self::Debug,
        Self::Perspective,
        Self::Offhand,
        Self::Shield,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Move => "Movement",
            Self::Sprint => "Sprint",
            Self::Jump => "Jump / fly up",
            Self::Sneak => "Sneak / fly down",
            Self::Attack => "Attack / mine",
            Self::Use => "Use / place",
            Self::Chat => "Chat",
            Self::Pause => "Pause",
            Self::Settings => "Touch settings",
            Self::Inventory => "Inventory",
            Self::Debug => "Debug overlay (F3)",
            Self::Perspective => "Camera perspective (F5)",
            Self::Offhand => "Swap hands",
            Self::Shield => "Raise shield",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ControlStyle {
    /// Classic Bedrock look: every built-in control in the MCPE style.
    #[default]
    Mcpe,
    /// GoyControl style (customizable static buttons, custom joystick, up to 4 events, no icons).
    GoyControl,
}
impl ControlStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mcpe => "MCPE",
            Self::GoyControl => "Vortex Controls",
        }
    }
    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Mcpe => "Vanilla Bedrock touch controls",
            Self::GoyControl => "Vortex touch controls",
        }
    }
    pub fn section_title(self) -> &'static str {
        match self {
            Self::Mcpe => "MCPE Controls",
            Self::GoyControl => "Vortex Controls",
        }
    }
    pub fn storage_subdir(self) -> &'static str {
        match self {
            Self::Mcpe => "controls/mcpe",
            Self::GoyControl => "controls/goycontrol",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetMeta {
    pub id: String,
    pub name: String,
    pub description: String,
    pub system: ControlStyle,
    pub is_default: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JoystickMoveArea {
    /// Move in mid-bottom-left region from anywhere inside that zone.
    MidBottomLeft,
    /// Move anywhere on the right side (ignores buttons).
    RightSideAnywhere,
    /// Joystick stays in its fixed absolute placement.
    AbsoluteFixed,
    /// Floating joystick center follows the finger where touched.
    #[default]
    FollowFinger,
}
impl JoystickMoveArea {
    pub const ALL: [Self; 4] = [
        Self::MidBottomLeft,
        Self::RightSideAnywhere,
        Self::AbsoluteFixed,
        Self::FollowFinger,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::MidBottomLeft => "Mid-Bottom Left (Anywhere)",
            Self::RightSideAnywhere => "Right Side (Ignores Buttons)",
            Self::AbsoluteFixed => "Joystick in Absolute Place",
            Self::FollowFinger => "Follow Finger (Floating)",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::MidBottomLeft => Self::RightSideAnywhere,
            Self::RightSideAnywhere => Self::AbsoluteFixed,
            Self::AbsoluteFixed => Self::FollowFinger,
            Self::FollowFinger => Self::MidBottomLeft,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct JoystickStyle {
    pub stick_stroke: f32,
    pub stick_stroke_color: u32,
    pub stick_color: u32,
    pub stick_opacity: f32,
    pub stick_size: f32,
    pub base_stroke: f32,
    pub base_stroke_color: u32,
    pub base_color: u32,
    pub base_opacity: f32,
    pub base_roundness: f32,
    pub move_area: JoystickMoveArea,
}
impl Default for JoystickStyle {
    fn default() -> Self {
        Self {
            stick_stroke: 1.4,
            stick_stroke_color: 0xFFEED322, // #22D3EE (ABGR)
            stick_color: 0xFFF9F5F1,        // #F1F5F9 (ABGR)
            stick_opacity: 0.86,
            stick_size: 0.42,
            base_stroke: 1.1,
            base_stroke_color: 0xFFFFFFFF,  // #FFFFFF (ABGR)
            base_color: 0xFF14100C,         // #0C1014 (ABGR)
            base_opacity: 0.46,
            base_roundness: 50.0,
            move_area: JoystickMoveArea::FollowFinger,
        }
    }
}
impl JoystickStyle {
    pub fn sanitize(&mut self) {
        self.stick_stroke = if self.stick_stroke.is_finite() {
            self.stick_stroke.clamp(0.0, 8.0)
        } else {
            2.0
        };
        self.stick_opacity = if self.stick_opacity.is_finite() {
            self.stick_opacity.clamp(0.0, 1.0)
        } else {
            0.90
        };
        self.stick_size = if self.stick_size.is_finite() {
            self.stick_size.clamp(0.20, 0.85)
        } else {
            0.42
        };
        self.base_stroke = if self.base_stroke.is_finite() {
            self.base_stroke.clamp(0.0, 8.0)
        } else {
            2.0
        };
        self.base_opacity = if self.base_opacity.is_finite() {
            self.base_opacity.clamp(0.0, 1.0)
        } else {
            0.72
        };
        self.base_roundness = if self.base_roundness.is_finite() {
            self.base_roundness.clamp(0.0, 50.0)
        } else {
            50.0
        };
    }
}

fn default_true() -> bool {
    true
}
fn default_one() -> f32 {
    1.0
}
fn default_stroke_size() -> f32 {
    1.6
}
fn default_roundness() -> f32 {
    3.0
}
fn default_stroke_color() -> u32 {
    0xFFFFFFFF // #FFFFFF (ABGR)
}
fn default_button_color() -> u32 {
    0xFF14100C // #0C1014 (ABGR)
}
fn default_shadow_size() -> f32 {
    0.0
}
fn default_shadow_color() -> u32 {
    0x96000000
}
fn default_click_color() -> u32 {
    0xFFD87E0E // #0E7ED8 (ABGR)
}
fn default_click_stroke() -> u32 {
    0xFFEED322 // #22D3EE (ABGR)
}
fn default_toggle_color() -> u32 {
    0xFFA16903 // #0369A1 (ABGR)
}
fn default_toggle_stroke() -> u32 {
    0xFFF9E867 // #67E8F9 (ABGR)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub center: [f32; 2],
    pub size: f32,
    pub opacity: f32,
    /// GoyControl Pass-through: dragging on this button also turns the camera.
    #[serde(default)]
    pub passthrough: bool,
    /// GoyControl Toggle mode: tapping latches the button on/off until tapped again.
    #[serde(default)]
    pub toggleable: bool,
    /// GoyControl Swipeable: sliding a finger from outside onto this button activates it.
    #[serde(default)]
    pub swipeable: bool,
    /// Button shape: 0 = Rounded, 1 = Square (Sharp 0px), 2 = Round/Circle, 3 = CutOctagon, 4 = Diamond, 5 = Hexagon, 6 = Triangle.
    #[serde(default)]
    pub shape: u8,
    /// Optional vector icon badge (0 = None/Text only, 1..=12 = built-in vector icon).
    #[serde(default)]
    pub icon_id: u8,
    /// Independent horizontal expansion ratio (drag right/left handle).
    #[serde(default = "default_one")]
    pub width_ratio: f32,
    /// Independent vertical expansion ratio (drag bottom/top handle).
    #[serde(default = "default_one")]
    pub height_ratio: f32,
    /// Component Style Manager: false = Default (MCPE look), true = Static (GoyControl look).
    #[serde(default)]
    pub use_goy_style: bool,
    #[serde(default = "default_stroke_size")]
    pub stroke_size: f32,
    #[serde(default)]
    pub stroke_margin: f32,
    #[serde(default = "default_roundness")]
    pub stroke_roundness: f32,
    #[serde(default = "default_stroke_color")]
    pub stroke_color: u32,
    #[serde(default = "default_button_color")]
    pub button_color: u32,
    #[serde(default = "default_shadow_size")]
    pub shadow_size: f32,
    #[serde(default = "default_shadow_color")]
    pub shadow_color: u32,
    #[serde(default = "default_roundness")]
    pub roundness: f32,
    #[serde(default = "default_click_color")]
    pub on_click_color: u32,
    #[serde(default = "default_click_stroke")]
    pub on_click_stroke_color: u32,
    #[serde(default = "default_toggle_color")]
    pub on_toggle_color: u32,
    #[serde(default = "default_toggle_stroke")]
    pub on_toggle_stroke_color: u32,
    /// Whether this control/button is visible while playing in the 3D world.
    #[serde(default = "default_true")]
    pub visible_in_game: bool,
    /// Whether this control/button is visible & interactive while a menu/inventory/title screen is open.
    #[serde(default)]
    pub visible_in_menu: bool,
}
impl Placement {
    pub fn new(x: f32, y: f32, size: f32) -> Self {
        Self {
            center: [x, y],
            size,
            opacity: 0.65,
            passthrough: false,
            toggleable: false,
            swipeable: false,
            shape: 0,
            icon_id: 0,
            width_ratio: 1.0,
            height_ratio: 1.0,
            use_goy_style: false,
            stroke_size: 1.0,
            stroke_margin: 0.0,
            stroke_roundness: 3.0,
            stroke_color: 0xFFFFFFFF,
            button_color: 0xFF14100C,
            shadow_size: 0.0,
            shadow_color: 0x96000000,
            roundness: 3.0,
            on_click_color: 0xFFD87E0E,
            on_click_stroke_color: 0xFFEED322,
            on_toggle_color: 0xFFA16903,
            on_toggle_stroke_color: 0xFFF9E867,
            visible_in_game: true,
            visible_in_menu: false,
        }
    }
    pub fn rect(self, aspect: f32) -> [f32; 4] {
        let wr = if self.width_ratio.is_finite() && self.width_ratio > 0.05 {
            self.width_ratio
        } else {
            1.0
        };
        let hr = if self.height_ratio.is_finite() && self.height_ratio > 0.05 {
            self.height_ratio
        } else {
            1.0
        };
        let sx = (self.size * wr) / aspect.max(0.1);
        let sy = self.size * hr;
        [self.center[0] - sx / 2.0, self.center[1] - sy / 2.0, sx, sy]
    }
    pub fn sanitize(&mut self) {
        if !self.size.is_finite() {
            self.size = 0.15;
        }
        if !self.opacity.is_finite() {
            self.opacity = 0.65;
        }
        self.size = self.size.clamp(0.045, 0.45);
        self.opacity = self.opacity.clamp(0.0, 1.0);
        self.shape = self.shape.min(6);
        self.icon_id = self.icon_id.min(12);
        self.width_ratio = if self.width_ratio.is_finite() && self.width_ratio > 0.05 {
            self.width_ratio.clamp(0.3, 6.0)
        } else {
            1.0
        };
        self.height_ratio = if self.height_ratio.is_finite() && self.height_ratio > 0.05 {
            self.height_ratio.clamp(0.3, 4.0)
        } else {
            1.0
        };
        self.stroke_size = if self.stroke_size.is_finite() {
            self.stroke_size.clamp(0.0, 8.0)
        } else {
            1.6
        };
        self.stroke_margin = if self.stroke_margin.is_finite() {
            self.stroke_margin.clamp(-4.0, 8.0)
        } else {
            0.0
        };
        self.stroke_roundness = if self.stroke_roundness.is_finite() {
            self.stroke_roundness.clamp(0.0, 50.0)
        } else {
            10.0
        };
        self.shadow_size = if self.shadow_size.is_finite() {
            self.shadow_size.clamp(0.0, 12.0)
        } else {
            0.0
        };
        self.roundness = if self.roundness.is_finite() {
            self.roundness.clamp(0.0, 50.0)
        } else {
            10.0
        };
        for c in &mut self.center {
            *c = if c.is_finite() {
                c.clamp(0.005, 0.995)
            } else {
                0.5
            };
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    pub split_controls: bool,
    pub contextual_interact: bool,
    pub left_handed: bool,
    pub sprint_with_joystick: bool,
    pub swap_jump_sneak: bool,
    pub sensitivity: f32,
    pub sensitivity_horizontal: f32,
    pub sensitivity_vertical: f32,
    #[serde(default)]
    pub invert_y: bool,
    pub offhand_button: bool,
    pub shield_button: bool,
    pub circle_size: f32,
    pub button_scale: f32,
    pub custom_buttons: Vec<super::CustomButton>,
    pub analog_movement: bool,
    pub sprint_button: bool,
    pub sprint_toggle: bool,
    /// The sprint control latches: a tap keeps sprinting until tapped again.
    #[serde(default)]
    pub toggle_sprint: bool,
    pub inventory_controls: bool,
    #[serde(default)]
    pub virtual_mouse_enabled: bool,
    #[serde(default)]
    pub disable_game_animations: bool,
    #[serde(default = "default_true")]
    pub zero_latency_touch: bool,
    #[serde(default = "default_res_scale")]
    pub resolution_scale_percent: u32,
    pub virtual_mouse_sensitivity: f32,
    /// Rendered size of the virtual mouse pointer, where 1.0 is the default height.
    #[serde(default = "default_pointer_scale")]
    pub virtual_mouse_pointer_scale: f32,
    pub crosshair_gestures: bool,
    pub attack_button_look: bool,
    pub gyroscope: bool,
    pub gyro_sensitivity: f32,
    pub attack_indicator_left: bool,
    pub dynamic_joystick: bool,
    /// Fraction of the width, from the movement edge inward, where a dynamic
    /// joystick may start.
    pub dynamic_area_x: f32,
    /// Fraction of the height the dynamic area spans, centred on the movement
    /// control (1.0 is the full surface).
    pub dynamic_area_y: f32,
    #[serde(default)]
    pub auto_jump: bool,
    #[serde(default)]
    pub vibrate: bool,
    #[serde(deserialize_with = "deserialize_visibility")]
    pub button_visibility: [u8; 14],
    pub horizontal_margin: f32,
    pub vertical_margin: f32,
    #[serde(default = "default_profile_name")]
    pub active_profile: String,
    #[serde(default = "default_profile_name")]
    pub default_profile: String,
    #[serde(default = "default_profile_name")]
    pub preset_id: String,
    #[serde(default = "default_preset_display_name")]
    pub preset_name: String,
    #[serde(default = "default_mcpe_preset_desc")]
    pub preset_description: String,
    #[serde(default = "default_profile_name")]
    pub active_mcpe_preset: String,
    #[serde(default = "default_profile_name")]
    pub active_goy_preset: String,
    #[serde(default)]
    pub control_style: ControlStyle,
    #[serde(default)]
    pub joystick_style: JoystickStyle,
    #[serde(default = "default_floating_pos")]
    pub floating_menu_pos: [f32; 2],
    #[serde(default)]
    pub snap_to_grid: bool,
    /// Optional custom display names for the 14 built-in controls (empty = default Control::name()).
    #[serde(default)]
    pub control_labels: [String; 14],
    #[serde(deserialize_with = "deserialize_layouts")]
    pub layouts: [[Placement; 14]; 3],
}
fn default_profile_name() -> String {
    "default".into()
}
fn default_preset_display_name() -> String {
    "Default".into()
}
fn default_mcpe_preset_desc() -> String {
    "Vanilla touch controls".into()
}
fn default_goy_preset_desc() -> String {
    "MojoLauncher exact default layout (v4)".into()
}
fn default_floating_pos() -> [f32; 2] {
    [0.73, 0.0]
}
fn is_legacy_floating_pos(pos: [f32; 2]) -> bool {
    ((pos[0] - 0.02).abs() < 0.006 && (pos[1] - 0.03).abs() < 0.006)
        || ((pos[0] - 0.48).abs() < 0.006 && (pos[1] - 0.02).abs() < 0.006)
        || ((pos[0] - 0.955).abs() < 0.006 && (pos[1] - 0.025).abs() < 0.006)
}
fn default_pointer_scale() -> f32 {
    1.0
}
fn default_res_scale() -> u32 {
    100
}
// Append new buttons without resetting a player's existing ten-button layout.
fn deserialize_layouts<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<[[Placement; 14]; 3], D::Error> {
    let rows = Vec::<Vec<Placement>>::deserialize(deserializer)?;
    if rows.len() != 3 || rows.iter().any(|r| !matches!(r.len(), 10 | 12 | 14)) {
        return Err(serde::de::Error::custom(
            "expected three touch layouts of 10, 12 or 14 controls",
        ));
    }
    let mut layouts = Settings::default().layouts;
    for (output, input) in layouts.iter_mut().zip(rows) {
        output[..input.len()].copy_from_slice(&input);
    }
    Ok(layouts)
}
fn deserialize_visibility<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[u8; 14], D::Error> {
    let old = Vec::<u8>::deserialize(d)?;
    if !matches!(old.len(), 12 | 14) {
        return Err(serde::de::Error::custom(
            "expected 12 or 14 visibility values",
        ));
    }
    let mut values = [0; 14];
    values[..old.len()].copy_from_slice(&old);
    Ok(values)
}
impl Default for Settings {
    fn default() -> Self {
        let base = [
            Placement::new(0.13, 0.76, 0.32),
            Placement::new(0.72, 0.78, 0.105),
            Placement::new(0.92, 0.78, 0.16),
            Placement::new(0.81, 0.86, 0.115),
            Placement::new(0.80, 0.64, 0.16),
            Placement::new(0.92, 0.52, 0.16),
            Placement::new(0.46, 0.055, 0.075),
            Placement::new(0.50, 0.055, 0.075),
            Placement::new(0.54, 0.055, 0.075),
            Placement::new(0.73, 0.95, 0.075),
            Placement::new(0.42, 0.055, 0.075),
            Placement::new(0.58, 0.055, 0.075),
            Placement::new(0.80, 0.96, 0.075),
            Placement::new(0.92, 0.36, 0.12),
        ];
        let mut layouts = [base; 3];
        layouts[2][Control::Sneak as usize] = Placement::new(0.13, 0.76, 0.10);
        layouts[2][Control::Jump as usize] = Placement::new(0.90, 0.78, 0.14);
        for row in &mut layouts {
            for c in Control::ALL {
                row[c as usize].visible_in_game = true;
                row[c as usize].visible_in_menu = false;
            }
            row[Control::Attack as usize].passthrough = true;
        }
        Self {
            mode: Mode::Crosshair,
            split_controls: false,
            contextual_interact: false,
            left_handed: false,
            sprint_with_joystick: false,
            swap_jump_sneak: false,
            sensitivity: 1.0,
            sensitivity_horizontal: 1.0,
            sensitivity_vertical: 1.0,
            invert_y: false,
            offhand_button: false,
            shield_button: true,
            circle_size: 32.0,
            button_scale: 1.0,
            custom_buttons: Vec::new(),
            analog_movement: false,
            sprint_button: true,
            sprint_toggle: false,
            toggle_sprint: false,
            inventory_controls: false,
            virtual_mouse_enabled: false,
            disable_game_animations: false,
            zero_latency_touch: true,
            resolution_scale_percent: default_res_scale(),
            virtual_mouse_sensitivity: 1.0,
            virtual_mouse_pointer_scale: default_pointer_scale(),
            crosshair_gestures: false,
            attack_button_look: true,
            gyroscope: false,
            gyro_sensitivity: 1.0,
            attack_indicator_left: true,
            dynamic_joystick: true,
            dynamic_area_x: 0.25,
            dynamic_area_y: 1.0,
            auto_jump: false,
            vibrate: true,
            button_visibility: [0; 14],
            horizontal_margin: 0.0,
            vertical_margin: 0.0,
            active_profile: default_profile_name(),
            default_profile: default_profile_name(),
            preset_id: default_profile_name(),
            preset_name: default_preset_display_name(),
            preset_description: default_mcpe_preset_desc(),
            active_mcpe_preset: default_profile_name(),
            active_goy_preset: default_profile_name(),
            control_style: ControlStyle::Mcpe,
            joystick_style: JoystickStyle::default(),
            floating_menu_pos: default_floating_pos(),
            snap_to_grid: false,
            control_labels: std::array::from_fn(|_| String::new()),
            layouts,
        }
    }
}
impl Settings {
    /// Protected factory Default layout for MCPE Controls.
    pub fn default_mcpe() -> Self {
        Self::default()
    }

    /// Protected factory Default layout for GoyControl.
    pub fn default_goycontrol() -> Self {
        let mut s = Self {
            control_style: ControlStyle::GoyControl,
            mode: Mode::Dpad,
            split_controls: true,
            floating_menu_pos: default_floating_pos(),
            preset_id: default_profile_name(),
            active_profile: default_profile_name(),
            preset_name: default_preset_display_name(),
            preset_description: default_goy_preset_desc(),
            joystick_style: JoystickStyle::default(),
            custom_buttons: Self::default_goy_buttons(),
            ..Self::default()
        };
        for m in 0..3 {
            let mut mv = Placement::new(0.0892, 0.8095, 0.36);
            mv.opacity = 0.0;
            mv.visible_in_game = false;
            mv.visible_in_menu = false;
            s.layouts[m][Control::Move as usize] = mv;
        }
        for c in Control::ALL {
            s.button_visibility[c as usize] = 2;
        }
        s.sanitize();
        s
    }

    /// Returns the protected Default configuration for the specified control system.
    pub fn default_for_style(style: ControlStyle) -> Self {
        match style {
            ControlStyle::Mcpe => Self::default_mcpe(),
            ControlStyle::GoyControl => Self::default_goycontrol(),
        }
    }

    /// Keep legacy built-in controls from rendering alongside the Vortex custom-button layout.
    fn hide_legacy_builtin_controls(&mut self) {
        for c in Control::ALL {
            self.button_visibility[c as usize] = 2;
            for row in &mut self.layouts {
                row[c as usize].visible_in_game = false;
                row[c as usize].visible_in_menu = false;
            }
        }
    }

    /// Storage directory for a control system (`controls/mcpe` or `controls/goycontrol`).
    pub fn system_dir(game_home: &std::path::Path, style: ControlStyle) -> std::path::PathBuf {
        game_home.join(style.storage_subdir())
    }

    /// Returns true if this configuration represents the protected Default preset of its system.
    pub fn is_default_preset(&self) -> bool {
        Self::sanitize_profile_name(&self.preset_id) == "default"
    }

    /// Returns the active preset ID for the given control system.
    pub fn active_preset_for(&self, style: ControlStyle) -> &str {
        let id = match style {
            ControlStyle::Mcpe => self.active_mcpe_preset.as_str(),
            ControlStyle::GoyControl => self.active_goy_preset.as_str(),
        };
        if id.trim().is_empty() { "default" } else { id }
    }

    pub fn load() -> Self {
        Self::load_from(std::path::Path::new("horizon-touch.json"))
    }
    pub fn load_from(path: &std::path::Path) -> Self {
        let mut s: Self = std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(Self::default_goycontrol);
        s.sanitize();
        if s.control_style == ControlStyle::Mcpe {
            // Migrate any legacy saved MCPE layout to the exact MojoLauncher default while
            // preserving the player's non-layout sensitivity, gyro, and mouse preferences.
            let old = s;
            s = Self::default_goycontrol();
            s.sensitivity = old.sensitivity;
            s.sensitivity_horizontal = old.sensitivity_horizontal;
            s.sensitivity_vertical = old.sensitivity_vertical;
            s.invert_y = old.invert_y;
            s.vibrate = old.vibrate;
            s.auto_jump = old.auto_jump;
            s.gyroscope = old.gyroscope;
            s.gyro_sensitivity = old.gyro_sensitivity;
            s.virtual_mouse_enabled = old.virtual_mouse_enabled;
            s.virtual_mouse_sensitivity = old.virtual_mouse_sensitivity;
            s.virtual_mouse_pointer_scale = old.virtual_mouse_pointer_scale;
            s.resolution_scale_percent = old.resolution_scale_percent;
            s.zero_latency_touch = old.zero_latency_touch;
            s.disable_game_animations = old.disable_game_animations;
            s.left_handed = old.left_handed;
            s.sprint_toggle = old.sprint_toggle;
            s.toggle_sprint = old.toggle_sprint;
            s.attack_button_look = old.attack_button_look;
            s.crosshair_gestures = old.crosshair_gestures;
            s.active_goy_preset = old.active_goy_preset;
            s.floating_menu_pos = old.floating_menu_pos;
        }
        if is_legacy_floating_pos(s.floating_menu_pos) {
            s.floating_menu_pos = default_floating_pos();
        }
        if s.control_style == ControlStyle::GoyControl {
            let refresh_default = s.is_default_preset()
                && (s.preset_description != default_goy_preset_desc()
                    || s.custom_buttons.iter().any(|b| {
                        (b.layouts[0].button_color == 0xFF1E1B2E
                            && b.layouts[0].stroke_color == 0xFF8A7AE6)
                            || (b.layouts[0].button_color == 0xFF1B130E
                                && b.layouts[0].stroke_color == 0xFFE1D5CB)
                    }));
            if s.custom_buttons.is_empty() || refresh_default {
                s.custom_buttons = Self::default_goy_buttons();
                for c in Control::ALL {
                    s.button_visibility[c as usize] = 2;
                }
            }
            if refresh_default {
                s.joystick_style = JoystickStyle::default();
                s.mode = Mode::Dpad;
                s.split_controls = true;
                for m in 0..3 {
                    let mut mv = Placement::new(0.0892, 0.8095, 0.36);
                    mv.opacity = 0.0;
                    mv.visible_in_game = false;
                    mv.visible_in_menu = false;
                    s.layouts[m][Control::Move as usize] = mv;
                }
                s.preset_description = default_goy_preset_desc();
            }
            // Older saves can retain the vanilla/MCPE movement pad visibility flags even
            // though their custom Mojo buttons are active. Keep the two layouts separate.
            s.hide_legacy_builtin_controls();
        }
        // Migrate legacy action:key.sneak / action:key.sprint tokens without overwriting user custom keybinds.
        for button in &mut s.custom_buttons {
            if button.key == "action:key.sneak" {
                button.key = "key.keyboard.left.shift".into();
                for extra in [&mut button.second_key, &mut button.third_key, &mut button.fourth_key] {
                    if *extra == "action:key.sneak" || *extra == "key.keyboard.left.shift" {
                        extra.clear();
                    }
                }
            } else if button.key == "action:key.sprint" {
                button.key = "key.keyboard.left.control".into();
                for extra in [&mut button.second_key, &mut button.third_key, &mut button.fourth_key] {
                    if *extra == "action:key.sprint" || *extra == "key.keyboard.left.control" {
                        extra.clear();
                    }
                }
            }
        }
        // Restore the original top-row spacing without moving custom layouts.
        for row in &mut s.layouts {
            for (control, old, new) in [
                (Control::Chat, 0.45, 0.46),
                (Control::Settings, 0.55, 0.54),
                (Control::Debug, 0.40, 0.42),
                (Control::Perspective, 0.60, 0.58),
            ] {
                let p = &mut row[control as usize];
                if p.center == [old, 0.055] && p.size == 0.075 {
                    p.center[0] = new;
                }
            }
        }
        // Migrate factory Swap placements only; keep the player's own layout.
        for row in &mut s.layouts {
            let swap = &mut row[Control::Offhand as usize];
            if matches!(swap.center, [0.68, 0.80] | [0.66, 0.38])
                && (swap.size - 0.09).abs() < 0.0001
            {
                swap.center = [0.80, 0.96];
                swap.size = 0.075;
            }
        }
        // Move the old factory sprint position only; keep customized placements.
        for mode in [Mode::Crosshair, Mode::Tap] {
            let sprint = &mut s.layouts[mode.index()][Control::Sprint as usize];
            if sprint.center == [0.13, 0.50] && (sprint.size - 0.105).abs() < 0.0001 {
                sprint.center = [0.72, 0.78];
            }
        }
        if (s.floating_menu_pos[0] - 0.44).abs() < 0.001
            && (s.floating_menu_pos[1] - 0.05).abs() < 0.001
        {
            s.floating_menu_pos = default_floating_pos();
        }
        s
    }
    pub fn sanitize(&mut self) {
        if self.mode == Mode::Tap && self.split_controls {
            self.mode = Mode::Crosshair;
            self.split_controls = false;
            self.crosshair_gestures = true;
        }
        if self.control_style == ControlStyle::Mcpe {
            if self.is_default_preset() {
                for row in &mut self.layouts {
                    row[Control::Attack as usize].passthrough = true;
                }
            }
            for row in &mut self.layouts {
                if row.iter().all(|p| p.visible_in_menu) {
                    for p in row.iter_mut() {
                        p.visible_in_menu = false;
                    }
                }
            }
        }
        if self.sprint_toggle != self.toggle_sprint {
            let latched = self.sprint_toggle || self.toggle_sprint;
            self.sprint_toggle = latched;
            self.toggle_sprint = latched;
        }
        self.virtual_mouse_sensitivity = if self.virtual_mouse_sensitivity.is_finite() {
            self.virtual_mouse_sensitivity.clamp(0.25, 3.0)
        } else {
            1.0
        };
        self.resolution_scale_percent = if self.resolution_scale_percent == 0 {
            100
        } else {
            self.resolution_scale_percent.clamp(25, 100)
        };
        self.virtual_mouse_pointer_scale = if self.virtual_mouse_pointer_scale.is_finite() {
            self.virtual_mouse_pointer_scale.clamp(0.5, 2.0)
        } else {
            default_pointer_scale()
        };
        self.gyro_sensitivity = if self.gyro_sensitivity.is_finite() {
            self.gyro_sensitivity.clamp(0.1, 3.0)
        } else {
            1.0
        };
        for value in [&mut self.horizontal_margin, &mut self.vertical_margin] {
            *value = if value.is_finite() {
                value.clamp(0.0, 0.12)
            } else {
                0.0
            };
        }
        if !self.sensitivity.is_finite() {
            self.sensitivity = 1.0;
        }
        self.sensitivity = self.sensitivity.clamp(0.1, 3.0);
        for value in [
            &mut self.sensitivity_horizontal,
            &mut self.sensitivity_vertical,
        ] {
            *value = if value.is_finite() {
                value.clamp(0.1, 3.0)
            } else {
                1.0
            };
        }
        self.button_scale = if self.button_scale.is_finite() {
            self.button_scale.clamp(0.5, 2.0)
        } else {
            1.0
        };
        self.dynamic_area_x = if self.dynamic_area_x.is_finite() {
            self.dynamic_area_x.clamp(0.0, 1.0)
        } else {
            0.25
        };
        self.dynamic_area_y = if self.dynamic_area_y.is_finite() {
            self.dynamic_area_y.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.circle_size = if self.circle_size.is_finite() {
            self.circle_size.clamp(16.0, 64.0)
        } else {
            32.0
        };
        self.custom_buttons.truncate(96);
        for button in &mut self.custom_buttons {
            if button.key.is_empty() {
                button.key = "key.keyboard.unknown".into();
            }
        }
        self.custom_buttons
            .retain(|b| super::CustomButton::valid_token(&b.key) || !b.active_tokens().is_empty());
        let is_mcpe = self.control_style == ControlStyle::Mcpe;
        for button in &mut self.custom_buttons {
            if is_mcpe {
                // Enforce strict single-binding exclusivity in MCPE mode (Keyboard OR Mouse)
                button.second_key.clear();
                button.third_key.clear();
                button.fourth_key.clear();
            } else {
                for extra in [&mut button.second_key, &mut button.third_key, &mut button.fourth_key] {
                    if *extra == "key.keyboard.unknown"
                        || (!extra.is_empty() && !super::CustomButton::valid_token(extra))
                    {
                        extra.clear();
                    }
                }
            }
            for p in &mut button.layouts {
                p.sanitize();
            }
        }
        if self.active_profile.trim().is_empty() {
            self.active_profile = default_profile_name();
        }
        if self.default_profile.trim().is_empty() {
            self.default_profile = default_profile_name();
        }
        if self.preset_id.trim().is_empty() {
            self.preset_id = Self::sanitize_profile_name(&self.active_profile);
        } else {
            self.preset_id = Self::sanitize_profile_name(&self.preset_id);
        }
        if self.active_mcpe_preset.trim().is_empty() {
            self.active_mcpe_preset = default_profile_name();
        } else {
            self.active_mcpe_preset = Self::sanitize_profile_name(&self.active_mcpe_preset);
        }
        if self.active_goy_preset.trim().is_empty() {
            self.active_goy_preset = default_profile_name();
        } else {
            self.active_goy_preset = Self::sanitize_profile_name(&self.active_goy_preset);
        }
        if self.preset_id == "default" {
            self.preset_name = "Default".into();
            if self.preset_description.trim().is_empty()
                || (self.control_style == ControlStyle::GoyControl
                    && self.preset_description == default_mcpe_preset_desc())
                || (self.control_style == ControlStyle::Mcpe
                    && self.preset_description == default_goy_preset_desc())
            {
                self.preset_description = match self.control_style {
                    ControlStyle::Mcpe => default_mcpe_preset_desc(),
                    ControlStyle::GoyControl => default_goy_preset_desc(),
                };
            }
        } else if self.preset_name.trim().is_empty()
            || (self.preset_name == "Default" && self.preset_id != "default")
        {
            self.preset_name = self.preset_id.clone();
        }
        self.joystick_style.sanitize();
        for (i, v) in self.floating_menu_pos.iter_mut().enumerate() {
            let def = default_floating_pos()[i];
            *v = if v.is_finite() {
                v.clamp(0.005, 0.96)
            } else {
                def
            };
        }
        for p in self.layouts.iter_mut().flatten() {
            p.sanitize();
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        let home = std::path::Path::new(".");
        if !self.is_default_preset() {
            let _ = self.save_profile(home, &self.preset_id);
        } else {
            Self::ensure_system_storage(home, self.control_style);
        }
        self.save_to(std::path::Path::new("horizon-touch.json"))
    }
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(temp, path)
    }
    pub fn sanitize_profile_name(name: &str) -> String {
        let cleaned: String = name
            .trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let trimmed = cleaned.trim_matches('-');
        if trimmed.is_empty() {
            "default".into()
        } else {
            trimmed.chars().take(40).collect()
        }
    }

    /// Ensures the independent storage directory for `style` (`controls/mcpe` or
    /// `controls/goycontrol`) exists, guarantees its protected `default.json` is intact,
    /// and migrates any legacy user profiles from `controlmap/` that match `style`.
    pub fn ensure_system_storage(game_home: &std::path::Path, style: ControlStyle) {
        let sys_dir = Self::system_dir(game_home, style);
        let _ = std::fs::create_dir_all(&sys_dir);
        let default_path = sys_dir.join("default.json");
        let needs_default = !default_path.is_file()
            || std::fs::read(&default_path)
                .ok()
                .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
                .is_none_or(|s| {
                    s.control_style != style
                        || s.preset_id != "default"
                        || (style == ControlStyle::GoyControl
                            && s.preset_description != default_goy_preset_desc())
                });
        if needs_default {
            let def = Self::default_for_style(style);
            let _ = def.save_to(&default_path);
        }
        // Migrate legacy user profiles from `controlmap/` into the matching system directory once.
        let legacy_dir = game_home.join("controlmap");
        if legacy_dir.is_dir() {
            for entry in std::fs::read_dir(&legacy_dir)
                .into_iter()
                .flatten()
                .flatten()
            {
                if !entry.file_type().is_ok_and(|t| t.is_file()) {
                    continue;
                }
                let fname = entry.file_name().to_string_lossy().into_owned();
                let Some(stem) = fname.strip_suffix(".json") else {
                    continue;
                };
                let clean = Self::sanitize_profile_name(stem);
                if clean == "default" {
                    continue;
                }
                let target = sys_dir.join(format!("{clean}.json"));
                if target.exists() {
                    continue;
                }
                if let Ok(bytes) = std::fs::read(entry.path())
                    && let Ok(mut parsed) = serde_json::from_slice::<Self>(&bytes)
                {
                    if parsed.control_style == style {
                        parsed.preset_id = clean.clone();
                        parsed.active_profile = clean.clone();
                        if parsed.preset_name.trim().is_empty() || parsed.preset_name == "Default" {
                            parsed.preset_name = stem.to_owned();
                        }
                        if parsed.preset_description.trim().is_empty() {
                            parsed.preset_description = format!("Saved {} preset", style.label());
                        }
                        parsed.sanitize();
                        let _ = parsed.save_to(&target);
                    }
                }
            }
        }
    }

    /// Lists all presets belonging to `style` (`MCPE` or `GoyControl` independently).
    /// Always includes the protected `Default` preset first, followed by user-created presets.
    pub fn list_presets(game_home: &std::path::Path, style: ControlStyle) -> Vec<PresetMeta> {
        Self::ensure_system_storage(game_home, style);
        let default_desc = match style {
            ControlStyle::Mcpe => default_mcpe_preset_desc(),
            ControlStyle::GoyControl => default_goy_preset_desc(),
        };
        let mut out = vec![PresetMeta {
            id: "default".into(),
            name: "Default".into(),
            description: default_desc,
            system: style,
            is_default: true,
        }];
        let dir = Self::system_dir(game_home, style);
        let mut user_presets = Vec::new();
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let Some(stem) = file_name.strip_suffix(".json") else {
                continue;
            };
            let clean = Self::sanitize_profile_name(stem);
            if clean == "default" {
                continue;
            }
            if let Ok(bytes) = std::fs::read(entry.path())
                && let Ok(parsed) = serde_json::from_slice::<Self>(&bytes)
            {
                let name =
                    if parsed.preset_name.trim().is_empty() || parsed.preset_name == "Default" {
                        clean.clone()
                    } else {
                        parsed.preset_name.trim().to_owned()
                    };
                let description = if parsed.preset_description.trim().is_empty() {
                    format!("Custom {} layout", style.label())
                } else {
                    parsed.preset_description.trim().to_owned()
                };
                user_presets.push(PresetMeta {
                    id: clean,
                    name,
                    description,
                    system: style,
                    is_default: false,
                });
            }
        }
        user_presets.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        user_presets.dedup_by(|a, b| a.id == b.id);
        out.extend(user_presets);
        out
    }

    /// Loads a preset for a specific control system (`MCPE` or `GoyControl`).
    /// Loading `"default"` always returns the protected factory Default for that system.
    pub fn load_preset(game_home: &std::path::Path, style: ControlStyle, id: &str) -> Self {
        Self::ensure_system_storage(game_home, style);
        let clean = Self::sanitize_profile_name(id);
        if clean == "default" {
            let def = Self::default_for_style(style);
            let default_path = Self::system_dir(game_home, style).join("default.json");
            let _ = def.save_to(&default_path);
            return def;
        }
        let candidate = Self::system_dir(game_home, style).join(format!("{clean}.json"));
        if candidate.is_file() {
            let mut loaded = Self::load_from(&candidate);
            loaded.control_style = style;
            loaded.preset_id = clean.clone();
            loaded.active_profile = clean;
            if loaded.preset_name.trim().is_empty() || loaded.preset_name == "Default" {
                loaded.preset_name = loaded.preset_id.clone();
            }
            loaded.sanitize();
            loaded
        } else {
            Self::default_for_style(style)
        }
    }

    /// Allocates a unique user preset ID inside `controls/<style>/` that is never `"default"`.
    pub fn allocate_unique_preset_id(
        game_home: &std::path::Path,
        style: ControlStyle,
        desired_name: &str,
    ) -> String {
        Self::ensure_system_storage(game_home, style);
        let base_raw = Self::sanitize_profile_name(desired_name);
        let base = if base_raw == "default" {
            "custom-preset".to_owned()
        } else {
            base_raw
        };
        let dir = Self::system_dir(game_home, style);
        if !dir.join(format!("{base}.json")).exists() {
            return base;
        }
        for index in 2..=999 {
            let candidate = format!("{base}-{index}");
            if !dir.join(format!("{candidate}.json")).exists() {
                return candidate;
            }
        }
        format!("{base}-copy")
    }

    /// Duplicates any preset in `style` (including `"default"`) into a brand-new independent preset
    /// with the specified `new_name` and `new_description`. Never modifies the original preset.
    pub fn copy_preset(
        game_home: &std::path::Path,
        style: ControlStyle,
        source_id: &str,
        new_name: &str,
        new_description: &str,
    ) -> std::io::Result<PresetMeta> {
        let trimmed_name = new_name.trim();
        let display_name =
            if trimmed_name.is_empty() || trimmed_name.eq_ignore_ascii_case("default") {
                "Custom Copy".to_owned()
            } else {
                trimmed_name.chars().take(48).collect()
            };
        let trimmed_desc = new_description.trim();
        let display_desc = if trimmed_desc.is_empty() {
            format!("Copied from {source_id}")
        } else {
            trimmed_desc.chars().take(120).collect()
        };
        let mut duplicated = Self::load_preset(game_home, style, source_id);
        let new_id = Self::allocate_unique_preset_id(game_home, style, &display_name);
        duplicated.control_style = style;
        duplicated.preset_id = new_id.clone();
        duplicated.active_profile = new_id.clone();
        duplicated.preset_name = display_name.clone();
        duplicated.preset_description = display_desc.clone();
        match style {
            ControlStyle::Mcpe => duplicated.active_mcpe_preset = new_id.clone(),
            ControlStyle::GoyControl => duplicated.active_goy_preset = new_id.clone(),
        }
        duplicated.sanitize();
        let target = Self::system_dir(game_home, style).join(format!("{new_id}.json"));
        duplicated.save_to(&target)?;
        Ok(PresetMeta {
            id: new_id,
            name: display_name,
            description: display_desc,
            system: style,
            is_default: false,
        })
    }

    /// Updates the name and description of a user-created preset.
    /// Rejects modifying the protected `"default"` preset.
    pub fn update_preset_meta(
        &mut self,
        game_home: &std::path::Path,
        style: ControlStyle,
        id: &str,
        new_name: &str,
        new_description: &str,
    ) -> std::io::Result<PresetMeta> {
        let clean = Self::sanitize_profile_name(id);
        if clean == "default" {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "The Default preset is protected and cannot be modified",
            ));
        }
        let target = Self::system_dir(game_home, style).join(format!("{clean}.json"));
        if !target.is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Preset not found",
            ));
        }
        let mut preset = Self::load_from(&target);
        let name_str: String = new_name.trim().chars().take(48).collect();
        let desc_str: String = new_description.trim().chars().take(120).collect();
        preset.control_style = style;
        preset.preset_id = clean.clone();
        preset.active_profile = clean.clone();
        if !name_str.is_empty() && !name_str.eq_ignore_ascii_case("default") {
            preset.preset_name = name_str;
        }
        preset.preset_description = desc_str;
        preset.sanitize();
        preset.save_to(&target)?;
        if self.control_style == style && self.preset_id == clean {
            self.preset_name = preset.preset_name.clone();
            self.preset_description = preset.preset_description.clone();
            let _ = self.save_to(&game_home.join("horizon-touch.json"));
        }
        Ok(PresetMeta {
            id: clean,
            name: preset.preset_name,
            description: preset.preset_description,
            system: style,
            is_default: false,
        })
    }

    /// Selects and activates a preset within `style`, preserving both systems' remembered selections.
    pub fn select_preset(&mut self, game_home: &std::path::Path, style: ControlStyle, id: &str) {
        let prev_mcpe = self.active_mcpe_preset.clone();
        let prev_goy = self.active_goy_preset.clone();
        let prev_floating = self.floating_menu_pos;
        let prev_invert_y = self.invert_y;
        let prev_vm_enabled = self.virtual_mouse_enabled;
        let prev_vm_sens = self.virtual_mouse_sensitivity;
        let prev_pointer_scale = self.virtual_mouse_pointer_scale;
        let prev_vibrate = self.vibrate;
        let prev_auto_jump = self.auto_jump;
        let prev_zero_latency = self.zero_latency_touch;
        let mut loaded = Self::load_preset(game_home, style, id);
        let clean = loaded.preset_id.clone();
        loaded.active_mcpe_preset = if style == ControlStyle::Mcpe {
            clean.clone()
        } else {
            prev_mcpe
        };
        loaded.active_goy_preset = if style == ControlStyle::GoyControl {
            clean.clone()
        } else {
            prev_goy
        };
        loaded.floating_menu_pos = if is_legacy_floating_pos(prev_floating) {
            default_floating_pos()
        } else {
            prev_floating
        };
        loaded.invert_y = prev_invert_y;
        loaded.virtual_mouse_enabled = prev_vm_enabled;
        loaded.virtual_mouse_sensitivity = prev_vm_sens;
        loaded.virtual_mouse_pointer_scale = prev_pointer_scale;
        loaded.vibrate = prev_vibrate;
        loaded.auto_jump = prev_auto_jump;
        loaded.zero_latency_touch = prev_zero_latency;
        *self = loaded;
        let _ = self.save_to(&game_home.join("horizon-touch.json"));
    }

    /// Switches between MCPE and GoyControl.
    /// Immediately activates the selected system's saved configuration and remembered preset
    /// without transferring, merging, resetting, or overwriting the other system's layouts.
    pub fn switch_control_system(&mut self, game_home: &std::path::Path, target: ControlStyle) {
        Self::ensure_system_storage(game_home, ControlStyle::Mcpe);
        Self::ensure_system_storage(game_home, ControlStyle::GoyControl);
        // Remember current system's active preset ID
        let current_id = Self::sanitize_profile_name(&self.preset_id);
        match self.control_style {
            ControlStyle::Mcpe => self.active_mcpe_preset = current_id,
            ControlStyle::GoyControl => self.active_goy_preset = current_id,
        }
        // Persist any unsaved state of a user-created preset in its own system folder before switching
        if !self.is_default_preset() {
            let current_path = Self::system_dir(game_home, self.control_style)
                .join(format!("{}.json", self.preset_id));
            let _ = self.save_to(&current_path);
        }
        let target_preset_id = match target {
            ControlStyle::Mcpe => self.active_mcpe_preset.clone(),
            ControlStyle::GoyControl => self.active_goy_preset.clone(),
        };
        let prev_mcpe = self.active_mcpe_preset.clone();
        let prev_goy = self.active_goy_preset.clone();
        let prev_floating = self.floating_menu_pos;
        let prev_invert_y = self.invert_y;
        let prev_vm_enabled = self.virtual_mouse_enabled;
        let prev_vm_sens = self.virtual_mouse_sensitivity;
        let prev_pointer_scale = self.virtual_mouse_pointer_scale;
        let prev_vibrate = self.vibrate;
        let prev_auto_jump = self.auto_jump;
        let prev_zero_latency = self.zero_latency_touch;
        let mut loaded = Self::load_preset(game_home, target, &target_preset_id);
        loaded.control_style = target;
        loaded.active_mcpe_preset = prev_mcpe;
        loaded.active_goy_preset = prev_goy;
        loaded.floating_menu_pos = if is_legacy_floating_pos(prev_floating) {
            default_floating_pos()
        } else {
            prev_floating
        };
        loaded.invert_y = prev_invert_y;
        loaded.virtual_mouse_enabled = prev_vm_enabled;
        loaded.virtual_mouse_sensitivity = prev_vm_sens;
        loaded.virtual_mouse_pointer_scale = prev_pointer_scale;
        loaded.vibrate = prev_vibrate;
        loaded.auto_jump = prev_auto_jump;
        loaded.zero_latency_touch = prev_zero_latency;
        *self = loaded;
        let _ = self.save_to(&game_home.join("horizon-touch.json"));
    }

    /// Control Editor Save Option A: Replace the currently selected user-created preset.
    /// Protected: Returns PermissionDenied if the currently selected preset is `"default"`.
    pub fn save_replace_preset(&mut self, game_home: &std::path::Path) -> std::io::Result<()> {
        if self.is_default_preset() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "The Default preset cannot be replaced. Create a new preset instead.",
            ));
        }
        Self::ensure_system_storage(game_home, self.control_style);
        let clean = Self::sanitize_profile_name(&self.preset_id);
        self.preset_id = clean.clone();
        self.active_profile = clean.clone();
        match self.control_style {
            ControlStyle::Mcpe => self.active_mcpe_preset = clean.clone(),
            ControlStyle::GoyControl => self.active_goy_preset = clean.clone(),
        }
        self.sanitize();
        let target = Self::system_dir(game_home, self.control_style).join(format!("{clean}.json"));
        self.save_to(&target)?;
        self.save_to(&game_home.join("horizon-touch.json"))
    }

    /// Control Editor Save Option B: Save the current editor layout as a new independent preset
    /// in the active control system's storage directory and make it active.
    pub fn save_new_preset(
        &mut self,
        game_home: &std::path::Path,
        name: &str,
        description: &str,
    ) -> std::io::Result<PresetMeta> {
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Preset name cannot be empty",
            ));
        }
        if trimmed_name.eq_ignore_ascii_case("default") {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Cannot name a preset Default",
            ));
        }
        let style = self.control_style;
        let new_id = Self::allocate_unique_preset_id(game_home, style, trimmed_name);
        let display_name: String = trimmed_name.chars().take(48).collect();
        let display_desc: String = if description.trim().is_empty() {
            format!("Custom {} preset", style.label())
        } else {
            description.trim().chars().take(120).collect()
        };
        self.preset_id = new_id.clone();
        self.active_profile = new_id.clone();
        self.preset_name = display_name.clone();
        self.preset_description = display_desc.clone();
        match style {
            ControlStyle::Mcpe => self.active_mcpe_preset = new_id.clone(),
            ControlStyle::GoyControl => self.active_goy_preset = new_id.clone(),
        }
        self.sanitize();
        let target = Self::system_dir(game_home, style).join(format!("{new_id}.json"));
        self.save_to(&target)?;
        self.save_to(&game_home.join("horizon-touch.json"))?;
        Ok(PresetMeta {
            id: new_id,
            name: display_name,
            description: display_desc,
            system: style,
            is_default: false,
        })
    }

    /// Finds an existing user preset in `style` with the same name (case-insensitive) or sanitized ID.
    pub fn find_preset_by_name(
        game_home: &std::path::Path,
        style: ControlStyle,
        desired_name: &str,
    ) -> Option<PresetMeta> {
        let trimmed = desired_name.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
            return None;
        }
        let clean = Self::sanitize_profile_name(trimmed);
        Self::list_presets(game_home, style)
            .into_iter()
            .find(|p| !p.is_default && (p.name.trim().eq_ignore_ascii_case(trimmed) || p.id == clean))
    }

    /// Saves the current layout under `name`, replacing the existing preset if one with the same
    /// name already exists (so duplicate preset names are never created).
    pub fn save_or_replace_preset_by_name(
        &mut self,
        game_home: &std::path::Path,
        name: &str,
        description: &str,
    ) -> std::io::Result<PresetMeta> {
        let style = self.control_style;
        if let Some(existing) = Self::find_preset_by_name(game_home, style, name) {
            let display_name: String = name.trim().chars().take(48).collect();
            let display_desc: String = if description.trim().is_empty() {
                existing.description.clone()
            } else {
                description.trim().chars().take(120).collect()
            };
            self.preset_id = existing.id.clone();
            self.active_profile = existing.id.clone();
            self.preset_name = display_name.clone();
            self.preset_description = display_desc.clone();
            match style {
                ControlStyle::Mcpe => self.active_mcpe_preset = existing.id.clone(),
                ControlStyle::GoyControl => self.active_goy_preset = existing.id.clone(),
            }
            self.sanitize();
            let target = Self::system_dir(game_home, style).join(format!("{}.json", existing.id));
            self.save_to(&target)?;
            self.save_to(&game_home.join("horizon-touch.json"))?;
            return Ok(PresetMeta {
                id: existing.id,
                name: display_name,
                description: display_desc,
                system: style,
                is_default: false,
            });
        }
        self.save_new_preset(game_home, name, description)
    }

    /// Copies `source_id` to `new_name`, replacing an existing preset with the same name if confirmed.
    pub fn copy_or_replace_preset_by_name(
        game_home: &std::path::Path,
        style: ControlStyle,
        source_id: &str,
        new_name: &str,
        new_description: &str,
    ) -> std::io::Result<PresetMeta> {
        if let Some(existing) = Self::find_preset_by_name(game_home, style, new_name) {
            let display_name: String = new_name.trim().chars().take(48).collect();
            let display_desc: String = if new_description.trim().is_empty() {
                existing.description.clone()
            } else {
                new_description.trim().chars().take(120).collect()
            };
            let mut duplicated = Self::load_preset(game_home, style, source_id);
            duplicated.control_style = style;
            duplicated.preset_id = existing.id.clone();
            duplicated.active_profile = existing.id.clone();
            duplicated.preset_name = display_name.clone();
            duplicated.preset_description = display_desc.clone();
            match style {
                ControlStyle::Mcpe => duplicated.active_mcpe_preset = existing.id.clone(),
                ControlStyle::GoyControl => duplicated.active_goy_preset = existing.id.clone(),
            }
            duplicated.sanitize();
            let target = Self::system_dir(game_home, style).join(format!("{}.json", existing.id));
            duplicated.save_to(&target)?;
            return Ok(PresetMeta {
                id: existing.id,
                name: display_name,
                description: display_desc,
                system: style,
                is_default: false,
            });
        }
        Self::copy_preset(game_home, style, source_id, new_name, new_description)
    }

    /// Automatically detects whether a JSON control file belongs to `MCPE` or `GoyControl`.
    pub fn detect_control_style(value: &serde_json::Value, parsed: &Self) -> ControlStyle {
        if let Some(raw_style) = value.get("control_style").and_then(|v| v.as_str()) {
            if raw_style.eq_ignore_ascii_case("goy-control")
                || raw_style.eq_ignore_ascii_case("goycontrol")
            {
                return ControlStyle::GoyControl;
            }
            if raw_style.eq_ignore_ascii_case("mcpe") {
                return ControlStyle::Mcpe;
            }
        }
        let has_goy_features = parsed.custom_buttons.iter().any(|b| {
            !b.second_key.is_empty()
                || !b.third_key.is_empty()
                || !b.fourth_key.is_empty()
                || b.layouts.iter().any(|p| p.use_goy_style)
        }) || parsed.button_visibility[Control::Jump as usize] == 2;
        if has_goy_features {
            ControlStyle::GoyControl
        } else {
            parsed.control_style
        }
    }

    /// Detects and imports a control layout JSON buffer (supporting MojoLauncher / PojavLauncher
    /// `mControlDataList` files as well as Vortex / Horizon `Settings` JSON), saves it under
    /// `controls/goycontrol/`, and activates it immediately.
    pub fn detect_and_import_preset(
        game_home: &std::path::Path,
        bytes: &[u8],
        file_name: &str,
    ) -> std::result::Result<PresetMeta, String> {
        let trimmed_bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
        let value: serde_json::Value = serde_json::from_slice(trimmed_bytes)
            .map_err(|e| format!("Invalid control JSON file: {e}"))?;
        let Some(obj) = value.as_object() else {
            return Err("Control preset JSON must be a JSON object.".into());
        };

        let mut parsed = if let Some(mojo) = parse_mojo_pojav_preset(obj)? {
            mojo
        } else {
            let looks_like_horizon = obj.contains_key("custom_buttons")
                || obj.contains_key("layouts")
                || obj.contains_key("control_style")
                || obj.contains_key("preset_id")
                || obj.contains_key("button_visibility")
                || obj.contains_key("mode");
            if !looks_like_horizon {
                return Err(
                    "Unrecognized control JSON. Pick a MojoLauncher, PojavLauncher, or Vortex control .json file."
                        .into(),
                );
            }
            let mut h: Self = serde_json::from_value(value.clone())
                .map_err(|e| format!("Unrecognized control preset format: {e}"))?;
            let _detected = Self::detect_control_style(&value, &h);
            // Normalize imported layouts into the active Mojo Controls engine so they appear right away.
            if h.control_style != ControlStyle::GoyControl {
                h.control_style = ControlStyle::GoyControl;
                if h.custom_buttons.is_empty() {
                    for row in &mut h.layouts {
                        for p in row.iter_mut() {
                            p.use_goy_style = true;
                        }
                    }
                } else {
                    for c in Control::ALL {
                        h.button_visibility[c as usize] = 2;
                    }
                    for btn in &mut h.custom_buttons {
                        for p in &mut btn.layouts {
                            p.use_goy_style = true;
                        }
                    }
                }
            }
            h
        };
        let style = ControlStyle::GoyControl;
        Self::ensure_system_storage(game_home, style);

        let clean_fname = file_name.trim();
        let no_ext = clean_fname
            .strip_suffix(".json")
            .or_else(|| clean_fname.strip_suffix(".JSON"))
            .unwrap_or(clean_fname);
        let stem = no_ext
            .strip_prefix("horizon-controls-")
            .or_else(|| no_ext.strip_prefix("vortex-controls-"))
            .unwrap_or(no_ext);
        let raw_name = if !parsed.preset_name.trim().is_empty()
            && !parsed.preset_name.trim().eq_ignore_ascii_case("default")
        {
            parsed.preset_name.trim().to_owned()
        } else if !stem.trim().is_empty() && !stem.trim().eq_ignore_ascii_case("default") {
            stem.trim().replace(['-', '_'], " ")
        } else {
            format!("Imported {}", style.label())
        };
        let display_name: String = raw_name.chars().take(48).collect();
        let display_desc: String = if parsed.preset_description.trim().is_empty()
            || parsed.preset_description == default_mcpe_preset_desc()
            || parsed.preset_description == default_goy_preset_desc()
        {
            format!("Imported {} control preset", style.label())
        } else {
            parsed.preset_description.trim().chars().take(120).collect()
        };

        let target_id = if let Some(existing) = Self::find_preset_by_name(game_home, style, &display_name) {
            existing.id
        } else {
            Self::allocate_unique_preset_id(game_home, style, &display_name)
        };

        parsed.control_style = style;
        parsed.hide_legacy_builtin_controls();
        parsed.preset_id = target_id.clone();
        parsed.active_profile = target_id.clone();
        parsed.preset_name = display_name.clone();
        parsed.preset_description = display_desc.clone();

        let current_touch_path = game_home.join("horizon-touch.json");
        let prev = Self::load_from(&current_touch_path);
        parsed.active_mcpe_preset = prev.active_mcpe_preset;
        parsed.active_goy_preset = target_id.clone();
        parsed.sanitize();

        let dest = Self::system_dir(game_home, style).join(format!("{target_id}.json"));
        parsed.save_to(&dest).map_err(|e| e.to_string())?;
        parsed
            .save_to(&current_touch_path)
            .map_err(|e| e.to_string())?;

        Ok(PresetMeta {
            id: target_id,
            name: display_name,
            description: display_desc,
            system: style,
            is_default: false,
        })
    }

    pub fn list_profiles(game_home: &std::path::Path) -> Vec<String> {
        let active = Self::load_from(&game_home.join("horizon-touch.json"));
        Self::list_presets(game_home, active.control_style)
            .into_iter()
            .map(|p| p.id)
            .collect()
    }
    pub fn save_profile(
        &self,
        game_home: &std::path::Path,
        name: &str,
    ) -> std::io::Result<std::path::PathBuf> {
        let style = self.control_style;
        Self::ensure_system_storage(game_home, style);
        let clean = Self::sanitize_profile_name(name);
        let dir = Self::system_dir(game_home, style);
        std::fs::create_dir_all(&dir)?;
        if clean == "default" {
            let def = Self::default_for_style(style);
            let target = dir.join("default.json");
            let _ = def.save_to(&target);
            let _ = self.save_to(&game_home.join("horizon-touch.json"));
            return Ok(target);
        }
        let mut copy = self.clone();
        copy.active_profile = clean.clone();
        copy.preset_id = clean.clone();
        if copy.preset_name.trim().is_empty() || copy.preset_name == "Default" {
            copy.preset_name = name.trim().to_owned();
        }
        match style {
            ControlStyle::Mcpe => copy.active_mcpe_preset = clean.clone(),
            ControlStyle::GoyControl => copy.active_goy_preset = clean.clone(),
        }
        let target = dir.join(format!("{clean}.json"));
        copy.save_to(&target)?;
        let active_file = game_home.join("horizon-touch.json");
        let _ = copy.save_to(&active_file);
        Ok(target)
    }
    pub const PRESETS: [(&'static str, &'static str, &'static str); 1] = [(
        "default",
        "Default",
        "Protected default layout for the active control system",
    )];

    /// Builds the super-optimized default GoyControl button layout (static buttons, no icons,
    /// custom stroke/shadow/roundness, comfortable touch sizes, dedicated Mouse button, and
    /// smart `visible_in_game` / `visible_in_menu` defaults).
    pub fn default_goy_buttons() -> Vec<super::CustomButton> {
        #[allow(clippy::too_many_arguments)]
        let make = |label: &str,
                    k1: &str,
                    x: f32,
                    y: f32,
                    sz: f32,
                    wr: f32,
                    hr: f32,
                    pass: bool,
                    tog: bool,
                    opacity: f32,
                    in_game: bool,
                    in_menu: bool| {
            let mut p = Placement::new(x, y, sz);
            p.width_ratio = wr;
            p.height_ratio = hr;
            p.passthrough = pass;
            p.toggleable = tog;
            p.use_goy_style = true;
            p.shape = 0;
            p.opacity = opacity;
            // Exact MojoLauncher default layout styling: sharp borderless flat dark tiles,
            // crisp white text/glyphs, soft press tint, subtle Vortex Neon toggle highlight.
            p.button_color = 0xFF000000;
            p.on_click_color = 0xFF5A5A5A;
            p.on_toggle_color = 0xFF1A4D24; // ABGR for #244D1A
            p.stroke_size = 0.0;
            p.stroke_margin = 0.0;
            p.stroke_color = 0xFFFFFFFF;
            p.on_click_stroke_color = 0xFFFFFFFF;
            p.on_toggle_stroke_color = 0xFF5AFF39; // ABGR for #39FF5A
            p.roundness = 0.0;
            p.stroke_roundness = 0.0;
            p.shadow_size = 0.0;
            p.swipeable = matches!(label, "▲" | "◀" | "▼" | "▶");
            p.visible_in_game = in_game;
            p.visible_in_menu = in_menu;
            super::CustomButton {
                key: k1.into(),
                second_key: String::new(),
                third_key: String::new(),
                fourth_key: String::new(),
                custom_label: label.into(),
                always_visible: in_menu,
                layouts: [p; 3],
            }
        };
        // Exact 1:1 MojoLauncher 16-button default layout (measured from 2408x1080 screenshot):
        // top-left flush strip (DEBUG, CHAT, KEYBOARD, TAB) + 3RD below DEBUG, top-right MOUSE,
        // bottom-left 3x3 square block (PRI/▲/SEC, ◀/◇/▶, GUI/▼/INV), and right ⬛ Jump.
        vec![
            make("DEBUG", "key.keyboard.f3", 0.0470, 0.0410, 0.074, 2.58, 1.00, false, false, 0.86, true, false),
            make("CHAT", "key.keyboard.t", 0.1380, 0.0410, 0.074, 2.58, 1.00, false, false, 0.86, true, false),
            make("KEYBOARD", "keyboard.toggle", 0.2290, 0.0410, 0.074, 2.58, 1.00, false, false, 0.88, true, true),
            make("TAB", "key.keyboard.tab", 0.3200, 0.0410, 0.074, 2.58, 1.00, false, false, 0.86, true, false),
            make("3RD", "key.keyboard.f5", 0.0470, 0.1180, 0.074, 2.58, 1.00, false, false, 0.86, true, false),
            make("MOUSE", "mouse.virtual.toggle", 0.9530, 0.0410, 0.074, 2.58, 1.00, false, false, 0.90, true, true),
            // 3x3 bottom-left flush MojoLauncher control block
            make("PRI", "key.mouse.left", 0.0308, 0.6840, 0.120, 1.00, 1.00, true, false, 0.88, true, true),
            make("▲", "key.keyboard.w", 0.0892, 0.6840, 0.120, 1.00, 1.00, false, false, 0.88, true, false),
            make("SEC", "key.mouse.right", 0.1476, 0.6840, 0.120, 1.00, 1.00, true, false, 0.88, true, true),
            make("◀", "key.keyboard.a", 0.0308, 0.8095, 0.120, 1.00, 1.00, false, false, 0.88, true, false),
            make("◇", "key.keyboard.left.shift", 0.0892, 0.8095, 0.120, 1.00, 1.00, false, true, 0.88, true, false),
            make("▶", "key.keyboard.d", 0.1476, 0.8095, 0.120, 1.00, 1.00, false, false, 0.88, true, false),
            make("GUI", "key.keyboard.f1", 0.0308, 0.9350, 0.120, 1.00, 1.00, false, false, 0.88, true, false),
            make("▼", "key.keyboard.s", 0.0892, 0.9350, 0.120, 1.00, 1.00, false, false, 0.88, true, false),
            make("INV", "key.keyboard.e", 0.1476, 0.9350, 0.120, 1.00, 1.00, false, false, 0.88, true, true),
            // Bottom-right Jump square (aligned with middle D-pad row)
            make("⬛", "key.keyboard.space", 0.9125, 0.8095, 0.120, 1.00, 1.00, true, false, 0.88, true, false),
        ]
    }

    /// Applies the smart preset visibility (`Visible in Game` vs `Visible in Menu`) across all
    /// built-in controls and custom GoyControl buttons.
    pub fn apply_visibility_preset_all(&mut self) {
        let is_mcpe = self.control_style == ControlStyle::Mcpe;
        for row in &mut self.layouts {
            for c in Control::ALL {
                let in_menu = if is_mcpe {
                    false
                } else {
                    !matches!(
                        c,
                        Control::Move
                            | Control::Jump
                            | Control::Sneak
                            | Control::Sprint
                            | Control::Offhand
                            | Control::Shield
                    )
                };
                row[c as usize].visible_in_game = true;
                row[c as usize].visible_in_menu = in_menu;
            }
        }
        for btn in &mut self.custom_buttons {
            let label = btn.custom_label.trim().to_ascii_uppercase();
            let is_movement_only = matches!(
                label.as_str(),
                "JUMP" | "SNEAK" | "SPRINT" | "SWAP" | "DROP" | "DEBUG" | "3RD" | "CHAT" | "TAB"
            ) || matches!(
                btn.key.as_str(),
                "key.keyboard.space"
                    | "action:key.jump"
                    | "key.keyboard.left.shift"
                    | "action:key.sneak"
                    | "key.keyboard.left.control"
                    | "action:key.sprint"
                    | "key.keyboard.q"
                    | "action:key.drop"
                    | "key.keyboard.f"
                    | "action:key.swapOffhand"
            );
            for p in &mut btn.layouts {
                p.visible_in_game = true;
                p.visible_in_menu = !is_movement_only;
            }
            btn.always_visible = !is_movement_only;
        }
    }

    pub fn set_control_style(&mut self, style: ControlStyle) {
        self.control_style = style;
        match style {
            ControlStyle::Mcpe => {
                self.button_visibility = [0; 14];
                self.custom_buttons.retain(|b| !b.layouts[0].use_goy_style);
            }
            ControlStyle::GoyControl => {
                self.mode = Mode::Dpad;
                self.split_controls = true;
                if self.custom_buttons.is_empty() {
                    self.custom_buttons = Self::default_goy_buttons();
                }
                self.hide_legacy_builtin_controls();
            }
        }
        self.sanitize();
    }

    pub fn apply_preset(&mut self, name: &str) {
        let clean = Self::sanitize_profile_name(name);
        if clean == "default" {
            let style = self.control_style;
            let prev_mcpe = self.active_mcpe_preset.clone();
            let prev_goy = self.active_goy_preset.clone();
            let prev_floating = self.floating_menu_pos;
            let prev_invert_y = self.invert_y;
            let prev_vm_enabled = self.virtual_mouse_enabled;
            let prev_vm_sens = self.virtual_mouse_sensitivity;
            let prev_pointer_scale = self.virtual_mouse_pointer_scale;
            let prev_vibrate = self.vibrate;
            let prev_auto_jump = self.auto_jump;
            let prev_zero_latency = self.zero_latency_touch;
            *self = Self::default_for_style(style);
            self.active_mcpe_preset = prev_mcpe;
            self.active_goy_preset = prev_goy;
            self.floating_menu_pos = prev_floating;
            self.invert_y = prev_invert_y;
            self.virtual_mouse_enabled = prev_vm_enabled;
            self.virtual_mouse_sensitivity = prev_vm_sens;
            self.virtual_mouse_pointer_scale = prev_pointer_scale;
            self.vibrate = prev_vibrate;
            self.auto_jump = prev_auto_jump;
            self.zero_latency_touch = prev_zero_latency;
            match style {
                ControlStyle::Mcpe => self.active_mcpe_preset = "default".into(),
                ControlStyle::GoyControl => self.active_goy_preset = "default".into(),
            }
            return;
        }
        self.active_profile = clean.clone();
        self.preset_id = clean;
        self.sanitize();
    }

    pub fn set_as_default_always(&mut self, game_home: &std::path::Path) {
        self.default_profile = self.preset_id.clone();
        match self.control_style {
            ControlStyle::Mcpe => self.active_mcpe_preset = self.preset_id.clone(),
            ControlStyle::GoyControl => self.active_goy_preset = self.preset_id.clone(),
        }
        if !self.is_default_preset() {
            let _ = self.save_profile(game_home, &self.preset_id);
        }
        let _ = self.save_to(&game_home.join("horizon-touch.json"));
    }

    pub fn load_profile(game_home: &std::path::Path, name: &str) -> Self {
        let active = Self::load_from(&game_home.join("horizon-touch.json"));
        let mut loaded = Self::load_preset(game_home, active.control_style, name);
        loaded.active_mcpe_preset = active.active_mcpe_preset;
        loaded.active_goy_preset = active.active_goy_preset;
        loaded.floating_menu_pos = active.floating_menu_pos;
        loaded.invert_y = active.invert_y;
        loaded.virtual_mouse_enabled = active.virtual_mouse_enabled;
        loaded.virtual_mouse_sensitivity = active.virtual_mouse_sensitivity;
        loaded.virtual_mouse_pointer_scale = active.virtual_mouse_pointer_scale;
        loaded.vibrate = active.vibrate;
        loaded.auto_jump = active.auto_jump;
        loaded.zero_latency_touch = active.zero_latency_touch;
        match loaded.control_style {
            ControlStyle::Mcpe => loaded.active_mcpe_preset = loaded.preset_id.clone(),
            ControlStyle::GoyControl => loaded.active_goy_preset = loaded.preset_id.clone(),
        }
        let _ = loaded.save_to(&game_home.join("horizon-touch.json"));
        loaded
    }
    pub fn export_profile(
        &self,
        _root_home: &std::path::Path,
        game_home: &std::path::Path,
        name: &str,
    ) -> std::io::Result<std::path::PathBuf> {
        let clean = Self::sanitize_profile_name(name);
        if clean != "default" {
            let _ = self.save_profile(game_home, &clean);
        }
        let dir = Self::system_dir(game_home, self.control_style);
        std::fs::create_dir_all(&dir)?;
        let exported = dir.join(format!("{clean}.json"));
        self.save_to(&exported)?;
        Ok(exported)
    }
    pub fn crosshair(&self) -> bool {
        self.control_style == ControlStyle::GoyControl
            || self.mode == Mode::Crosshair
            || self.split_controls
    }
    /// Toggles split-touch (crosshair aiming vs tap-anywhere interaction) across all movement modes.
    pub fn toggle_split_touch(&mut self) {
        if self.crosshair() {
            self.split_controls = false;
            if self.mode == Mode::Crosshair {
                self.mode = Mode::Tap;
            }
        } else if self.mode == Mode::Tap {
            self.mode = Mode::Crosshair;
            self.split_controls = false;
        } else {
            self.split_controls = true;
        }
    }
    pub fn visible(&self, c: Control) -> bool {
        if self.control_style == ControlStyle::GoyControl && c != Control::Move {
            return false;
        }
        match self.button_visibility[c as usize] {
            1 => return true,
            2 => return false,
            _ => {}
        }
        match c {
            Control::Offhand => self.offhand_button,
            Control::Shield => self.shield_button && !self.visible(Control::Use),
            Control::Attack | Control::Use => self.crosshair(),
            Control::Sprint => {
                self.sprint_button && self.mode != Mode::Dpad && !self.sprint_with_joystick
            }
            _ => true,
        }
    }
    pub fn control_label(&self, c: Control) -> &str {
        let custom = self.control_labels[c as usize].trim();
        if custom.is_empty() {
            c.name()
        } else {
            custom
        }
    }
    pub fn slot(&self, c: Control) -> usize {
        match c {
            Control::Jump if self.mode == Mode::Dpad && self.swap_jump_sneak => {
                Control::Sneak as usize
            }
            Control::Sneak if self.mode == Mode::Dpad && self.swap_jump_sneak => {
                Control::Jump as usize
            }
            _ => c as usize,
        }
    }
    pub fn placement(&self, c: Control) -> Placement {
        let mut p = self.layouts[self.mode.index()][self.slot(c)];
        if self.left_handed {
            p.center[0] = 1.0 - p.center[0];
        }
        p
    }
}
pub fn contains([x, y, w, h]: [f32; 4], p: [f32; 2]) -> bool {
    (x..=x + w).contains(&p[0]) && (y..=y + h).contains(&p[1])
}

fn json_f32(v: &serde_json::Value) -> Option<f32> {
    v.as_f64()
        .map(|f| f as f32)
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f32>().ok()))
        .filter(|f| f.is_finite())
}

fn json_color_argb(v: &serde_json::Value) -> Option<u32> {
    match v {
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i as u32)
            } else if let Some(u) = n.as_u64() {
                Some(u as u32)
            } else {
                n.as_f64().filter(|f| f.is_finite()).map(|f| f as i64 as u32)
            }
        }
        serde_json::Value::String(s) => {
            let clean = s
                .trim()
                .trim_start_matches('#')
                .trim_start_matches("0x")
                .trim_start_matches("0X");
            let parsed = u32::from_str_radix(clean, 16).ok()?;
            if clean.len() <= 6 {
                Some(0xFF00_0000 | parsed)
            } else {
                Some(parsed)
            }
        }
        _ => None,
    }
}

fn argb_to_abgr(argb: u32) -> (u32, f32) {
    let a = ((argb >> 24) & 0xFF) as f32 / 255.0;
    let r = (argb >> 16) & 0xFF;
    let g = (argb >> 8) & 0xFF;
    let b = argb & 0xFF;
    (0xFF00_0000 | (b << 16) | (g << 8) | r, a)
}

fn glfw_to_token(code: i32) -> Option<&'static str> {
    match code {
        -1 => Some("keyboard.toggle"),
        -3 => Some("key.mouse.left"),
        -4 => Some("key.mouse.right"),
        -5 => Some("mouse.virtual.toggle"),
        -6 => Some("key.mouse.middle"),
        -7 => Some("mouse.scroll.up"),
        -8 => Some("mouse.scroll.down"),
        -9 => Some("key.keyboard.escape"),
        32 => Some("key.keyboard.space"),
        39 => Some("key.keyboard.apostrophe"),
        44 => Some("key.keyboard.comma"),
        45 => Some("key.keyboard.minus"),
        46 => Some("key.keyboard.period"),
        47 => Some("key.keyboard.slash"),
        48 => Some("key.keyboard.0"),
        49 => Some("key.keyboard.1"),
        50 => Some("key.keyboard.2"),
        51 => Some("key.keyboard.3"),
        52 => Some("key.keyboard.4"),
        53 => Some("key.keyboard.5"),
        54 => Some("key.keyboard.6"),
        55 => Some("key.keyboard.7"),
        56 => Some("key.keyboard.8"),
        57 => Some("key.keyboard.9"),
        59 => Some("key.keyboard.semicolon"),
        61 => Some("key.keyboard.equal"),
        65 => Some("key.keyboard.a"),
        66 => Some("key.keyboard.b"),
        67 => Some("key.keyboard.c"),
        68 => Some("key.keyboard.d"),
        69 => Some("key.keyboard.e"),
        70 => Some("key.keyboard.f"),
        71 => Some("key.keyboard.g"),
        72 => Some("key.keyboard.h"),
        73 => Some("key.keyboard.i"),
        74 => Some("key.keyboard.j"),
        75 => Some("key.keyboard.k"),
        76 => Some("key.keyboard.l"),
        77 => Some("key.keyboard.m"),
        78 => Some("key.keyboard.n"),
        79 => Some("key.keyboard.o"),
        80 => Some("key.keyboard.p"),
        81 => Some("key.keyboard.q"),
        82 => Some("key.keyboard.r"),
        83 => Some("key.keyboard.s"),
        84 => Some("key.keyboard.t"),
        85 => Some("key.keyboard.u"),
        86 => Some("key.keyboard.v"),
        87 => Some("key.keyboard.w"),
        88 => Some("key.keyboard.x"),
        89 => Some("key.keyboard.y"),
        90 => Some("key.keyboard.z"),
        91 => Some("key.keyboard.left.bracket"),
        92 => Some("key.keyboard.backslash"),
        93 => Some("key.keyboard.right.bracket"),
        96 => Some("key.keyboard.grave.accent"),
        256 => Some("key.keyboard.escape"),
        257 => Some("key.keyboard.enter"),
        258 => Some("key.keyboard.tab"),
        259 => Some("key.keyboard.backspace"),
        260 => Some("key.keyboard.insert"),
        261 => Some("key.keyboard.delete"),
        262 => Some("key.keyboard.right"),
        263 => Some("key.keyboard.left"),
        264 => Some("key.keyboard.down"),
        265 => Some("key.keyboard.up"),
        266 => Some("key.keyboard.page.up"),
        267 => Some("key.keyboard.page.down"),
        268 => Some("key.keyboard.home"),
        269 => Some("key.keyboard.end"),
        280 => Some("key.keyboard.caps.lock"),
        281 => Some("key.keyboard.scroll.lock"),
        282 => Some("key.keyboard.num.lock"),
        283 => Some("key.keyboard.print.screen"),
        284 => Some("key.keyboard.pause"),
        290 => Some("key.keyboard.f1"),
        291 => Some("key.keyboard.f2"),
        292 => Some("key.keyboard.f3"),
        293 => Some("key.keyboard.f4"),
        294 => Some("key.keyboard.f5"),
        295 => Some("key.keyboard.f6"),
        296 => Some("key.keyboard.f7"),
        297 => Some("key.keyboard.f8"),
        298 => Some("key.keyboard.f9"),
        299 => Some("key.keyboard.f10"),
        300 => Some("key.keyboard.f11"),
        301 => Some("key.keyboard.f12"),
        320 => Some("key.keyboard.keypad.0"),
        321 => Some("key.keyboard.keypad.1"),
        322 => Some("key.keyboard.keypad.2"),
        323 => Some("key.keyboard.keypad.3"),
        324 => Some("key.keyboard.keypad.4"),
        325 => Some("key.keyboard.keypad.5"),
        326 => Some("key.keyboard.keypad.6"),
        327 => Some("key.keyboard.keypad.7"),
        328 => Some("key.keyboard.keypad.8"),
        329 => Some("key.keyboard.keypad.9"),
        330 => Some("key.keyboard.keypad.period"),
        331 => Some("key.keyboard.keypad.divide"),
        332 => Some("key.keyboard.keypad.multiply"),
        333 => Some("key.keyboard.keypad.subtract"),
        334 => Some("key.keyboard.keypad.add"),
        335 => Some("key.keyboard.keypad.enter"),
        336 => Some("key.keyboard.keypad.equal"),
        340 => Some("key.keyboard.left.shift"),
        341 => Some("key.keyboard.left.control"),
        342 => Some("key.keyboard.left.alt"),
        343 => Some("key.keyboard.left.win"),
        344 => Some("key.keyboard.right.shift"),
        345 => Some("key.keyboard.right.control"),
        346 => Some("key.keyboard.right.alt"),
        347 => Some("key.keyboard.right.win"),
        348 => Some("key.keyboard.menu"),
        _ => None,
    }
}

fn parse_mojo_key(v: &serde_json::Value) -> Option<String> {
    if let Some(code) = v.as_i64() {
        let c = i32::try_from(code).ok()?;
        return glfw_to_token(c).map(str::to_owned);
    }
    if let Some(raw) = v.as_str() {
        let s = raw.trim();
        if s.is_empty() || s == "key.keyboard.unknown" {
            return None;
        }
        if super::CustomButton::valid_token(s) {
            return Some(s.to_owned());
        }
        if let Ok(code) = s.parse::<i32>() {
            return glfw_to_token(code).map(str::to_owned);
        }
    }
    None
}

#[derive(Clone, Copy)]
enum ExprTok {
    Num(f32),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
    Min,
    Max,
    Abs,
}

fn eval_mojo_expr(expr: &str, vars: &[(&str, f32)]) -> Option<f32> {
    let mut expanded = expr.trim().to_owned();
    if expanded.is_empty() {
        return None;
    }
    for (k, v) in vars {
        let needle = format!("${{{k}}}");
        if expanded.contains(&needle) {
            expanded = expanded.replace(&needle, &format!("({v})"));
        }
    }
    let bytes = expanded.as_bytes();
    let mut toks = Vec::with_capacity(32);
    let mut p = 0usize;
    while p < bytes.len() {
        let b = bytes[p];
        if b.is_ascii_whitespace() {
            p += 1;
            continue;
        }
        match b {
            b'+' => {
                toks.push(ExprTok::Plus);
                p += 1;
            }
            b'-' => {
                toks.push(ExprTok::Minus);
                p += 1;
            }
            b'*' => {
                toks.push(ExprTok::Star);
                p += 1;
            }
            b'/' => {
                toks.push(ExprTok::Slash);
                p += 1;
            }
            b'(' => {
                toks.push(ExprTok::LParen);
                p += 1;
            }
            b')' => {
                toks.push(ExprTok::RParen);
                p += 1;
            }
            b',' => {
                toks.push(ExprTok::Comma);
                p += 1;
            }
            b'0'..=b'9' | b'.' => {
                let start = p;
                while p < bytes.len() && (bytes[p].is_ascii_digit() || bytes[p] == b'.') {
                    p += 1;
                }
                let num = expanded[start..p].parse::<f32>().ok()?;
                toks.push(ExprTok::Num(num));
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let start = p;
                while p < bytes.len()
                    && (bytes[p].is_ascii_alphanumeric() || bytes[p] == b'_')
                {
                    p += 1;
                }
                let ident = expanded[start..p].to_ascii_lowercase();
                match ident.as_str() {
                    "min" => toks.push(ExprTok::Min),
                    "max" => toks.push(ExprTok::Max),
                    "abs" => toks.push(ExprTok::Abs),
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    let mut idx = 0usize;
    let val = parse_mojo_add(&toks, &mut idx, 0)?;
    if idx == toks.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

fn parse_mojo_add(toks: &[ExprTok], idx: &mut usize, depth: u8) -> Option<f32> {
    if depth > 32 {
        return None;
    }
    let mut lhs = parse_mojo_mul(toks, idx, depth + 1)?;
    while *idx < toks.len() {
        match toks[*idx] {
            ExprTok::Plus => {
                *idx += 1;
                lhs += parse_mojo_mul(toks, idx, depth + 1)?;
            }
            ExprTok::Minus => {
                *idx += 1;
                lhs -= parse_mojo_mul(toks, idx, depth + 1)?;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_mojo_mul(toks: &[ExprTok], idx: &mut usize, depth: u8) -> Option<f32> {
    if depth > 32 {
        return None;
    }
    let mut lhs = parse_mojo_unary(toks, idx, depth + 1)?;
    while *idx < toks.len() {
        match toks[*idx] {
            ExprTok::Star => {
                *idx += 1;
                lhs *= parse_mojo_unary(toks, idx, depth + 1)?;
            }
            ExprTok::Slash => {
                *idx += 1;
                let rhs = parse_mojo_unary(toks, idx, depth + 1)?;
                lhs = if rhs.abs() < 1e-6 { 0.0 } else { lhs / rhs };
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_mojo_unary(toks: &[ExprTok], idx: &mut usize, depth: u8) -> Option<f32> {
    if depth > 32 || *idx >= toks.len() {
        return None;
    }
    match toks[*idx] {
        ExprTok::Plus => {
            *idx += 1;
            parse_mojo_unary(toks, idx, depth + 1)
        }
        ExprTok::Minus => {
            *idx += 1;
            Some(-parse_mojo_unary(toks, idx, depth + 1)?)
        }
        ExprTok::Num(n) => {
            *idx += 1;
            Some(n)
        }
        ExprTok::LParen => {
            *idx += 1;
            let v = parse_mojo_add(toks, idx, depth + 1)?;
            if matches!(toks.get(*idx), Some(ExprTok::RParen)) {
                *idx += 1;
                Some(v)
            } else {
                None
            }
        }
        ExprTok::Abs => {
            *idx += 1;
            if !matches!(toks.get(*idx), Some(ExprTok::LParen)) {
                return None;
            }
            *idx += 1;
            let v = parse_mojo_add(toks, idx, depth + 1)?;
            if matches!(toks.get(*idx), Some(ExprTok::RParen)) {
                *idx += 1;
                Some(v.abs())
            } else {
                None
            }
        }
        ExprTok::Min | ExprTok::Max => {
            let is_min = matches!(toks[*idx], ExprTok::Min);
            *idx += 1;
            if !matches!(toks.get(*idx), Some(ExprTok::LParen)) {
                return None;
            }
            *idx += 1;
            let a = parse_mojo_add(toks, idx, depth + 1)?;
            if !matches!(toks.get(*idx), Some(ExprTok::Comma)) {
                return None;
            }
            *idx += 1;
            let b = parse_mojo_add(toks, idx, depth + 1)?;
            if matches!(toks.get(*idx), Some(ExprTok::RParen)) {
                *idx += 1;
                Some(if is_min { a.min(b) } else { a.max(b) })
            } else {
                None
            }
        }
        _ => None,
    }
}

fn resolve_mojo_rect(
    item: &serde_json::Map<String, serde_json::Value>,
    ref_w: f32,
    ref_h: f32,
    default_dim: f32,
) -> (f32, f32, f32, f32) {
    let bw = item
        .get("width")
        .and_then(json_f32)
        .unwrap_or(default_dim)
        .clamp(12.0, ref_w * 0.8);
    let bh = item
        .get("height")
        .and_then(json_f32)
        .unwrap_or(default_dim)
        .clamp(12.0, ref_h * 0.8);
    let margin = 2.0_f32;
    let vars = [
        ("screen_width", ref_w),
        ("screen_height", ref_h),
        ("width", bw),
        ("height", bh),
        ("margin", margin),
        ("preferred_scale", 1.0_f32),
        ("dp", 1.0_f32),
        ("left", 0.0_f32),
        ("top", 0.0_f32),
        ("right", (ref_w - bw - margin).max(0.0)),
        ("bottom", (ref_h - bh - margin).max(0.0)),
    ];
    let left = item
        .get("dynamicX")
        .and_then(|v| v.as_str())
        .and_then(|s| eval_mojo_expr(s, &vars))
        .or_else(|| {
            item.get("x").and_then(json_f32).map(|x| {
                if (0.0..=1.0).contains(&x) {
                    x * ref_w
                } else {
                    x
                }
            })
        })
        .unwrap_or((ref_w - bw) * 0.5);
    let top = item
        .get("dynamicY")
        .and_then(|v| v.as_str())
        .and_then(|s| eval_mojo_expr(s, &vars))
        .or_else(|| {
            item.get("y").and_then(json_f32).map(|y| {
                if (0.0..=1.0).contains(&y) {
                    y * ref_h
                } else {
                    y
                }
            })
        })
        .unwrap_or((ref_h - bh) * 0.5);
    (left, top, bw, bh)
}

fn build_mojo_button(
    item: &serde_json::Map<String, serde_json::Value>,
    ref_w: f32,
    ref_h: f32,
    override_pos: Option<(f32, f32)>,
) -> Option<super::CustomButton> {
    let mut keys: Vec<String> = Vec::with_capacity(4);
    let mut has_only_toggle_ctrl = false;
    if let Some(arr) = item.get("keycodes").and_then(|v| v.as_array()) {
        let mut saw_neg2 = false;
        let mut saw_other = false;
        for entry in arr {
            if entry.as_i64() == Some(-2) {
                saw_neg2 = true;
                continue;
            }
            if let Some(tok) = parse_mojo_key(entry) {
                saw_other = true;
                if keys.len() < 4 && !keys.iter().any(|k| k == &tok) {
                    keys.push(tok);
                }
            }
        }
        has_only_toggle_ctrl = saw_neg2 && !saw_other;
    } else if let Some(single) = item.get("key").and_then(parse_mojo_key) {
        keys.push(single);
    }
    if has_only_toggle_ctrl {
        return None;
    }
    let name = item
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_owned();
    if keys.is_empty() && name.is_empty() {
        return None;
    }

    let (mut left, mut top, bw, bh) = resolve_mojo_rect(item, ref_w, ref_h, 46.0);
    if let Some((ox, oy)) = override_pos {
        left = ox;
        top = oy;
    }
    let cx = ((left + bw * 0.5) / ref_w).clamp(0.005, 0.995);
    let cy = ((top + bh * 0.5) / ref_h).clamp(0.005, 0.995);
    let size = (bh / ref_h).clamp(0.045, 0.45);
    let width_ratio = (bw / bh.max(1.0)).clamp(0.3, 6.0);

    let raw_opacity = item.get("opacity").and_then(json_f32).unwrap_or(0.85);
    let (bg_abgr, bg_alpha) = item
        .get("bgColor")
        .and_then(json_color_argb)
        .map(argb_to_abgr)
        .unwrap_or((0xFF00_0000, 0.45));
    let (stroke_abgr, _) = item
        .get("strokeColor")
        .and_then(json_color_argb)
        .map(argb_to_abgr)
        .unwrap_or((0xFFFF_FFFF, 1.0));
    let stroke_w = item
        .get("strokeWidth")
        .and_then(json_f32)
        .unwrap_or(0.0)
        .clamp(0.0, 8.0);
    let corner_pct = item
        .get("cornerRadius")
        .and_then(json_f32)
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);
    let roundness = (corner_pct * 0.5).clamp(0.0, 50.0);
    let effective_opacity = if raw_opacity <= 0.01 {
        0.0
    } else if bg_alpha <= 0.02 && stroke_w > 0.0 {
        raw_opacity.clamp(0.25, 1.0)
    } else {
        raw_opacity.clamp(0.18, 1.0)
    };

    let mut p = Placement::new(cx, cy, size);
    p.width_ratio = width_ratio;
    p.height_ratio = 1.0;
    p.use_goy_style = true;
    p.shape = 0;
    p.opacity = effective_opacity;
    p.button_color = bg_abgr;
    p.on_click_color = 0xFF5A_5A5A;
    p.on_toggle_color = 0xFF1A_4D24;
    p.stroke_size = stroke_w;
    p.stroke_margin = 0.0;
    p.stroke_color = stroke_abgr;
    p.on_click_stroke_color = 0xFFFF_FFFF;
    p.on_toggle_stroke_color = 0xFF5A_FF39;
    p.roundness = roundness;
    p.stroke_roundness = roundness;
    p.shadow_size = 0.0;
    p.toggleable = item
        .get("isToggle")
        .or_else(|| item.get("isToggleable"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    p.passthrough = item
        .get("passThruEnabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    p.swipeable = item
        .get("isSwipeable")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    p.visible_in_game = item
        .get("displayInGame")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    p.visible_in_menu = item
        .get("displayInMenu")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let k1 = keys
        .first()
        .cloned()
        .unwrap_or_else(|| "key.keyboard.unknown".into());
    let k2 = keys.get(1).cloned().unwrap_or_default();
    let k3 = keys.get(2).cloned().unwrap_or_default();
    let k4 = keys.get(3).cloned().unwrap_or_default();
    let label = if name.is_empty() {
        super::custom::friendly_token_name_cow(&k1).into_owned()
    } else {
        name
    };
    Some(super::CustomButton {
        key: k1,
        second_key: k2,
        third_key: k3,
        fourth_key: k4,
        custom_label: label,
        always_visible: p.visible_in_menu,
        layouts: [p; 3],
    })
}

fn parse_mojo_pojav_preset(
    obj: &serde_json::Map<String, serde_json::Value>,
) -> std::result::Result<Option<Settings>, String> {
    let has_mojo_keys = obj.contains_key("mControlDataList")
        || obj.contains_key("mDrawerDataList")
        || obj.contains_key("mJoystickDataList");
    if !has_mojo_keys {
        return Ok(None);
    }
    let ref_w = 780.0_f32;
    let ref_h = 360.0_f32;
    let mut buttons: Vec<super::CustomButton> = Vec::new();

    if let Some(list) = obj.get("mControlDataList").and_then(|v| v.as_array()) {
        for entry in list {
            if buttons.len() >= 96 {
                break;
            }
            if let Some(item) = entry.as_object()
                && let Some(btn) = build_mojo_button(item, ref_w, ref_h, None)
            {
                buttons.push(btn);
            }
        }
    }

    if let Some(drawers) = obj.get("mDrawerDataList").and_then(|v| v.as_array()) {
        for drawer in drawers {
            let Some(dobj) = drawer.as_object() else {
                continue;
            };
            let props = dobj.get("properties").and_then(|v| v.as_object());
            let (dl, dt, dw, dh) = props
                .map(|p| resolve_mojo_rect(p, ref_w, ref_h, 42.0))
                .unwrap_or((16.0, 120.0, 42.0, 42.0));
            let orient = dobj
                .get("orientation")
                .and_then(|v| v.as_str())
                .unwrap_or("RIGHT")
                .to_ascii_uppercase();
            if let Some(children) = dobj.get("buttonProperties").and_then(|v| v.as_array()) {
                for (ci, child) in children.iter().enumerate() {
                    if buttons.len() >= 96 {
                        break;
                    }
                    let Some(cobj) = child.as_object() else {
                        continue;
                    };
                    let step = (ci + 1) as f32;
                    let gap = 2.0_f32;
                    let override_pos = match orient.as_str() {
                        "FREE" => None,
                        "LEFT" => Some((dl - step * (dw + gap), dt)),
                        "UP" => Some((dl, dt - step * (dh + gap))),
                        "DOWN" => Some((dl, dt + step * (dh + gap))),
                        _ => Some((dl + step * (dw + gap), dt)),
                    };
                    if let Some(btn) = build_mojo_button(cobj, ref_w, ref_h, override_pos) {
                        buttons.push(btn);
                    }
                }
            }
        }
    }

    let mut has_joystick = false;
    let mut s = Settings::default_goycontrol();
    if let Some(joys) = obj.get("mJoystickDataList").and_then(|v| v.as_array()) {
        if let Some(jobj) = joys.iter().find_map(|v| v.as_object()) {
            let (jl, jt, jw, jh) = resolve_mojo_rect(jobj, ref_w, ref_h, 110.0);
            let cx = ((jl + jw * 0.5) / ref_w).clamp(0.05, 0.95);
            let cy = ((jt + jh * 0.5) / ref_h).clamp(0.05, 0.95);
            let sz = (jh.max(jw) / ref_h).clamp(0.18, 0.45);
            for m in 0..3 {
                let mut mv = Placement::new(cx, cy, sz);
                mv.use_goy_style = true;
                mv.opacity = jobj.get("opacity").and_then(json_f32).unwrap_or(0.85).clamp(0.0, 1.0);
                mv.visible_in_game = jobj
                    .get("displayInGame")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                mv.visible_in_menu = jobj
                    .get("displayInMenu")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                s.layouts[m][Control::Move as usize] = mv;
            }
            s.mode = Mode::Crosshair;
            s.dynamic_joystick = !jobj
                .get("lockInPlace")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            s.button_visibility[Control::Move as usize] = 1;
            has_joystick = true;
        }
    }

    if buttons.is_empty() && !has_joystick {
        return Err("No control buttons found in this Mojo/Pojav JSON file.".into());
    }
    let count = buttons.len();
    s.custom_buttons = buttons;
    if !has_joystick {
        for c in Control::ALL {
            s.button_visibility[c as usize] = 2;
        }
    }
    s.preset_name = String::new();
    s.preset_description = format!("Imported Mojo/Pojav layout ({count} buttons)");
    Ok(Some(s))
}

#[cfg(test)]
mod tests {
    #[test]
    fn gyro_preferences_roundtrip_and_reject_bad_values() {
        let mut s = super::Settings::default();
        assert!(!s.gyroscope);
        s.gyroscope = true;
        s.gyro_sensitivity = 2.0;
        let restored: super::Settings =
            serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert!(restored.gyroscope);
        assert_eq!(restored.gyro_sensitivity, 2.0);
        s.gyro_sensitivity = f32::NAN;
        s.sanitize();
        assert_eq!(s.gyro_sensitivity, 1.0);
    }
    #[test]
    fn blank_buttons_and_game_actions_survive_settings_validation() {
        let mut settings = super::Settings::default();
        settings
            .custom_buttons
            .push(super::super::CustomButton::new(
                "key.keyboard.unknown".into(),
                0,
            ));
        settings
            .custom_buttons
            .push(super::super::CustomButton::new("action:key.jump".into(), 1));
        settings.sanitize();
        assert_eq!(settings.custom_buttons.len(), 2);
        let encoded = serde_json::to_string(&settings.custom_buttons[1]).unwrap();
        assert_eq!(
            serde_json::from_str::<super::super::CustomButton>(&encoded)
                .unwrap()
                .key,
            "action:key.jump"
        );
        assert!(!super::super::CustomButton::valid_token(
            "action:no-such-action"
        ));
        assert!(
            super::super::custom::choices(false)
                .iter()
                .any(|(token, _)| token == "action:key.attack")
        );
        assert!(
            super::super::custom::choices(true)
                .iter()
                .any(|(token, _)| token == "key.keyboard.z")
        );
    }

    use super::*;

    #[test]
    fn added_buttons_override_scheme_and_removed_buttons_stay_hidden() {
        let mut settings = Settings {
            mode: Mode::Tap,
            ..Settings::default()
        };
        assert!(!settings.visible(Control::Attack));
        settings.button_visibility[Control::Attack as usize] = 1;
        assert!(settings.visible(Control::Attack));
        settings.button_visibility[Control::Chat as usize] = 2;
        assert!(!settings.visible(Control::Chat));
        let restored: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert!(restored.visible(Control::Attack));
        assert!(!restored.visible(Control::Chat));
    }

    #[test]
    fn legacy_builtin_controls_are_hidden_without_dropping_custom_buttons() {
        let file = std::env::temp_dir().join(format!(
            "vortex-legacy-controls-{}.json",
            std::process::id()
        ));
        let mut settings = Settings::default_goycontrol();
        settings.button_visibility = [0; 14];
        for row in &mut settings.layouts {
            row[Control::Move as usize].visible_in_game = true;
            row[Control::Move as usize].visible_in_menu = true;
        }
        let mut user_button = super::super::CustomButton::new("key.keyboard.r".into(), 16);
        user_button.custom_label = "MY BUTTON".into();
        settings.custom_buttons.push(user_button);
        settings.save_to(&file).unwrap();

        let loaded = Settings::load_from(&file);
        assert_eq!(loaded.custom_buttons.len(), 17);
        assert_eq!(loaded.custom_buttons.last().unwrap().custom_label, "MY BUTTON");
        assert!(loaded.button_visibility.iter().all(|visibility| *visibility == 2));
        assert!(loaded.layouts.iter().all(|row| {
            !row[Control::Move as usize].visible_in_game
                && !row[Control::Move as usize].visible_in_menu
        }));
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn old_layout_preserves_custom_buttons_when_shortcuts_are_added() {
        let mut json = serde_json::to_value(Settings::default()).unwrap();
        json["circle_size"] = 48.into();
        for row in json["layouts"].as_array_mut().unwrap() {
            row.as_array_mut().unwrap().truncate(10);
            row[6]["center"] = serde_json::json!([0.25, 0.2]);
            row[6]["opacity"] = serde_json::json!(0.35);
        }
        let settings: Settings = serde_json::from_value(json).unwrap();
        assert_eq!(settings.circle_size, 48.0);
        for row in settings.layouts {
            assert_eq!(row[6].center, [0.25, 0.2]);
            assert_eq!(row[6].opacity, 0.35);
            assert_eq!(row[Control::Debug as usize].center, [0.42, 0.055]);
            assert_eq!(row[Control::Perspective as usize].center, [0.58, 0.055]);
        }
        let roundtrip: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert_eq!(roundtrip.layouts[0][6].center, [0.25, 0.2]);
    }
    #[test]
    fn swap_factory_migration_keeps_custom_positions() {
        let file =
            std::env::temp_dir().join(format!("horizon-swap-layout-{}.json", std::process::id()));
        let mut settings = Settings::default();
        settings.layouts[0][Control::Offhand as usize] = super::Placement::new(0.68, 0.80, 0.09);
        settings.layouts[1][Control::Offhand as usize].center = [0.55, 0.43];
        settings.layouts[2][Control::Offhand as usize] = super::Placement::new(0.66, 0.38, 0.09);
        settings.save_to(&file).unwrap();
        let read = Settings::load_from(&file);
        assert_eq!(
            read.layouts[0][Control::Offhand as usize].center,
            [0.80, 0.96]
        );
        assert_eq!(
            read.layouts[1][Control::Offhand as usize].center,
            [0.55, 0.43]
        );
        assert_eq!(
            read.layouts[2][Control::Offhand as usize].center,
            [0.80, 0.96]
        );
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn goy_control_style_and_three_events_roundtrip_and_resize() {
        let mut settings = Settings::default();
        settings.set_control_style(ControlStyle::GoyControl);
        assert_eq!(settings.control_style, ControlStyle::GoyControl);
        assert!(!settings.custom_buttons.is_empty());
        let mut btn = super::super::CustomButton::new("key.mouse.left".into(), 0);
        btn.set_event_slot(1, "key.keyboard.left.control".into());
        btn.set_event_slot(2, "key.keyboard.w".into());
        btn.custom_label = "MACRO".into();
        btn.layouts[0].use_goy_style = true;
        btn.layouts[0].width_ratio = 1.5;
        btn.layouts[0].height_ratio = 0.8;
        btn.layouts[0].stroke_size = 2.5;
        btn.layouts[0].stroke_margin = 1.5;
        btn.layouts[0].stroke_roundness = 12.0;
        btn.layouts[0].shadow_size = 4.0;
        btn.layouts[0].shape = 3;
        assert_eq!(btn.active_tokens().len(), 3);
        settings.custom_buttons.push(btn);
        settings.joystick_style.move_area = JoystickMoveArea::MidBottomLeft;
        let json = serde_json::to_vec(&settings).unwrap();
        let restored: Settings = serde_json::from_slice(&json).unwrap();
        assert_eq!(restored.control_style, ControlStyle::GoyControl);
        assert_eq!(
            restored.joystick_style.move_area,
            JoystickMoveArea::MidBottomLeft
        );
        let last = restored.custom_buttons.last().unwrap();
        assert_eq!(last.active_tokens().len(), 3);
        assert_eq!(last.layouts[0].width_ratio, 1.5);
        assert_eq!(last.layouts[0].shape, 3);
    }

    #[test]
    fn visible_in_game_and_menu_presets_and_named_profiles_roundtrip() {
        let mut settings = Settings::default();
        settings.set_control_style(ControlStyle::GoyControl);
        assert_eq!(settings.custom_buttons.len(), 16);
        // PRI, SEC, MOUSE, INV, KEYBOARD are visible in both game and menu; DEBUG, CHAT, TAB, 3RD, GUI are game-only
        let find_btn = |lbl: &str| {
            settings
                .custom_buttons
                .iter()
                .find(|b| b.custom_label == lbl)
                .unwrap()
        };
        for menu_btn in ["PRI", "SEC", "MOUSE", "INV", "KEYBOARD"] {
            let b = find_btn(menu_btn);
            assert!(b.layouts[0].visible_in_game, "{menu_btn} in game");
            assert!(b.layouts[0].visible_in_menu, "{menu_btn} in menu");
        }
        for game_btn in ["DEBUG", "CHAT", "TAB", "3RD", "GUI", "▲", "▼", "◀", "▶", "◇", "⬛"] {
            let b = find_btn(game_btn);
            assert!(b.layouts[0].visible_in_game, "{game_btn} in game");
            assert!(!b.layouts[0].visible_in_menu, "{game_btn} not in menu");
        }
        // Named profile save & load
        let tmp = std::env::temp_dir().join(format!("horizon-named-prof-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        settings.save_profile(&tmp, "My Custom PvP").unwrap();
        let listed = Settings::list_profiles(&tmp);
        assert!(listed.contains(&"my-custom-pvp".to_owned()));
        let loaded = Settings::load_profile(&tmp, "my-custom-pvp");
        assert_eq!(loaded.active_profile, "my-custom-pvp");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn imports_mojo_pojav_json_and_rejects_unrelated_json() {
        let tmp = std::env::temp_dir().join(format!("horizon-mojo-imp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(Settings::detect_and_import_preset(&tmp, b"{}", "empty.json").is_err());
        let sample = br#"{
            "version": 8,
            "scaledAt": 100.0,
            "mControlDataList": [
                {"name": "DEBUG", "keycodes": [292, 0, 0, 0], "dynamicX": "0", "dynamicY": "0", "width": 80, "height": 30, "opacity": 0.5, "displayInGame": true, "displayInMenu": false},
                {"name": "KEYBOARD", "keycodes": [-1, 0, 0, 0], "dynamicX": "2 * ${width}", "dynamicY": "0", "width": 80, "height": 30, "opacity": 0.8, "displayInGame": true, "displayInMenu": true},
                {"name": "PRI", "keycodes": [-3, 0, 0, 0], "dynamicX": "0", "dynamicY": "${screen_height} - 3 * ${height}", "width": 50, "height": 50, "passThruEnabled": true, "displayInGame": true, "displayInMenu": true},
                {"name": "MOUSE", "keycodes": [-5, 0, 0, 0], "dynamicX": "${right}", "dynamicY": "0", "width": 80, "height": 30, "displayInGame": true, "displayInMenu": true}
            ]
        }"#;
        let meta = Settings::detect_and_import_preset(&tmp, sample, "my_pvp.json").unwrap();
        assert_eq!(meta.system, ControlStyle::GoyControl);
        assert_eq!(meta.name, "my pvp");
        let active = Settings::load_from(&tmp.join("horizon-touch.json"));
        assert_eq!(active.custom_buttons.len(), 4);
        assert_eq!(active.custom_buttons[0].key, "key.keyboard.f3");
        assert_eq!(active.custom_buttons[1].key, "keyboard.toggle");
        assert_eq!(active.custom_buttons[2].key, "key.mouse.left");
        assert_eq!(active.custom_buttons[3].key, "mouse.virtual.toggle");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn independent_mcpe_and_goycontrol_storage_and_protected_defaults() {
        let tmp = std::env::temp_dir().join(format!("horizon-sep-systems-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);

        // Fresh default is MCPE Default
        let mut settings = Settings::default();
        assert_eq!(settings.control_style, ControlStyle::Mcpe);
        assert!(settings.is_default_preset());

        // Default preset cannot be replaced
        assert!(settings.save_replace_preset(&tmp).is_err());

        // Copy Default MCPE preset into a new MCPE preset
        let mcpe_copy = Settings::copy_preset(
            &tmp,
            ControlStyle::Mcpe,
            "default",
            "My MCPE Layout",
            "Customized Bedrock layout",
        )
        .unwrap();
        assert_eq!(mcpe_copy.id, "my-mcpe-layout");
        assert_eq!(mcpe_copy.system, ControlStyle::Mcpe);
        assert!(!mcpe_copy.is_default);
        assert!(
            tmp.join("controls/mcpe/my-mcpe-layout.json").is_file(),
            "MCPE preset stored in controls/mcpe/"
        );
        assert!(
            !tmp.join("controls/goycontrol/my-mcpe-layout.json")
                .is_file(),
            "MCPE preset never leaks into controls/goycontrol/"
        );

        // Select MCPE custom preset and modify Jump position, then Replace existing preset
        settings.select_preset(&tmp, ControlStyle::Mcpe, &mcpe_copy.id);
        assert!(!settings.is_default_preset());
        settings.layouts[0][Control::Jump as usize].center = [0.85, 0.70];
        settings.save_replace_preset(&tmp).unwrap();

        // Switch to GoyControl: activates GoyControl Default, remembers MCPE preset
        settings.switch_control_system(&tmp, ControlStyle::GoyControl);
        assert_eq!(settings.control_style, ControlStyle::GoyControl);
        assert_eq!(settings.preset_id, "default");
        assert_eq!(settings.active_mcpe_preset, "my-mcpe-layout");

        // Save a new GoyControl preset via Option B (Create new preset as...)
        settings.custom_buttons[0].layouts[0].center = [0.20, 0.25];
        let goy_new = settings
            .save_new_preset(&tmp, "Claw Pro", "4-finger GoyControl claw")
            .unwrap();
        assert_eq!(goy_new.id, "claw-pro");
        assert!(tmp.join("controls/goycontrol/claw-pro.json").is_file());
        assert!(!tmp.join("controls/mcpe/claw-pro.json").is_file());

        // Switch back to MCPE: immediately restores "my-mcpe-layout" and its Jump position,
        // while remembering GoyControl's "claw-pro"
        settings.switch_control_system(&tmp, ControlStyle::Mcpe);
        assert_eq!(settings.control_style, ControlStyle::Mcpe);
        assert_eq!(settings.preset_id, "my-mcpe-layout");
        assert_eq!(settings.active_goy_preset, "claw-pro");
        assert_eq!(
            settings.layouts[0][Control::Jump as usize].center,
            [0.85, 0.70]
        );

        // Verify MCPE Default was never modified
        let mcpe_def = Settings::load_preset(&tmp, ControlStyle::Mcpe, "default");
        assert_eq!(
            mcpe_def.layouts[0][Control::Jump as usize].center,
            [0.92, 0.78]
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn virtual_mouse_and_floating_menu_settings_persist_across_system_switches() {
        let tmp = std::env::temp_dir().join(format!("horizon-vm-persist-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);

        let mut settings = Settings::default();
        assert!(!settings.virtual_mouse_enabled);
        settings.virtual_mouse_enabled = true;
        settings.virtual_mouse_sensitivity = 1.75;
        settings.virtual_mouse_pointer_scale = 1.6;
        settings.vibrate = false;
        settings.auto_jump = true;
        settings.toggle_sprint = true;
        settings.sanitize();
        assert!(settings.sprint_toggle);

        settings.switch_control_system(&tmp, ControlStyle::GoyControl);
        assert!(settings.virtual_mouse_enabled);
        assert_eq!(settings.virtual_mouse_sensitivity, 1.75);
        assert_eq!(settings.virtual_mouse_pointer_scale, 1.6);
        assert!(!settings.vibrate);
        assert!(settings.auto_jump);

        settings.switch_control_system(&tmp, ControlStyle::Mcpe);
        assert!(settings.virtual_mouse_enabled);
        assert_eq!(settings.virtual_mouse_sensitivity, 1.75);
        assert_eq!(settings.virtual_mouse_pointer_scale, 1.6);
        assert!(!settings.vibrate);
        assert!(settings.auto_jump);

        // A layout file written before the pointer-size setting keeps the default size.
        let mut old_json = serde_json::to_value(Settings::default()).unwrap();
        old_json
            .as_object_mut()
            .unwrap()
            .remove("virtual_mouse_pointer_scale");
        let old: Settings = serde_json::from_value(old_json).unwrap();
        assert_eq!(old.virtual_mouse_pointer_scale, 1.0);

        // Sizes outside the slider's range clamp to its ends.
        settings.virtual_mouse_pointer_scale = 9.0;
        settings.sanitize();
        assert_eq!(settings.virtual_mouse_pointer_scale, 2.0);
        settings.virtual_mouse_pointer_scale = 0.1;
        settings.sanitize();
        assert_eq!(settings.virtual_mouse_pointer_scale, 0.5);

        // Split touch toggles cleanly between Crosshair and Tap modes
        assert!(settings.crosshair());
        settings.toggle_split_touch();
        assert!(!settings.crosshair());
        assert_eq!(settings.mode, Mode::Tap);
        settings.toggle_split_touch();
        assert!(settings.crosshair());
        assert_eq!(settings.mode, Mode::Crosshair);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn event_slot_4_detected_on_import_and_cleared_in_mcpe_sanitize() {
        let mut btn = super::super::CustomButton::new("key.keyboard.unknown".into(), 0);
        btn.set_event_slot(3, "key.keyboard.f5".into());
        // Out-of-range slot must not overwrite slot 4
        btn.set_event_slot(4, "key.keyboard.a".into());
        assert_eq!(btn.event_slot(3), "key.keyboard.f5");
        assert_eq!(btn.event_slot(4), "");

        // detect_control_style detects GoyControl when only fourth_key is set
        let mut goy = Settings::default();
        goy.custom_buttons = vec![btn.clone()];
        let mut val = serde_json::to_value(&goy).unwrap();
        val.as_object_mut().unwrap().remove("control_style");
        assert_eq!(Settings::detect_control_style(&val, &goy), ControlStyle::GoyControl);

        // MCPE sanitize clears all secondary slots including fourth_key
        let mut mcpe = Settings::default();
        mcpe.control_style = ControlStyle::Mcpe;
        mcpe.custom_buttons = vec![btn];
        mcpe.sanitize();
        assert!(mcpe.custom_buttons[0].fourth_key.is_empty());
    }
}
