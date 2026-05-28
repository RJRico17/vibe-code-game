use bevy::prelude::*;
use rand::prelude::*;

const ROUND_TIMEOUT: f32 = 6.0;
const ROUND_RESTART_DELAY: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlInput {
    W,
    A,
    S,
    D,
    Up,
    Down,
    Left,
    Right,
}

impl ControlInput {
    fn key(self) -> KeyCode {
        match self {
            ControlInput::W => KeyCode::KeyW,
            ControlInput::A => KeyCode::KeyA,
            ControlInput::S => KeyCode::KeyS,
            ControlInput::D => KeyCode::KeyD,
            ControlInput::Up => KeyCode::ArrowUp,
            ControlInput::Down => KeyCode::ArrowDown,
            ControlInput::Left => KeyCode::ArrowLeft,
            ControlInput::Right => KeyCode::ArrowRight,
        }
    }

    fn display(self) -> &'static str {
        match self {
            ControlInput::W => "W",
            ControlInput::A => "A",
            ControlInput::S => "S",
            ControlInput::D => "D",
            ControlInput::Up => "↑",
            ControlInput::Down => "↓",
            ControlInput::Left => "←",
            ControlInput::Right => "→",
        }
    }

    fn left_pool() -> [ControlInput; 4] {
        [ControlInput::W, ControlInput::A, ControlInput::S, ControlInput::D]
    }

    fn right_pool() -> [ControlInput; 4] {
        [ControlInput::Up, ControlInput::Down, ControlInput::Left, ControlInput::Right]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

#[derive(Resource)]
struct RoundState {
    round: u32,
    left_target: Vec<ControlInput>,
    right_target: Vec<ControlInput>,
    left_progress: usize,
    right_progress: usize,
    started_at: f32,
    winner: Option<Side>,
    round_ended_at: Option<f32>,
    left_score: u32,
    right_score: u32,
}

impl Default for RoundState {
    fn default() -> Self {
        Self {
            round: 0,
            left_target: Vec::new(),
            right_target: Vec::new(),
            left_progress: 0,
            right_progress: 0,
            started_at: 0.0,
            winner: None,
            round_ended_at: None,
            left_score: 0,
            right_score: 0,
        }
    }
}

impl RoundState {
    fn reset_round<R: Rng + ?Sized>(&mut self, now: f32, rng: &mut R) {
        self.round += 1;
        self.left_target = random_sequence(ControlInput::left_pool(), 4, rng);
        self.right_target = random_sequence(ControlInput::right_pool(), 4, rng);
        self.left_progress = 0;
        self.right_progress = 0;
        self.started_at = now;
        self.winner = None;
        self.round_ended_at = None;
    }
}

#[derive(Component)]
struct LeftPanel;

#[derive(Component)]
struct RightPanel;

#[derive(Component)]
struct CenterStatusText;

#[derive(Component)]
struct LeftPromptText;

#[derive(Component)]
struct RightPromptText;

#[derive(Component)]
struct LeftProgressText;

#[derive(Component)]
struct RightProgressText;

#[derive(Component)]
struct ScoreText;

fn random_sequence<R: Rng + ?Sized>(pool: [ControlInput; 4], length: usize, rng: &mut R) -> Vec<ControlInput> {
    let mut sequence = Vec::with_capacity(length);
    for _ in 0..length {
        sequence.push(*pool.choose(rng).expect("pool should not be empty"));
    }
    sequence
}

fn setup(mut commands: Commands, mut round_state: ResMut<RoundState>) {
    let mut rng = rand::rng();
    round_state.reset_round(0.0, &mut rng);

    commands.spawn(Camera2d);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(24.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.09, 0.14)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Rapid Reactions"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::FlexStart,
                        column_gap: Val::Px(20.0),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|parent| {
                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(45.0),
                                height: Val::Percent(100.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::FlexStart,
                                padding: UiRect::all(Val::Px(20.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.86, 0.62, 0.20)),
                            BorderColor(Color::WHITE),
                            LeftPanel,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Left Fighter"),
                                TextFont {
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Controls: WASD"),
                                TextFont {
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Prompt: \n"),
                                TextFont {
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                LeftPromptText,
                            ));
                            parent.spawn((
                                Text::new("Progress: \n"),
                                TextFont {
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                LeftProgressText,
                            ));
                        });

                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(45.0),
                                height: Val::Percent(100.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::FlexStart,
                                padding: UiRect::all(Val::Px(20.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.20, 0.48, 0.86)),
                            BorderColor(Color::WHITE),
                            RightPanel,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Right Fighter"),
                                TextFont {
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Controls: Arrow Keys"),
                                TextFont {
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Prompt: \n"),
                                TextFont {
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                RightPromptText,
                            ));
                            parent.spawn((
                                Text::new("Progress: \n"),
                                TextFont {
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                RightProgressText,
                            ));
                        });
                });

            parent.spawn((
                Text::new("Round 1 | Left 0 - Right 0"),
                TextFont {
                    font_size: 26.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));

            parent.spawn((
                Text::new("Watch the prompt, then smash the matching input first!"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.9)),
                CenterStatusText,
            ));
        });
}

