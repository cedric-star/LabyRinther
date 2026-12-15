use bevy::prelude::*;
use avian2d::prelude::*;
use crate::components::{CordsExt, Direction};
use crate::ingame::animation::*;
use crate::ingame::player::structs::*;
use crate::ingame::items::modifier::*;
use crate::world::grid::*;
use crate::ingame::entity::enemy::*;
use crate::net::RemotePlayer;
use crate::ingame::entity::structs::*;

//gegner movement:
//1. jeder enemy hat einen EnemyPath
    //wird zeitbasiert pro enemy gesetzt durch a*
    //speicher wegpunkte
//2. enemy bewegt sich immer zum nächsten wegpunkt in enemypath


//update enemy path 
//finde nächsten spieler, und update EnemyPath 
pub fn update_enemy_path(
    mut enemies: Query<(&mut Enemy, &Transform)>,
    players: Query<&Transform, Or<(With<Player>, With<RemotePlayer>)>>,
    time: Res<Time>,
    grid: WorldGrid,
) {
    let delta = time.delta();

    //für jeden enemy pfad finden
    for (mut enemy, tf) in &mut enemies {
        let enemy_heading = enemy.heading.clone();
        
        //path extrahieren
        let EnemyTarget::NextPlayer(path) = &mut enemy.target else { continue; };

        //abbrechen, wenn timer noch nicht vorbei
        path.repath_timer.tick(delta);
        if !path.repath_timer.is_finished() { continue; }

        //nächsten player finden
        let Some(target) = nearest_player(&players.iter().collect(), tf)
        else { continue };

        //neuen pfad generiern
        let new_path = grid.search_path(tf.translation.truncate(), target, enemy_heading);


        match new_path {
            Some(new_path) => {
                *path = EnemyPath {
                    waypoints: new_path,
                    target_tile: IVec2::vec2_to_tile(target),
                    repath_timer: Timer::from_seconds(2.0, TimerMode::Once),
                } 
            }

            None => {
                enemy.target = EnemyTarget::Nothing(MovementState::Standing(StandingMovementState {
                    current: 0.0,
                    max: 5.0,
                }));
            }
        }

       
    }
}



