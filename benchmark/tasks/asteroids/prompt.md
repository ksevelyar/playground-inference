# Asteroids in Bevy/WASM
Implement a playable Asteroids game in the provided Bevy starter project. Build on the existing project and its provided WASM build setup.

## Game requirements
- The player ship rotates and thrusts, and wraps around screen edges.
- Bullets fire in the direction the ship is facing and wrap around once.
- Asteroids have large, medium and small sizes. When hit, a large or medium asteroid splits into two fragments of the next smaller size. Large asteroids spawn at screen edges.
- Bullets collide with asteroids, and the ship collides with asteroids.
- The player starts with three lives. Display the remaining lives and score, and show a game over screen when all lives are lost.
- Provide keyboard controls and display or document them so the game can be played.

## Architecture
main.rs should be thin wrapper, first level modules should be facades with clean ownership

## Deliverable
Leave the complete game source in the project workspace. Use the provided build instructions to build the game for WASM. Before reporting the job done, run the game in a browser and visually inspect it at both 16:10 landscape and 3:4 portrait viewport aspect ratios. Check that the game and its UI are visible, readable, and not clipped or distorted at both sizes, and fix any issues found. In your final report, describe the controls, the checks you ran at each aspect ratio, and any unmet requirements or obstacles. If visual inspection is not possible, say so explicitly rather than claiming it was completed.
