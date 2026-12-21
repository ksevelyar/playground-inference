# llama commands

## `rocm-server`
Start llama.cpp server with ROCm GPU acceleration, the main command which allow to connect pi or other agent using `http://127.0.0.1:8080/v1`.

llama-ui for chats available in browser using `http://127.0.0.1:8080`

```
Server listening on http://0.0.0.0:8080
```

## `benchmark-prompt`
Run a prompt file from `./text/prompts/` against the running `rocm-server` and save the result to `./text/bench/`.

Sends a deterministic chat request (temperature 0.1, seed 42, cache_prompt, reasoning effort low) to `http://127.0.0.1:8080/v1/chat/completions`.
Start `rocm-server` first. Model section from `llama/models.ini` provides load-time flags only, sampling lives in the request.

```
benchmark-prompt asteroids
```
```
Wrote ./text/bench/inkling2-code-asteroids-<TIMESTAMP>.md
```

Each run writes a timestamped file with the response text and the server timings block (prompt eval tok/s, generation tok/s, total time).

To run the 131k code variant, set `MODEL` and send a request (router loads on demand):

```
MODEL=inkling2-code benchmark-prompt asteroids
```

Presets in `llama/models.ini`: `inkling2-vision` (65k + projector), `inkling2-code` (131k, text-only), `qwen4-vision` (65k + projector), `qwen4-code` (131k, text-only).

## Env
`benchmark-prompt` uses the MODEL env: `MODEL=inkling2-code benchmark-prompt asteroids`.
The dev shell sets a default via `MODEL` in `flake.nix`, so override inside the shell, not before `nix develop`.

Model is auto-downloaded from Hugging Face on first run.