/*pub fn move_enemy_by_waypoints(
    mut enemies: Query<&mut LinearVelocity, &mut Anim, &mut Enemy, &Stats, &Transform>,
    time: Res<Time>,
) {
    for (mut path, tf) in enemies {

    }
}

//hat ein enemy einen player gesehen? -> dann soll verfolgung aufgenommen werden!
pub fn set_enemy_player_seen(
    mut enemies: Query<(&mut Enemy, &Transform)>,
    grid: WorldGrid,
    players: Query<&Transform, Or<(With<Player>, With<RemotePlayer>)>>, 
) {
    for (mut enemy, transform) in &mut enemies {
        if enemy.target == EnemyTarget::NextPlayer { continue; }
        for p in &players { 
            if grid.can_view(&enemy, transform, p) {
                enemy.target = EnemyTarget::NextPlayer;
                break;
            }
        }
    }
}*/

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
    players: Query<&Transform, (Or<(With<Player>, With<RemotePlayer>)>, Without<Enemy>)>,
    grid: WorldGrid,
) {

    //für bewegung: beschleunigung
    const ACCEL: f32 = 8.0;
    let t = (ACCEL * time.delta_secs()).min(1.0);

    //einmalig player speichern
    let player_tfs: Vec<&Transform> = players.iter().collect();

    for (mut l_vel, tf, mut anim, mut enemy, stats) in &mut enemies {
        //in welche richtung soll der Enemy laufen? -> None = stehen bleiben
        let mut new_direction: Option<Direction> = None;

        //neuer richtungsvektor
        let mut desired: Option<Vec2> = None;

        //neue animation 
        let mut new_anim: Option<Anim> = None;

        //enemy world pos
        let cur_point = tf.translation.truncate();
        //enemy stop distance 
        let stop_distance = enemy.stop_distance;

        //soll enemy chillen oder verfolgen?
        match &mut enemy.target {

            //chillen: hin und herlaufen, ab und zu warten stoppen 
            EnemyTarget::Nothing(m) => {

                //richtung anhand von movementatate bestimmen
                match m {

                    //stehenbleiben
                    MovementState::Standing(_) => {
                        desired = None; //keine bewegung irgendwohin
                        new_anim = Some(standing_anim(*anim));
                    }

                    //in inrgendeine richtung laufen, anhand von walkingmovementstate
                    MovementState::Walking(w) => {
                        // zu direction umwandeln -> enemies können nur in 4 himmelsrichtungen walken
                        let dir = Direction::from_vec(w.direction);

                        desired = Some(dir.to_vec() * stats.get(Stat::WalkSpeed));
                        new_direction = Some(dir);
                        new_anim = Some(walking_anim(dir.to_vec())); //"gerundete" richtung
                    }
                };
            }

            EnemyTarget::NextPlayer(p) => {
                while let Some(wp) = p.waypoints.first() { //alle ersten punkte entfernen, bei denen man nah ist
                    if cur_point.distance(*wp) < stop_distance {//wenn enemy in nähe ist
                        p.waypoints.remove(0);//entfernen
                    } else {
                        break;//wenn nicht in nähe vom nächsten punkt -> weitermachen mit laufen
                    }
                }

                //nächster spieler
                let player_pos = nearest_player(&player_tfs, tf);
                //distanz zum nächsten spieler
                let to_player = player_pos.map(|pp| pp - cur_point);


                //stopdistance nur, wenn freie sichtlinie
                let player_in_sight = player_pos 
                    .map(|pp| grid.has_line_of_sight(IVec2::vec2_to_tile(cur_point), IVec2::vec2_to_tile(pp)))
                    .unwrap_or(false);

                match to_player {
                    //nach am spieler + freie sichtlinie -> stehen bleiben + schwert in playerrichtung
                    Some(to_p) if player_in_sight && to_p.length() <= stop_distance => {
                        desired = None;
                        new_direction = Some(Direction::from_vec(to_p));
                        new_anim = Some(standing_anim(*anim));
                    }

                    //wenn nicht stehenbleiben, dann pfad ablaufen
                    _ => {
                        //nächsten punkt holen
                        if let Some(next_point) = p.waypoints.first() {
                            //richtung bestimmen 
                            let dir = (*next_point - cur_point).normalize_or_zero();

                            new_direction = Some(Direction::from_vec(dir));
                            desired = Some(dir * stats.get(Stat::WalkSpeed));
                            new_anim = Some(walking_anim(dir));
                        } else { //kein wegpunkt mehr da -> stoppen
                            desired = None;
                            new_anim = Some(standing_anim(*anim));
                        }
                    }
                }
            }
        }

        //heading von enemy setzen, für andere systeme, wie in welche richtung schwert gehalten wird
        if let Some(dir) = new_direction {
            enemy.heading = dir;
        }

        //eigentliche velocity für bewegung setzen
        if let Some(dir) = desired {
            l_vel.0 = l_vel.0.lerp(dir, t);
        } else { l_vel.0 = l_vel.0.lerp(Vec2::ZERO, t) } //weiches stoppen mit lerp

        //animation nur setzen, wenn geändert
        if let Some(new_anim) = new_anim {
            if *anim != new_anim {
                *anim = new_anim;
            }    
        }
    }
}

// Lauf-Animation anhand der dominanten achse der Richtung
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

//stehen-animation passend zur aktuellen animation (bleibt auch bei weiteren Anim-varianten gültig)
fn standing_anim(anim: Anim) -> Anim {
    match anim {
        Anim::Humanoid(s) => s.to_standing().into(),
        other => other,
    }
}

fn nearest_player(players: &Vec<&Transform>, tf: &Transform) -> Option<Vec2> {
    players.iter()
            .map(|p| p.translation.truncate())
            .min_by(|a, b| {
                a.distance_squared(tf.translation.truncate())
                    .partial_cmp(&b.distance_squared(tf.translation.truncate()))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
}