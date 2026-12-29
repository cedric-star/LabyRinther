use bevy::prelude::*;
use bevy::sprite::*;
use avian2d::prelude::*;
use crate::components::*;
use crate::resources::*;
use crate::constants::*;
use crate::world::region::*;
use crate::settings::settings::*;
use crate::ingame::player::structs::*;
use crate::ingame::structs::*;
use crate::net::RemotePlayer; 

pub fn load_map(
    mut commands: Commands,
    players: Query<&Transform, Or<(With<Player>, With<RemotePlayer>)>>,
    mut pool: ResMut<ChunkPool>,
    asset_server: Res<AssetServer>,
    seed: Res<WorldSeed>,
    mut regions: ResMut<RegionPool>,
    region_query: Query<&Region>,
    s: Res<GameSettings>,
) {
    for player in &players {
        let player_chunk_x = (player.translation.x / CHUNK_WORLD_SIZE as f32).floor() as i32;
        let player_chunk_y = (player.translation.y / CHUNK_WORLD_SIZE as f32).floor() as i32;

        let player_chunks: Vec<IVec2> = players
            .iter()
            .map(|t| IVec2::new(
                (t.translation.x / CHUNK_WORLD_SIZE as f32).floor() as i32,
                (t.translation.y / CHUNK_WORLD_SIZE as f32).floor() as i32,
            ))
            .collect();

        let out_of_scope: Vec<IVec2> = pool
            .chunks
            .keys()
            .copied()
            .filter(|c| {
                !player_chunks.iter().any(|p| {
                    (c.x - p.x).abs() <= s.ui.chunks_loading && (c.y - p.y).abs() <= s.ui.chunks_loading
                })
            })
            .collect();

        for c in out_of_scope {
            if let Some(entity) = pool.chunks.remove(&c) {
                commands.entity(entity).despawn();
            }
        }
        for c_view_x in -s.ui.chunks_loading..=s.ui.chunks_loading {
            for c_view_y in -s.ui.chunks_loading..=s.ui.chunks_loading {
                let chunk_cords = IVec2::new(player_chunk_x + c_view_x, player_chunk_y + c_view_y);

                if pool.chunks.contains_key(&chunk_cords) {
                    continue;
                }

                // Region, zu der dieser Chunk gehört
                let region_key = chunk_cords.chunk_to_region();

                let region_entity = regions.regions.get(&region_key).copied();
                let Some(region_entity) = region_entity else {
                    let e = commands
                        .spawn((GameEntity, generate_region(seed.seed, region_key)))
                        .id();
                    regions.regions.insert(region_key, e);
                    continue; // Region ist erst im nächsten Frame abfragbar
                };
                let Ok(region) = region_query.get(region_entity) else {
                    continue;
                };

                let tiles = gen_tiles(seed.seed, region, chunk_cords);
                let chunk_world_pos = chunk_cords.chunk_to_world().as_vec2();


                //collider aus tile walls für chunk bauen
                let collider = build_chunk_collider(&tiles);

                let mut chunk_cmd = commands
                    .spawn((
                        GameEntity,
                        Chunk { tiles, cords: chunk_cords },
                        Transform::from_xyz(chunk_world_pos.x, chunk_world_pos.y, ZLayer::Wall.z()),
                        Visibility::default(),
                        RigidBody::Static,
                    ));
                if let Some(c) = collider {
                    chunk_cmd.insert(c);
                    chunk_cmd.insert(CollisionLayers::new(Layer::Wall, [Layer::Player, Layer::Enemy]));
                }
                let chunk_entity = chunk_cmd.id();

                commands.entity(chunk_entity).with_children(|parent| {
                    for (local_x, row) in tiles.iter().enumerate() {
                        for (local_y, tile) in row.iter().enumerate() {
                            let z = tile.get_z_layer().z();
                            parent.spawn((
                                GameEntity,
                                Sprite {
                                    image: asset_server.load(tile.asset(region.biom_id)),
                                    custom_size: Some(IVec2::new(TILE_SIZE, TILE_SIZE).as_vec2()),
                                    ..default()
                                },
                                Transform::from_xyz(
                                    local_x as f32 * TILE_SIZE as f32,
                                    local_y as f32 * TILE_SIZE as f32,
                                    z,
                                ),
                                Anchor::BOTTOM_LEFT,
                            ));
                        }
                    }
                });

                pool.chunks.insert(chunk_cords, chunk_entity);
            }
        }
    }
}
fn gen_tiles(seed: u64, region: &Region, chunk_cords: IVec2) -> [[Tile; U_CHUNK_SIZE]; U_CHUNK_SIZE] {
    let mut tiles: [[Tile; U_CHUNK_SIZE]; U_CHUNK_SIZE] = [[Tile::Wall; U_CHUNK_SIZE]; U_CHUNK_SIZE];

    for local_x in 0..U_CHUNK_SIZE {
        for local_y in 0..U_CHUNK_SIZE {

            let world_x = chunk_cords.x * CHUNK_SIZE as i32 + local_x as i32;
            let world_y = chunk_cords.y * CHUNK_SIZE as i32 + local_y as i32;

            tiles[local_x][local_y] = set_region_tiles(world_x, world_y, &region);
        }
    }

    tiles
}

fn is_even(num: u64) -> bool {
    num as usize % 2 == 0
}


fn build_chunk_collider(tiles: &[[Tile; U_CHUNK_SIZE]; U_CHUNK_SIZE]) -> Option<Collider> {
    let mut parts: Vec<(Vec2, f32, Collider)> = Vec::new();

    for x in 0..U_CHUNK_SIZE {
        let mut y = 0;
        while y < U_CHUNK_SIZE {
            if tiles[x][y] == Tile::Wall {
                let start = y;
                while y < U_CHUNK_SIZE && tiles[x][y] == Tile::Wall {
                    y += 1;
                }
                let len = (y - start) as f32;

                // lokal zum Chunk-Entity, Mittelpunkt des Rechtecks
                let center = Vec2::new(
                    (x as f32 + 0.5) * TILE_SIZE as f32,
                    (start as f32 + len / 2.0) * TILE_SIZE as f32,
                );
                parts.push((center, 0.0, Collider::rectangle(TILE_SIZE as f32, len * TILE_SIZE as f32)));
            } else {
                y += 1;
            }
        }
    }

    if parts.is_empty() { None } else { Some(Collider::compound(parts)) }
}