# Changes and origins

What it carries:
- Cargo.toml: no [workspace] table (vendored as a plain path dependency).
- Transport::process_mode: the render mode of THIS process call (VST3 processMode, CLAP render
  extension); VST3 setupProcessing reads the mode before storing the buffer config. REAPER does not
  re-initialize a CLAP plugin for an offline render.
- ParamPtr::set_normalized_value is pub (a plugin without an editor rewrites its own parameter).
- AsyncExecutor::execute_gui_weak + host_params (CLAP, VST3, standalone): weak handles for a plugin
  without an editor (the upstream closures hold the wrapper strongly).
- CLAP, to pass clap-validator: state length capped at 256 MiB with a fallible allocation;
  clap_host_params::rescan(VALUES) after a state load (upstream issue #279); latency changes
  reported only inside activate (restart request while activated).
- CLAP: the first event of a buffer is checked before splitting the block, null events skipped.
  Ported from nice-plug 41e04a10 (#91, Billy Messenger).
- CLAP, VST3: non-finite parameter values from the host are ignored.
  Ported from nice-plug 0899f500 (#86, Billy Messenger).
- VST3: a state stream with a negative or huge size fails the load instead of aborting the host.
  Partly ported from nice-plug 19cad814 (#85).
- VST3: parameter changes are applied directly when the host keeps the plugin processing but
  stops calling process() for 500 ms (REAPER: bypassed plugin). Cherry-picked from upstream PR
  robbert-vdh/nih-plug#289 (0viri, commit 016190c3, open at the time).

Sources: [NIH-plug](https://github.com/robbert-vdh/nih-plug), [nice-plug](https://codeberg.org/RustAudio/nice-plug) and [PR 289](https://github.com/robbert-vdh/nih-plug/pull/289). Both framework source trees carry the same [ISC notice](LICENSE).
