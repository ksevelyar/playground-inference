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
Configure a provider and model in Shodan, then run:

```
nix develop
benchmark llama asteroids --model muse-glimmer-1.5
```

The runner starts and stops local llama, Radiance or Strata servers. Configure the Shodan addresses for llama and Radiance as `http://127.0.0.1:8080` and `http://127.0.0.1:8000`, respectively. Cloud providers such as `openrouter` use the existing Shodan configuration. The benchmark prints its workspace and log paths and retains them for inspection.

### Strata

Run `benchmark strata asteroids-plan --model muse-glimmer-1.5` in `nix develop`. This uses the local ISTA IQ3_S model at `text/models/muse-glimmer-1.5-30b/Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf`, the Nix-built `gfx1200` HIP engine, a 131,072-token context and q4_0 global KV cache. It serves on `127.0.0.1:18080` with CPU vision and the local DFlash-2 drafter (up to 8 draft tokens, with automatic suffix lookahead) and uses a separate, temporary Shodan configuration; it does not change your Shodan settings. The Strata model name is `muse-glimmer-1.5`.

Run `strata-server` from the repository to start the same server configuration without a benchmark. Both commands use a generated profile rather than `strata launch`, which downloads its own engine. A direct server run stores its generated tokenizer and profile in `log/strata`; a benchmark stores them and its Shodan state in the workspace's parent directory.

## Image Generation
```
nix develop

SD_MODEL=Krea2-Turbo generate "Top-down view pixel art retro Asteroids game spaceship sprite"
```
![krea2](graphics/output/krea2-turbo/2026-06-28_22-04-58-asteroids.png)

