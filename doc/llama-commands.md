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
Wrote ./text/bench/Inkling-2-Mini-UD-IQ3_XXS-asteroids-2026-11-28_23-21-43.md
```

Each run writes a timestamped file with the response text and the server timings block (prompt eval tok/s, generation tok/s, total time).

To run the kept max-context variant, flip `load-on-startup` to it in `llama/models.ini` and restart `rocm-server`, then:

```
MODEL=Inkling-2-Mini-UD-IQ3_XXS-Moe-Cpu4-131k benchmark-prompt asteroids
```

## Env
`benchmark-prompt` uses the MODEL env: `MODEL=Inkling-2-Mini-UD-IQ3_XXS benchmark-prompt asteroids`.
The dev shell sets a default via `MODEL` in `flake.nix`, so override inside the shell, not before `nix develop`.

Model is auto-downloaded from Hugging Face on first run.

Only one `load-on-startup = true` section is allowed (see `--models-max 1` in `rocm-server`).

