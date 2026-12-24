use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SIZE: i32 = 480;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenKind {
    Clock,
    Stats,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelMode {
    IconOnly,
    #[default]
    IconAndText,
    TextOnly,
}

impl LabelMode {
    pub const ALL: [LabelMode; 3] = [
        LabelMode::IconOnly,
        LabelMode::IconAndText,
        LabelMode::TextOnly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LabelMode::IconOnly => "Icon Only",
            LabelMode::IconAndText => "Icon + Text",
            LabelMode::TextOnly => "Text Only",
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MetricIcon {
    Cpu,
    Gpu,
    Vram,
    Ram,
    Temp,
    Power,
    ClockSpeed,
    Fps,
    Fan,
    Pump,
    NetDown,
    NetUp,
    Network,
    Disk,
    Mainboard,
    Time,
    Date,
    Flame,
    Snowflake,
    Gamepad,
    Heart,
    Star,
    Pulse,
    Sparkle,
    Shield,
}

impl MetricIcon {
    pub const ALL: [MetricIcon; 25] = [
        Self::Cpu,
        Self::Gpu,
        Self::Vram,
        Self::Ram,
        Self::Temp,
        Self::Power,
        Self::ClockSpeed,
        Self::Fps,
        Self::Fan,
        Self::Pump,
        Self::NetDown,
        Self::NetUp,
        Self::Network,
        Self::Disk,
        Self::Mainboard,
        Self::Time,
        Self::Date,
        Self::Flame,
        Self::Snowflake,
        Self::Gamepad,
        Self::Heart,
        Self::Star,
        Self::Pulse,
        Self::Sparkle,
        Self::Shield,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Gpu => "GPU",
            Self::Vram => "VRAM",
            Self::Ram => "RAM",
            Self::Temp => "Temp",
            Self::Power => "Power",
            Self::ClockSpeed => "Clock",
            Self::Fps => "FPS",
            Self::Fan => "Fan",
            Self::Pump => "Pump",
            Self::NetDown => "Down",
            Self::NetUp => "Up",
            Self::Network => "Net",
            Self::Disk => "Disk",
            Self::Mainboard => "Board",
            Self::Time => "Time",
            Self::Date => "Date",
            Self::Flame => "Flame",
            Self::Snowflake => "Cool",
            Self::Gamepad => "Game",
            Self::Heart => "Heart",
            Self::Star => "Star",
            Self::Pulse => "Pulse",
            Self::Sparkle => "Sparkle",
            Self::Shield => "Shield",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabelPos {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl LabelPos {
    pub const ALL: [LabelPos; 4] = [
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleGroup {
    All,
    Modern,
    Gaming,
    Metrics,
    Aesthetic,
    Cute,
    Custom,
}

impl StyleGroup {
    pub const ALL: [StyleGroup; 7] = [
        StyleGroup::All,
        StyleGroup::Modern,
        StyleGroup::Gaming,
        StyleGroup::Metrics,
        StyleGroup::Aesthetic,
        StyleGroup::Cute,
        StyleGroup::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StyleGroup::All => "All",
            StyleGroup::Modern => "Modern",
            StyleGroup::Gaming => "Gaming",
            StyleGroup::Metrics => "Metrics",
            StyleGroup::Aesthetic => "Aesthetic",
            StyleGroup::Cute => "Cute",
            StyleGroup::Custom => "Custom",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WidgetStyle {
    #[default]
    Classic,
    // Modern (5)
    BentoGlass,
    LightFrosted,
    ArcGauges,
    SplitHorizon,
    PillFloat,
    // Gaming & Tech (5)
    CyberpunkGaming,
    CockpitSpeedo,
    TerminalDev,
    NeonFrame,
    EsportsBar,
    // Metrics & Charts (5)
    MetroFull,
    MinimalSparkline,
    MinimalGraphs,
    ThermalRadar,
    CompactTable,
    // Aesthetic & Clocks (6 + Classic)
    AnimeShowcase,
    SpaceGalaxy,
    AnalogMinimal,
    RetroDigital,
    FlipClock,
    BigTypoPoster,
    // Cute (8)
    MochiCat,
    BunnyMilk,
    SunnyChicks,
    StrawberryMilk,
    SleepyCloud,
    MoonKitty,
    BobaTea,
    ForestBear,
}

impl WidgetStyle {
    pub const WIDGET_STYLES: [WidgetStyle; 29] = [
        WidgetStyle::BentoGlass,
        WidgetStyle::LightFrosted,
        WidgetStyle::ArcGauges,
        WidgetStyle::SplitHorizon,
        WidgetStyle::PillFloat,
        WidgetStyle::CyberpunkGaming,
        WidgetStyle::CockpitSpeedo,
        WidgetStyle::TerminalDev,
        WidgetStyle::NeonFrame,
        WidgetStyle::EsportsBar,
        WidgetStyle::MetroFull,
        WidgetStyle::MinimalSparkline,
        WidgetStyle::MinimalGraphs,
        WidgetStyle::ThermalRadar,
        WidgetStyle::CompactTable,
        WidgetStyle::AnimeShowcase,
        WidgetStyle::SpaceGalaxy,
        WidgetStyle::AnalogMinimal,
        WidgetStyle::RetroDigital,
        WidgetStyle::FlipClock,
        WidgetStyle::BigTypoPoster,
        WidgetStyle::MochiCat,
        WidgetStyle::BunnyMilk,
        WidgetStyle::SunnyChicks,
        WidgetStyle::StrawberryMilk,
        WidgetStyle::SleepyCloud,
        WidgetStyle::MoonKitty,
        WidgetStyle::BobaTea,
        WidgetStyle::ForestBear,
    ];

    pub const ALL: [WidgetStyle; 30] = [
        WidgetStyle::BentoGlass,
        WidgetStyle::LightFrosted,
        WidgetStyle::ArcGauges,
        WidgetStyle::SplitHorizon,
        WidgetStyle::PillFloat,
        WidgetStyle::CyberpunkGaming,
        WidgetStyle::CockpitSpeedo,
        WidgetStyle::TerminalDev,
        WidgetStyle::NeonFrame,
        WidgetStyle::EsportsBar,
        WidgetStyle::MetroFull,
        WidgetStyle::MinimalSparkline,
        WidgetStyle::MinimalGraphs,
        WidgetStyle::ThermalRadar,
        WidgetStyle::CompactTable,
        WidgetStyle::AnimeShowcase,
        WidgetStyle::SpaceGalaxy,
        WidgetStyle::AnalogMinimal,
        WidgetStyle::RetroDigital,
        WidgetStyle::FlipClock,
        WidgetStyle::BigTypoPoster,
        WidgetStyle::MochiCat,
        WidgetStyle::BunnyMilk,
        WidgetStyle::SunnyChicks,
        WidgetStyle::StrawberryMilk,
        WidgetStyle::SleepyCloud,
        WidgetStyle::MoonKitty,
        WidgetStyle::BobaTea,
        WidgetStyle::ForestBear,
        WidgetStyle::Classic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WidgetStyle::Classic => "Classic (Freeform)",
            WidgetStyle::BentoGlass => "Bento Glass",
            WidgetStyle::LightFrosted => "Light Frosted",
            WidgetStyle::ArcGauges => "Arc Gauges",
            WidgetStyle::SplitHorizon => "Split Horizon",
            WidgetStyle::PillFloat => "Pill Float",
            WidgetStyle::CyberpunkGaming => "Cyberpunk Gaming",
            WidgetStyle::CockpitSpeedo => "Cockpit Speedo",
            WidgetStyle::TerminalDev => "Terminal / Dev",
            WidgetStyle::NeonFrame => "Neon Frame",
            WidgetStyle::EsportsBar => "Esports Bar",
            WidgetStyle::MetroFull => "Metro Full 4×4",
            WidgetStyle::MinimalSparkline => "Minimal Sparkline",
            WidgetStyle::MinimalGraphs => "Live Graphs",
            WidgetStyle::ThermalRadar => "Thermal Radar",
            WidgetStyle::CompactTable => "Compact Table",
            WidgetStyle::AnimeShowcase => "Anime Showcase",
            WidgetStyle::SpaceGalaxy => "Space Galaxy",
            WidgetStyle::AnalogMinimal => "Analog Minimal",
            WidgetStyle::RetroDigital => "Retro Digital",
            WidgetStyle::FlipClock => "Flip Clock",
            WidgetStyle::BigTypoPoster => "Big Typo Poster",
            WidgetStyle::MochiCat => "Mochi Cat",
            WidgetStyle::BunnyMilk => "Bunny Milk",
            WidgetStyle::SunnyChicks => "Sunny Chicks",
            WidgetStyle::StrawberryMilk => "Strawberry Milk",
            WidgetStyle::SleepyCloud => "Sleepy Cloud",
            WidgetStyle::MoonKitty => "Moon Kitty",
            WidgetStyle::BobaTea => "Boba Tea",
            WidgetStyle::ForestBear => "Forest Bear",
        }
    }

    pub fn group(self) -> StyleGroup {
        match self {
            WidgetStyle::BentoGlass
            | WidgetStyle::LightFrosted
            | WidgetStyle::ArcGauges
            | WidgetStyle::SplitHorizon
            | WidgetStyle::PillFloat => StyleGroup::Modern,
            WidgetStyle::CyberpunkGaming
            | WidgetStyle::CockpitSpeedo
            | WidgetStyle::TerminalDev
            | WidgetStyle::NeonFrame
            | WidgetStyle::EsportsBar => StyleGroup::Gaming,
            WidgetStyle::MetroFull
            | WidgetStyle::MinimalSparkline
            | WidgetStyle::MinimalGraphs
            | WidgetStyle::ThermalRadar
            | WidgetStyle::CompactTable => StyleGroup::Metrics,
            WidgetStyle::AnimeShowcase
            | WidgetStyle::SpaceGalaxy
            | WidgetStyle::AnalogMinimal
            | WidgetStyle::RetroDigital
            | WidgetStyle::FlipClock
            | WidgetStyle::BigTypoPoster
            | WidgetStyle::Classic => StyleGroup::Aesthetic,
            WidgetStyle::MochiCat
            | WidgetStyle::BunnyMilk
            | WidgetStyle::SunnyChicks
            | WidgetStyle::StrawberryMilk
            | WidgetStyle::SleepyCloud
            | WidgetStyle::MoonKitty
            | WidgetStyle::BobaTea
            | WidgetStyle::ForestBear => StyleGroup::Cute,
        }
    }

    pub fn short_desc(self) -> &'static str {
        match self {
            WidgetStyle::Classic => "Original freeform drag-and-drop layout",
            WidgetStyle::BentoGlass => "Modern frosted glass cards, crisp readability",
            WidgetStyle::LightFrosted => "Bright frosted glass with high-contrast dark text",
            WidgetStyle::ArcGauges => "270° dual arc gauges for CPU & GPU",
            WidgetStyle::SplitHorizon => "Large top clock with 3 bottom stat bars",
            WidgetStyle::PillFloat => "4 corner floating pills, open center canvas",
            WidgetStyle::CyberpunkGaming => "Chamfered sci-fi HUD with bold FPS readout",
            WidgetStyle::CockpitSpeedo => "Dual 180° tachometer gauges + FPS",
            WidgetStyle::TerminalDev => "Monospace developer CLI telemetry console",
            WidgetStyle::NeonFrame => "4-corner neon brackets + 3 bottom tiles",
            WidgetStyle::EsportsBar => "2 slim edge strips leaving 80% art clear",
            WidgetStyle::MetroFull => "Full 8-metric colorful bento grid",
            WidgetStyle::MinimalSparkline => "Minimal live sparkline trend curves",
            WidgetStyle::MinimalGraphs => "3 vertical live graphs along left edge",
            WidgetStyle::ThermalRadar => "2×2 thermal & fan cooling monitor",
            WidgetStyle::CompactTable => "7-row aligned technical telemetry table",
            WidgetStyle::AnimeShowcase => "Ultra-minimal overlay for full backdrop art",
            WidgetStyle::SpaceGalaxy => "3 concentric orbital telemetry rings",
            WidgetStyle::AnalogMinimal => "Classic analog dial with live vitals",
            WidgetStyle::RetroDigital => "Retro LED dot-matrix display",
            WidgetStyle::FlipClock => "Dual-card mechanical flip clock",
            WidgetStyle::BigTypoPoster => "Oversized 2-row lockscreen typography clock",
            WidgetStyle::MochiCat => "Warm cream pastel with cute black mochi cat",
            WidgetStyle::BunnyMilk => "Strawberry-pink pastel with peeking white bunny",
            WidgetStyle::SunnyChicks => "Sunny meadow with three cheerful yellow chicks",
            WidgetStyle::StrawberryMilk => "Scalloped pink awning with cute strawberries",
            WidgetStyle::SleepyCloud => "Soft sky blue with sleepy smiling rain cloud",
            WidgetStyle::MoonKitty => "Starry night sky with kitty sleeping on crescent moon",
            WidgetStyle::BobaTea => "Milk tea cup whose level rises & falls with CPU %",
            WidgetStyle::ForestBear => "Mint forest pastel with friendly little brown bear",
        }
    }

    pub fn swatch_colors(self) -> ([u8; 3], [u8; 3]) {
        match self {
            WidgetStyle::BentoGlass => ([15, 23, 42], [56, 189, 248]),
            WidgetStyle::LightFrosted => ([241, 245, 249], [14, 165, 233]),
            WidgetStyle::ArcGauges => ([17, 24, 39], [52, 211, 153]),
            WidgetStyle::SplitHorizon => ([14, 165, 233], [236, 72, 153]),
            WidgetStyle::PillFloat => ([56, 189, 248], [253, 224, 71]),
            WidgetStyle::CyberpunkGaming => ([17, 24, 39], [250, 204, 21]),
            WidgetStyle::CockpitSpeedo => ([69, 10, 10], [248, 113, 113]),
            WidgetStyle::TerminalDev => ([7, 10, 9], [52, 211, 153]),
            WidgetStyle::NeonFrame => ([30, 27, 75], [56, 189, 248]),
            WidgetStyle::EsportsBar => ([15, 23, 42], [250, 204, 21]),
            WidgetStyle::MetroFull => ([2, 132, 199], [16, 185, 129]),
            WidgetStyle::MinimalSparkline => ([15, 23, 42], [96, 165, 250]),
            WidgetStyle::MinimalGraphs => ([17, 24, 39], [56, 189, 248]),
            WidgetStyle::ThermalRadar => ([4, 47, 46], [251, 191, 36]),
            WidgetStyle::CompactTable => ([12, 16, 23], [148, 163, 184]),
            WidgetStyle::AnimeShowcase => ([236, 72, 153], [168, 85, 247]),
            WidgetStyle::SpaceGalaxy => ([30, 27, 75], [192, 132, 252]),
            WidgetStyle::AnalogMinimal => ([15, 23, 42], [203, 213, 225]),
            WidgetStyle::RetroDigital => ([24, 24, 27], [251, 191, 36]),
            WidgetStyle::FlipClock => ([17, 19, 24], [241, 245, 249]),
            WidgetStyle::BigTypoPoster => ([245, 158, 11], [79, 70, 229]),
            WidgetStyle::MochiCat => ([255, 244, 228], [43, 43, 51]),
            WidgetStyle::BunnyMilk => ([255, 228, 236], [236, 72, 153]),
            WidgetStyle::SunnyChicks => ([255, 249, 219], [250, 204, 21]),
            WidgetStyle::StrawberryMilk => ([255, 241, 242], [244, 63, 94]),
            WidgetStyle::SleepyCloud => ([165, 216, 255], [14, 165, 233]),
            WidgetStyle::MoonKitty => ([21, 29, 54], [253, 230, 138]),
            WidgetStyle::BobaTea => ([245, 230, 211], [139, 94, 60]),
            WidgetStyle::ForestBear => ([227, 244, 215], [101, 163, 13]),
            WidgetStyle::Classic => ([30, 41, 59], [148, 163, 184]),
        }
    }

    pub fn default_label_mode(self) -> LabelMode {
        match self {
            WidgetStyle::PillFloat
            | WidgetStyle::EsportsBar
            | WidgetStyle::AnimeShowcase
            | WidgetStyle::FlipClock
            | WidgetStyle::MinimalSparkline => LabelMode::IconOnly,
            WidgetStyle::TerminalDev
            | WidgetStyle::CompactTable
            | WidgetStyle::RetroDigital => LabelMode::TextOnly,
            _ => LabelMode::IconAndText,
        }
    }

    pub fn is_widget(self) -> bool {
        !matches!(self, WidgetStyle::Classic)
    }

    pub fn is_cute(self) -> bool {
        matches!(
            self,
            WidgetStyle::MochiCat
                | WidgetStyle::BunnyMilk
                | WidgetStyle::SunnyChicks
                | WidgetStyle::StrawberryMilk
                | WidgetStyle::SleepyCloud
                | WidgetStyle::MoonKitty
                | WidgetStyle::BobaTea
                | WidgetStyle::ForestBear
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WidgetCardKind {
    Clock,
    Cpu,
    Gpu,
    Ram,
    Fps,
    ThermalChip,
    GamingFooter,
    Network,
    OrbitalCore,
    RetroFooter,
    SplitBars,
    CockpitGauges,
    TerminalPanel,
    EsportsTop,
    EsportsBottom,
    ThermalGrid,
    CompactTable,
    FlipDigits,
    PosterClock,
    Metric(Metric),
}

impl WidgetCardKind {
    pub fn label(self) -> &'static str {
        match self {
            WidgetCardKind::Clock => "Clock & Date Card",
            WidgetCardKind::Cpu => "CPU Card (% + Temp)",
            WidgetCardKind::Gpu => "GPU Card (% + Temp)",
            WidgetCardKind::Ram => "RAM Card",
            WidgetCardKind::Fps => "FPS Card",
            WidgetCardKind::ThermalChip => "CPU · GPU Thermal Chip",
            WidgetCardKind::GamingFooter => "CPU + Fan Footer Bar",
            WidgetCardKind::Network => "Network Up/Down Card",
            WidgetCardKind::OrbitalCore => "Concentric Orbital Rings",
            WidgetCardKind::RetroFooter => "RAM · Network Footer",
            WidgetCardKind::SplitBars => "3 thanh ngang CPU · GPU · RAM",
            WidgetCardKind::CockpitGauges => "Dual 180° Cockpit Gauges",
            WidgetCardKind::TerminalPanel => "Khung CLI Terminal",
            WidgetCardKind::EsportsTop => "Esports Top Strip",
            WidgetCardKind::EsportsBottom => "Esports Bottom Strip",
            WidgetCardKind::ThermalGrid => "2×2 Thermal & Fan Grid",
            WidgetCardKind::CompactTable => "7-Row Telemetry Table",
            WidgetCardKind::FlipDigits => "Flip Clock HH : MM",
            WidgetCardKind::PosterClock => "Oversized 2-Row Clock",
            WidgetCardKind::Metric(m) => m.label(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WidgetCard {
    pub kind: WidgetCardKind,
    pub x: i32,
    pub y: i32,
    #[serde(default = "default_true")]
    pub visible: bool,
}

impl WidgetCard {
    pub fn new(kind: WidgetCardKind, x: i32, y: i32) -> Self {
        Self {
            kind,
            x,
            y,
            visible: true,
        }
    }

    pub fn clamp(&mut self) {
        self.x = self.x.clamp(0, SIZE - 24);
        self.y = self.y.clamp(0, SIZE - 24);
    }
}

pub fn default_widget_cards(style: WidgetStyle) -> Vec<WidgetCard> {
    match style {
        WidgetStyle::Classic => Vec::new(),
        WidgetStyle::BentoGlass | WidgetStyle::LightFrosted => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 16),
            WidgetCard::new(WidgetCardKind::Fps, 272, 16),
            WidgetCard::new(WidgetCardKind::Ram, 272, 80),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 336),
            WidgetCard::new(WidgetCardKind::Gpu, 246, 336),
        ],
        WidgetStyle::ArcGauges => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 16),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 294),
            WidgetCard::new(WidgetCardKind::Gpu, 174, 294),
            WidgetCard::new(WidgetCardKind::Ram, 332, 294),
            WidgetCard::new(WidgetCardKind::Fps, 332, 354),
            WidgetCard::new(WidgetCardKind::Metric(Metric::CpuFanRpm), 332, 414),
        ],
        WidgetStyle::MinimalSparkline => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 16),
            WidgetCard::new(WidgetCardKind::Fps, 340, 16),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 348),
            WidgetCard::new(WidgetCardKind::Gpu, 168, 348),
            WidgetCard::new(WidgetCardKind::Ram, 320, 348),
        ],
        WidgetStyle::CyberpunkGaming => vec![
            WidgetCard::new(WidgetCardKind::Fps, 16, 16),
            WidgetCard::new(WidgetCardKind::Gpu, 260, 16),
            WidgetCard::new(WidgetCardKind::GamingFooter, 16, 408),
        ],
        WidgetStyle::AnimeShowcase => vec![
            WidgetCard::new(WidgetCardKind::ThermalChip, 316, 16),
            WidgetCard::new(WidgetCardKind::Clock, 18, 344),
        ],
        WidgetStyle::MetroFull => vec![
            // 4x4 grid on (10,10,460x460), gap=6 -> cell=110.5 (use 110 / 226)
            WidgetCard::new(WidgetCardKind::Clock, 10, 10),
            WidgetCard::new(WidgetCardKind::Fps, 243, 10),
            WidgetCard::new(WidgetCardKind::Metric(Metric::BoardTemp), 360, 10),
            WidgetCard::new(WidgetCardKind::Cpu, 10, 127),
            WidgetCard::new(WidgetCardKind::Gpu, 243, 127),
            WidgetCard::new(WidgetCardKind::Ram, 10, 360),
            WidgetCard::new(WidgetCardKind::Network, 127, 360),
            WidgetCard::new(WidgetCardKind::Metric(Metric::CpuFanRpm), 360, 360),
        ],
        WidgetStyle::SpaceGalaxy => vec![
            WidgetCard::new(WidgetCardKind::OrbitalCore, 64, 36),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 414),
            WidgetCard::new(WidgetCardKind::Gpu, 168, 414),
            WidgetCard::new(WidgetCardKind::Ram, 320, 414),
        ],
        WidgetStyle::MinimalGraphs => vec![
            WidgetCard::new(WidgetCardKind::Clock, 14, 14),
            WidgetCard::new(WidgetCardKind::Cpu, 14, 74),
            WidgetCard::new(WidgetCardKind::Gpu, 14, 208),
            WidgetCard::new(WidgetCardKind::Network, 14, 342),
        ],
        WidgetStyle::AnalogMinimal => vec![
            WidgetCard::new(WidgetCardKind::Clock, 122, 22),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 358),
            WidgetCard::new(WidgetCardKind::Gpu, 245, 358),
            WidgetCard::new(WidgetCardKind::Ram, 16, 416),
            WidgetCard::new(WidgetCardKind::Fps, 245, 416),
        ],
        WidgetStyle::RetroDigital => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 16),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 296),
            WidgetCard::new(WidgetCardKind::Gpu, 245, 296),
            WidgetCard::new(WidgetCardKind::RetroFooter, 16, 418),
        ],
        WidgetStyle::SplitHorizon => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 16),
            WidgetCard::new(WidgetCardKind::SplitBars, 16, 326),
        ],
        WidgetStyle::PillFloat => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 16),
            WidgetCard::new(WidgetCardKind::Fps, 322, 16),
            WidgetCard::new(WidgetCardKind::Cpu, 16, 404),
            WidgetCard::new(WidgetCardKind::Gpu, 250, 404),
        ],
        WidgetStyle::CockpitSpeedo => vec![
            WidgetCard::new(WidgetCardKind::Fps, 135, 16),
            WidgetCard::new(WidgetCardKind::CockpitGauges, 16, 126),
            WidgetCard::new(WidgetCardKind::GamingFooter, 16, 400),
        ],
        WidgetStyle::TerminalDev => vec![
            WidgetCard::new(WidgetCardKind::TerminalPanel, 14, 14),
        ],
        WidgetStyle::NeonFrame => vec![
            WidgetCard::new(WidgetCardKind::Clock, 80, 48),
            WidgetCard::new(WidgetCardKind::Cpu, 28, 344),
            WidgetCard::new(WidgetCardKind::Fps, 178, 344),
            WidgetCard::new(WidgetCardKind::Gpu, 328, 344),
        ],
        WidgetStyle::EsportsBar => vec![
            WidgetCard::new(WidgetCardKind::EsportsTop, 0, 0),
            WidgetCard::new(WidgetCardKind::EsportsBottom, 0, 432),
        ],
        WidgetStyle::ThermalRadar => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 12),
            WidgetCard::new(WidgetCardKind::ThermalGrid, 16, 52),
        ],
        WidgetStyle::CompactTable => vec![
            WidgetCard::new(WidgetCardKind::CompactTable, 16, 16),
        ],
        WidgetStyle::FlipClock => vec![
            WidgetCard::new(WidgetCardKind::Clock, 16, 34),
            WidgetCard::new(WidgetCardKind::FlipDigits, 24, 96),
            WidgetCard::new(WidgetCardKind::RetroFooter, 24, 392),
        ],
        WidgetStyle::BigTypoPoster => vec![
            WidgetCard::new(WidgetCardKind::PosterClock, 28, 28),
            WidgetCard::new(WidgetCardKind::Clock, 288, 28),
            WidgetCard::new(WidgetCardKind::Cpu, 288, 138),
            WidgetCard::new(WidgetCardKind::Gpu, 288, 250),
        ],
        WidgetStyle::MochiCat
        | WidgetStyle::BunnyMilk
        | WidgetStyle::SunnyChicks
        | WidgetStyle::StrawberryMilk
        | WidgetStyle::SleepyCloud
        | WidgetStyle::MoonKitty
        | WidgetStyle::BobaTea
        | WidgetStyle::ForestBear => vec![
            WidgetCard::new(WidgetCardKind::Clock, 24, 36),
            WidgetCard::new(WidgetCardKind::Cpu, 24, 372),
            WidgetCard::new(WidgetCardKind::Gpu, 172, 372),
            WidgetCard::new(WidgetCardKind::Ram, 320, 372),
        ],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClockStyle {
    Digital24,
    Digital12,
    Analog,
    WithStats,
}

