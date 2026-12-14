# Learner for Android

Learn systems topics — embedded systems, systems design, computer architecture,
networking, database internals, and more — through structured lessons with
diagrams, code walkthroughs, gotchas, quizzes, and spaced-repetition flashcards.

This repository is the Android port of the desktop application
[benjaminjamesxyz/learner](https://github.com/benjaminjamesxyz/learner). It is
GPL-2.0, contains no trackers or ads, and requests only the INTERNET permission.
Seed curricula, quizzes, flashcards and progress tracking work fully offline;
the optional AI tutor brings its own provider credentials.

Fourteen learning domains ship behind one UI, each with its own lesson library,
curriculum and AI-tutor persona: SVG schematics and timing diagrams,
bitfield/register visualizations, syntax-highlighted code, per-lesson quizzes,
SM-2 spaced-repetition flashcards, and local SQLite storage.

## Build

Requirements: Rust (aarch64-linux-android target), Android NDK r26+, JDK 17+,
Android SDK (platform 36, build-tools 36). No dioxus-cli needed — the gradle
wrapper project is committed under [`android/`](android/README.md).

```sh
scripts/build-fdroid.sh            # unsigned release APK
scripts/build-fdroid.sh --sign     # + debug-signed APK for local install
```

## Install

Releases are built from source by F-Droid (see
[F-DROID-CHECKLIST.md](F-DROID-CHECKLIST.md)). Debug-signed APKs from CI can be
sideloaded directly.

## Upstream

Shared logic (lessons, quizzes, flashcards, domain content, UI) lives in the
upstream desktop repository; this repo tracks it and carries the Android
packaging. License: GPL-2.0 (see [LICENSE](LICENSE) and
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for bundled components).
