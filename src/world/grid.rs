use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::collections::HashMap;

use crate::components::*;
use crate::resources::*;
use crate::constants::*;
use crate::ingame::entity::enemy::*;

pub trait Grid {
    //eingabe tilekoordinate -> tile? (floor, wall, ...)
    fn tile(&self, t: IVec2) -> Option<Tile>;

    //nimmt eine zilekoordinate -> findet im zellenraster des labyrinths das mittlere tile der zelle, in dem eingabe tile liegt
    fn cell_middletile_by_tile(&self, t: IVec2, dir: Direction) -> Option<IVec2>;

    //blockiert ein tile ein sichtfeld? (wie eine wall)
    fn block_sight(&self, t: IVec2) -> bool;

    //kann enemy einen punkt (transformtranslation) sehen?
    fn can_view(&self, viewer: &Enemy, viewer_pos: &Transform, to_view: &Transform) -> bool;

    //freie sichtlinie zwischen zwei tiles?
    fn has_line_of_sight(&self, from: IVec2, to: IVec2) -> bool;

    fn search_path(&self, from: Vec2, to: Vec2, from_heading: Direction) -> Option<Vec<Vec2>>;
}

#[derive(SystemParam)]
pub struct WorldGrid<'w, 's> {
    pool: Res<'w, ChunkPool>,
    chunks: Query<'w, 's, &'static Chunk>,
}

impl Grid for WorldGrid<'_, '_> {
    fn tile(&self, t: IVec2) -> Option<Tile> {
        let chunk_cords = t.tile_to_chunk(); //chunk koordinaten, wo tile liegt
        let entity = self.pool.chunks.get(&chunk_cords)?; // entity aus hashmap holen (bz. aus pool)
        let chunk = self.chunks.get(*entity).ok()?; //query -> entity(id) -> &Chunk
        let local_tile_in_chunk = t.rem_euclid(CHUNK_SIZE_VEC2); //lokale position im chunk von tile

        Some(chunk.tiles[local_tile_in_chunk.x as usize][local_tile_in_chunk.y as usize])
    }

    fn block_sight(&self, t: IVec2) -> bool {
        match self.tile(t) {
            Some(Tile::Wall) | None => true,
            Some(_) => false,
        }
    }

    //option, weil koordinate eigentlich immer floor sein sollte (gibt nur korrekte floor tile sonst none)
    //wenn eingabe auf einer wand ist, dann wird tile in richtung von direction genommen
    fn cell_middletile_by_tile(&self, t: IVec2, dir: Direction) -> Option<IVec2> {
        let local = t.rem_euclid(REGION_TILE_SIZE_VEC2);
        let region_origin = t - local;

        // forward = true: bei Wandspalte die Zelle in positiver Richtung nehmen
        fn one_axis(n: i32, forward: bool) -> i32 {
            let offset = (n - 1).rem_euclid(CELL_PITCH);
            let mid = n - offset + CELL_FLOOR / 2;          // Mitte der Zelle davor
            if offset >= CELL_FLOOR && forward {
                mid + CELL_PITCH                            // Mitte der Zelle danach
            } else {
                mid
            }
        }

        // pro Achse: schaut der Enemy in positive Richtung dieser Achse?
        // annahme: North = +y, East = +x (bei umgekehrter y-achse north/south tauschen)
        let (fwd_x, fwd_y) = match dir {
            Direction::East  => (true,  false),
            Direction::North => (false, true),
            Direction::West | Direction::South => (false, false),
        };

        let x = one_axis(local.x, fwd_x);
        let y = one_axis(local.y, fwd_y);

        let new_tile = IVec2::new(x, y) + region_origin;
        if self.tile(new_tile)? != Tile::Floor { return None; }
        Some(new_tile)
    }


    fn can_view(&self, viewer: &Enemy, viewer_pos: &Transform, to_view: &Transform) -> bool {
        //pos in welcher richtung? -> richtung bestimmen
        let dir_vec = to_view.translation.truncate() - viewer_pos.translation.truncate();

        //enemy_tile
        let from_tile = IVec2::transform_to_tile(viewer_pos);
        //2 view tile
        let to = IVec2::transform_to_tile(to_view);

        /*
        //wenn to_view direkt um enemy ist dann wird er immer gesehen
        let tiles_near_enemy = from_tile.get_surrounding(3);
        
        if tiles_near_enemy.contains(&to) { return true; } */

        if Direction::from_vec(dir_vec) != viewer.heading { return false; }

        //current für algorithmus setzen
        let mut cur = from_tile;

        // Bresenham-Vorbereitung
        let d = (to - from_tile).abs();                 // Abstand in Tiles pro Achse
        let step = IVec2::new(                          // Schrittrichtung: +1 oder -1
            if from_tile.x < to.x { 1 } else { -1 },
            if from_tile.y < to.y { 1 } else { -1 },
        );
        let mut err = d.x - d.y;                        // Fehlerterm: Abweichung von der idealen Geraden

        while cur != to {
            let e2 = 2 * err;
            // Je nach Fehlerterm in x, in y oder in beide Richtungen einen Schritt gehen
            if e2 > -d.y { err -= d.y; cur.x += step.x; }
            if e2 <  d.x { err += d.x; cur.y += step.y; }

            // Zwischenfelder auf Wand prüfen; das Zielfeld selbst nicht
            if cur != to && self.block_sight(cur) { return false; }
        }

        true
    }

