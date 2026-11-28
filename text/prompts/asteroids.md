# Asteroids (1979) in Bevy: module design

## Scope
* player ship: rotate, thrust, wrap around screen edges
* bullets: fire in facing direction, wrap around once
* asteroids: large, medium, small; splitting into 2 fragments, spawn at edges
* collisions: bullet-asteroid, ship-asteroid
* 3 lives, score, game over screen

## Task
* list game modules, each with one responsibility
* for each module write public api: function signatures with argument and return types
* no implementation details, no function bodies
* draw a mermaid graph showing dependency direction between modules

## Output format
* one `##` section per module: name, responsibility in one sentence, public api list
* one `##` section `Dependencies` with a single mermaid `graph TD` block
