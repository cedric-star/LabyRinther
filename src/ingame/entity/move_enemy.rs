use bevy::ecs::schedule::MultiThreadedExecutor;
use bevy::prelude::*;
use avian2d::prelude::*;
use crate::components::Direction;
use crate::ingame::animation::*;
use crate::ingame::player::structs::*;
use crate::ingame::items::modifier::*;
use crate::world::grid::*;
use crate::ingame::entity::enemy::*;
use crate::net::RemotePlayer;
use crate::ingame::entity::structs::*;

//hat ein enemy einen player gesehen? -> dann soll verfolgung aufgenommen werden!
pub fn set_enemy_player_seen(
    mut enemies: Query<(&mut Enemy, &Transform)>,
    grid: WorldGrid,
    players: Query<&Transform, Or<(With<Player>, With<RemotePlayer>)>>, // GEÄNDERT: war Single<&Transform, With<Player>>
) {
    for (mut enemy, transform) in &mut enemies {
        if enemy.target == EnemyTarget::NextPlayer { continue; }
        for p in &players { // NEU: irgendein Spieler reicht
            if grid.can_view(&enemy, transform, p) {
                enemy.target = EnemyTarget::NextPlayer;
                break;
            }
        }
    }
}



//schaltet zwischen movementstate(warten, laufen, ...)
pub fn set_enemy_movement(
    mut enemies: Query<(&mut Enemy, &mut WasColliding, &CollidingEntities)>,
    time: Res<Time>,
) {
    //zeit seit letzter systemausführung erfassen
    let delta_t = time.delta_secs();

    //durch alle enemies iterieren + ob er schon kollidiert ist + ob er gerade kollidiert
    for (mut enemy, mut was_colliding, colliding) in &mut enemies {

        //mobementstate extrahieren
        let mut w_state = match &mut enemy.target {
            EnemyTarget::Nothing(s) => { s }
            _ => { continue; }
        };

        //wenn eine collision da ist (egal womit) dann richtung ändern und laufen
        let is_colliding = !colliding.is_empty();
        let new_collision = is_colliding && !was_colliding.0;
        was_colliding.0 = is_colliding;

        let mut next_state: Option<MovementState> = None;

        if new_collision {
            match w_state {
                MovementState::Walking(w) => {
                    let dir = w.direction;
                    next_state = Some(MovementState::Walking(WalkingMovementState::rand_away_from_wall(dir)));
                }
                MovementState::Standing(_) => { }
            }
            
        } else {
            match &mut w_state {
                MovementState::Standing(s) => {
                    s.current += delta_t;
                    if s.current >= s.max { next_state = Some(MovementState::Walking(WalkingMovementState::rand()))}
                }
                MovementState::Walking(w) => {
                    w.current += delta_t;
                    if w.current >= w.max { next_state = Some(MovementState::Standing(StandingMovementState::default()))}
                }
            }
        }

        if let Some(state) = next_state {
            *w_state = state;
        }
    }
}

//bewege enemies: rumlaufen oder in richtung player
pub fn move_enemies(
    time: Res<Time>,
    mut enemies: Query<(&mut LinearVelocity, &Transform, &mut Anim, &mut Enemy, &Stats)>,
    players: Query<&Transform, (Or<(With<Player>, With<RemotePlayer>)>, Without<Enemy>)>
) {
    const ACCEL: f32 = 8.0;

    //für bewegung: beschleunigung
    let t = (ACCEL * time.delta_secs()).min(1.0);

    for (mut l_vel, transform, mut anim, mut enemy, stats) in &mut enemies {

        //nächsten spieler finden
        let Some(p_pos) = players.iter()
            .map(|p| p.translation.truncate())
            .min_by(|a, b| {
                a.distance_squared(transform.translation.truncate())
                    .partial_cmp(&b.distance_squared(transform.translation.truncate()))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        else { continue };

        //in welche richtung soll der Enemy laufen? -> None = stehen bleiben
        let mut new_direction: Option<Direction> = None;
        let dir: Option<Vec2> = match &enemy.target {
            EnemyTarget::Nothing(MovementState::Standing(_)) => None,
            EnemyTarget::Nothing(MovementState::Walking(w)) => {
                new_direction = Some(Direction::from_vec(w.direction));
                Some(w.direction)
            },
            EnemyTarget::NextPlayer => {
                let to_player = p_pos - transform.translation.truncate();
                new_direction = Some(Direction::from_vec(to_player));
                (to_player.length() > enemy.stop_distance).then(|| to_player.normalize())

            }
            
        };
        if let Some(dir) = new_direction {
            enemy.heading = dir;
        }

        //gschwindigkeit und passende animation
        let (desired, new_anim) = match dir {
            Some(d) => (d * stats.get(Stat::WalkSpeed), walking_anim(d)),
            None => (
                Vec2::ZERO,
                match *anim {
                    Anim::Humanoid(s) => s.to_standing().into(),
                    other => other,
                },
            ),
        };

        l_vel.0 = l_vel.0.lerp(desired, t);

        //animation nur setzen, wenn geändert
        if *anim != new_anim {
            *anim = new_anim;
        }
    }
}

/// Lauf-Animation anhand der dominanten Achse der Richtung.
fn walking_anim(dir: Vec2) -> Anim {
    if dir.x.abs() > dir.y.abs() {
        if dir.x > 0.0 { HumanoidState::WalkingRight.into() }
        else { HumanoidState::WalkingLeft.into() }
    } else if dir.y > 0.0 {
        HumanoidState::WalkingBack.into()
    } else {
        HumanoidState::WalkingFront.into()
    }
}