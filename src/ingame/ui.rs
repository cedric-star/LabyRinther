use bevy::prelude::*;
use crate::components::*;
use crate::ingame::entity::enemy_waves_ui::*;
use crate::util::ui::constants::*;
use crate::ingame::player::structs::*;
use crate::settings::settings::*;
use crate::ingame::status_bars::*;
use crate::ingame::recipes::structs::*;
use crate::ingame::recipes::ui::*;
use crate::ingame::structs::*;
use crate::ingame::inventory::ui::*;
use crate::ingame::inventory::structs::*;



pub fn spawn_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    s: Res<GameSettings>,
    player: Query<&Player>,
    craftable_items: Res<CraftableItems>,
) {
    let col = Color::srgba(1.0,1.0,1.0,0.1);
    let scale = s.ui.ui_scale;
    let Ok(player) = player.single() else {
        println!("no player found");
        return; // kein oder mehrere Spieler
    };
    commands.spawn(get_info_tooltip(CursorItemInfoText));
    commands.spawn(get_info_tooltip(CursorCraftInfoText));
    commands.spawn((
        GameEntity,
        IngameUi,
        Node {
            display: Display::Grid,
            width: percent(100),
            height: percent(100),
            grid_template_columns: vec![
                GridTrack::percent(20.0),
                GridTrack::percent(60.0),
                GridTrack::percent(20.0),
            ],
            grid_template_rows: vec![
                GridTrack::percent(20.0),
                GridTrack::flex(1.0),
                GridTrack::percent(20.0),
            ],
            ..default()
        },
        Visibility::default(),
        children![
            get_bars(&s, &player),
            get_inventory(&asset_server, &s),
            get_craftable_item_field(&s, &player, &craftable_items),
            get_cursor(),
            get_wave_bar(),
            (
                HotBar,
                Node {
                    width: percent(30.0 * scale * 0.3),
                    height: percent(30.0 * scale * 0.3),
                    justify_self: JustifySelf::Center,
                    align_self: AlignSelf::End,
                    grid_column: GridPlacement::start(2),
                    grid_row: GridPlacement::start(3),
                    ..default()
                },
                Visibility::default(),
                ImageNode::new(asset_server.load("ingame_ui/hotbar.png")),
                children![
                    (
                        Visibility::default(),
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100.0),
                            height: percent(100.0),
                            ..default()
                        },
                        Children::spawn(SpawnIter((0..=9).map(move |i| (
                            Node {
                                position_type: PositionType::Absolute,
                                width: percent(10.0),
                                height: percent(100.0),
                                left: percent(i as f32 * 10.0),
                                padding: UiRect::all(px(1.0 * scale)),
                                ..default()
                            },
                            Visibility::default(),
                            children![(
                                HotBarItem(i),
                                Node {
                                    width: percent(100.0),
                                    height: percent(100.0),
                                    ..default()
                                },
                                ImageNode::default(),
                                Visibility::Hidden,
                                children![(
                                    HotBarItemNum(i),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: percent(50.0),
                                        top: percent(35.0),
                                        width: percent(65.0),
                                        height: percent(65.0),
                                        padding: UiRect::all(px(1.0 * scale)),
                                        ..default()
                                    },
                                    Visibility::Hidden,
                                    Text::new(""),
                                    TextFont { font_size: FontSize::Px(14.0), ..default()},
                                    TextColor(TXT_COL),
                                )]
                            )]
                        ))))
                    ),
                (
                    HotBarSelector,
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(0.0),
                        top: percent(0.0),
                        width: percent(10.0),
                        height: percent(100.0),
                        ..default()
                    },
                    ImageNode::new(asset_server.load("ingame_ui/selected_slot.png")),
                )],
            ),
        ]
    ));
}

//spawnt kästchen global, für tooltip am cursor
pub fn get_info_tooltip(comp: impl Component) -> impl Bundle {
    (
        Pickable::IGNORE,
        comp,
        IngameUi,
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::all(px(4.0)),
            min_width: px(100.0),    // nie schmaler als das
            max_width: px(400.0),   // nie breiter, dann wird umgebrochen
            ..default()
        },
        BackgroundColor(BG_COL),
        Text::new(""),
        TextFont { font_size: FontSize::Px(14.0), ..default() },
        TextColor(TXT_COL),
        GlobalZIndex(101),            // über dem Cursor-Item
        Visibility::Hidden,
    )
}

pub fn update_selected_hotbar_slot_ui(
    inventory: Single<&Inventory, With<Player>>,
    mut hot_bar_slot: Query<&mut Node, With<HotBarSelector>>,
) {
    for mut node in &mut hot_bar_slot {
        node.left = percent(inventory.selected as f32 * 10.0);
    }
}

pub fn cleanup_ui(
    mut commands: Commands,
    ui: Query<Entity, (With<IngameUi>, Without<ChildOf>)>,
) {
    println!("cleanup ingame ui...");
    for entity in &ui {
        commands.entity(entity).despawn();
    }
}
