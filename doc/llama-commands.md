# llama commands

## `rocm-server`
Start llama.cpp server with ROCm GPU acceleration, the main command which allow to connect pi or other agent using `http://127.0.0.1:8080/v1`.

llama-ui for chats available in browser using `http://127.0.0.1:8080`

```
Server listening on http://0.0.0.0:8080
```

Radiance reads `radiance/models.yaml` and needs the configured local `.rad` containers.

Presets in `llama/models.ini`: `inkling2-vision` (65k + projector), `inkling2-code` (131k, text-only), `qwen4-vision` (65k + projector), `qwen4-code` (131k, text-only).

llama.cpp models are auto-downloaded from Hugging Face on first run; the Radiance presets use local files.