impl ClockStyle {
    pub const ALL: [ClockStyle; 4] = [
        ClockStyle::Digital24,
        ClockStyle::Digital12,
        ClockStyle::Analog,
        ClockStyle::WithStats,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ClockStyle::Digital24 => "Digital 24-hour",
            ClockStyle::Digital12 => "Digital 12-hour (AM/PM)",
            ClockStyle::Analog => "Analog Clock",
            ClockStyle::WithStats => "Clock with Stats",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DateFormat {
    DayMonthYear,
    YearMonthDay,
    Weekday,
    None,
}

impl DateFormat {
    pub const ALL: [DateFormat; 4] = [
        DateFormat::DayMonthYear,
        DateFormat::YearMonthDay,
        DateFormat::Weekday,
        DateFormat::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DateFormat::DayMonthYear => "DD/MM/YYYY",
            DateFormat::YearMonthDay => "YYYY-MM-DD",
            DateFormat::Weekday => "Weekday & Date",
            DateFormat::None => "Hide Date",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Metric {
    CpuUsage,
    CpuTemp,
    CpuFreq,
    CpuPower,
    GpuUsage,
    GpuTemp,
    GpuFreq,
    GpuPower,
    RamUsage,
    RamUsed,
    DiskUsage,
    DiskRead,
    DiskWrite,
    NetDown,
    NetUp,
    BoardTemp,
    GpuFan,
    GpuFan2,
    GpuFanRpm,
    GpuFanRpm2,
    Fps,
    GpuMemoryUsed,
    GpuMemoryUsage,
    GpuMemoryClock,
    GpuVideoUsage,
    GpuBusUsage,
    CommitCharge,
    CpuFanRpm,
    CpuFanPercent,
    PumpFanRpm,
    SystemFan1Rpm,
    SystemFan2Rpm,
    SystemFan3Rpm,
    SystemFan4Rpm,
    SystemFan5Rpm,
    SystemFan6Rpm,
}

impl Metric {
    pub const ALL: [Metric; 33] = [
        Metric::CpuUsage,
        Metric::CpuTemp,
        Metric::CpuFreq,
        Metric::CpuPower,
        Metric::GpuUsage,
        Metric::GpuTemp,
        Metric::GpuFreq,
        Metric::GpuPower,
        Metric::RamUsage,
        Metric::RamUsed,
        Metric::DiskUsage,
        Metric::DiskRead,
        Metric::DiskWrite,
        Metric::NetDown,
        Metric::NetUp,
        Metric::BoardTemp,
        Metric::GpuFan,
        Metric::GpuFanRpm,
        Metric::Fps,
        Metric::GpuMemoryUsed,
        Metric::GpuMemoryUsage,
        Metric::GpuMemoryClock,
        Metric::GpuVideoUsage,
        Metric::CommitCharge,
        Metric::CpuFanRpm,
        Metric::CpuFanPercent,
        Metric::PumpFanRpm,
        Metric::SystemFan1Rpm,
        Metric::SystemFan2Rpm,
        Metric::SystemFan3Rpm,
        Metric::SystemFan4Rpm,
        Metric::SystemFan5Rpm,
        Metric::SystemFan6Rpm,
    ];

    /// Extra secondary metrics commonly toggled as optional mini-pill cards in widget mode.
    pub const EXTRA_WIDGET_METRICS: [Metric; 12] = [
        Metric::NetDown,
        Metric::NetUp,
        Metric::DiskRead,
        Metric::DiskWrite,
        Metric::CpuFanRpm,
        Metric::GpuFanRpm,
        Metric::BoardTemp,
        Metric::GpuMemoryUsed,
        Metric::CpuPower,
        Metric::GpuPower,
        Metric::DiskUsage,
        Metric::PumpFanRpm,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Metric::CpuUsage => "CPU Usage",
            Metric::CpuTemp => "CPU Temperature",
            Metric::CpuFreq => "CPU Frequency",
            Metric::CpuPower => "CPU Power",
            Metric::GpuUsage => "GPU Usage",
            Metric::GpuTemp => "GPU Temperature",
            Metric::GpuFreq => "GPU Frequency",
            Metric::GpuPower => "GPU Power",
            Metric::RamUsage => "RAM Usage",
            Metric::RamUsed => "RAM Used",
            Metric::DiskUsage => "Disk Usage",
            Metric::DiskRead => "Disk Read Speed",
            Metric::DiskWrite => "Disk Write Speed",
            Metric::NetDown => "Download Speed",
            Metric::NetUp => "Upload Speed",
            Metric::BoardTemp => "Motherboard Temperature",
            Metric::GpuFan => "GPU Fan Speed (%)",
            Metric::GpuFan2 => "GPU Fan 2 Speed (%)",
            Metric::GpuFanRpm => "GPU Fan RPM",
            Metric::GpuFanRpm2 => "GPU Fan 2 RPM",
            Metric::Fps => "FPS",
            Metric::GpuMemoryUsed => "VRAM Used",
            Metric::GpuMemoryUsage => "VRAM Usage",
            Metric::GpuMemoryClock => "VRAM Clock",
            Metric::GpuVideoUsage => "GPU Video Engine Usage",
            Metric::GpuBusUsage => "GPU Bus Usage",
            Metric::CommitCharge => "Commit Charge",
            Metric::CpuFanRpm => "CPU Fan RPM",
            Metric::CpuFanPercent => "CPU Fan Speed (%)",
            Metric::PumpFanRpm => "Pump Fan RPM",
            Metric::SystemFan1Rpm => "System Fan 1 RPM",
            Metric::SystemFan2Rpm => "System Fan 2 RPM",
            Metric::SystemFan3Rpm => "System Fan 3 RPM",
            Metric::SystemFan4Rpm => "System Fan 4 RPM",
            Metric::SystemFan5Rpm => "System Fan 5 RPM",
            Metric::SystemFan6Rpm => "System Fan 6 RPM",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Metric::CpuUsage => "CPU",
            Metric::CpuTemp => "CPU TEMP",
            Metric::CpuFreq => "XUNG CPU",
            Metric::CpuPower => "CPU PWR",
            Metric::GpuUsage => "GPU",
            Metric::GpuTemp => "GPU TEMP",
            Metric::GpuFreq => "XUNG GPU",
            Metric::GpuPower => "GPU PWR",
            Metric::RamUsage => "RAM",
            Metric::RamUsed => "RAM USED",
            Metric::DiskUsage => "DISK",
            Metric::DiskRead => "DISK RD",
            Metric::DiskWrite => "DISK WR",
            Metric::NetDown => "NET DN",
            Metric::NetUp => "NET UP",
            Metric::BoardTemp => "BOARD",
            Metric::GpuFan => "GPU FAN",
            Metric::GpuFan2 => "GPU FAN 2",
            Metric::GpuFanRpm => "GPU FAN",
            Metric::GpuFanRpm2 => "GPU FAN 2",
            Metric::Fps => "FPS",
            Metric::GpuMemoryUsed => "VRAM USED",
            Metric::GpuMemoryUsage => "VRAM",
            Metric::GpuMemoryClock => "XUNG VRAM",
            Metric::GpuVideoUsage => "VIDEO GPU",
            Metric::GpuBusUsage => "BUS GPU",
            Metric::CommitCharge => "COMMIT",
            Metric::CpuFanRpm => "CPU FAN",
            Metric::CpuFanPercent => "CPU FAN",
            Metric::PumpFanRpm => "PUMP FAN",
            Metric::SystemFan1Rpm => "SYS FAN 1",
            Metric::SystemFan2Rpm => "SYS FAN 2",
            Metric::SystemFan3Rpm => "SYS FAN 3",
            Metric::SystemFan4Rpm => "SYS FAN 4",
            Metric::SystemFan5Rpm => "SYS FAN 5",
            Metric::SystemFan6Rpm => "SYS FAN 6",
        }
    }

    pub fn compact_label(self) -> &'static str {
        match self {
            Metric::CpuUsage => "CPU",
            Metric::CpuTemp => "CPU °",
            Metric::CpuFreq => "CPU",
            Metric::CpuPower => "CPU W",
            Metric::GpuUsage => "GPU",
            Metric::GpuTemp => "GPU °",
            Metric::GpuFreq => "GPU",
            Metric::GpuPower => "GPU W",
            Metric::RamUsage | Metric::RamUsed => "RAM",
            Metric::DiskUsage => "DISK",
            Metric::DiskRead => "READ",
            Metric::DiskWrite => "WRITE",
            Metric::NetDown => "DOWN",
            Metric::NetUp => "UP",
            Metric::BoardTemp => "MAIN",
            Metric::GpuFan | Metric::GpuFan2 | Metric::GpuFanRpm | Metric::GpuFanRpm2 => "GPU FAN",
            Metric::Fps => "FPS",
            Metric::GpuMemoryUsed | Metric::GpuMemoryUsage | Metric::GpuMemoryClock => "VRAM",
            Metric::GpuVideoUsage => "VIDEO",
            Metric::GpuBusUsage => "BUS",
            Metric::CommitCharge => "COMMIT",
            Metric::CpuFanRpm | Metric::CpuFanPercent => "FAN",
            Metric::PumpFanRpm => "PUMP",
            Metric::SystemFan1Rpm => "SYS1",
            Metric::SystemFan2Rpm => "SYS2",
            Metric::SystemFan3Rpm => "SYS3",
            Metric::SystemFan4Rpm => "SYS4",
            Metric::SystemFan5Rpm => "SYS5",
            Metric::SystemFan6Rpm => "SYS6",
        }
    }

    /// Metrics removed from the display list at the user's request.
    /// The variants remain so older configuration files can still be read.
    pub fn is_removed(self) -> bool {
        matches!(
            self,
            Metric::GpuFan2 | Metric::GpuFanRpm2 | Metric::GpuBusUsage
        )
    }

    pub fn is_temperature(self) -> bool {
        matches!(self, Metric::CpuTemp | Metric::GpuTemp | Metric::BoardTemp)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Element {
    pub metric: Metric,
    pub x: i32,
    pub y: i32,
    pub size: f32,
    pub color: [u8; 3],
    pub show_label: bool,
    #[serde(default = "default_true")]
    pub show_unit: bool,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub font: String,
    #[serde(default)]
    pub label_color: Option<[u8; 3]>,
    /// Custom name shown on the screen.
    /// `None` keeps the original name. An empty string hides the element.
    #[serde(default)]
    pub display_name: Option<String>,
}

impl Element {
    pub fn name_hides_element(&self) -> bool {
        self.display_name
            .as_ref()
            .is_some_and(|name| name.trim().is_empty())
    }

    pub fn display_label(&self) -> &str {
        match &self.display_name {
            Some(name) if !name.trim().is_empty() => name.as_str(),
            _ => self.metric.short_label(),
        }
    }
}

fn default_true() -> bool {
    true
}

impl Element {
    pub fn new(metric: Metric, x: i32, y: i32, size: f32, color: [u8; 3]) -> Self {
        Self {
            metric,
            x,
            y,
            size,
            color,
            show_label: true,
            show_unit: true,
            visible: true,
            font: String::new(),
            label_color: None,
            display_name: None,
        }
    }

    pub fn clamp(&mut self) {
        self.x = self.x.clamp(0, SIZE - 8);
        self.y = self.y.clamp(0, SIZE - 8);
        self.size = self.size.clamp(10.0, 160.0);
    }
}


pub fn snap_angle(deg: f32) -> f32 {
    let norm = deg.rem_euclid(360.0);
    for snap in [0.0_f32, 90.0, 180.0, 270.0, 360.0] {
        if (norm - snap).abs() <= 6.0 {
            return if snap >= 360.0 { 0.0 } else { snap };
        }
    }
    norm
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClusterItemKind {
    Clock,
    Date,
    CpuLoad,
    CpuTemp,
    GpuLoad,
    GpuTemp,
    Vram,
    Ram,
    Fps,
    NetDown,
    NetUp,
    Fan,
    Pump,
    CpuPower,
    GpuPower,
    CpuFreq,
    CustomText,
}

impl ClusterItemKind {
    pub const ALL: [ClusterItemKind; 16] = [
        ClusterItemKind::Clock,
        ClusterItemKind::Date,
        ClusterItemKind::CpuLoad,
        ClusterItemKind::CpuTemp,
        ClusterItemKind::GpuLoad,
        ClusterItemKind::GpuTemp,
        ClusterItemKind::Vram,
        ClusterItemKind::Ram,
        ClusterItemKind::Fps,
        ClusterItemKind::NetDown,
        ClusterItemKind::NetUp,
        ClusterItemKind::Fan,
        ClusterItemKind::Pump,
        ClusterItemKind::CpuPower,
        ClusterItemKind::GpuPower,
        ClusterItemKind::CpuFreq,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Clock => "Clock",
            Self::Date => "Date",
            Self::CpuLoad => "CPU %",
            Self::CpuTemp => "CPU °C",
            Self::GpuLoad => "GPU %",
            Self::GpuTemp => "GPU °C",
            Self::Vram => "VRAM",
            Self::Ram => "RAM",
            Self::Fps => "FPS",
            Self::NetDown => "Net ↓",
            Self::NetUp => "Net ↑",
            Self::Fan => "Fan",
            Self::Pump => "Pump",
            Self::CpuPower => "CPU W",
            Self::GpuPower => "GPU W",
            Self::CpuFreq => "CPU GHz",
            Self::CustomText => "Text",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            Self::Clock => "TIME",
            Self::Date => "DATE",
            Self::CpuLoad => "CPU",
            Self::CpuTemp => "CPU",
            Self::GpuLoad => "GPU",
            Self::GpuTemp => "GPU",
            Self::Vram => "VRAM",
            Self::Ram => "RAM",
            Self::Fps => "FPS",
            Self::NetDown => "DOWN",
            Self::NetUp => "UP",
            Self::Fan => "FAN",
            Self::Pump => "PUMP",
            Self::CpuPower => "CPU W",
            Self::GpuPower => "GPU W",
            Self::CpuFreq => "GHz",
            Self::CustomText => "TEXT",
        }
    }

    pub fn default_color(self) -> [u8; 3] {
        match self {
            Self::Clock => [248, 250, 252],
            Self::Date => [148, 163, 184],
            Self::CpuLoad | Self::CpuPower | Self::CpuFreq => [56, 189, 248],
            Self::CpuTemp => [251, 146, 60],
            Self::GpuLoad | Self::GpuPower => [52, 211, 153],
            Self::GpuTemp => [244, 114, 182],
            Self::Vram => [167, 139, 250],
            Self::Ram => [192, 132, 252],
            Self::Fps => [250, 204, 21],
            Self::NetDown => [56, 189, 248],
            Self::NetUp => [129, 140, 248],
            Self::Fan => [45, 212, 191],
            Self::Pump => [34, 211, 238],
            Self::CustomText => [241, 245, 249],
        }
    }

    /// Base (width, height) in pixels at scale = 1.0
    pub fn base_size(self) -> (f32, f32) {
        match self {
            Self::Clock => (160.0, 56.0),
            Self::Date => (150.0, 28.0),
            Self::CustomText => (140.0, 32.0),
            _ => (136.0, 44.0),
        }
    }
}


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClusterLayout {
    #[default]
    Free,
    Row,
    Column,
    Grid,
}

impl ClusterLayout {
    pub const ALL: [ClusterLayout; 4] = [
        Self::Free,
        Self::Row,
        Self::Column,
        Self::Grid,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Row => "Row",
            Self::Column => "Column",
            Self::Grid => "Grid",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameShape {
    #[default]
    Rounded,
    Tech,
    Circle,
    None,
}

impl FrameShape {
    pub const ALL: [FrameShape; 4] = [
        Self::Rounded,
        Self::Tech,
        Self::Circle,
        Self::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rounded => "Rounded",
            Self::Tech => "Tech",
            Self::Circle => "Circle",
            Self::None => "None",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WidgetVisual {
    #[default]
    Value,
    Bar,
    SegmentedBar,
    Arc,
    Sparkline,
    Rings,
    Radar,
    AnalogClock,
    FlipClock,
}

impl WidgetVisual {
    pub const METRIC_STYLES: [WidgetVisual; 6] = [
        Self::Value,
        Self::Bar,
        Self::SegmentedBar,
        Self::Arc,
        Self::Sparkline,
        Self::Rings,
    ];

    pub const CLOCK_STYLES: [WidgetVisual; 3] = [
        Self::Value,
        Self::AnalogClock,
        Self::FlipClock,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Value => "Value",
            Self::Bar => "Bar",
            Self::SegmentedBar => "Segments",
            Self::Arc => "Arc",
            Self::Sparkline => "Sparkline",
            Self::Rings => "Rings",
            Self::Radar => "Radar",
            Self::AnalogClock => "Analog",
            Self::FlipClock => "Flip",
        }
    }

    pub fn clock_label(self) -> &'static str {
        match self {
            Self::Value => "Digital",
            Self::AnalogClock => "Analog",
            Self::FlipClock => "Flip",
            _ => self.label(),
        }
    }

    pub fn default_size_for(self, kind: ClusterItemKind) -> (f32, f32) {
        match self {
            Self::Value => kind.base_size(),
            Self::Bar | Self::SegmentedBar => (160.0, 56.0),
            Self::Arc => (124.0, 124.0),
            Self::Sparkline => (144.0, 92.0),
            Self::Rings => (180.0, 180.0),
            Self::Radar => (200.0, 200.0),
            Self::AnalogClock => (180.0, 180.0),
            Self::FlipClock => (260.0, 128.0),
        }
    }
}

fn default_one() -> f32 {
    1.0
}

fn default_bg_opacity() -> f32 {
    0.72
}

fn default_bg_color() -> [u8; 3] {
    [12, 17, 28]
}

fn default_corner_radius() -> f32 {
    16.0
}

fn default_grid_cols() -> u8 {
    2
}

fn default_cluster_gap() -> f32 {
    8.0
}

fn default_ring_kinds() -> [ClusterItemKind; 3] {
    [
        ClusterItemKind::CpuLoad,
        ClusterItemKind::GpuLoad,
        ClusterItemKind::Ram,
    ]
}

fn default_next_cluster_id() -> u32 {
    1
}

fn default_next_preset_id() -> u64 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClusterItem {
    pub id: u32,
    pub kind: ClusterItemKind,
    pub rel_x: f32,
    pub rel_y: f32,
    #[serde(default = "default_one")]
    pub scale: f32,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub custom_text: String,
    #[serde(default = "default_true")]
    pub show_unit: bool,
    #[serde(default)]
    pub label_override: Option<String>,
    #[serde(default)]
    pub label_pos: LabelPos,
    #[serde(default)]
    pub label_mode: Option<LabelMode>,
    #[serde(default)]
    pub icon_override: Option<MetricIcon>,
    #[serde(default)]
    pub visual: WidgetVisual,
    #[serde(default)]
    pub secondary_kind: Option<ClusterItemKind>,
    #[serde(default = "default_ring_kinds")]
    pub ring_kinds: [ClusterItemKind; 3],
    #[serde(default)]
    pub box_w: Option<f32>,
    #[serde(default)]
    pub box_h: Option<f32>,
}

impl ClusterItem {
    pub fn new(id: u32, kind: ClusterItemKind, rel_x: f32, rel_y: f32) -> Self {
        Self {
            id,
            kind,
            rel_x,
            rel_y,
            scale: 1.0,
            rotation: 0.0,
            color: None,
            custom_text: String::new(),
            show_unit: true,
            label_override: None,
            label_pos: LabelPos::Top,
            label_mode: None,
            icon_override: None,
            visual: WidgetVisual::Value,
            secondary_kind: None,
            ring_kinds: default_ring_kinds(),
            box_w: None,
            box_h: None,
        }
    }

    pub fn scaled_size(&self) -> (f32, f32) {
        let (dw, dh) = self.visual.default_size_for(self.kind);
        let bw = self.box_w.unwrap_or(dw);
        let bh = self.box_h.unwrap_or(dh);
        let sc = self.scale.clamp(0.5, 2.5);
        (bw * sc, bh * sc)
    }

    pub fn clamp_in(&mut self, cw: f32, ch: f32) {
        self.scale = self.scale.clamp(0.5, 2.5);
        self.rotation = self.rotation.rem_euclid(360.0);
        let (iw, ih) = self.scaled_size();
        let max_x = (cw - iw.min(cw - 4.0) - 2.0).max(2.0);
        let max_y = (ch - ih.min(ch - 4.0) - 2.0).max(2.0);
        self.rel_x = self.rel_x.clamp(2.0, max_x);
        self.rel_y = self.rel_y.clamp(2.0, max_y);
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cluster {
    pub id: u32,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default = "default_true")]
    pub show_bg: bool,
    #[serde(default = "default_true")]
    pub show_border: bool,
    #[serde(default = "default_bg_opacity")]
    pub bg_opacity: f32,
    #[serde(default = "default_bg_color")]
    pub bg_color: [u8; 3],
    #[serde(default = "default_corner_radius")]
    pub corner_radius: f32,
    #[serde(default)]
    pub layout: ClusterLayout,
    #[serde(default = "default_grid_cols")]
    pub grid_cols: u8,
    #[serde(default = "default_cluster_gap")]
    pub gap: f32,
    #[serde(default)]
    pub shape: FrameShape,
    #[serde(default)]
    pub border_color: Option<[u8; 3]>,
    #[serde(default)]
    pub items: Vec<ClusterItem>,
}

impl Cluster {
    pub fn clamp(&mut self) {
        self.w = self.w.clamp(60.0, SIZE as f32);
        self.h = self.h.clamp(34.0, SIZE as f32);
        self.x = self.x.clamp(0.0, (SIZE as f32 - self.w).max(0.0));
        self.y = self.y.clamp(0.0, (SIZE as f32 - self.h).max(0.0));
        self.rotation = self.rotation.rem_euclid(360.0);
        self.bg_opacity = self.bg_opacity.clamp(0.0, 1.0);
        self.corner_radius = self.corner_radius.clamp(0.0, 48.0);
        self.grid_cols = self.grid_cols.clamp(2, 3);
        self.gap = self.gap.clamp(2.0, 24.0);
        if self.layout == ClusterLayout::Free {
            for item in &mut self.items {
                item.clamp_in(self.w, self.h);
            }
        }
    }

    /// Compute effective (item_id, rel_x, rel_y, w, h) inside this cluster according to self.layout.
    /// Single source of truth for both rendering (widgets.rs) and hit-testing/overlays (main.rs).
    pub fn item_rects(&self) -> Vec<(u32, f32, f32, f32, f32)> {
        let n = self.items.len();
        if n == 0 {
            return Vec::new();
        }
        let pad = if self.shape == FrameShape::None { 4.0 } else { 8.0 };
        let inner_w = (self.w - pad * 2.0).max(20.0);
        let inner_h = (self.h - pad * 2.0).max(20.0);
        let gap = self.gap.clamp(2.0, 24.0);

        match self.layout {
            ClusterLayout::Free => self
                .items
                .iter()
                .map(|it| {
                    let (iw, ih) = it.scaled_size();
                    (it.id, it.rel_x, it.rel_y, iw.min(self.w - 4.0).max(20.0), ih.min(self.h - 4.0).max(18.0))
                })
                .collect(),
            ClusterLayout::Row => {
                let total_gap = gap * (n.saturating_sub(1) as f32);
                let cell_w = ((inner_w - total_gap) / n as f32).max(20.0);
                self.items
                    .iter()
                    .enumerate()
                    .map(|(i, it)| {
                        let rx = pad + (i as f32) * (cell_w + gap);
                        (it.id, rx, pad, cell_w, inner_h)
                    })
                    .collect()
            }
            ClusterLayout::Column => {
                let total_gap = gap * (n.saturating_sub(1) as f32);
                let cell_h = ((inner_h - total_gap) / n as f32).max(18.0);
                self.items
                    .iter()
                    .enumerate()
                    .map(|(i, it)| {
                        let ry = pad + (i as f32) * (cell_h + gap);
                        (it.id, pad, ry, inner_w, cell_h)
                    })
                    .collect()
            }
            ClusterLayout::Grid => {
                let cols = (self.grid_cols.clamp(2, 3) as usize).min(n.max(1));
                let rows = (n + cols - 1) / cols;
                let cell_w = ((inner_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(20.0);
                let cell_h = ((inner_h - gap * (rows.saturating_sub(1) as f32)) / rows as f32).max(18.0);
                self.items
                    .iter()
                    .enumerate()
                    .map(|(i, it)| {
                        let c = i % cols;
                        let r = i / cols;
                        let rx = pad + (c as f32) * (cell_w + gap);
                        let ry = pad + (r as f32) * (cell_h + gap);
                        (it.id, rx, ry, cell_w, cell_h)
                    })
                    .collect()
            }
        }
    }

    /// Bake the current Row/Column/Grid rects into each item's Free coordinates and switch to Free
    /// so dragging an inner widget on Preview transitions smoothly with zero jump.
    pub fn bake_layout_to_free(&mut self) {
        if self.layout == ClusterLayout::Free {
            return;
        }
        let rects = self.item_rects();
        for (id, rx, ry, rw, rh) in rects {
            if let Some(it) = self.items.iter_mut().find(|x| x.id == id) {
                let sc = it.scale.clamp(0.5, 2.5);
                it.rel_x = rx;
                it.rel_y = ry;
                it.box_w = Some((rw / sc).max(24.0));
                it.box_h = Some((rh / sc).max(20.0));
            }
        }
        self.layout = ClusterLayout::Free;
    }

    /// Keep the ROTATED bounding box (AABB) of this cluster fully inside the 480x480 LCD,
    /// with a 2px margin. Oversized rotated clusters are scaled down proportionally first.
    pub fn clamp_rotated_in_480(&mut self) {
        if !self.x.is_finite() || !self.y.is_finite() || !self.w.is_finite() || !self.h.is_finite() {
            return;
        }
        if !self.rotation.is_finite() {
            self.rotation = 0.0;
        }
        if self.rotation.abs() <= 0.05 {
            self.x = self.x.clamp(0.0, (SIZE as f32 - self.w).max(0.0));
            self.y = self.y.clamp(0.0, (SIZE as f32 - self.h).max(0.0));
            return;
        }
        let rad = self.rotation.to_radians();
        let (c, s) = (rad.cos().abs(), rad.sin().abs());
        let mut bb_w = self.w * c + self.h * s;
        let mut bb_h = self.w * s + self.h * c;
        if bb_w > 476.0 || bb_h > 476.0 {
            let k = (476.0 / bb_w).min(476.0 / bb_h);
            self.w = (self.w * k).max(40.0);
            self.h = (self.h * k).max(32.0);
            bb_w = self.w * c + self.h * s;
            bb_h = self.w * s + self.h * c;
        }
        let mut cx = self.x + self.w * 0.5;
        let mut cy = self.y + self.h * 0.5;
        let (min_cx, max_cx) = (bb_w * 0.5 + 2.0, 478.0 - bb_w * 0.5);
        let (min_cy, max_cy) = (bb_h * 0.5 + 2.0, 478.0 - bb_h * 0.5);
        cx = if min_cx <= max_cx { cx.clamp(min_cx, max_cx) } else { 240.0 };
        cy = if min_cy <= max_cy { cy.clamp(min_cy, max_cy) } else { 240.0 };
        self.x = cx - self.w * 0.5;
        self.y = cy - self.h * 0.5;
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomPreset {
    pub id: u64,
    pub name: String,
    pub screen: Screen,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Screen {
    pub id: u64,
    pub name: String,
    pub kind: ScreenKind,
    pub background: Option<String>,
    pub clock_style: ClockStyle,
    pub show_seconds: bool,
    pub date_format: DateFormat,
    pub clock_x: i32,
    pub clock_y: i32,
    pub clock_size: f32,
    pub clock_color: [u8; 3],
    pub date_x: i32,
    pub date_y: i32,
    pub date_size: f32,
    pub elements: Vec<Element>,
    pub include_in_mix: bool,
    #[serde(default)]
    pub clock_font: String,
    #[serde(default)]
    pub date_font: String,
    #[serde(default)]
    pub date_color: Option<[u8; 3]>,
    /// Show the clock and date on a screen whose content is PC parameters.
    #[serde(default = "default_true")]
    pub show_clock: bool,
    #[serde(default)]
    pub stats_clock_placed: bool,
    #[serde(default)]
    pub widget_style: WidgetStyle,
    #[serde(default = "default_true")]
    pub widget_show_labels: bool,
    #[serde(default = "default_true")]
    pub widget_show_units: bool,
    #[serde(default)]
    pub widget_cards: Vec<WidgetCard>,
    #[serde(default)]
    pub label_mode: LabelMode,
    #[serde(default)]
    pub clusters: Vec<Cluster>,
    #[serde(default = "default_next_cluster_id")]
    pub next_cluster_id: u32,
}

impl Screen {
    pub fn clock(id: u64) -> Self {
        Self {
            id,
            name: "Clock".into(),
            kind: ScreenKind::Clock,
            background: None,
            clock_style: ClockStyle::Digital24,
            show_seconds: false,
            date_format: DateFormat::Weekday,
            clock_x: 54,
            clock_y: 175,
            clock_size: 76.0,
            clock_color: [255, 255, 255],
            date_x: 112,
            date_y: 285,
            date_size: 28.0,
            elements: Vec::new(),
            include_in_mix: true,
            clock_font: String::new(),
            date_font: String::new(),
            date_color: None,
            show_clock: true,
            stats_clock_placed: true,
            widget_style: WidgetStyle::Classic,
            widget_show_labels: true,
            widget_show_units: true,
            widget_cards: Vec::new(),
            label_mode: LabelMode::IconAndText,
            clusters: Vec::new(),
            next_cluster_id: 1,
        }
    }

    pub fn stats(id: u64) -> Self {
        let white = [245, 248, 255];
        let mut screen = Self {
            id,
            name: "PC Stats".into(),
            kind: ScreenKind::Stats,
            background: None,
            clock_style: ClockStyle::Digital24,
            show_seconds: false,
            date_format: DateFormat::Weekday,
            clock_x: 190,
            clock_y: 350,
            clock_size: 48.0,
            clock_color: white,
            date_x: 210,
            date_y: 415,
            date_size: 22.0,
            elements: Vec::new(),
            include_in_mix: true,
            clock_font: String::new(),
            date_font: String::new(),
            date_color: None,
            show_clock: true,
            stats_clock_placed: true,
            widget_style: WidgetStyle::BentoGlass,
            widget_show_labels: true,
            widget_show_units: true,
            widget_cards: default_widget_cards(WidgetStyle::BentoGlass),
            label_mode: LabelMode::IconAndText,
            clusters: Vec::new(),
            next_cluster_id: 1,
        };
        screen.elements = all_metric_elements();
        screen
    }

    pub fn apply_widget_style(&mut self, style: WidgetStyle) {
        self.widget_style = style;
        self.clusters.clear();
        if style.is_widget() {
            self.widget_cards = default_widget_cards(style);
            self.label_mode = style.default_label_mode();
        }
    }

    pub fn reset_widget_layout(&mut self) {
        if self.widget_style.is_widget() {
            self.widget_cards = default_widget_cards(self.widget_style);
        }
    }

    /// Reset all visual & metric properties of this screen back to its style's factory defaults.
    pub fn reset_to_factory_defaults(&mut self) {
        let style = self.widget_style;
        self.clusters.clear();
        self.background = None;
        self.clock_style = ClockStyle::Digital24;
        self.show_seconds = false;
        self.date_format = DateFormat::Weekday;
        self.clock_font.clear();
        self.date_font.clear();
        self.clock_color = [255, 255, 255];
        self.date_color = None;
        self.show_clock = true;
        self.widget_show_labels = true;
        self.widget_show_units = true;
        self.elements = all_metric_elements();
        if style.is_widget() {
            self.apply_widget_style(style);
        } else {
            self.label_mode = LabelMode::IconAndText;
            self.clock_x = 190;
            self.clock_y = 350;
            self.clock_size = 48.0;
            self.date_x = 210;
            self.date_y = 415;
            self.date_size = 22.0;
        }
    }

    pub fn ensure_widget_cards(&mut self) {
        if self.widget_style.is_widget() && self.widget_cards.is_empty() {
            self.widget_cards = default_widget_cards(self.widget_style);
        }
    }

    pub fn toggle_extra_metric_card(&mut self, metric: Metric, enabled: bool) {
        let target = WidgetCardKind::Metric(metric);
        if let Some(card) = self.widget_cards.iter_mut().find(|c| c.kind == target) {
            card.visible = enabled;
        } else if enabled {
            let extra_count = self
                .widget_cards
                .iter()
                .filter(|c| matches!(c.kind, WidgetCardKind::Metric(_)) && c.visible)
                .count();
            let col = (extra_count % 2) as i32;
            let row = (extra_count / 2) as i32;
            let x = 16 + col * 230;
            let y = (156 + row * 64).min(272);
            self.widget_cards.push(WidgetCard::new(target, x, y));
        }
    }

    pub fn has_visible_card(&self, kind: WidgetCardKind) -> bool {
        self.widget_cards
            .iter()
            .any(|c| c.kind == kind && c.visible)
    }

    pub fn add_missing_metrics(&mut self) {
        let shows_metrics = self.kind == ScreenKind::Stats
            || (self.kind == ScreenKind::Clock && self.clock_style == ClockStyle::WithStats);
        if !shows_metrics {
            return;
        }
        let previous = std::mem::take(&mut self.elements);
        let mut arranged = all_metric_elements();
        for element in &mut arranged {
            if let Some(old) = previous.iter().find(|old| old.metric == element.metric) {
                let (x, y) = (element.x, element.y);
                *element = old.clone();
                element.x = x;
                element.y = y;
                element.size = element.size.min(21.0);
                element.visible = true;
            }
        }
        for old in previous {
            if !old.metric.is_removed()
                && !arranged.iter().any(|element| element.metric == old.metric)
            {
                arranged.push(old);
            }
        }
        self.elements = arranged;
    }
}

pub fn all_metric_elements() -> Vec<Element> {
    let columns = 4;
    let rows = Metric::ALL.len().div_ceil(columns);
    let cell_h = 440.0 / rows as f32;
    Metric::ALL
        .iter()
        .enumerate()
        .map(|(index, metric)| {
            let column = index % columns;
            let row = index / columns;
            let x = 10 + column as i32 * 118;
            let y = 14 + (row as f32 * cell_h) as i32;
            let color = match metric {
                Metric::CpuTemp | Metric::CpuPower => [255, 190, 110],
                Metric::GpuUsage | Metric::GpuTemp | Metric::GpuPower => [150, 235, 150],
                _ => [245, 248, 255],
            };
            Element::new(*metric, x, y, 21.0, color)
        })
        .collect()
}

impl Screen {
    pub fn next_cluster_uid(&mut self) -> u32 {
        let mut max_id = self.next_cluster_id;
        for c in &self.clusters {
            if c.id >= max_id {
                max_id = c.id + 1;
            }
            for item in &c.items {
                if item.id >= max_id {
                    max_id = item.id + 1;
                }
            }
        }
        self.next_cluster_id = max_id + 1;
        max_id
    }

    pub fn add_cluster(&mut self) -> u32 {
        let cid = self.next_cluster_uid();
        let idx = self.clusters.len();
        let (name, x, y, w, h, kinds): (String, f32, f32, f32, f32, Vec<ClusterItemKind>) = match idx % 5 {
            0 => (
                format!("{} {}", "Cluster", idx + 1),
                20.0, 20.0, 440.0, 126.0,
                vec![ClusterItemKind::Clock, ClusterItemKind::Date],
            ),
            1 => (
                format!("{} {}", "Cluster", idx + 1),
                20.0, 162.0, 212.0, 140.0,
                vec![ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp],
            ),
            2 => (
                format!("{} {}", "Cluster", idx + 1),
                248.0, 162.0, 212.0, 140.0,
                vec![ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp],
            ),
            3 => (
                format!("{} {}", "Cluster", idx + 1),
                20.0, 318.0, 440.0, 140.0,
                vec![ClusterItemKind::Ram, ClusterItemKind::Fps],
            ),
            _ => (
                format!("{} {}", "Cluster", idx + 1),
                32.0 + ((idx % 4) as f32) * 18.0,
                32.0 + ((idx % 4) as f32) * 18.0,
                220.0, 120.0,
                vec![ClusterItemKind::NetDown, ClusterItemKind::Fan],
            ),
        };
        let mut items = Vec::new();
        for (i, kind) in kinds.into_iter().enumerate() {
            let iid = self.next_cluster_uid();
            let (rx, ry) = if w > 300.0 {
                (16.0 + (i as f32) * 190.0, 28.0)
            } else {
                (16.0, 16.0 + (i as f32) * 56.0)
            };
            items.push(ClusterItem::new(iid, kind, rx, ry));
        }
        let mut cluster = Cluster {
            id: cid,
            name,
            x,
            y,
            w,
            h,
            rotation: 0.0,
            show_bg: true,
            show_border: true,
            bg_opacity: default_bg_opacity(),
            bg_color: default_bg_color(),
            corner_radius: default_corner_radius(),
            layout: ClusterLayout::Free,
            grid_cols: default_grid_cols(),
            gap: default_cluster_gap(),
            shape: FrameShape::Rounded,
            border_color: None,
            items,
        };
        cluster.clamp();
        self.clusters.push(cluster);
        cid
    }

    /// Convert any of the 22 built-in styles into real editable Clusters at the EXACT
    /// coordinates, sizes, shapes, colors, and WidgetVisual types of that preset (zero layout shock).
    pub fn ensure_editable_clusters(&mut self) {
        if !self.clusters.is_empty() {
            return;
        }
        let generated = self.preset_clusters_for_style();
        self.clusters = generated;
    }

    pub fn preset_clusters_for_style(&mut self) -> Vec<Cluster> {
        let style = self.widget_style;
        let clock_col = self.clock_color;
        let date_col = self.date_color;

        let mk_item = |scr: &mut Screen, kind: ClusterItemKind, visual: WidgetVisual| -> ClusterItem {
            let id = scr.next_cluster_uid();
            let mut it = ClusterItem::new(id, kind, 8.0, 8.0);
            it.visual = visual;
            it
        };
        let mk_dual = |scr: &mut Screen, kind: ClusterItemKind, sec: ClusterItemKind, visual: WidgetVisual, pos: LabelPos, col: Option<[u8; 3]>| -> ClusterItem {
            let mut it = mk_item(scr, kind, visual);
            it.secondary_kind = Some(sec);
            it.label_pos = pos;
            it.color = col;
            it
        };
        // `scaled_size()` multiplies box_w/box_h by scale, so store the unscaled box
        // that yields the intended on-screen width/height.
        let set_display_box = |it: &mut ClusterItem, display_w: f32, display_h: f32| {
            let sc = it.scale.clamp(0.5, 2.5);
            it.box_w = Some((display_w / sc).max(24.0));
            it.box_h = Some((display_h / sc).max(18.0));
        };
        let mk_cl = |scr: &mut Screen, name: &str, x: f32, y: f32, w: f32, h: f32, layout: ClusterLayout, shape: FrameShape, bg: [u8; 3], opacity: f32, radius: f32, border: Option<[u8; 3]>, items: Vec<ClusterItem>| -> Cluster {
            let id = scr.next_cluster_uid();
            let mut cl = Cluster {
                id,
                name: name.to_string(),
                x,
                y,
                w,
                h,
                rotation: 0.0,
                show_bg: shape != FrameShape::None,
                show_border: shape != FrameShape::None,
                bg_opacity: opacity,
                bg_color: bg,
                corner_radius: radius,
                layout,
                grid_cols: 2,
                gap: 6.0,
                shape,
                border_color: border,
                items,
            };
            cl.clamp();
            cl
        };

        let mut out: Vec<Cluster> = Vec::new();
        match style {
            WidgetStyle::SpaceGalaxy => {
                // Exact Image 1: 4 real Clusters — central Orbital Rings + Clock, plus 3 bottom pills (CPU, GPU, RAM)
                let mut rings = mk_item(self, ClusterItemKind::CpuLoad, WidgetVisual::Rings);
                rings.ring_kinds = [ClusterItemKind::CpuLoad, ClusterItemKind::GpuLoad, ClusterItemKind::Ram];
                rings.rel_x = 16.0;
                rings.rel_y = 16.0;
                rings.box_w = Some(320.0);
                rings.box_h = Some(320.0);

                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.rel_x = 84.0;
                ck.rel_y = 132.0;
                ck.box_w = Some(184.0);
                ck.box_h = Some(52.0);
                ck.color = Some([255, 255, 255]);

                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.rel_x = 92.0;
                dt.rel_y = 190.0;
                dt.box_w = Some(168.0);
                dt.box_h = Some(26.0);
                dt.color = Some([203, 213, 225]);

                out.push(mk_cl(
                    self, "Orbital Core",
                    64.0, 36.0, 352.0, 352.0,
                    ClusterLayout::Free, FrameShape::Circle,
                    [10, 9, 24], 0.78, 176.0, Some([199, 210, 254]),
                    vec![rings, ck, dt],
                ));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([52, 211, 153]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.color = Some([192, 132, 252]);

                out.push(mk_cl(self, "CPU", 16.0, 414.0, 144.0, 50.0, ClusterLayout::Column, FrameShape::Rounded, [12, 11, 28], 0.82, 14.0, Some([199, 210, 254]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 168.0, 414.0, 144.0, 50.0, ClusterLayout::Column, FrameShape::Rounded, [12, 11, 28], 0.82, 14.0, Some([199, 210, 254]), vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 414.0, 144.0, 50.0, ClusterLayout::Column, FrameShape::Rounded, [12, 11, 28], 0.82, 14.0, Some([199, 210, 254]), vec![ram]));
            }
            WidgetStyle::BentoGlass | WidgetStyle::LightFrosted => {
                let is_light = style == WidgetStyle::LightFrosted;
                let bg = if is_light { [252, 253, 255] } else { [16, 20, 30] };
                let op = if is_light { 0.88 } else { 0.82 };
                let br = if is_light { Some([255, 255, 255]) } else { None };
                let rad = if is_light { 22.0 } else { 20.0 };
                let cpu_col = if is_light { [2, 132, 199] } else { [56, 189, 248] };
                let gpu_col = if is_light { [5, 150, 105] } else { [52, 211, 153] };
                let ram_col = if is_light { [124, 58, 237] } else { [192, 132, 252] };
                let txt_col = if is_light { Some([15, 23, 42]) } else { Some([255, 255, 255]) };

                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.color = txt_col;
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.color = if is_light { Some([71, 85, 105]) } else { Some([203, 213, 225]) };
                out.push(mk_cl(self, "Clock", 16.0, 16.0, 244.0, 118.0, ClusterLayout::Column, FrameShape::Rounded, bg, op, rad, br, vec![ck, dt]));

                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                fps.color = Some(gpu_col);
                out.push(mk_cl(self, "FPS", 272.0, 16.0, 192.0, 54.0, ClusterLayout::Column, FrameShape::Rounded, bg, op, 16.0, br, vec![fps]));

                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                ram.color = Some(ram_col);
                out.push(mk_cl(self, "RAM", 272.0, 80.0, 192.0, 54.0, ClusterLayout::Column, FrameShape::Rounded, bg, op, 16.0, br, vec![ram]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Bar, LabelPos::Top, Some(cpu_col));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Bar, LabelPos::Top, Some(gpu_col));
                out.push(mk_cl(self, "CPU", 16.0, 336.0, 218.0, 128.0, ClusterLayout::Column, FrameShape::Rounded, bg, op, rad, br, vec![cpu]));
                out.push(mk_cl(self, "GPU", 246.0, 336.0, 218.0, 128.0, ClusterLayout::Column, FrameShape::Rounded, bg, op, rad, br, vec![gpu]));
            }
            WidgetStyle::ArcGauges => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 16.0, 16.0, 448.0, 80.0, ClusterLayout::Row, FrameShape::Rounded, [16, 20, 30], 0.82, 20.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Arc, LabelPos::Top, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Arc, LabelPos::Top, Some([52, 211, 153]));
                out.push(mk_cl(self, "CPU", 16.0, 294.0, 148.0, 170.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 20.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 174.0, 294.0, 148.0, 170.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 20.0, None, vec![gpu]));

                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                let mut fan = mk_item(self, ClusterItemKind::Fan, WidgetVisual::Value);
                fan.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "RAM", 332.0, 294.0, 132.0, 50.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![ram]));
                out.push(mk_cl(self, "FPS", 332.0, 354.0, 132.0, 50.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![fps]));
                out.push(mk_cl(self, "Fan", 332.0, 414.0, 132.0, 50.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![fan]));
            }
            WidgetStyle::MinimalSparkline => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 16.0, 16.0, 218.0, 76.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![ck, dt]));

                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "FPS", 340.0, 16.0, 124.0, 46.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![fps]));

                let cpu = mk_item(self, ClusterItemKind::CpuLoad, WidgetVisual::Sparkline);
                let gpu = mk_item(self, ClusterItemKind::GpuLoad, WidgetVisual::Sparkline);
                let ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Sparkline);
                out.push(mk_cl(self, "CPU", 16.0, 348.0, 144.0, 116.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 168.0, 348.0, 144.0, 116.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 348.0, 144.0, 116.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![ram]));
            }
            WidgetStyle::CyberpunkGaming => {
                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.color = Some([250, 204, 21]);
                out.push(mk_cl(self, "FPS", 16.0, 16.0, 232.0, 142.0, ClusterLayout::Column, FrameShape::Tech, [12, 15, 22], 0.90, 12.0, Some([250, 204, 21]), vec![fps]));

                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::SegmentedBar, LabelPos::Top, Some([56, 189, 248]));
                out.push(mk_cl(self, "GPU", 260.0, 16.0, 204.0, 142.0, ClusterLayout::Column, FrameShape::Tech, [12, 15, 22], 0.90, 12.0, Some([250, 204, 21]), vec![gpu]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Left, Some([250, 204, 21]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.color = Some([254, 240, 138]);
                out.push(mk_cl(self, "Footer", 16.0, 408.0, 448.0, 56.0, ClusterLayout::Row, FrameShape::Tech, [12, 15, 22], 0.90, 10.0, Some([250, 204, 21]), vec![cpu, ram, ck]));
            }
            WidgetStyle::AnimeShowcase => {
                let mut ct = mk_item(self, ClusterItemKind::CpuTemp, WidgetVisual::Value);
                ct.label_pos = LabelPos::Left;
                ct.color = Some([236, 72, 153]);
                let mut gt = mk_item(self, ClusterItemKind::GpuTemp, WidgetVisual::Value);
                gt.label_pos = LabelPos::Left;
                gt.color = Some([56, 189, 248]);
                out.push(mk_cl(self, "Temps", 316.0, 16.0, 150.0, 40.0, ClusterLayout::Row, FrameShape::Rounded, [255, 248, 252], 0.88, 18.0, Some([255, 255, 255]), vec![ct, gt]));

                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.color = Some([49, 46, 129]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.color = Some([157, 23, 77]);
                out.push(mk_cl(self, "Clock", 18.0, 344.0, 214.0, 118.0, ClusterLayout::Column, FrameShape::Rounded, [255, 248, 252], 0.88, 24.0, Some([255, 255, 255]), vec![ck, dt]));
            }
            WidgetStyle::MetroFull => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 10.0, 10.0, 227.0, 111.0, ClusterLayout::Column, FrameShape::Rounded, [30, 41, 59], 0.94, 4.0, None, vec![ck, dt]));

                let fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                out.push(mk_cl(self, "FPS", 243.0, 10.0, 111.0, 111.0, ClusterLayout::Column, FrameShape::Rounded, [16, 185, 129], 0.94, 4.0, None, vec![fps]));

                let ct = mk_item(self, ClusterItemKind::CpuTemp, WidgetVisual::Value);
                out.push(mk_cl(self, "CPU °C", 360.0, 10.0, 110.0, 111.0, ClusterLayout::Column, FrameShape::Rounded, [234, 88, 12], 0.94, 4.0, None, vec![ct]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Bar, LabelPos::Top, Some([255, 255, 255]));
                out.push(mk_cl(self, "CPU", 10.0, 127.0, 227.0, 227.0, ClusterLayout::Column, FrameShape::Rounded, [2, 132, 199], 0.94, 4.0, None, vec![cpu]));

                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Bar, LabelPos::Top, Some([255, 255, 255]));
                out.push(mk_cl(self, "GPU", 243.0, 127.0, 227.0, 227.0, ClusterLayout::Column, FrameShape::Rounded, [13, 148, 136], 0.94, 4.0, None, vec![gpu]));

                let ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                out.push(mk_cl(self, "RAM", 10.0, 360.0, 111.0, 110.0, ClusterLayout::Column, FrameShape::Rounded, [124, 58, 237], 0.94, 4.0, None, vec![ram]));

                let nd = mk_item(self, ClusterItemKind::NetDown, WidgetVisual::Value);
                let nu = mk_item(self, ClusterItemKind::NetUp, WidgetVisual::Value);
                out.push(mk_cl(self, "Net", 127.0, 360.0, 227.0, 110.0, ClusterLayout::Row, FrameShape::Rounded, [217, 119, 6], 0.94, 4.0, None, vec![nd, nu]));

                let fan = mk_item(self, ClusterItemKind::Fan, WidgetVisual::Value);
                out.push(mk_cl(self, "Fan", 360.0, 360.0, 110.0, 110.0, ClusterLayout::Column, FrameShape::Rounded, [71, 85, 105], 0.94, 4.0, None, vec![fan]));
            }
            WidgetStyle::MinimalGraphs => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 14.0, 14.0, 188.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 16.0, None, vec![ck]));

                let cpu = mk_item(self, ClusterItemKind::CpuLoad, WidgetVisual::Sparkline);
                let gpu = mk_item(self, ClusterItemKind::GpuLoad, WidgetVisual::Sparkline);
                let net = mk_item(self, ClusterItemKind::NetDown, WidgetVisual::Sparkline);
                out.push(mk_cl(self, "CPU", 14.0, 74.0, 188.0, 126.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 16.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 14.0, 208.0, 188.0, 126.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 16.0, None, vec![gpu]));
                out.push(mk_cl(self, "Net", 14.0, 342.0, 188.0, 124.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 16.0, None, vec![net]));
            }
            WidgetStyle::AnalogMinimal => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::AnalogClock);
                out.push(mk_cl(self, "Analog Clock", 122.0, 22.0, 236.0, 236.0, ClusterLayout::Column, FrameShape::Circle, [12, 15, 23], 0.84, 118.0, None, vec![ck]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Left, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Left, Some([52, 211, 153]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "CPU", 16.0, 358.0, 219.0, 48.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 245.0, 358.0, 219.0, 48.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![gpu]));
                out.push(mk_cl(self, "RAM", 16.0, 416.0, 219.0, 48.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![ram]));
                out.push(mk_cl(self, "FPS", 245.0, 416.0, 219.0, 48.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 14.0, None, vec![fps]));
            }
            WidgetStyle::RetroDigital => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.color = Some([254, 243, 199]);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 16.0, 16.0, 448.0, 98.0, ClusterLayout::Column, FrameShape::Rounded, [17, 19, 18], 0.90, 12.0, Some([235, 238, 232]), vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::SegmentedBar, LabelPos::Top, Some([251, 191, 36]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::SegmentedBar, LabelPos::Top, Some([110, 231, 183]));
                out.push(mk_cl(self, "CPU", 16.0, 296.0, 219.0, 112.0, ClusterLayout::Column, FrameShape::Rounded, [17, 19, 18], 0.90, 12.0, Some([235, 238, 232]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 245.0, 296.0, 219.0, 112.0, ClusterLayout::Column, FrameShape::Rounded, [17, 19, 18], 0.90, 12.0, Some([235, 238, 232]), vec![gpu]));

                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                let mut fan = mk_item(self, ClusterItemKind::Fan, WidgetVisual::Value);
                fan.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "Footer", 16.0, 418.0, 448.0, 46.0, ClusterLayout::Row, FrameShape::Rounded, [17, 19, 18], 0.90, 10.0, Some([235, 238, 232]), vec![ram, fps, fan]));
            }
            WidgetStyle::SplitHorizon => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 16.0, 16.0, 448.0, 134.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 20.0, None, vec![ck, dt]));

                let cpu = mk_item(self, ClusterItemKind::CpuLoad, WidgetVisual::Bar);
                let gpu = mk_item(self, ClusterItemKind::GpuLoad, WidgetVisual::Bar);
                let ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Bar);
                out.push(mk_cl(self, "Bars", 16.0, 326.0, 448.0, 138.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 20.0, None, vec![cpu, gpu, ram]));
            }
            WidgetStyle::PillFloat => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 16.0, 16.0, 238.0, 62.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 30.0, None, vec![ck]));

                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "FPS", 322.0, 16.0, 142.0, 62.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 30.0, None, vec![fps]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Left, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Left, Some([52, 211, 153]));
                out.push(mk_cl(self, "CPU", 16.0, 404.0, 214.0, 60.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 30.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 250.0, 404.0, 214.0, 60.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.84, 30.0, None, vec![gpu]));
            }
            WidgetStyle::CockpitSpeedo => {
                let fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                out.push(mk_cl(self, "FPS", 135.0, 16.0, 210.0, 92.0, ClusterLayout::Column, FrameShape::Tech, [14, 18, 28], 0.86, 14.0, None, vec![fps]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Arc, LabelPos::Top, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Arc, LabelPos::Top, Some([52, 211, 153]));
                out.push(mk_cl(self, "Gauges", 16.0, 126.0, 448.0, 252.0, ClusterLayout::Row, FrameShape::Rounded, [14, 18, 28], 0.84, 20.0, None, vec![cpu, gpu]));

                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                let mut pwr = mk_item(self, ClusterItemKind::CpuPower, WidgetVisual::Value);
                pwr.label_pos = LabelPos::Left;
                let mut fan = mk_item(self, ClusterItemKind::Fan, WidgetVisual::Value);
                fan.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "Footer", 16.0, 400.0, 448.0, 64.0, ClusterLayout::Row, FrameShape::Tech, [14, 18, 28], 0.86, 14.0, None, vec![ram, pwr, fan]));
            }
            WidgetStyle::TerminalDev => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.color = Some([52, 211, 153]);
                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::SegmentedBar, LabelPos::Top, Some([52, 211, 153]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::SegmentedBar, LabelPos::Top, Some([56, 189, 248]));
                let ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::SegmentedBar);
                let mut nd = mk_item(self, ClusterItemKind::NetDown, WidgetVisual::Value);
                nd.label_pos = LabelPos::Left;
                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "Terminal", 14.0, 14.0, 452.0, 452.0, ClusterLayout::Column, FrameShape::Rounded, [8, 14, 12], 0.92, 10.0, Some([52, 211, 153]), vec![ck, cpu, gpu, ram, nd, fps]));
            }
            WidgetStyle::NeonFrame => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 80.0, 48.0, 320.0, 110.0, ClusterLayout::Column, FrameShape::Rounded, [10, 12, 24], 0.86, 18.0, Some([56, 189, 248]), vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([56, 189, 248]));
                let fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([52, 211, 153]));
                out.push(mk_cl(self, "CPU", 28.0, 344.0, 134.0, 96.0, ClusterLayout::Column, FrameShape::Rounded, [10, 12, 24], 0.86, 16.0, Some([56, 189, 248]), vec![cpu]));
                out.push(mk_cl(self, "FPS", 178.0, 344.0, 134.0, 96.0, ClusterLayout::Column, FrameShape::Rounded, [10, 12, 24], 0.86, 16.0, Some([244, 114, 182]), vec![fps]));
                out.push(mk_cl(self, "GPU", 328.0, 344.0, 134.0, 96.0, ClusterLayout::Column, FrameShape::Rounded, [10, 12, 24], 0.86, 16.0, Some([52, 211, 153]), vec![gpu]));
            }
            WidgetStyle::EsportsBar => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let mut fps = mk_item(self, ClusterItemKind::Fps, WidgetVisual::Value);
                fps.label_pos = LabelPos::Left;
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "Top Bar", 0.0, 0.0, 480.0, 44.0, ClusterLayout::Row, FrameShape::Rounded, [8, 12, 20], 0.90, 0.0, None, vec![ck, fps, ram]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Left, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Left, Some([52, 211, 153]));
                let mut fan = mk_item(self, ClusterItemKind::Fan, WidgetVisual::Value);
                fan.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "Bottom Bar", 0.0, 432.0, 480.0, 48.0, ClusterLayout::Row, FrameShape::Rounded, [8, 12, 20], 0.90, 0.0, None, vec![cpu, gpu, fan]));
            }
            WidgetStyle::ThermalRadar => {
                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Clock", 16.0, 12.0, 448.0, 38.0, ClusterLayout::Row, FrameShape::Rounded, [14, 18, 28], 0.84, 12.0, None, vec![ck, dt]));

                let radar = mk_item(self, ClusterItemKind::CpuTemp, WidgetVisual::Radar);
                out.push(mk_cl(self, "Radar", 16.0, 56.0, 448.0, 286.0, ClusterLayout::Column, FrameShape::Rounded, [14, 18, 28], 0.84, 18.0, None, vec![radar]));

                let mut ct = mk_item(self, ClusterItemKind::CpuTemp, WidgetVisual::Value);
                ct.label_pos = LabelPos::Left;
                let mut gt = mk_item(self, ClusterItemKind::GpuTemp, WidgetVisual::Value);
                gt.label_pos = LabelPos::Left;
                let mut fan = mk_item(self, ClusterItemKind::Fan, WidgetVisual::Value);
                fan.label_pos = LabelPos::Left;
                let mut pump = mk_item(self, ClusterItemKind::Pump, WidgetVisual::Value);
                pump.label_pos = LabelPos::Left;
                let mut cl_t = mk_cl(self, "Temps", 16.0, 350.0, 448.0, 114.0, ClusterLayout::Grid, FrameShape::Rounded, [14, 18, 28], 0.84, 16.0, None, vec![ct, gt, fan, pump]);
                cl_t.grid_cols = 2;
                out.push(cl_t);
            }
            WidgetStyle::CompactTable => {
                let kinds = [
                    ClusterItemKind::Clock,
                    ClusterItemKind::Date,
                    ClusterItemKind::CpuLoad,
                    ClusterItemKind::CpuTemp,
                    ClusterItemKind::GpuLoad,
                    ClusterItemKind::GpuTemp,
                    ClusterItemKind::Ram,
                    ClusterItemKind::Vram,
                    ClusterItemKind::Fps,
                    ClusterItemKind::Fan,
                ];
                let items: Vec<ClusterItem> = kinds
                    .into_iter()
                    .map(|k| {
                        let mut it = mk_item(self, k, WidgetVisual::Value);
                        if !matches!(k, ClusterItemKind::Clock | ClusterItemKind::Date) {
                            it.label_pos = LabelPos::Left;
                        }
                        it
                    })
                    .collect();
                let mut cl = mk_cl(self, "Table", 16.0, 16.0, 448.0, 448.0, ClusterLayout::Grid, FrameShape::Rounded, [14, 18, 28], 0.88, 16.0, None, items);
                cl.grid_cols = 2;
                cl.gap = 8.0;
                out.push(cl);
            }
            WidgetStyle::FlipClock => {
                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Date", 16.0, 34.0, 448.0, 38.0, ClusterLayout::Column, FrameShape::None, [12, 17, 28], 0.0, 12.0, None, vec![dt]));

                let ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::FlipClock);
                out.push(mk_cl(self, "Flip Clock", 24.0, 96.0, 432.0, 224.0, ClusterLayout::Column, FrameShape::None, [12, 17, 28], 0.0, 16.0, None, vec![ck]));

                let mut cpu = mk_item(self, ClusterItemKind::CpuLoad, WidgetVisual::Value);
                cpu.label_pos = LabelPos::Left;
                let mut gpu = mk_item(self, ClusterItemKind::GpuLoad, WidgetVisual::Value);
                gpu.label_pos = LabelPos::Left;
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                out.push(mk_cl(self, "Footer", 24.0, 392.0, 432.0, 56.0, ClusterLayout::Row, FrameShape::Rounded, [18, 22, 30], 0.84, 14.0, None, vec![cpu, gpu, ram]));
            }
            WidgetStyle::BigTypoPoster => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.6;
                out.push(mk_cl(self, "Poster Clock", 28.0, 28.0, 240.0, 326.0, ClusterLayout::Column, FrameShape::None, [12, 17, 28], 0.0, 16.0, None, vec![ck]));

                let dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                out.push(mk_cl(self, "Date", 288.0, 28.0, 166.0, 96.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Bar, LabelPos::Top, Some([56, 189, 248]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Bar, LabelPos::Top, Some([52, 211, 153]));
                out.push(mk_cl(self, "CPU", 288.0, 138.0, 166.0, 98.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 288.0, 250.0, 166.0, 98.0, ClusterLayout::Column, FrameShape::Rounded, [16, 20, 30], 0.82, 18.0, None, vec![gpu]));
            }
            WidgetStyle::MochiCat => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.95;
                ck.rel_x = 10.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 420.0, 118.0);
                ck.color = Some([43, 43, 51]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.05;
                dt.rel_x = 10.0; dt.rel_y = 124.0;
                set_display_box(&mut dt, 420.0, 34.0);
                dt.color = Some([168, 134, 106]);
                out.push(mk_cl(self, "Clock", 20.0, 38.0, 440.0, 164.0, ClusterLayout::Free, FrameShape::None, [255, 255, 255], 0.0, 18.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Left, Some([249, 115, 22]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Left, Some([16, 185, 129]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left;
                ram.color = Some([168, 85, 247]);
                out.push(mk_cl(self, "CPU", 24.0, 262.0, 236.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.96, 18.0, Some([234, 219, 200]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 24.0, 326.0, 236.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.96, 18.0, Some([234, 219, 200]), vec![gpu]));
                out.push(mk_cl(self, "RAM", 24.0, 390.0, 236.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.96, 18.0, Some([234, 219, 200]), vec![ram]));
            }
            WidgetStyle::BunnyMilk => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.80;
                ck.rel_x = 10.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 420.0, 110.0);
                ck.color = Some([157, 23, 77]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.05;
                dt.rel_x = 10.0; dt.rel_y = 116.0;
                set_display_box(&mut dt, 420.0, 34.0);
                dt.color = Some([232, 121, 166]);
                out.push(mk_cl(self, "Clock", 20.0, 156.0, 440.0, 156.0, ClusterLayout::Free, FrameShape::None, [255, 255, 255], 0.0, 22.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([236, 72, 153]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([219, 39, 119]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Top;
                ram.color = Some([190, 24, 93]);
                out.push(mk_cl(self, "CPU", 24.0, 372.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.85, 22.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 172.0, 372.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.85, 22.0, None, vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 372.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.85, 22.0, None, vec![ram]));
            }
            WidgetStyle::SunnyChicks => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.90;
                ck.rel_x = 10.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 420.0, 114.0);
                ck.color = Some([146, 64, 14]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.05;
                dt.rel_x = 10.0; dt.rel_y = 120.0;
                set_display_box(&mut dt, 420.0, 34.0);
                dt.color = Some([217, 119, 6]);
                out.push(mk_cl(self, "Clock", 20.0, 42.0, 440.0, 160.0, ClusterLayout::Free, FrameShape::None, [255, 255, 255], 0.0, 16.0, None, vec![ck, dt]));

                let mut cpu = mk_item(self, ClusterItemKind::CpuLoad, WidgetVisual::Value);
                cpu.label_pos = LabelPos::Left; cpu.color = Some([180, 83, 9]);
                let mut gpu = mk_item(self, ClusterItemKind::GpuLoad, WidgetVisual::Value);
                gpu.label_pos = LabelPos::Left; gpu.color = Some([180, 83, 9]);
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left; ram.color = Some([180, 83, 9]);
                out.push(mk_cl(self, "CPU", 32.0, 232.0, 134.0, 46.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.96, 16.0, Some([245, 158, 11]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 173.0, 232.0, 134.0, 46.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.96, 16.0, Some([245, 158, 11]), vec![gpu]));
                out.push(mk_cl(self, "RAM", 314.0, 232.0, 134.0, 46.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.96, 16.0, Some([245, 158, 11]), vec![ram]));
            }
            WidgetStyle::StrawberryMilk => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.90;
                ck.rel_x = 10.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 420.0, 112.0);
                ck.color = Some([190, 18, 60]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.05;
                dt.rel_x = 10.0; dt.rel_y = 118.0;
                set_display_box(&mut dt, 420.0, 34.0);
                dt.color = Some([251, 113, 133]);
                out.push(mk_cl(self, "Clock", 20.0, 82.0, 440.0, 156.0, ClusterLayout::Free, FrameShape::None, [255, 255, 255], 0.0, 22.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([244, 63, 94]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([244, 63, 94]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Top; ram.color = Some([244, 63, 94]);
                out.push(mk_cl(self, "CPU", 24.0, 248.0, 136.0, 80.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.98, 22.0, Some([254, 205, 211]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 172.0, 248.0, 136.0, 80.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.98, 22.0, Some([254, 205, 211]), vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 248.0, 136.0, 80.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.98, 22.0, Some([254, 205, 211]), vec![ram]));
            }
            WidgetStyle::SleepyCloud => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.75;
                ck.rel_x = 10.0; ck.rel_y = 2.0;
                set_display_box(&mut ck, 420.0, 102.0);
                ck.color = Some([12, 74, 110]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.00;
                dt.rel_x = 10.0; dt.rel_y = 106.0;
                set_display_box(&mut dt, 420.0, 30.0);
                dt.color = Some([3, 105, 161]);
                out.push(mk_cl(self, "Clock", 20.0, 226.0, 440.0, 140.0, ClusterLayout::Free, FrameShape::None, [255, 255, 255], 0.0, 26.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([14, 165, 233]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([6, 182, 212]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Top; ram.color = Some([99, 102, 241]);
                out.push(mk_cl(self, "CPU", 24.0, 374.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.88, 26.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 172.0, 374.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.88, 26.0, None, vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 374.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.88, 26.0, None, vec![ram]));
            }
            WidgetStyle::MoonKitty => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.80;
                ck.rel_x = 4.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 272.0, 108.0);
                ck.color = Some([248, 250, 252]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.00;
                dt.rel_x = 4.0; dt.rel_y = 114.0;
                set_display_box(&mut dt, 272.0, 32.0);
                dt.color = Some([165, 180, 252]);
                out.push(mk_cl(self, "Clock", 24.0, 144.0, 280.0, 152.0, ClusterLayout::Free, FrameShape::None, [21, 29, 54], 0.0, 22.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([253, 230, 138]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([147, 197, 253]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Top; ram.color = Some([196, 181, 253]);
                out.push(mk_cl(self, "CPU", 24.0, 372.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [36, 48, 86], 0.65, 22.0, Some([148, 163, 184]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 172.0, 372.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [36, 48, 86], 0.65, 22.0, Some([148, 163, 184]), vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 372.0, 136.0, 84.0, ClusterLayout::Column, FrameShape::Rounded, [36, 48, 86], 0.65, 22.0, Some([148, 163, 184]), vec![ram]));
            }
            WidgetStyle::BobaTea => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.80;
                ck.rel_x = 4.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 272.0, 106.0);
                ck.color = Some([91, 58, 36]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.00;
                dt.rel_x = 4.0; dt.rel_y = 112.0;
                set_display_box(&mut dt, 272.0, 32.0);
                dt.color = Some([164, 117, 81]);
                out.push(mk_cl(self, "Clock", 24.0, 34.0, 280.0, 150.0, ClusterLayout::Free, FrameShape::None, [245, 230, 211], 0.0, 18.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Left, Some([139, 94, 60]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Left, Some([139, 94, 60]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Left; ram.color = Some([139, 94, 60]);
                out.push(mk_cl(self, "CPU", 26.0, 220.0, 234.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [255, 248, 239], 0.96, 18.0, Some([231, 207, 179]), vec![cpu]));
                out.push(mk_cl(self, "GPU", 26.0, 284.0, 234.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [255, 248, 239], 0.96, 18.0, Some([231, 207, 179]), vec![gpu]));
                out.push(mk_cl(self, "RAM", 26.0, 348.0, 234.0, 52.0, ClusterLayout::Column, FrameShape::Rounded, [255, 248, 239], 0.96, 18.0, Some([231, 207, 179]), vec![ram]));
            }
            WidgetStyle::ForestBear => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.scale = 1.90;
                ck.rel_x = 10.0; ck.rel_y = 4.0;
                set_display_box(&mut ck, 420.0, 112.0);
                ck.color = Some([54, 83, 20]);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.scale = 1.00;
                dt.rel_x = 10.0; dt.rel_y = 118.0;
                set_display_box(&mut dt, 420.0, 32.0);
                dt.color = Some([77, 124, 15]);
                out.push(mk_cl(self, "Clock", 20.0, 32.0, 440.0, 154.0, ClusterLayout::Free, FrameShape::None, [255, 255, 255], 0.0, 36.0, None, vec![ck, dt]));

                let cpu = mk_dual(self, ClusterItemKind::CpuLoad, ClusterItemKind::CpuTemp, WidgetVisual::Value, LabelPos::Top, Some([101, 163, 13]));
                let gpu = mk_dual(self, ClusterItemKind::GpuLoad, ClusterItemKind::GpuTemp, WidgetVisual::Value, LabelPos::Top, Some([180, 83, 9]));
                let mut ram = mk_item(self, ClusterItemKind::Ram, WidgetVisual::Value);
                ram.label_pos = LabelPos::Top; ram.color = Some([15, 118, 110]);
                out.push(mk_cl(self, "CPU", 24.0, 198.0, 136.0, 76.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.85, 36.0, None, vec![cpu]));
                out.push(mk_cl(self, "GPU", 172.0, 198.0, 136.0, 76.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.85, 36.0, None, vec![gpu]));
                out.push(mk_cl(self, "RAM", 320.0, 198.0, 136.0, 76.0, ClusterLayout::Column, FrameShape::Rounded, [255, 255, 255], 0.85, 36.0, None, vec![ram]));
            }
            WidgetStyle::Classic => {
                let mut ck = mk_item(self, ClusterItemKind::Clock, WidgetVisual::Value);
                ck.color = Some(clock_col);
                let mut dt = mk_item(self, ClusterItemKind::Date, WidgetVisual::Value);
                dt.color = date_col;
                out.push(mk_cl(self, "Clock", 40.0, 36.0, 400.0, 136.0, ClusterLayout::Column, FrameShape::Rounded, default_bg_color(), default_bg_opacity(), 16.0, None, vec![ck, dt]));

                let kinds = [
                    ClusterItemKind::CpuLoad,
                    ClusterItemKind::CpuTemp,
                    ClusterItemKind::GpuLoad,
                    ClusterItemKind::GpuTemp,
                    ClusterItemKind::Ram,
                    ClusterItemKind::Fps,
                ];
                let items: Vec<ClusterItem> = kinds.into_iter().map(|k| mk_item(self, k, WidgetVisual::Value)).collect();
                let mut cl2 = mk_cl(self, "Metrics", 40.0, 196.0, 400.0, 244.0, ClusterLayout::Grid, FrameShape::Rounded, default_bg_color(), default_bg_opacity(), 16.0, None, items);
                cl2.grid_cols = 2;
                out.push(cl2);
            }
        }
        out
    }

    pub fn remove_cluster(&mut self, cluster_id: u32) {
        self.clusters.retain(|c| c.id != cluster_id);
    }

    pub fn add_item_to_cluster(&mut self, cluster_id: u32, kind: ClusterItemKind) -> Option<u32> {
        let iid = self.next_cluster_uid();
        let cluster = self.clusters.iter_mut().find(|c| c.id == cluster_id)?;
        let n = cluster.items.len();
        let rx = 14.0 + ((n % 2) as f32) * 120.0;
        let ry = 14.0 + ((n / 2) as f32) * 50.0;
        let mut item = ClusterItem::new(iid, kind, rx, ry);
        item.clamp_in(cluster.w, cluster.h);
        cluster.items.push(item);
        Some(iid)
    }

    pub fn remove_item_from_cluster(&mut self, cluster_id: u32, item_id: u32) {
        if let Some(cluster) = self.clusters.iter_mut().find(|c| c.id == cluster_id) {
            cluster.items.retain(|it| it.id != item_id);
        }
    }

    pub fn clamp_positions(&mut self) {
        self.clock_x = self.clock_x.clamp(0, SIZE - 8);
        self.clock_y = self.clock_y.clamp(0, SIZE - 8);
        self.date_x = self.date_x.clamp(0, SIZE - 8);
        self.date_y = self.date_y.clamp(0, SIZE - 8);
        self.clock_size = self.clock_size.clamp(12.0, 180.0);
        self.date_size = self.date_size.clamp(10.0, 80.0);
        for e in &mut self.elements {
            e.clamp();
        }
        for c in &mut self.widget_cards {
            c.clamp();
        }
        for cl in &mut self.clusters {
            cl.clamp();
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub brightness: u8,
    pub angle: u16,
    pub fahrenheit: bool,
    pub startup: bool,
    pub mix_enabled: bool,
    pub selected_id: u64,
    pub next_id: u64,
    pub screens: Vec<Screen>,
    pub zmatrices_disabled: bool,
    #[serde(default)]
    pub all_metrics_listed: bool,
    #[serde(default)]
    pub fan_metrics_listed: bool,
    /// Executable names whose frame rate is shown as FPS.
    /// When empty, the application in the foreground is used.
    #[serde(default)]
    pub fps_apps: Vec<String>,
    #[serde(default)]
    pub removed_metrics_compacted: bool,
    /// Auto-cycle interval in seconds when Mix mode is enabled.
    #[serde(default = "default_mix_interval_secs")]
    pub mix_interval_secs: u32,
    /// When true, Mix mode picks the next screen at random instead of sequentially.
    #[serde(default)]
    pub mix_shuffle: bool,
    /// Animated GIF streaming refresh rate (fixed default 10 FPS with automatic USB backoff).
    #[serde(default = "default_gif_fps")]
    pub gif_fps: u8,
    #[serde(default)]
    pub custom_presets: Vec<CustomPreset>,
    #[serde(default = "default_next_preset_id")]
    pub next_preset_id: u64,
}

fn default_mix_interval_secs() -> u32 {
    15
}

fn default_gif_fps() -> u8 {
    10
}

impl Default for Config {
    fn default() -> Self {
        Self {
            brightness: 80,
            angle: 0,
            fahrenheit: false,
            startup: false,
            mix_enabled: false,
            selected_id: 1,
            next_id: 3,
            screens: vec![Screen::clock(1), Screen::stats(2)],
            zmatrices_disabled: false,
            all_metrics_listed: false,
            fan_metrics_listed: false,
            fps_apps: Vec::new(),
            removed_metrics_compacted: false,
            mix_interval_secs: default_mix_interval_secs(),
            mix_shuffle: false,
            gif_fps: default_gif_fps(),
            custom_presets: Vec::new(),
            next_preset_id: 1,
        }
    }
}

impl Config {
    pub fn normalize(&mut self) {
        if self.screens.is_empty() {
            self.screens = Config::default().screens;
        }
        self.brightness = self.brightness.min(100);
        self.mix_interval_secs = self.mix_interval_secs.clamp(5, 3600);
        // GIF playback is fixed at 10 FPS default (with automatic USB error backoff)
        self.gif_fps = 10;
        let max_pid = self.custom_presets.iter().map(|p| p.id).max().unwrap_or(0);
        if self.next_preset_id <= max_pid {
            self.next_preset_id = max_pid + 1;
        }
        for p in &mut self.custom_presets {
            p.screen.clamp_positions();
        }
        if ![0, 90, 180, 270].contains(&self.angle) {
            self.angle = 0;
        }
        let max_id = self.screens.iter().map(|s| s.id).max().unwrap_or(0);
        if self.next_id <= max_id {
            self.next_id = max_id + 1;
        }
        if !self.screens.iter().any(|s| s.id == self.selected_id) {
            self.selected_id = self.screens[0].id;
        }
        for screen in &mut self.screens {
            if !self.all_metrics_listed || !self.fan_metrics_listed {
                screen.add_missing_metrics();
            }
            let had_removed = screen
                .elements
                .iter()
                .any(|element| element.metric.is_removed());
            screen
                .elements
                .retain(|element| !element.metric.is_removed());
            if had_removed && !self.removed_metrics_compacted {
                let columns = 4;
                let rows = screen.elements.len().max(1).div_ceil(columns);
                let cell_h = 440.0 / rows as f32;
                for (index, element) in screen.elements.iter_mut().enumerate() {
                    element.x = 10 + (index % columns) as i32 * 118;
                    element.y = 14 + ((index / columns) as f32 * cell_h) as i32;
                }
            }
            if screen.kind == ScreenKind::Stats && !screen.stats_clock_placed {
                if screen.clock_x == 54 && screen.clock_y == 175 {
                    screen.clock_x = 190;
                    screen.clock_y = 350;
                    screen.clock_size = screen.clock_size.min(48.0);
                }
                if screen.date_x == 112 && screen.date_y == 285 {
                    screen.date_x = 210;
                    screen.date_y = 415;
                    screen.date_size = screen.date_size.min(22.0);
                }
                screen.stats_clock_placed = true;
            }
            screen.ensure_widget_cards();
            screen.clamp_positions();
            if screen.name.trim().is_empty() {
                screen.name = "Screen".into();
            }
        }
        self.all_metrics_listed = true;
        self.fan_metrics_listed = true;
        self.removed_metrics_compacted = true;
    }

    pub fn save_custom_preset(&mut self, screen: &Screen, name: String) -> u64 {
        let id = self.next_preset_id.max(1);
        self.next_preset_id = id + 1;
        let mut snap = screen.clone();
        snap.clamp_positions();
        let clean_name = if name.trim().is_empty() {
            format!("Custom {id}")
        } else {
            name.trim().to_string()
        };
        self.custom_presets.push(CustomPreset {
            id,
            name: clean_name,
            screen: snap,
        });
        id
    }

    pub fn delete_custom_preset(&mut self, preset_id: u64) {
        self.custom_presets.retain(|p| p.id != preset_id);
    }

    pub fn selected_index(&self) -> usize {
        self.screens
            .iter()
            .position(|s| s.id == self.selected_id)
            .unwrap_or(0)
    }

    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("LCD-395")
}

pub fn background_dir() -> PathBuf {
    data_dir().join("backgrounds")
}

pub fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(data_dir);
    base.join("LCD-395")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

fn backup_path() -> PathBuf {
    data_dir().join("config.backup.json")
}

pub fn load() -> (Config, Option<String>) {
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    let _ = fs::create_dir_all(background_dir());
    let primary = config_path();
    if !primary.exists() && !backup_path().exists() {
        let cfg = Config::default();
        let _ = save(&cfg);
        return (cfg, None);
    }
    if let Some(cfg) = read_config(&primary) {
        return (cfg, None);
    }
    if let Some(cfg) = read_config(&backup_path()) {
        let _ = save(&cfg);
        return (
            cfg,
            Some("Primary config file was corrupted. Restored from backup.".into()),
        );
    }
    let cfg = Config::default();
    let _ = save(&cfg);
    (
        cfg,
        Some(
            "Config file was corrupted with no valid backup. Loaded default settings."
                .into(),
        ),
    )
}

fn read_config(path: &Path) -> Option<Config> {
    let text = fs::read_to_string(path).ok()?;
    let mut cfg: Config = serde_json::from_str(&text).ok()?;
    cfg.normalize();
    Some(cfg)
}

pub fn save(cfg: &Config) -> std::io::Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let path = config_path();
    let tmp = dir.join("config.json.tmp");
    let data = serde_json::to_vec_pretty(cfg).map_err(std::io::Error::other)?;
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(&data)?;
        file.sync_all()?;
    }
    if path.exists() && read_config(&path).is_some() {
        let _ = fs::copy(&path, backup_path());
    }
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&tmp, &path)?;
    if read_config(&backup_path()).is_none() {
        let _ = fs::copy(&path, backup_path());
    }
    Ok(())
}

pub fn import_background(source: &Path) -> std::io::Result<String> {
    let dir = background_dir();
    fs::create_dir_all(&dir)?;
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let name = format!("bg-{stamp}.{ext}");
    let dest = dir.join(&name);
    fs::copy(source, &dest)?;
    Ok(name)
}

pub fn background_path(name: &str) -> PathBuf {
    let path = PathBuf::from(name);
    if path.is_absolute() {
        path
    } else {
        background_dir().join(name)
    }
}

pub fn log_line(message: &str) {
    static LOG_LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOG_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = data_dir();
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("lcd395.log");
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > 512 * 1024 {
            let _ = fs::rename(&path, dir.join("lcd395.old.log"));
        }
    }
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{now} {message}");
    }
}
