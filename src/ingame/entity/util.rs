use crate::ingame::entity::structs::*;
use bevy::prelude::*;
use bevy::sprite::*;
use crate::ingame::player::structs::*;
use avian2d::prelude::*;

use crate::ingame::structs::Layer;

impl Default for Health {
    fn default() -> Self {
        Self {
            health_points: 100.0,
            max_health: 100.0,
        }
    }
}

impl Default for Mana {
    fn default() -> Self {
        Self {
            mana_points: 0.0,
            max_mana: 100.0,
        }
    }
}

pub fn get_hand_bundle() -> impl Bundle {
    (
        HandPivot,
        Visibility::default(),
        Transform::default(),
        children![(
            HeldItemSprite,
            Sprite::default(),
            Anchor::BOTTOM_LEFT, //weil sprite mittig starten soll
            Visibility::Hidden,
            Sensor,
            Collider::compound(vec![(Vec2::new(16.0, 16.0), 0.0, Collider::rectangle(32.0, 32.0))]),
            ColliderDisabled, 
            CollisionLayers::new(Layer::PlayerWeapon, [Layer::Enemy]),
            CollidingEntities::default(),
        )]
    )
}




