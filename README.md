# VIctory — Diego Development Fork

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)
[![Status: Experimental](https://img.shields.io/badge/Status-Experimental-orange.svg)](#project-status)

An independent development fork of **[VIctorious](https://github.com/randomguy12000/VIctorious)**, built on **[VIctory](https://github.com/Marvisak/VIctory)**. The project explores compatibility, stability and performance of an Xbox Series title on Windows, focusing on **CPU/GPU synchronization, memory management, command submission, diagnostics, and rendering correctness**.

> **Independent project.** This repository is not affiliated with or endorsed by the upstream maintainers, Microsoft, Rockstar Games, or Take-Two Interactive. It does not provide game executables, game assets, console firmware, encryption keys, or other copyrighted game material. Users are responsible for obtaining and using their own files lawfully.

## Project status

**Experimental / work in progress.** The active development branch is [`perf/rx9070-memory-streaming`](https://github.com/DiegoFR20/Victory-Victorius-Diego/tree/perf/rx9070-memory-streaming). This fork currently concentrates on correctness and measurable performance improvements. There are **no independently verified FPS or memory benchmarks for Diego's changes yet**.

For the hardware configuration, performance measurements, launch options, known rendering issues, and ongoing work inherited from the upstream fork, see [VIctorious](https://github.com/randomguy12000/VIctorious). Those measurements are **upstream results**, not benchmarks from this fork.

## Changes developed in this fork

The following changes have been worked on in the local development line; consult the Git history for the authoritative list of committed changes:

- **GPU upload allocation metadata** — track each upload's exact start and length in the low-address arenas, so adjacent allocations cannot be mistaken for one allocation by `upload::block()`.
- **Upload regression tests** — cover allocation boundaries, interior addresses, zero-initialization on reuse, and block allocation behavior. The four upload unit tests passed locally.
- **Command-recording test improvement** — verify that a copied render-target descriptor remains unchanged when the original data is modified (`list/thin.rs`).
- **Memory diagnostics** — expose idle window-pool memory through existing diagnostics, without changing the allocation policy.
- **Code maintenance** — replace unnecessary `drop()` calls on `Copy` return values with explicit ignored results where applied.

These are **correctness, diagnostic, and maintenance changes**. No FPS improvement is claimed without a repeatable comparison.

## Current investigation priorities

| Area | Question | Evidence needed |
| --- | --- | --- |
| RAM and long sessions | Which resources remain allocated as frame times worsen? | Process memory, live texture counts, pool occupancy, frame-time history |
| CPU/GPU scheduling | Where are frames blocked: translation, submission, GPU fences, or copy-back? | Frame timeline, waits, submission timings |
| Upload arenas | How much memory is committed versus requested? | Allocated blocks, requested bytes, free spans |
| Small copies and write-watch | Can repeated copy and page-tracking work be reduced safely? | A/B benchmarks and regression tests |

Experimental optimizations should be isolated, measurable and reversible.

## Requirements

- Windows 10/11 x64
- CPU with AVX2 support
- Direct3D 12-capable GPU supporting Shader Model 6.6 and mesh shaders
- Rust toolchain specified by [`rust-toolchain.toml`](rust-toolchain.toml)
- Visual Studio C++ build tools (MSVC)
- User-supplied, lawfully obtained title files; **not included** in this repository

The inherited setup and renderer options were developed and tested primarily for AMD GPUs, especially the RX 9070 XT. Compatibility and performance on other hardware are not guaranteed.

## Build and run

Clone the active branch:

```powershell
git clone --branch perf/rx9070-memory-streaming https://github.com/DiegoFR20/Victory-Victorius-Diego.git
cd Victory-Victorius-Diego
Copy-Item victory.example.toml victory.toml
```

Edit `victory.toml` to point to your own files **outside the repository**. Then build:

```powershell
cargo build --locked --profile diag -p victory --features diagnostics
```

Run from a non-administrator PowerShell session, following the inherited launcher conventions:

```powershell
.\scripts\play.ps1 -Exe 'C:\path\to\your\game.exe' -Console series-s
```

For alternative modes, `-Ports`, upscaling, diagnostics, known limitations and other environment switches, see the [upstream VIctorious README](https://github.com/randomguy12000/VIctorious). Some settings trade visual correctness for performance; they should not be assumed safe for every build or GPU. **Do not run an old executable if the build fails.**

## Testing and diagnostics

```powershell
cargo test -p victory-gpu --lib upload::tests -- --nocapture
cargo test -p victory-gpu --lib
cargo xtask policy
```

For the project-wide test suite and benchmarking procedures, follow the upstream documentation and the checked-in tooling. Keep detailed gameplay logs, dumps, private paths, and proprietary assets out of Git.

## Upstream projects and attribution

This repository continues a substantial body of work by the original VIctory developers and many downstream contributors. **The upstream commit history, copyright notices and license remain authoritative.** Key references include:

- [Marvisak/VIctory](https://github.com/Marvisak/VIctory) — original project
- [fxceless/victory-fork](https://github.com/fxceless/victory-fork) — major downstream development
- [avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX) — AMD-related development lineage
- [randomguy12000/VIctorious](https://github.com/randomguy12000/VIctorious) — direct reference and base for this development line
- [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) — external research/reference; listing it here **does not imply code was incorporated**

Please consult the upstream README and its acknowledgements for the full contributor lineage. When porting a change from another fork, record its source repository and commit in the corresponding Git commit message.

## License and third-party assets

The software is distributed under the upstream **GNU General Public License, version 3**; see [`LICENSE`](LICENSE), the copyright headers, and relevant upstream notices. Keep existing copyright and attribution statements intact when redistributing modified source.

Some repository files may have separate provenance or redistribution limitations. In particular, consult [`docs/asset-policy.md`](docs/asset-policy.md) where present and review third-party binary assets individually before public redistribution. A software license does not automatically authorize redistributing game files or separately licensed assets.

## Contributing and reporting issues

Please include the exact branch and commit, GPU/driver and Windows versions, reproducible steps, relevant `VICTORY_*` settings, and logs with sensitive paths or proprietary material removed. Performance reports should include comparable settings and frame-time statistics, not just peak FPS.
