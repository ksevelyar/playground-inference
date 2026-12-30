# Benchmark

## Requirements

* User can run `benchmark <provider> <benchmark-name> --model <model>` for a task directory in `benchmark/tasks/`.
* User can benchmark the Asteroids starter in `benchmark/tasks/asteroids/`.
* Each run uses a separate copy of the starter, leaves the original unchanged, and preserves the workspace for inspection.
* Runs are stored under `~/agent-benchmarks` by default, or under the directory specified by `BENCHMARK_ROOT`. The directory is created if needed. Each workspace is named `<provider>-<model>-<yy-mm-dd_hh-mm-ss>/workspace` using local time; characters other than ASCII letters, digits, `.`, `_`, and `-` in provider and model names are replaced with `-`. An existing run directory is never overwritten.
* Report durations in whole seconds, truncating fractions; show minutes and remaining seconds for durations over 60 seconds.
* User sees the workspace and diagnostic log paths, including on failure or interruption.
* The benchmark uses Shodan with a blank system prompt and the benchmark prompt.
* User sees Shodan's benchmark results and measurements, with the final response as the last field.
* User sees sampled peak host RAM usage and peak VRAM usage on the AMD GPU with the most VRAM, including on failure or interruption.
* User can select `radiance`, `llama`, `strata`, or a configured cloud provider.
* For `radiance`, `llama`, and `strata`, the runner starts the provider before the benchmark
  and shuts it down afterward, including when the run fails or is interrupted.
* User sees an error if the benchmark cannot be run.
* The legacy `benchmark-prompt` and Blender `benchmark` commands are removed.

## Commands

Run from the repository after configuring Shodan and entering `nix develop`:

```sh
benchmark strata asteroids-plan --model muse-glimmer-1.5
benchmark strata asteroids --model muse-glimmer-1.5
benchmark radiance asteroids --model inkling2-code
```

Llama and Strata use isolated Shodan configurations with high thinking effort. Configure the Shodan address for Radiance as `http://127.0.0.1:8000`. Cloud providers use the existing Shodan configuration.

Strata uses the local ISTA IQ3_S model at `text/models/muse-glimmer-1.5-30b/Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf`, the Nix-built `gfx1200` HIP engine, a 200,000-token context and q4_0 global KV cache. It serves on `127.0.0.1:18080` with CPU vision and the local DFlash-2 drafter (up to 8 draft tokens, with automatic suffix lookahead). The benchmark uses Shodan's Strata provider and a separate configuration in the run directory, leaving existing Shodan settings unchanged. The model name is `muse-glimmer-1.5`.

Run `strata-server` from the repository to start the same server configuration independently. Both commands use a generated profile rather than `strata launch`, which downloads its own engine. A direct server run stores its generated tokenizer and profile in `log/strata`; a benchmark stores them in the run directory.

Run comparisons sequentially and inspect each result before starting the next run. Set `BENCHMARK_ROOT` to change the directory containing retained runs, for example `export BENCHMARK_ROOT="$HOME/benchmarks"`. The runner prints Shodan's result as formatted fields to standard output and prints the workspace and log paths to standard error. Each workspace is a Git repository with an initial starter commit, so `git diff` shows changes to tracked starter files.

Memory usage is sampled once per second from before provider startup until shutdown. RAM usage is `MemTotal - MemAvailable`; VRAM usage is device-wide and includes other processes. The GPU is identified by PCI address and chosen by largest AMD VRAM capacity, which may not be the provider's GPU on a multi-GPU machine. These are host-wide measurements, not remote-provider memory; brief peaks may be missed. Unavailable counters are reported as unavailable.

## User scenarios

### 1. User benchmarks Asteroids with Radiance

* Radiance and a model are configured.
* User runs `benchmark radiance asteroids --model inkling2-code`.
* Radiance starts and Shodan receives the Asteroids prompt in a temporary
  copy of the starter, with a blank system prompt.
* User sees the final response and benchmark measurements.
* Radiance shuts down and the original starter remains unchanged.

### 2. User benchmarks Asteroids with Strata

* User runs `benchmark strata asteroids --model muse-glimmer-1.5`.
* Strata starts and Shodan uses its Strata provider and an isolated configuration to receive the Asteroids prompt in a temporary copy of the starter.
* User sees the final response and benchmark measurements.
* Strata shuts down.

### 3. User benchmarks Asteroids with a cloud provider

* OpenRouter and a model are configured, and the API key is available.
* User runs `benchmark openrouter asteroids --model <model>`.
* Shodan sends the Asteroids prompt to OpenRouter from a temporary copy of
  the starter.
* User sees the final response and benchmark measurements.
* No local provider starts.

### 4. User interrupts a benchmark

* An Asteroids benchmark is running with Radiance.
* User interrupts the command.
* Radiance shuts down and the workspace and log remain available for inspection.
