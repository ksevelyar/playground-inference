# Asteroids

Implement a playable Asteroids game in the provided Bevy/WASM starter.

## Gameplay
- Rotate and thrust the ship; wrap it around screen edges.
- Fire bullets in the ship's direction; bullets wrap once.
- Spawn large asteroids at screen edges. Hits split large and medium asteroids into two smaller fragments; bullets and the ship collide with asteroids.
- Start with three lives; display lives and score, and show game over when lives run out.
- Provide and display or document keyboard controls.

## Architecture
Keep `main.rs` thin; first-level modules must be facades with clean ownership.

## Features and tests
Write user scenarios in `doc/features/` before implementation. Disable unit tests; write only minimal vertical-slice feature tests in `tests/features/`, one per scenario. Run the same application logic as the game; put shared helpers in `tests/features/support.rs`.

## Research and verification
Use examples for the installed Bevy version to research APIs. Run the game in a browser and inspect it at 16:10 landscape and 3:4 portrait; fix visibility, readability, clipping, and distortion issues. Report controls and checks for each aspect ratio.
