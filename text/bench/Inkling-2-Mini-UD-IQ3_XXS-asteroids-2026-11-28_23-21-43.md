# Asteroids (1979) in Bevy — Module Design

## Modules

### `config`
Holds all tuning constants and size/speed tables so gameplay logic never hardcodes numbers.

```rust
pub fn asteroid_radius(size: AsteroidSize) -> f32;
pub fn asteroid_speed(size: AsteroidSize) -> f32;
pub fn bullet_speed() -> f32;
pub fn bullet_lifetime() -> f32;
pub fn player_thrust_accel() -> f32;
pub fn player_rotation_speed() -> f32;
pub fn initial_asteroid_count() -> usize;
pub fn max_lives() -> u32;
pub fn score_for(size: AsteroidSize) -> u32;
```

### `state`
Owns the global game state (score, lives, phase) as Bevy resources and provides the mutation API.

```rust
pub fn add_score(score: &mut Score, points: u32);
pub fn lose_life(lives: &mut Lives, state: &mut GameState) -> bool; // returns true if game over
pub fn reset_game(score: &mut Score, lives: &mut Lives, state: &mut GameState);
pub fn is_playing(state: &GameState) -> bool;
```

### `wrap`
Applies screen-edge wrapping to any entity with a `Transform`.

```rust
pub fn wrap_position(transform: &mut Transform, bounds: Vec2);
```

### `player`
Spawns and controls the player ship: rotation, thrust, and edge wrapping.

```rust
pub fn spawn_player(commands: &mut Commands) -> Entity;
pub fn player_input(keys: Res<ButtonInput<KeyCode>>, query: Query<&mut PlayerRotation, With<Player>>);
pub fn player_physics(time: Res<Time>, query: Query<(&mut Transform, &mut Velocity, &Player)>, bounds: Res<ScreenBounds>);
```

### `bullets`
Spawns bullets in the ship's facing direction, moves them, wraps them once, and expires them.

```rust
pub fn fire_bullet(commands: &mut Commands, transform: &Transform, velocity: &Velocity) -> Entity;
pub fn bullet_update(time: Res<Time>, query: Query<(&mut Transform, &mut BulletLifetime), With<Bullet>>, bounds: Res<ScreenBounds>);
pub fn cleanup_bullets(commands: &mut Commands, query: Query<(Entity, &BulletLifetime), With<Bullet>>);
```

### `asteroids`
Spawns large asteroids at screen edges, moves and wraps them, and splits a hit asteroid into two fragments of the next smaller size.

```rust
pub fn spawn_initial_asteroids(commands: &mut Commands, count: usize, bounds: Vec2);
pub fn spawn_asteroid(commands: &mut Commands, position: Vec2, size: AsteroidSize, bounds: Vec2) -> Entity;
pub fn asteroid_update(time: Res<Time>, query: Query<(&mut Transform, &Velocity), With<Asteroid>>, bounds: Res<ScreenBounds>);
pub fn split_asteroid(commands: &mut Commands, position: Vec2, size: AsteroidSize, bounds: Vec2);
```

### `collisions`
Detects bullet–asteroid and ship–asteroid collisions and applies the resulting effects (split, score, life loss).

```rust
pub fn bullet_asteroid_collisions(
    commands: &mut Commands,
    bullets: Query<(Entity, &Transform, &Bullet)>,
    asteroids: Query<(Entity, &Transform, &Asteroid)>,
    score: &mut Score,
    bounds: Res<ScreenBounds>,
);
pub fn ship_asteroid_collisions(
    commands: &mut Commands,
    ship: Query<(Entity, &Transform), With<Player>>,
    asteroids: Query<(Entity, &Transform, &Asteroid)>,
    lives: &mut Lives,
    state: &mut GameState,
);
```

### `ui`
Renders the HUD (score, lives) and the game-over screen.

```rust
pub fn render_hud(score: Res<Score>, lives: Res<Lives>, query: Query<&mut Text, With<HudText>>);
pub fn render_game_over(state: Res<GameState>, query: Query<&mut Visibility, With<GameOverScreen>>);
```

### `app`
Wires everything together: plugin registration, startup, and the update schedule.

```rust
pub fn build_app() -> App;
pub fn setup(commands: &mut Commands, bounds: Res<ScreenBounds>);
pub fn update(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    ... // grouped queries/resources for player, bullets, asteroids, collisions, ui
);
```

## Dependencies

```mermaid
graph TD
    app --> config
    app --> state
    app --> wrap
    app --> player
    app --> bullets
    app --> asteroids
    app --> collisions
    app --> ui

    player --> config
    player --> wrap

    bullets --> config
    bullets --> wrap

    asteroids --> config
    asteroids --> wrap

    collisions --> config
    collisions --> state
    collisions --> asteroids

    ui --> state
```

## Server timings
[58463] 1.17.632.885 I slot print_timing: id  0 | task 0 | prompt eval time =    4301.51 ms /   184 tokens (   23.38 ms per token,    42.78 tokens per second)
[58463] 1.17.632.888 I slot print_timing: id  0 | task 0 |        eval time =   68496.10 ms /  2090 tokens (   32.79 ms per token,    30.50 tokens per second)
