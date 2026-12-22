# Playground Inference

## Text Generation
[llama.cpp](https://github.com/ggml-org/llama.cpp) server tuned for agentic flow on AMD Radeon RX 9060 XT 16GB

### Run Server
```
nix develop

rocm-server
```

Connect pi or another agent at `http://127.0.0.1:8080/v1`.

For Radiance, put `.rad` models at the paths in `radiance/models.yaml`, then run:

```
radiance-server
```

Radiance listens on `http://127.0.0.1:8000/v1`.

### Benchmark a Prompt

Inside the shell, start the corresponding server first:

```
nix develop

MODEL=qwen4-code benchmark-prompt asteroids llama
MODEL=qwen4-code benchmark-prompt asteroids radiance
```

The server argument defaults to `llama`. The command sends the same chat request to either server and writes response text, server timings and token usage to `text/bench/<SERVER>-<MODEL>-<PROMPT>-<TIMESTAMP>.md`. The servers handle prompt caching independently; compare cache hits when interpreting prefill speed.

## Image Generation
```
nix develop

SD_MODEL=Krea2-Turbo generate "Top-down view pixel art retro Asteroids game spaceship sprite"
```
![krea2](graphics/output/krea2-turbo/2026-06-28_22-04-58-asteroids.png)

