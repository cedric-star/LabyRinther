use bevy::prelude::*;
use crate::constants::PLAYER_WIDTH;
use crate::ingame::entity::structs::*;
use crate::ingame::entity::enemy_waves::*;
use crate::ingame::entity::enemy::*;
use crate::ingame::items::attack::structs::*;
use crate::ingame::player::structs::*;
use crate::ingame::items::structs::*;
use crate::net::RemotePlayer;

pub fn draw_enemy_health_bar(
    enemies: Query<&Health, With<Enemy>>,
    mut bars: Query<(&ChildOf, &mut Sprite, &mut Transform), With<EnemyHealthBar>>,
) {
    const FULL: f32 = 35.0;
    for (child_of, mut sprite, mut tf) in &mut bars {
        let Ok(health) = enemies.get(child_of.parent()) else { continue };
        let ratio = (health.health_points / health.max_health).clamp(0.0, 1.0);
        sprite.custom_size = Some(Vec2::new(FULL * ratio, 2.0));
        // linksbündig halten: Mitte nach links verschieben
        tf.translation.x = -FULL * (1.0 - ratio) * 0.5;
    }
}

pub fn despawn_enemy_by_health(
    enemies: Query<(&Health, Entity), With<Enemy>>,
    mut commands: Commands,
    mut enemy_res: ResMut<Enemies>,
) {
    for (health, entity) in &enemies {
        if health.health_points <= 0.0 {
            commands.entity(entity).despawn();
            if enemy_res.alive != 0 {
                enemy_res.alive = enemy_res.alive.saturating_sub(1);//over/underflow verhinder
            }
        }
    }
}



pub fn enemy_attack(
    mut enemies: Query<(&Enemy, &Transform, &mut Attacker), With<Enemy>>,
    targets: Query<&Transform, Or<(With<Player>, With<RemotePlayer>)>>,
    items: Res<Items>,
) {
    for (enemy, tf, mut attacker) in &mut enemies {
        //abbrechen, wenn angriff bereits läuft
        if attacker.active.is_some() || attacker.cooldown_left > 0.0 { continue; }

        let my_pos: Vec2 = tf.translation.truncate();

        let Some(to_target) = targets 
            .iter() //durch player iterieren
            .map(|t| t.translation.truncate() - my_pos) //jede position zu 2d abstandsvektor zwischen player und angreifer enemy berechnen
            .min_by(|a,b | a.length_squared().total_cmp(&b.length_squared()))
        else { continue; };

        //abstand zwischen rändern (mit collidergrößen)
        let dist = to_target.length() - enemy.size / 2.0 - PLAYER_WIDTH / 2.0;

        //item weapon def bestimen
        let Some(item) = items.0.get(&enemy.weapon) else { continue; };
        let Some(weapon_def) = item.weapon else { continue; };

        //hit feuern, wenn player nah genug
        if dist <= weapon_def.base.attack_from {
            attacker.active = Some(ActiveAttack::new(
                enemy.weapon, 
                to_target.normalize()
            ));
        }
    }
}