# NIH-plug · Talentless Studio patches

A single patch for the Rust plugin framework [NIH-plug](https://github.com/robbert-vdh/nih-plug). [Pult](https://github.com/Talentless-Studio/pult) and Kamerton use the same change set. This is an independent downstream build. Start with [the changes and their authors](CREDITS.md).

**Which mode is the host using right now?** A host can switch to offline rendering without reinitializing a plugin. The patch exposes the mode on the current process call. It also includes separate changes to host handles, parameter updates and state handling.

## Inspect without installing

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
