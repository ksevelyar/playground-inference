# Playground Inference

## Text Generation
### Run Server
```
rocm-server
```
```
radiance-server
```

### Run a Benchmark
Configure a provider and its default model in Shodan, then run:

```
nix develop
benchmark llama asteroids
```

The runner starts and stops local llama or Radiance servers. Configure their Shodan addresses as `http://127.0.0.1:8080` for llama and `http://127.0.0.1:8000` for Radiance. Cloud providers such as `openrouter` use the existing Shodan configuration. The benchmark runs in a temporary workspace and prints Shodan's result as JSON. Generated files are removed with the workspace.

## Image Generation
```
nix develop

SD_MODEL=Krea2-Turbo generate "Top-down view pixel art retro Asteroids game spaceship sprite"
```
![krea2](graphics/output/krea2-turbo/2026-06-28_22-04-58-asteroids.png)

