use bevy::prelude::*;
use crate::ingame::entity::enemy_waves::*;
use bevy::color::palettes::css::*;

#[derive(Component)]
pub struct WaveBar;

pub fn get_wave_bar() -> impl Bundle {
    (
        WaveBar,
        Node {
            width: percent(100.0),
            height: percent(100.0),
            justify_self: JustifySelf::Center,
            align_self: AlignSelf::End,
            grid_column: GridPlacement::start(2),
            grid_row: GridPlacement::start(1),   
            ..default()         
        },
        Visibility::default(),
        BackgroundColor(Color::srgba(0.2, 0.2, 0.2, 0.2)),
        Text::new("Wave: "),
        TextFont { font_size: FontSize::Rem(2.0), ..default()},
        TextColor(WHITE.into()),
    )
}

pub fn update_wave_bar(
    mut bar: Query<&mut Text, With<WaveBar>>,
    waves: Res<Enemies>,
) {
    for mut txt in  &mut bar {
        txt.0 = format!("Wave: {}", waves.wave_counter); 
    }
}