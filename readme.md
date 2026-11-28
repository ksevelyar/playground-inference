# Playground Inference

## Text Generation
[llama.cpp](https://github.com/ggml-org/llama.cpp) server tuned for agentic flow on AMD Radeon RX 9060 XT 16GB

### Run Server
```
nix develop

rocm-server
```

### Connect pi or other agent using `http://127.0.0.1:8080/v1`

### Benchmark a Prompt

Inside the shell (start `rocm-server` first):

```
nix develop

MODEL=Inkling-2-Mini-UD-IQ3_XXS benchmark-prompt asteroids
```

Sends a deterministic chat request to the running server and writes
response text and server timings to `text/bench/<MODEL>-<PROMPT>-<TIMESTAMP>.md`.
Sampling lives in the request; `llama/models.ini` sections provide load-time flags only.

## Image Generation
```
nix develop

SD_MODEL=Krea2-Turbo generate "Top-down view pixel art retro Asteroids game spaceship sprite"
```
![krea2](graphics/output/krea2-turbo/2026-06-28_22-04-58-asteroids.png)

