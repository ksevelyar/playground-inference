# Benchmark

## Requirements

* User can run `benchmark <provider> <benchmark-name>` for a task directory in `benchmark/tasks/`.
* User can select a configured model with `--model <model>`; otherwise the provider's default is used.
* User can benchmark the Asteroids starter in `benchmark/tasks/asteroids/`.
* Each run uses a separate copy of the starter, leaves the original unchanged, and preserves the workspace for inspection.
* User sees the workspace and diagnostic log paths, including on failure or interruption.
* The benchmark uses Shodan with a blank system prompt and the benchmark prompt.
* User sees Shodan's benchmark results, including the final response and measurements.
* User can select `radiance`, `llama`, or a configured cloud provider.
* For `radiance` and `llama`, the runner starts the provider before the benchmark
  and shuts it down afterward, including when the run fails or is interrupted.
* User sees an error if the benchmark cannot be run.
* The legacy `benchmark-prompt` and Blender `benchmark` commands are removed.

## Commands

Run from the repository after configuring Shodan and entering `nix develop`:

```sh
benchmark llama asteroids-plan
benchmark llama asteroids --model muse-glimmer-1.5-code
benchmark radiance asteroids
```

Run comparisons sequentially and inspect each result before starting the next run. The runner prints Shodan's result as formatted fields to standard output and prints the workspace and log paths to standard error. Provider output and Shodan diagnostics go to the log, not the terminal; use `tail -f <log-path>` to observe them. The log is not a full provider interaction recording. The workspace and log are retained even on failure or interruption; remove their parent directory when no longer needed. Selecting a model does not enable MCP or vision tools.

## User scenarios

### 1. User benchmarks Asteroids with Radiance

* Radiance and a model are configured.
* User runs `benchmark radiance asteroids`.
* Radiance starts and Shodan receives the Asteroids prompt in a temporary
  copy of the starter, with a blank system prompt.
* User sees the final response and benchmark measurements.
* Radiance shuts down and the original starter remains unchanged.

### 2. User benchmarks Asteroids with llama

* llama and a model are configured.
* User runs `benchmark llama asteroids`.
* llama starts and Shodan receives the Asteroids prompt in a temporary copy
  of the starter.
* User sees the final response and benchmark measurements.
* llama shuts down.

### 3. User benchmarks Asteroids with a cloud provider

* OpenRouter and a model are configured, and the API key is available.
* User runs `benchmark openrouter asteroids`.
* Shodan sends the Asteroids prompt to OpenRouter from a temporary copy of
  the starter.
* User sees the final response and benchmark measurements.
* Neither Radiance nor llama starts.

### 4. User interrupts a benchmark

* An Asteroids benchmark is running with Radiance.
* User interrupts the command.
* Radiance shuts down and the workspace and log remain available for inspection.
