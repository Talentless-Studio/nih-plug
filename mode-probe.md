# One VST3 instance, six setups

[The host](mode_probe.rs) loads a local build of NIH-plug’s **Safety Limiter** on macOS. It keeps a single component alive across all six setups. It feeds the plugin two 64-frame stereo blocks per setup and compares the output with the input. The samples stay in memory. This host never opens an audio device.

We used two impulses. A quiet one at 0.25 should always pass through unchanged. A second one at 1.5 exceeds the default threshold. The [plugin deliberately skips offline processing](https://github.com/robbert-vdh/nih-plug/blob/de421011f41a6d10fc8c7a6084e4f4dee0143683/plugins/safety_limiter/src/lib.rs#L206-L216), so that second impulse tells us which path it actually took. Counts cover both channels, 128 sample values per block. Peaks are absolute linear amplitudes.

## Repeat the measurement

You need macOS, a Rust toolchain and the usual NIH-plug build dependencies. Start in this directory with two unused checkout names. Keep the two target directories separate. Build only the pinned sources you have reviewed. This small host assumes the specific component, exported symbols and stereo layout of this example.

```sh
git clone https://github.com/robbert-vdh/nih-plug.git base
git -C base checkout --detach de421011f41a6d10fc8c7a6084e4f4dee0143683
git clone https://github.com/talentlesssghoul/nih-plug.git proposed
git -C proposed checkout --detach 22548d5a030504ee4c3d02dde3bfb0e0fa1118d5
mkdir -p base/examples proposed/examples
cp mode_probe.rs base/examples/
cp mode_probe.rs proposed/examples/
```

Run this block in each checkout, first in `base`, then in `proposed`. The host prints all six rows before reporting a mismatch. Expect exit 1 on the base and exit 0 on the proposal.

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo xtask bundle safety_limiter --release --locked
cargo run --locked --release -p nih_plug --example mode_probe
```

## Observed output

On 26 December 2026 with macOS arm64 and Rust 1.100.1, both builds produced identical host executables. We reran the same host five times against each plugin in fresh processes. The corresponding rows repeated exactly.

### Base · de421011

```text
Mode       Quiet changes    Hot changes    Hot peak    Result
Realtime               0            128    0.124965    ok
Offline                0            128    0.124965    MISMATCH
Offline                0              0    1.500000    ok
Realtime               0              0    1.500000    MISMATCH
Realtime               0            128    0.124965    ok
Prefetch               0            128    0.124965    ok
```

### [PR #291](https://github.com/robbert-vdh/nih-plug/pull/291) · 22548d5a

```text
Mode       Quiet changes    Hot changes    Hot peak    Result
Realtime               0            128    0.124965    ok
Offline                0              0    1.500000    ok
Offline                0              0    1.500000    ok
Realtime               0            128    0.124965    ok
Realtime               0            128    0.124965    ok
Prefetch               0            128    0.124965    ok
```

Only the switches into and out of offline rendering failed on the base. Asking for each mode a second time masked the bug. [Guramannen identified the ordering problem](https://github.com/robbert-vdh/nih-plug/issues/71#issuecomment-7097674030). The [regression test](https://github.com/talentlesssghoul/nih-plug/blob/22548d5a030504ee4c3d02dde3bfb0e0fa1118d5/tests/vst3_process_mode.rs) checks what the wrapper reports during initialization. This host checks how the compiled plugin behaves.

The output test distinguishes a bypass from a response. It cannot distinguish `Realtime` from `Buffered` on its own. The wrapper test makes that distinction. Every row includes a new `setupProcessing` call, and the component is inactive between rows. The experiment does not cover a host switching modes inside a run, or the original Windows/Ableton setup.
