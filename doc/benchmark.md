# Benchmark

## Requirements

* User can run `benchmark <provider> <benchmark-name>`.
* User can benchmark the Asteroids starter in `benchmark/tasks/asteroids/`.
* Each run uses a temporary copy of the starter and leaves the original unchanged.
* The benchmark uses Shodan with a blank system prompt and the benchmark prompt.
* User sees Shodan's benchmark results, including the final response and measurements.
* User can select `radiance`, `llama`, or a configured cloud provider.
* For `radiance` and `llama`, the runner starts the provider before the benchmark
  and shuts it down afterward, including when the run fails or is interrupted.
* User sees an error if the benchmark cannot be run.
* The legacy `benchmark-prompt` and Blender `benchmark` commands are removed.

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
* Radiance shuts down and the temporary workspace is removed.
