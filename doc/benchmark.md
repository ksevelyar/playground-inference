# Benchmark

## Requirements

* User can run `benchmark <provider> <benchmark-name> --model <model>` for a task directory in `benchmark/tasks/`.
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
benchmark llama asteroids-plan --model muse-glimmer-1.5
benchmark llama asteroids --model muse-glimmer-1.5
benchmark radiance asteroids --model inkling2-code
```

Run comparisons sequentially and inspect each result before starting the next run. The runner prints Shodan's result as formatted fields to standard output and prints the workspace and log paths to standard error. Each workspace is a Git repository with an initial starter commit, so `git diff` shows changes to tracked starter files.

## User scenarios

### 1. User benchmarks Asteroids with Radiance

* Radiance and a model are configured.
* User runs `benchmark radiance asteroids --model inkling2-code`.
* Radiance starts and Shodan receives the Asteroids prompt in a temporary
  copy of the starter, with a blank system prompt.
* User sees the final response and benchmark measurements.
* Radiance shuts down and the original starter remains unchanged.

### 2. User benchmarks Asteroids with llama

* llama and a model are configured.
* User runs `benchmark llama asteroids --model muse-glimmer-1.5`.
* llama starts and Shodan receives the Asteroids prompt in a temporary copy
  of the starter.
* User sees the final response and benchmark measurements.
* llama shuts down.

### 3. User benchmarks Asteroids with a cloud provider

* OpenRouter and a model are configured, and the API key is available.
* User runs `benchmark openrouter asteroids --model <model>`.
* Shodan sends the Asteroids prompt to OpenRouter from a temporary copy of
  the starter.
* User sees the final response and benchmark measurements.
* Neither Radiance nor llama starts.

### 4. User interrupts a benchmark

* An Asteroids benchmark is running with Radiance.
* User interrupts the command.
* Radiance shuts down and the workspace and log remain available for inspection.
