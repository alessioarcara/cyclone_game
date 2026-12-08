use bevy::{app::AppExit, prelude::*};

use crate::GameState;

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), menu_setup)
            .add_systems(Update, menu_action.run_if(in_state(GameState::Menu)));
    }
}

#[derive(Component, Clone, Copy)]
enum MenuButton {
    Play,
    Quit,
}

fn menu_setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(20),
                ..default()
            },
            DespawnOnExit(GameState::Menu),
        ))
        .with_children(|parent| {
            for (action, text) in [(MenuButton::Play, "Play"), (MenuButton::Quit, "Quit")] {
                parent.spawn((
                    Button,
                    action,
                    Node {
                        width: px(250),
                        height: px(65),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(NORMAL_BUTTON),
                    children![(
                        Text::new(text),
                        TextFont {
                            font_size: FontSize::Px(40.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.9)),
                    )],
                ));
            }
        });
}

fn menu_action(
    mut interaction_query: Query<
        (&Interaction, &MenuButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut app_exit: MessageWriter<AppExit>,
    mut game_state: ResMut<NextState<GameState>>,
) {
    for (interaction, menu_button, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => match menu_button {
                MenuButton::Play => game_state.set(GameState::InGame),
                MenuButton::Quit => {
                    app_exit.write(AppExit::Success);
                }
            },
            Interaction::Hovered => *color = HOVERED_BUTTON.into(),
            Interaction::None => *color = NORMAL_BUTTON.into(),
        }
    }
}
