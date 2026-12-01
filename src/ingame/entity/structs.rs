use bevy::prelude::*;

#[derive(Component)]
pub struct MyEntity;

#[derive(Component)]
pub struct Health {
    pub health_points: f32,
    pub max_health: f32, //normal: 100
}

#[derive(Component)]
pub struct Mana {
    pub mana_points: f32, 
    pub max_mana: f32, //normal: 100
}

#[derive(Component, Default, Clone, Copy)]
pub struct Velocity {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Default)]
pub struct Hittable;

#[derive(Component, Default)]
pub struct WasColliding(pub bool);//zeigt an, ob man kolisiert ist, kann direkt auf false gesetzt werden, obwohl collision noch da ist