fn update_round(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut round_state: ResMut<RoundState>,
) {
    let now = time.elapsed_secs();

    if let Some(round_end_at) = round_state.round_ended_at {
        if now - round_end_at >= ROUND_RESTART_DELAY {
            let mut rng = rand::rng();
            round_state.reset_round(now, &mut rng);
        }
        return;
    }

    if now - round_state.started_at >= ROUND_TIMEOUT {
        let mut rng = rand::rng();
        round_state.reset_round(now, &mut rng);
        return;
    }

    if round_state.winner.is_some() {
        return;
    }

    let left_target = round_state.left_target.clone();
    let right_target = round_state.right_target.clone();

    for input in left_target.iter().copied() {
        if keyboard.just_pressed(input.key()) && round_state.left_progress < left_target.len() {
            if round_state.left_target[round_state.left_progress] == input {
                round_state.left_progress += 1;
            }
            break;
        }
    }

    for input in right_target.iter().copied() {
        if keyboard.just_pressed(input.key()) && round_state.right_progress < right_target.len() {
            if round_state.right_target[round_state.right_progress] == input {
                round_state.right_progress += 1;
            }
            break;
        }
    }

    if round_state.left_progress == round_state.left_target.len() && round_state.right_progress == round_state.right_target.len() {
        round_state.winner = None;
        round_state.round_ended_at = Some(now);
    } else if round_state.left_progress == round_state.left_target.len() {
        round_state.winner = Some(Side::Left);
        round_state.left_score += 1;
        round_state.round_ended_at = Some(now);
    } else if round_state.right_progress == round_state.right_target.len() {
        round_state.winner = Some(Side::Right);
        round_state.right_score += 1;
        round_state.round_ended_at = Some(now);
    }
}

fn update_ui(
    round_state: Res<RoundState>,
    mut text_queries: ParamSet<(
        Query<&mut Text, (With<LeftPromptText>, Without<RightPromptText>)>,
        Query<&mut Text, (With<RightPromptText>, Without<LeftPromptText>)>,
        Query<&mut Text, (With<LeftProgressText>, Without<RightProgressText>)>,
        Query<&mut Text, (With<RightProgressText>, Without<LeftProgressText>)>,
        Query<&mut Text, With<CenterStatusText>>,
        Query<&mut Text, With<ScoreText>>,
    )>,
) {
    let left_target = round_state.left_target.iter().map(|input| input.display()).collect::<Vec<_>>().join(" → ");
    let right_target = round_state.right_target.iter().map(|input| input.display()).collect::<Vec<_>>().join(" → ");

    let left_progress_display = round_state.left_target[..round_state.left_progress]
        .iter()
        .map(|input| input.display())
        .collect::<Vec<_>>()
        .join(" → ");
    let right_progress_display = round_state.right_target[..round_state.right_progress]
        .iter()
        .map(|input| input.display())
        .collect::<Vec<_>>()
        .join(" → ");

    {
        let mut left_prompt = text_queries.p0();
        let mut text = left_prompt.single_mut();
        text.0 = format!("Prompt:\n{}", left_target);
    }

    {
        let mut right_prompt = text_queries.p1();
        let mut text = right_prompt.single_mut();
        text.0 = format!("Prompt:\n{}", right_target);
    }

    {
        let mut left_progress = text_queries.p2();
        let mut text = left_progress.single_mut();
        text.0 = format!("Progress:\n{}", left_progress_display);
    }

    {
        let mut right_progress = text_queries.p3();
        let mut text = right_progress.single_mut();
        text.0 = format!("Progress:\n{}", right_progress_display);
    }

    {
        let mut score = text_queries.p5();
        let mut text = score.single_mut();
        text.0 = format!(
            "Round {} | Left {} - Right {}",
            round_state.round, round_state.left_score, round_state.right_score
        );
    }

    {
        let mut status = text_queries.p4();
        let mut text = status.single_mut();
        match round_state.winner {
            Some(Side::Left) => {
                text.0 = format!(
                    "Left Fighter wins the round! Left {} - Right {}",
                    round_state.left_score, round_state.right_score
                );
            }
            Some(Side::Right) => {
                text.0 = format!(
                    "Right Fighter wins the round! Left {} - Right {}",
                    round_state.left_score, round_state.right_score
                );
            }
            None => {
                text.0 = format!(
                    "Round {}: match the displayed input as fast as you can!",
                    round_state.round
                );
            }
        }
    }
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.04, 0.05, 0.08)))
        .insert_resource(RoundState::default())
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (update_round, update_ui))
        .run();
}
