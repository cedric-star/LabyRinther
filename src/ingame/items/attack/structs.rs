use bevy::prelude::*;
use serde::{Serialize, Deserialize};
use crate::ingame::items::structs::*;


////definition einer waffe
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WeaponDef {// eigentliche waffe mit stats
    pub base: WeaponBase,
    pub kind: WeaponKind,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WeaponBase {
    pub damage: f32,
    pub knockback: f32,
    pub attack_from: f32, //direkter abstand zwischen angreifer und ziel in pixeln, ab diesem abstand wird angegriffen (von enemies)
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WeaponKind {
    Dagger(DaggerDef),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct DaggerDef {
    pub distance: f32, //von player mitte zu dieser entfernung in maus richtung eine linie: alles in der linie ist getroffen, in pixeln 
    pub duration: f32, //zeit von klick über ausgefahrenen dolch zurück zum normalen zustand in sekunden
    pub hit_at: f32, //zeit punk zwischen 0 - duration, an dem es als physischer hit zählt
    pub cooldown: f32, //zeit nach duration (animations- ) ende, die gewartet wird bis nächsten angriff
}
////ende waffendefinition


//zustand eines attacks:
#[derive(Component)]
pub struct Attacker {
    pub active: Option<ActiveAttack>,
    pub cooldown_left: f32,
}

pub struct ActiveAttack {
    pub item: ItemId,
    pub elapsed: f32,
    pub hit_fired: bool,
    pub aim: Vec2,        // Richtung beim Start einfrieren
    pub hit_entities: Vec<Entity>,
}//attack zustand ende

impl ActiveAttack {
    pub fn new(item: ItemId, aim: Vec2) -> Self {
        ActiveAttack { 
            item,
            elapsed: 0.0, 
            hit_fired: false, 
            aim,
            hit_entities: Vec::new()
        }
    }
}

//löst dann aus, wenn hit_at in attack_timing erreicht wird und speichert wichtige infos
//message die gesetzt und ausgelesen wird
#[derive(Message)] 
pub struct AttackHit {
    pub attacker: Entity,
    pub item: ItemId,
    pub origin: Vec2, //trefferkoordinate ursprung in px
    pub aim: Vec2,    //richtungsvektor: kreis um origin, darauf ein punkt
}