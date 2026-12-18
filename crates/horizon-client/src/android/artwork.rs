//! Bundled, original voxel landscape artwork for the Vortex Launcher home screen.
//!
//! Decoded lazily once from compact embedded JPEGs (~140 KB total) and uploaded into the
//! HUD atlas image shelf by `Ui::banner_image`.

use std::sync::OnceLock;

pub struct DecodedArt {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Art {
    HeroAurora,
    HeroCitadel,
    CardPerformance,
    CardAdventure,
    CardShaders,
    CardHardcore,
    CardSurvival,
}

impl Art {
    pub fn key(self) -> &'static str {
        match self {
            Self::HeroAurora => "vortex:art/hero_aurora",
            Self::HeroCitadel => "vortex:art/hero_citadel",
            Self::CardPerformance => "vortex:art/card_performance",
            Self::CardAdventure => "vortex:art/card_adventure",
            Self::CardShaders => "vortex:art/card_shaders",
            Self::CardHardcore => "vortex:art/card_hardcore",
            Self::CardSurvival => "vortex:art/card_survival",
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::HeroAurora => include_bytes!("artwork/hero_banner.jpg"),
            Self::HeroCitadel => include_bytes!("artwork/hero_citadel.jpg"),
            Self::CardPerformance => include_bytes!("artwork/card_performance.jpg"),
            Self::CardAdventure => include_bytes!("artwork/card_adventure.jpg"),
            Self::CardShaders => include_bytes!("artwork/card_shaders.jpg"),
            Self::CardHardcore => include_bytes!("artwork/card_hardcore.jpg"),
            Self::CardSurvival => include_bytes!("artwork/card_survival.jpg"),
        }
    }

    pub fn decode(self) -> Option<&'static DecodedArt> {
        static CACHE: [OnceLock<Option<DecodedArt>>; 7] = [const { OnceLock::new() }; 7];
        let slot = &CACHE[self as usize];
        slot.get_or_init(|| {
            let img = image::load_from_memory_with_format(self.bytes(), image::ImageFormat::Jpeg)
                .ok()?
                .to_rgba8();
            Some(DecodedArt {
                width: img.width(),
                height: img.height(),
                rgba: img.into_raw(),
            })
        })
        .as_ref()
    }
}
