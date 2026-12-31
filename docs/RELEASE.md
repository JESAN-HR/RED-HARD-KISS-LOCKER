# Reproduce and review the alpha

The [release notes](RELEASE_NOTES.md) describe the desktop preview. The local release is under `dist/kiss-0.5` for this candidate. Only the explicit list in `scripts/release/manifest.py` may leave the workspace with owner approval. Older all-platform bundles are unsuitable for upload. Keep the original distribution intact.

## Inputs

Use the [toolchain and offline cache instructions](PLATFORMS.md) in a fresh checkout. Use Python 3.11+, Pillow, PyGObject with librsvg, pefile, MinGW-w64, NSIS including the amd64 Unicode stub, 7-Zip, desktop-file-utils, dpkg, squashfs-tools, a signed Ubuntu 22.04 amd64 development sysroot with glibc headers and startup objects, and the Rust Windows GNU target. Prepare the Android dependencies separately. Cargo.lock pins Rust dependencies. The Gradle wrapper and distribution are hash checked. Release build scripts use relative workspace paths and run from the repository root.

The matching source ZIP contains the complete Git input tree plus a sibling corresponding-source folder. It includes the application, build scripts, resources, lockfiles, project icon vector, dependency sources for both desktop targets and the runtime build scripts and patches. Extract the included Rust archives with tar. Three upstream packages are already unpacked without two unrelated Windows test DLLs and two local shell environment files. The registry archive digests in Cargo.lock can also be checked after a normal fetch. Import libraries supplied by Windows target crates are build inputs. The source ZIP excludes installed compilers, caches, signing credentials and generated application packages.

Use the exact runtime prefix from the verified AppImage or a matching copy of the [upstream runtime](https://github.com/AppImage/type2-runtime/releases). The continuous download can change. Check before use.

~~~sh
mkdir -p .tools/public-alpha
head -c 944632 RED-HARD-KISS-LOCKER-x86_64.AppImage > .tools/public-alpha/runtime-x86_64
echo '617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  .tools/public-alpha/runtime-x86_64' | sha256sum -c -
~~~

The matching [runtime source](https://github.com/AppImage/type2-runtime/tree/fedfad5), [libfuse 3.15.0](https://github.com/libfuse/libfuse/releases/tag/fuse-3.15.0) and [squashfuse 0.5.2](https://github.com/vasi/squashfuse/tree/0.5.2) archives are included. Input hashes and paths are pinned in `scripts/release/stage.py`. Copy them to the indicated paths for restaging. To relink with a modified library, unpack the runtime, set src/runtime/version to fedfad5 and follow its BUILD.md Docker recipe for x86_64. In the isolated builder, point scripts/common/install-dependencies.sh at the supplied archives or your modified sources and update their checksums as appropriate. Preserve the mount patch or account for it in your changes. To replace the runtime locally, extract the filesystem with `tail -c +944633 RED-HARD-KISS-LOCKER-x86_64.AppImage > fs.squashfs`, then concatenate your new runtime and fs.squashfs, in that order, and mark the result executable. Keep modified packages separate from the reviewed inputs.

## Build and verify

~~~sh
export RHK_STAGE_DIR="$PWD/dist/kiss-0.5"
export RHK_LINUX_OUT="$RHK_STAGE_DIR/private/LINUX"
export RHK_RELEASE_WORK="$PWD/.tools/kiss-05/packages"
export RHK_DEB_VERSION="0.1.0~alpha5"
mkdir -p "$RHK_RELEASE_WORK" "$RHK_STAGE_DIR/private/ANDROID"
cp .tools/public-alpha/runtime-x86_64 "$RHK_RELEASE_WORK/"
scripts/check.sh
scripts/release/prepare.sh
RHK_SYSROOT="$PWD/.tools/alpha/jammy/root" scripts/release/linux.sh
scripts/release/verify-linux.sh
unshare --user --map-root-user --net bash scripts/release/dpkg-test.sh
scripts/release/package-ui.sh deb tar image
scripts/release/windows.sh
python3 scripts/release/verify-win.py
scripts/build-android.sh
(cd android && ./gradlew --offline :app:testReleaseUnitTest :app:lintRelease :app:assembleRelease :app:bundleRelease)
python3 scripts/release/verify-android.py
~~~

Use the NSIS copyright file from the build host or set NSIS_COPYRIGHT. The isolated dpkg fixture uses a private package database with dependency records and a synthetic home. A separate APT simulation checks the real dependency set. The [Android signing checklist](ANDROID-SIGNING.md) applies only to a future release candidate. Never sign with an unapproved key.

For baseline comparison provide the original distribution and private baseline.json, an array of original relative paths and SHA-256 values under original and sha256. Save the single public certificate SHA-256 line from apksigner verify --print-certs on the development APK in private/debug-fingerprint.txt. Review all nine results before staging. From a clean, reviewed local main commit with the private inputs available, run the following.

~~~sh
export RHK_HANDOFF_DIR="$RHK_STAGE_DIR/private"
python3 scripts/release/audit.py
python3 scripts/source.py
scripts/smoke-source.sh
python3 scripts/review.py
python3 scripts/verify-handoff.py
python3 scripts/release/stage.py
python3 scripts/release/publish.py
~~~

The source smoke test builds in a fresh extraction using prepared offline caches. Compiler versions, archive timestamps and debug signing can affect output bytes. The local review manifest binds the accepted asset hashes to one exact Git commit. Compare it independently with the inventory and approved files. Do not re-stage changed bytes without a fresh review.

## Release controls

The default command is a local dry run. Authenticated GitHub CLI access is needed for remote work. Only after owner approval, push the reviewed commit to main without force and run `python3 scripts/release/publish.py --draft`. This verifies the repository, tag and release state, creates a new tag at the exact reviewed commit and prepares a [draft pre-release](https://cli.github.com/manual/gh_release_create). On failure, inspect any partial tag or draft manually. Never overwrite one. Inspect the candidate on GitHub, verify its audience and obtain separate approval before `python3 scripts/release/publish.py --publish`. This checks the draft and digests, publishes the pre-release and tests the real download URLs. No command changes repository visibility. A private repository requires an independent owner decision about access.

## Redistribution review

GPL-3.0-only remains unchanged. The [notice](../DISCLAIMER.md) adds no license terms. The project supplies the vector artwork. Lato uses OFL. Bundled egui fonts retain their own font notices. Cargo metadata and packaged copyright and licensing files feed the desktop notices, including Apache, MIT, Boost and the MPL-covered option-ext source. The runtime and its components have [separate notices](APPIMAGE-NOTICES.txt). Corresponding Source accompanies the binary downloads. Standard OS libraries remain system dependencies. Build tools are prerequisites, with the Gradle wrapper retained as a verified source input. NSIS stub attribution stays in the private installer. [Android components](ANDROID-NOTICES.md) and release signing remain subject to final device and redistribution review before any mobile upload. This inventory is a technical review and offers no legal guarantee.
