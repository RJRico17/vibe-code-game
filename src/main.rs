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
            ControlInput::W => "↑",
            ControlInput::A => "←",
            ControlInput::S => "↓",
            ControlInput::D => "→",
            ControlInput::Up => "↑",
            ControlInput::Down => "↓",
            ControlInput::Left => "←",
            ControlInput::Right => "→",
        }
    }

    fn direction_pool() -> [ControlInput; 4] {
        [ControlInput::Up, ControlInput::Left, ControlInput::Down, ControlInput::Right]
    }

    fn as_left_input(self) -> ControlInput {
        match self {
            ControlInput::Up => ControlInput::W,
            ControlInput::Left => ControlInput::A,
            ControlInput::Down => ControlInput::S,
            ControlInput::Right => ControlInput::D,
            other => other,
        }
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
    left_health: u32,
    right_health: u32,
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
            left_health: 100,
            right_health: 100,
        }
    }
}

impl RoundState {
    fn reset_round<R: Rng + ?Sized>(&mut self, now: f32, rng: &mut R) {
        self.round += 1;
        let shared_prompt = random_sequence(ControlInput::direction_pool(), 4, rng);
        self.left_target = shared_prompt.iter().copied().map(ControlInput::as_left_input).collect();
        self.right_target = shared_prompt;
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
struct LeftHealthText;

#[derive(Component)]
struct RightHealthText;

#[derive(Component)]
struct RightPromptText;

#[derive(Component)]
struct LeftProgressText;

#[derive(Component)]
struct RightProgressText;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct SharedPromptText;

fn random_sequence<R: Rng + ?Sized>(pool: [ControlInput; 4], length: usize, rng: &mut R) -> Vec<ControlInput> {
    let mut sequence = Vec::with_capacity(length);
    for _ in 0..length {
        sequence.push(*pool.choose(rng).expect("pool should not be empty"));
    }
    sequence
}

fn health_bar(health: u32) -> String {
    let total_cells = 10;
    let filled = (health.min(100) * total_cells) / 100;
    let empty = total_cells - filled;
    format!("[{}{}]", "█".repeat(filled as usize), "░".repeat(empty as usize))
}

fn setup(
    mut commands: Commands,
    mut round_state: ResMut<RoundState>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let mut rng = rand::rng();
    let font_bytes = std::fs::read("C:\\Windows\\Fonts\\seguisym.ttf").expect("Failed to load Segoe UI Symbol font");
    let font_handle = fonts
        .add(Font::try_from_bytes(font_bytes).expect("Failed to parse font bytes"));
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

            parent.spawn((
                Text::new("Prompt: " ),
                TextFont {
                    font: font_handle.clone(),
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.75, 0.20)),
                SharedPromptText,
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
                                    font: font_handle.clone(),
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Controls: WASD (arrow prompts)"),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Health: 100 "),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                LeftHealthText,
                            ));
                            parent.spawn((
                                Text::new("Prompt: \n"),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                LeftPromptText,
                            ));
                            parent.spawn((
                                Text::new("Progress: \n"),
                                TextFont {
                                    font: font_handle.clone(),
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
                                    font: font_handle.clone(),
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Controls: Arrow Keys"),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            parent.spawn((
                                Text::new("Health: 100 "),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                RightHealthText,
                            ));
                            parent.spawn((
                                Text::new("Prompt: \n"),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                RightPromptText,
                            ));
                            parent.spawn((
                                Text::new("Progress: \n"),
                                TextFont {
                                    font: font_handle.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                RightProgressText,
                            ));
                        });
                });

            parent.spawn((
                Text::new("Round 1 | Left 100 HP - Right 100 HP"),
                TextFont {
                    font: font_handle.clone(),
                    font_size: 26.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));

            parent.spawn((
                Text::new("Watch the prompt, then smash the matching input first!"),
                TextFont {
                    font: font_handle.clone(),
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
        if round_state.left_health == 0 || round_state.right_health == 0 {
            return;
        }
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

    let left_target = round_state.left_target.clone();
    let right_target = round_state.right_target.clone();

    let mut left_progress = round_state.left_progress;
    while left_progress < left_target.len() {
        let expected = left_target[left_progress].key();
        if keyboard.just_pressed(expected) {
            left_progress += 1;
        } else {
            break;
        }
    }
    round_state.left_progress = left_progress;

    let mut right_progress = round_state.right_progress;
    while right_progress < right_target.len() {
        let expected = right_target[right_progress].key();
        if keyboard.just_pressed(expected) {
            right_progress += 1;
        } else {
            break;
        }
    }
    round_state.right_progress = right_progress;

    if round_state.left_progress == round_state.left_target.len() && round_state.right_progress == round_state.right_target.len() {
        round_state.winner = None;
        round_state.round_ended_at = Some(now);
    } else if round_state.left_progress == round_state.left_target.len() {
        round_state.winner = Some(Side::Left);
        round_state.right_health = round_state.right_health.saturating_sub(20);
        round_state.round_ended_at = Some(now);
    } else if round_state.right_progress == round_state.right_target.len() {
        round_state.winner = Some(Side::Right);
        round_state.left_health = round_state.left_health.saturating_sub(20);
        round_state.round_ended_at = Some(now);
    }
}

fn update_ui(
    round_state: Res<RoundState>,
    mut text_query: Query<(
        &mut Text,
        Option<&LeftPromptText>,
        Option<&RightPromptText>,
        Option<&LeftProgressText>,
        Option<&LeftHealthText>,
        Option<&RightProgressText>,
        Option<&RightHealthText>,
        Option<&SharedPromptText>,
        Option<&CenterStatusText>,
        Option<&ScoreText>,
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

    for (
        mut text,
        left_prompt,
        right_prompt,
        left_progress,
        left_health,
        right_progress,
        right_health,
        shared_prompt,
        center_status,
        score_text,
    ) in text_query.iter_mut()
    {
        if left_prompt.is_some() {
            text.0 = format!("Prompt:\n{}", left_target);
        } else if right_prompt.is_some() {
            text.0 = format!("Prompt:\n{}", right_target);
        } else if left_progress.is_some() {
            text.0 = format!("Progress:\n{}", left_progress_display);
        } else if right_progress.is_some() {
            text.0 = format!("Progress:\n{}", right_progress_display);
        } else if left_health.is_some() {
            text.0 = format!(
                "Health: {} {}",
                round_state.left_health,
                health_bar(round_state.left_health)
            );
        } else if right_health.is_some() {
            text.0 = format!(
                "Health: {} {}",
                round_state.right_health,
                health_bar(round_state.right_health)
            );
        } else if shared_prompt.is_some() {
            text.0 = format!("Prompt: {}", right_target);
        } else if score_text.is_some() {
            text.0 = format!(
                "Round {} | Left {} HP - Right {} HP",
                round_state.round, round_state.left_health, round_state.right_health
            );
        } else if center_status.is_some() {
            text.0 = match round_state.winner {
                Some(Side::Left) if round_state.right_health == 0 => format!(
                    "Left knocks out Right! Left wins with {} HP remaining.",
                    round_state.left_health
                ),
                Some(Side::Right) if round_state.left_health == 0 => format!(
                    "Right knocks out Left! Right wins with {} HP remaining.",
                    round_state.right_health
                ),
                Some(Side::Left) => format!(
                    "Left hits Right for 20 damage! Right is at {} HP.",
                    round_state.right_health
                ),
                Some(Side::Right) => format!(
                    "Right hits Left for 20 damage! Left is at {} HP.",
                    round_state.left_health
                ),
                None => format!(
                    "Round {}: match the displayed input as fast as you can!",
                    round_state.round
                ),
            };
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
