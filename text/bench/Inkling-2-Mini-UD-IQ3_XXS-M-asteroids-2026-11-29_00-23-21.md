# Asteroids (1979) in Bevy — Module Design

## Modules

### `game_state`
Owns the global game phase and shared resources.
- `fn init_game_state() -> GameState`
- `fn set_game_state(state: GameState, next: GameState) -> GameState`
- `fn is_playing(state: &GameState) -> bool`

### `player`
Spawns and moves the player ship (rotation, thrust, edge wrapping).
- `fn spawn_player(commands: &mut Commands) -> Entity`
- `fn update_player(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut query: Query<(&mut Transform, &mut Velocity, &mut AngularVelocity), With<Player>>)`
- `fn wrap_position(position: Vec2, screen_size: Vec2) -> Vec2`

### `bullets`
Fires bullets in the ship's facing direction and moves them, wrapping once.
- `fn fire_bullet(commands: &mut Commands, transform: &Transform) -> Entity`
- `fn update_bullets(time: Res<Time>, mut query: Query<(&mut Transform, &mut Bullet), With<Bullet>>)`
- `fn bullet_lifetime_expired(bullet: &Bullet) -> bool`

### `asteroids`
Spawns large asteroids at screen edges, moves them, and splits them on hit.
- `fn spawn_asteroid(commands: &mut Commands, size: AsteroidSize, position: Vec2) -> Entity`
- `fn spawn_initial_asteroids(commands: &mut Commands, count: usize, screen_size: Vec2)`
- `fn update_asteroids(time: Res<Time>, mut query: Query<(&mut Transform, &mut Velocity), With<Asteroid>>)`
- `fn split_asteroid(commands: &mut Commands, position: Vec2, size: AsteroidSize)`

### `collisions`
Detects bullet–asteroid and ship–asteroid collisions and applies their effects.
- `fn detect_bullet_asteroid_collisions(bullets: Query<(Entity, &Transform), With<Bullet>>, asteroids: Query<(Entity, &Transform, &Asteroid)>, mut commands: Commands, mut score: ResMut<Score>)`
- `fn detect_ship_asteroid_collisions(ship: Query<(Entity, &Transform), With<Player>>, asteroids: Query<(Entity, &Transform), With<Asteroid>>, mut lives: ResMut<Lives>, mut state: ResMut<GameState>)`

### `score`
Tracks score and remaining lives.
- `fn add_score(score: &mut Score, points: u32)`
- `fn lose_life(lives: &mut Lives) -> bool`
- `fn score_for_size(size: AsteroidSize) -> u32`

### `game_over`
Renders the game-over screen and handles restart.
- `fn show_game_over(commands: &mut Commands, score: &Score)`
- `fn restart_game(commands: &mut Commands, state: &mut GameState)`

## Dependencies

```mermaid
graph TD
    game_state
    player --> game_state
    bullets --> game_state
    asteroids --> game_state
    score --> game_state
    collisions --> player
    collisions --> bullets
    collisions --> asteroids
    collisions --> score
    collisions --> game_state
    game_over --> game_state
    game_over --> score
```

