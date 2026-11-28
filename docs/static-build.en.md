# Static distribution and CentOS 7.4

[한국어 (default)](static-build.md) · **English**

Go, Rust, C and C++ support statically linked Linux hosts. When distributing an executable, validate it on its target architecture and inspect its ELF headers for a dynamic loader and shared-library dependencies. The C SDK ships source and headers and the C++ SDK ships independent headers. Hosts choose their final link settings. Future executable distributions follow the static-linking rule unless an explicit language exception applies.

Python wheels, the TypeScript/JavaScript npm package and the Java JAR use their respective runtimes. Validate those packages by installing and importing or compiling a host application in a clean environment. Shell provides an interpreter-based reference. [Installation by language](installation.en.md) · [Language support](languages.en.md)

CentOS validation ended on 2026-10-29. The commands and results below preserve the earlier checks. The 0.2.0 release included static Go and Rust binaries. [Historical assets and validation](release-0.2.0.en.md)

## Build

The 0.9.1 TVR-27 change builds one unified executable per language, only for the current Linux host architecture. See [unified demos, architecture detection and options](examples.en.md). Requires Go 1.24+, Rust examples 1.88+, and Python 3.

```sh
make build                    # bin/go/tuivory-linux-<host architecture>
make build-rust               # bin/rust/tuivory-linux-<host architecture>
```

Rust uses the host-matching musl standard library and rustup's bundled `rust-lld`. Run `rustup target add aarch64-unknown-linux-musl` on ARM64 or `rustup target add x86_64-unknown-linux-musl` on x86_64. No separate GNU linker or target glibc is required. These tools are needed only during development.

Builds verify ELF architecture and reject `PT_INTERP` and `DT_NEEDED`. Rust static PIE may retain `PT_DYNAMIC` for self-relocation. ELF inspection cannot guarantee absence of runtime file access, so execution checks are also required. Check any extra dependencies in the final host application.

```sh
# Current ARM64 server
python3 tools/check_static_elf.py --arch arm64 bin/go/tuivory-linux-arm64 bin/rust/tuivory-linux-arm64
python3 tools/check_showcase.py bin/go/tuivory-linux-arm64 bin/rust/tuivory-linux-arm64
```

The 0.10.0 release archived each executable by language and architecture. Current sample builds are opt-in and target the local Linux host.

## Historical CentOS kernel validation (no longer performed)

Docker exports a root filesystem from a pinned official CentOS 7.4.1708 AMD64 image. QEMU boots the actual CentOS 7.4 `3.10.0-693.el7.x86_64` kernel. A container sharing a modern host kernel alone does not establish kernel compatibility. The guest glibc is `2.17-196.el7`. The VM runs without networking, KVM or host binfmt registration.

Docker, `qemu-system-x86_64` and BIOS files are required. Download the kernel from the [official CentOS archive](https://vault.centos.org/7.4.1708/os/x86_64/isolinux/vmlinuz); the script checks its SHA256. Both the image digest and kernel hash are pinned in `tools/check_centos74.py`.

```sh
curl --fail --location https://vault.centos.org/7.4.1708/os/x86_64/isolinux/vmlinuz -o /tmp/tuivory-centos74-vmlinuz
python3 tools/check_centos74.py --kernel /tmp/tuivory-centos74-vmlinuz \
  --binary go=bin/go/tuivory-linux-x86_64 \
  --binary rust=bin/rust/tuivory-linux-x86_64 \
  --consumer go-host=/tmp/tuivory-go-consumer \
  --consumer rust-host=/tmp/tuivory-rust-consumer
```

Checks cover Korean/English startup, Ctrl+Q exit, alternate-screen restoration and external host APIs/rendering. Add Tree/workspace examples using additional `--binary` arguments. Physical servers, SSH, user terminals and LazyOra/LazyBeaver integration remain separate checks. ARM64 static artifacts are checked separately; x86_64 results do not establish ARM64 CentOS compatibility. See the [validation record](evidence/static-build.en.md).

## Historical 0.2.0 publication

These static builds are included in the v0.2.0 tagged release. The existing `v0.1.0` Rust ARM64 release binary uses GNU/glibc 2.39 and differs from the new static artifacts. Existing tags and assets have not been changed. The previous Go ARM64 artifact is already static but is not a CentOS 7.4 x86_64 artifact. Record new commits, publication and remote CI results separately.
