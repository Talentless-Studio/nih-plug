# NIH-plug · Talentless Studio patches

A single patch for the Rust plugin framework [NIH-plug](https://github.com/robbert-vdh/nih-plug). [Pult](https://github.com/Talentless-Studio/pult) and Kamerton use the same change set. This is an independent downstream build. Start with [the changes and their authors](CREDITS.md).

**Which mode is the host using right now?** A host can switch to offline rendering without reinitializing a plugin. The patch exposes the mode on the current process call. It also includes separate changes to host handles, parameter updates and state handling.

## Run a real VST3 bundle through six setups

[Build the macOS test host and compare the output](mode-probe.md). One component, two in-memory impulses and six calls to `setupProcessing`. On the original revision, repeating the same mode twice hid both failures. Switching from playback to offline rendering and back exposed them.

[![Two wrong responses disappear after the fix. The plugin now passes the first offline block through and responds to the first playback impulse.](mode-switch.svg)](mode-probe.md)

## Three smaller changes sent upstream

These are independent proposals against upstream `de421011`. The first two isolate behavior we needed downstream. The third came from testing a bundled example. Applying [changes.patch](changes.patch) does not install these three PRs.

| Test case | What we observed before the fix | Reproduce on the linked PR branch |
| --- | --- | --- |
| [#291 · VST3 switches back to playback](https://github.com/robbert-vdh/nih-plug/pull/291) | After offline rendering, initialization still received `Offline` | `cargo test --locked -p nih_plug --test vst3_process_mode` |
| [#292 · CLAP changes latency between processing runs](https://github.com/robbert-vdh/nih-plug/pull/292) | The host missed a restart while the plugin was still active | `cargo test --locked -p nih_plug --test clap_latency` |
| [#293 · Soft Vacuum reads its own label](https://github.com/robbert-vdh/nih-plug/pull/293) | A displayed `4x` failed to parse and a bare `0` could panic | `cargo test --locked -p soft_vacuum` |

For the first case, [Guramannen identified the ordering bug](https://github.com/robbert-vdh/nih-plug/issues/71#issuecomment-7097674030). The regression test drives the wrapper directly and records the mode seen by the plugin each time. It covers hosts that call `setupProcessing`. Hosts that change render mode without another setup are a separate problem.

The latency and label fixes can also be checked with [clap-validator](https://github.com/free-audio/clap-validator) on the corresponding branches. With version 0.4.1 on macOS arm64, we saw 4 of 9 selected tests pass on the base, 8 with the latency fix and 9 with both fixes in a local integration run.

```sh
cargo xtask bundle soft_vacuum --release --locked
clap-validator validate -j 2 --include '^param-(set-|fuzz-|conversions|default-values)' 'target/bundled/Soft Vacuum.clap'
```

## Inspect the downstream patch without installing

From this directory, use a new checkout for review.

```sh
git clone https://github.com/robbert-vdh/nih-plug.git upstream
git -C upstream checkout --detach de421011f41a6d10fc8c7a6084e4f4dee0143683
git -C upstream apply --stat ../changes.patch
git -C upstream apply --check ../changes.patch
```

The patch removes the root workspace definition for vendoring. Applying it to the upstream developer workspace changes how Cargo resolves workspace members. No compiled plugins or SDKs are included.

Useful reproduction reports list the host, OS, plugin format, transition from live to offline, whether initialization ran again and the mode seen by the first block. A clean patch application only checks source compatibility.

---

[More open source from Talentless Studio](https://github.com/Talentless-Studio)