    //bresenham aus can_view, ohne heading-check
    fn has_line_of_sight(&self, from: IVec2, to: IVec2) -> bool {
        //current für algorithmus setzen
        let mut cur = from;
    
        // Bresenham-Vorbereitung
        let d = (to - from).abs();                      // Abstand in Tiles pro Achse
        let step = IVec2::new(                          // Schrittrichtung: +1 oder -1
            if from.x < to.x { 1 } else { -1 },
            if from.y < to.y { 1 } else { -1 },
        );
        let mut err = d.x - d.y;                        // Fehlerterm: Abweichung von der idealen Geraden
    
        while cur != to {
            let e2 = 2 * err;
            // Je nach Fehlerterm in x, in y oder in beide Richtungen einen Schritt gehen
            if e2 > -d.y { err -= d.y; cur.x += step.x; }
            if e2 <  d.x { err += d.x; cur.y += step.y; }
    
            // Zwischenfelder auf Wand prüfen; das Zielfeld selbst nicht
            if cur != to && self.block_sight(cur) { return false; }
        }
    
        true
    }
    
    //dfs
    //findet weg zellenbasiert
    //zellen durch labyrinth-generator gegeben
    fn search_path(&self, from: Vec2, to: Vec2, from_heading: Direction) -> Option<Vec<Vec2>> {
        //ein vec aus mittelpunkten von zellen (tiles)
        let from_tile = self.cell_middletile_by_tile(from.as_ivec2().world_to_tile(), from_heading)?;
        let to_tile = self.cell_middletile_by_tile(to.as_ivec2().world_to_tile(), from_heading.opposite())?;

        //cell pitch ist offset von einer zellenmitte zur nächsten (himmelsrichtung egal)
        //wandprüfung: bei offset 2: (cellfloor - 1) / 2 + (cellpitch - cellfloor)
        //speichert (nextcell, possiblewall) als tupel (immer zwischen zwei zellmittelpunkten kann eine wall sein)
        let nexts: Vec<(IVec2, IVec2)> = vec![
            (IVec2::new(-CELL_PITCH, 0), IVec2::new(-2, 0)),
            (IVec2::new(CELL_PITCH, 0), IVec2::new(2, 0)),
            (IVec2::new(0, -CELL_PITCH), IVec2::new(0, -2)),
            (IVec2::new(0, CELL_PITCH), IVec2::new(0, 2)),
        ];

        //stack für suche
        let mut stack: Vec<IVec2> = Vec::new();
        stack.push(from_tile);

        //came_from -> besuchte knoten + vorgänger dieses knotens
        let mut came_from: HashMap<IVec2, IVec2> = HashMap::new();
        came_from.insert(from_tile, from_tile);

        let mut found = false;
        while let Some(cur) = stack.pop() {
            //abbruch, wenn gefunden
            if cur == to_tile {
                found = true;
                break;
            }



            //alle 4 nachbarn iterieren (einmal nächste teil, und potentielle wall dazwischen)
            for (next, wall) in nexts.iter() {
                //nächste potentielle wall und wegpunkt bestimmten
                let next_point = cur + next;
                let next_wall = cur + wall;

                //wenn bereits besucht, dann continue
                if came_from.contains_key(&next_point) { continue; }

                //nächsten wegpunkt überprüfen (existier? und ist begehbar?)
                if let Some(t) = self.tile(next_point) {
                    if t != Tile::Floor { continue; }
                } else { continue; }

                //nächste wall überprüfen (existier? und kann man durchlaufen?)
                if let Some(t) = self.tile(next_wall) {
                    if t.get_z_layer() != ZLayer::Floor { continue; }
                } else { continue; }

                came_from.insert(next_point, cur); //vorgänger (cur) merken
                stack.push(next_point);
            }
        }

        //none zurückgeben, wenn kein weg gefunden wurde
        if !found { return None; }
        

        //pfad
        let mut waypoints: Vec<IVec2> = Vec::new();

        //pfad rückwärts, vom ziel zum start aufbauen
        let mut cur = to_tile; //am ende anfangen
        while cur != from_tile { //solange neuen wegpunkt hinzufügen, bis anfang erreicht ist
            waypoints.push(cur);
            cur = came_from[&cur];
        }
        waypoints.push(from_tile);
        waypoints.reverse();//umdrehen
        
        let mut res: Vec<Vec2> = waypoints
            .iter()
            .map(|p| p.tile_to_world().as_vec2())
            .collect();

        //überprüfen, ob enemy schon am ersten punkt war, wenn ja den nicht ablaufen
        if res.len() > 1 {
            //ersten & zweiten punk
            let p0 = res[0];
            let p1 = res[1];

            //von p0 aus, gegner ist schon in richtung w1 -> p0 liegt hinter gegenr
            //dot = skalarprodukt -> zwischen richtungsvektor von p0 zu player und richtungsvektor p0 zu p1
            if (from - p0).dot(p1 - p0) > 0.0 {
                res.remove(0);
            }
        }

        res.push(to);
        Some(res)
    }
}