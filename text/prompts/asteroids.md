# Asteroids (1979) in Bevy: module design

Design the module structure for the game described below.

## Game scope
* player ship rotates and thrusts, wraps around screen edges
* bullets fire in the ship facing direction and wrap around once
* asteroids come in large, medium and small sizes; a hit asteroid splits into 2 fragments of the next smaller size, large asteroids spawn at screen edges
* collisions: bullet with asteroid, ship with asteroid
* 3 lives, score, game over screen

## Deliverable
* for each module: name, one-sentence responsibility, public api as function signatures with argument and return types
* then a section `Dependencies` with a mermaid `graph TD` block showing dependency direction between modules
