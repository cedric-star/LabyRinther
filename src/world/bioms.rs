use bevy::prelude::*;
use crate::util::seed_service::*;

#[derive(Default, Copy, Debug, Clone)]
pub enum BiomId {
    #[default]
    StoneCave,
    IceCave,
    HauntedHouse,
    Bib,
}

impl BiomId {
    pub const COUNT: usize = 4;
    
    pub fn get_floor_asset(&self) -> &'static str {
        use BiomId::*;
        
        return match self {
            StoneCave => {"bioms/stone/ground_simple.png"}
            IceCave => {"bioms/ice/ground_simple.png"}
            HauntedHouse => {"bioms/spuk/ground_simple.png"}
            Bib => {"bioms/bib/ground_simple.png"}
        };
    }
    
    pub fn get_by_seed(seed: u64, region_cords: IVec2) -> BiomId {
        let s = calc_any_hash_2(seed, region_cords.x, region_cords.y); //neuer regionsseed
        
        let index = s % BiomId::COUNT as u64; //index/id des bioms für region

        match index {
            0 => BiomId::StoneCave,
            1 => BiomId::IceCave,
            2 => BiomId::HauntedHouse,
            3 => BiomId::Bib,
            _ => unreachable!("index out of range"),
        }
    }

    
    
}