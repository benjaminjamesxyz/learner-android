# F-Droid submission checklist

Everything machine-doable is done. Submission = one merge request you open.

## What exists

| Artifact | Path |
|---|---|
| fdroiddata build recipe | `fdroiddata/metadata/io.github.benjaminjamesxyz.learner.yml` |
| Committed android wrapper (no dx needed) | `learner/android/` (README documents provenance + patches) |
| Proven build script (identical to recipe) | `learner/scripts/build-fdroid.sh` |
| Store listing (read by F-Droid from repo) | `learner/metadata/en-US/` (title, descriptions, changelog 302, icon, 5 screenshots) |

- Recipe builds commit **v0.3.2** (tag pushed) → versionCode 302, arm64-v8a
- Verified end-to-end locally: cargo build → libmain.so → gradle assembleRelease → signed APK launches and works on the emulator
- FOSS audit: GPL-2.0 app; vendored JS all MIT (KaTeX, Mermaid, WaveDrom, Prism), fonts OFL, documented in `THIRD_PARTY_LICENSES.md`; only INTERNET permission; no trackers/ads; `AntiFeatures: NonFreeNet` declared for the optional AI tutor

## Submission steps (you)

1. Create a GitLab account on gitlab.com and fork **https://gitlab.com/fdroid/fdroiddata**.
2. Copy `fdroiddata/metadata/io.github.benjaminjamesxyz.learner.yml` into your fork under `metadata/` (same path).
3. Open a merge request to fdroiddata titled "Add io.github.benjaminjamesxyz.learner". A reviewer will:
   - run `fdroid lint` / `fdroid checkupdate` — fix any nits they report in the YAML
   - run the build on the buildserver (NDK r27, rustup target aarch64-linux-android)
   - ask questions if the `NonFreeNet` anti-feature or the build needs adjustment
4. After merge, the app builds in their pipeline and appears on f-droid.org within a few days.

## Likely review feedback (be ready)

- **Vendored minified JS** (`assets/vendor/*.min.js`): they sometimes ask to build these from source. Mitigation already in place: license table + pinned copyright in `THIRD_PARTY_LICENSES.md`. If pushed back, the fallback is excluding KaTeX/Mermaid/Prism from the F-Droid flavor and loading them lazily — decide only if a reviewer objects.
- **NDK version**: if r27 isn't provisioned in their image when reviewed, change `ndk: r27` in the YAML to whatever they support (any r26+ works for this build).
- **rustup targets**: recipe runs `rustup target add aarch64-linux-android`; buildserver images have rustup preinstalled.
- **armv7/x86_64**: single-ABI arm64 first; add per-ABI Builds entries later if requested.

## Releasing updates to F-Droid

1. Bump version in `Cargo.toml` + `Dioxus.toml` + `android/app/build.gradle.kts` (versionCode = major*1000+minor*100+patch).
2. Add `metadata/en-US/changelogs/<versionCode>.txt`.
3. Commit, tag `vX.Y.Z`, push.
4. Update the fdroiddata YAML (new Build block + CurrentVersion) and open an MR.