## Server timings
[50117] 1.05.072.377 I slot print_timing: id  0 | task 0 | n_gen =    100, tg =  15.60 t/s, tg_3s =  15.76 t/s
[50117] 1.08.121.520 I slot print_timing: id  0 | task 0 | n_gen =    148, tg =  15.65 t/s, tg_3s =  15.74 t/s
[50117] 1.11.126.470 I slot print_timing: id  0 | task 0 | n_gen =    195, tg =  15.65 t/s, tg_3s =  15.64 t/s
[50117] 1.14.157.577 I slot print_timing: id  0 | task 0 | n_gen =    242, tg =  15.62 t/s, tg_3s =  15.51 t/s
[50117] 1.17.188.200 I slot print_timing: id  0 | task 0 | n_gen =    288, tg =  15.55 t/s, tg_3s =  15.18 t/s
[50117] 1.20.249.539 I slot print_timing: id  0 | task 0 | n_gen =    336, tg =  15.57 t/s, tg_3s =  15.68 t/s
[50117] 1.23.283.688 I slot print_timing: id  0 | task 0 | n_gen =    383, tg =  15.56 t/s, tg_3s =  15.49 t/s
[50117] 1.26.338.932 I slot print_timing: id  0 | task 0 | n_gen =    431, tg =  15.57 t/s, tg_3s =  15.71 t/s
[50117] 1.29.398.963 I slot print_timing: id  0 | task 0 | n_gen =    479, tg =  15.58 t/s, tg_3s =  15.69 t/s
[50117] 1.32.456.763 I slot print_timing: id  0 | task 0 | n_gen =    527, tg =  15.59 t/s, tg_3s =  15.70 t/s
[50117] 1.35.506.775 I slot print_timing: id  0 | task 0 | n_gen =    574, tg =  15.58 t/s, tg_3s =  15.41 t/s
[50117] 1.38.531.354 I slot print_timing: id  0 | task 0 | n_gen =    621, tg =  15.58 t/s, tg_3s =  15.54 t/s
[50117] 1.41.545.719 I slot print_timing: id  0 | task 0 | n_gen =    668, tg =  15.58 t/s, tg_3s =  15.59 t/s
[50117] 1.44.551.520 I slot print_timing: id  0 | task 0 | n_gen =    714, tg =  15.56 t/s, tg_3s =  15.30 t/s
[50117] 1.47.584.767 I slot print_timing: id  0 | task 0 | n_gen =    761, tg =  15.56 t/s, tg_3s =  15.49 t/s
[50117] 1.50.628.024 I slot print_timing: id  0 | task 0 | n_gen =    808, tg =  15.55 t/s, tg_3s =  15.44 t/s
[50117] 1.53.644.094 I slot print_timing: id  0 | task 0 | n_gen =    854, tg =  15.53 t/s, tg_3s =  15.25 t/s
[50117] 1.56.691.084 I slot print_timing: id  0 | task 0 | n_gen =    901, tg =  15.53 t/s, tg_3s =  15.43 t/s
[50117] 1.59.733.361 I slot print_timing: id  0 | task 0 | n_gen =    948, tg =  15.52 t/s, tg_3s =  15.45 t/s
[50117] 2.02.774.532 I slot print_timing: id  0 | task 0 | n_gen =    995, tg =  15.52 t/s, tg_3s =  15.45 t/s
[50117] 2.05.774.549 I slot print_timing: id  0 | task 0 | n_gen =   1041, tg =  15.51 t/s, tg_3s =  15.33 t/s
[50117] 2.08.818.364 I slot print_timing: id  0 | task 0 | n_gen =   1088, tg =  15.51 t/s, tg_3s =  15.44 t/s
[50117] 2.11.878.243 I slot print_timing: id  0 | task 0 | n_gen =   1135, tg =  15.50 t/s, tg_3s =  15.36 t/s
[50117] 2.14.896.215 I slot print_timing: id  0 | task 0 | n_gen =   1181, tg =  15.49 t/s, tg_3s =  15.24 t/s
[50117] 2.17.941.988 I slot print_timing: id  0 | task 0 | n_gen =   1228, tg =  15.49 t/s, tg_3s =  15.43 t/s
[50117] 2.20.953.225 I slot print_timing: id  0 | task 0 | n_gen =   1274, tg =  15.48 t/s, tg_3s =  15.28 t/s
[50117] 2.24.006.803 I slot print_timing: id  0 | task 0 | n_gen =   1321, tg =  15.48 t/s, tg_3s =  15.39 t/s
[50117] 2.27.039.324 I slot print_timing: id  0 | task 0 | n_gen =   1367, tg =  15.47 t/s, tg_3s =  15.17 t/s
[50117] 2.30.087.386 I slot print_timing: id  0 | task 0 | n_gen =   1414, tg =  15.47 t/s, tg_3s =  15.42 t/s
[50117] 2.33.144.963 I slot print_timing: id  0 | task 0 | n_gen =   1461, tg =  15.46 t/s, tg_3s =  15.37 t/s
[50117] 2.36.192.262 I slot print_timing: id  0 | task 0 | n_gen =   1507, tg =  15.45 t/s, tg_3s =  15.10 t/s
[50117] 2.39.195.417 I slot print_timing: id  0 | task 0 | n_gen =   1553, tg =  15.45 t/s, tg_3s =  15.32 t/s
[50117] 2.42.256.158 I slot print_timing: id  0 | task 0 | n_gen =   1600, tg =  15.45 t/s, tg_3s =  15.36 t/s
[50117] 2.45.313.402 I slot print_timing: id  0 | task 0 | n_gen =   1646, tg =  15.43 t/s, tg_3s =  15.05 t/s
[50117] 2.47.265.733 I slot print_timing: id  0 | task 0 | prompt eval time =    4964.25 ms /   184 tokens (   26.98 ms per token,    37.06 tokens per second)
[50117] 2.47.265.735 I slot print_timing: id  0 | task 0 |        eval time =  108537.96 ms /  1676 tokens (   64.80 ms per token,    15.43 tokens per second)
[50117] 2.47.265.736 I slot print_timing: id  0 | task 0 |       total time =  113502.21 ms /  1860 tokens
