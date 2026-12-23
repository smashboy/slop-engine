# Rust dependency inventory

Generated with `python scripts/update_dependency_inventory.py` from `cargo metadata --locked --all-features`. Refresh when `Cargo.lock` changes.

Target conditions describe incoming Cargo edges and may be further restricted by their parents. A native link name denotes Cargo's `links` metadata. Windows x64 was tested locally. Other targets require their own verification.

| Package release | License | Rust minimum | Build script | Native link | Incoming target conditions |
|---|---|---|---|---|---|
| [adler2 2.0.1](https://crates.io/crates/adler2/2.0.1) | 0BSD OR MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [ahash 0.8.17](https://crates.io/crates/ahash/0.8.17) | MIT OR Apache-2.0 | 1.65.0 | Yes | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), unconditional |
| [aho-corasick 1.1.5](https://crates.io/crates/aho-corasick/1.1.5) | Unlicense OR MIT | 1.60.0 | No | — | unconditional |
| [allocator-api2 0.2.22](https://crates.io/crates/allocator-api2/0.2.22) | MIT OR Apache-2.0 | 1.63 | No | — | unconditional |
| [android-activity 0.6.1](https://crates.io/crates/android-activity/0.6.1) | MIT OR Apache-2.0 | 1.85.0 | Yes | — | cfg(target_os = "android") |
| [android-properties 0.2.2](https://crates.io/crates/android-properties/0.2.2) | MIT | unspecified | No | — | unconditional |
| [android_system_properties 0.1.7](https://crates.io/crates/android_system_properties/0.1.7) | MIT OR Apache-2.0 | unspecified | No | — | cfg(target_os = "android") |
| [as-raw-xcb-connection 1.0.1](https://crates.io/crates/as-raw-xcb-connection/1.0.1) | MIT OR Apache-2.0 | unspecified | No | — | cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), unconditional |
| [atomic-waker 1.1.2](https://crates.io/crates/atomic-waker/1.1.2) | Apache-2.0 OR MIT | 1.36 | No | — | cfg(all(target_family = "wasm", target_feature = "atomics")) |
| [autocfg 1.5.2](https://crates.io/crates/autocfg/1.5.2) | Apache-2.0 OR MIT | 1.0 | No | — | unconditional |
| [base64 0.22.1](https://crates.io/crates/base64/0.22.1) | MIT OR Apache-2.0 | 1.48.0 | No | — | unconditional |
| [bindgen 0.70.1](https://crates.io/crates/bindgen/0.70.1) | BSD-3-Clause | 1.70.0 | Yes | — | unconditional |
| [bitflags 1.3.2](https://crates.io/crates/bitflags/1.3.2) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [bitflags 2.13.2](https://crates.io/crates/bitflags/2.13.2) | MIT OR Apache-2.0 | 1.56.0 | No | — | unconditional |
| [block-buffer 0.10.4](https://crates.io/crates/block-buffer/0.10.4) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [block2 0.5.1](https://crates.io/crates/block2/0.5.1) | MIT | 1.60 | No | — | cfg(any(target_os = "ios", target_os = "macos")), unconditional |
| [bumpalo 3.20.4](https://crates.io/crates/bumpalo/3.20.4) | MIT OR Apache-2.0 | 1.71.1 | No | — | unconditional |
| [bytemuck 1.25.2](https://crates.io/crates/bytemuck/1.25.2) | Zlib OR Apache-2.0 OR MIT | unspecified | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), cfg(target_os = "android"), unconditional |
| [byteorder 1.5.1](https://crates.io/crates/byteorder/1.5.1) | Unlicense OR MIT | 1.60 | No | — | unconditional |
| [byteorder-lite 0.1.0](https://crates.io/crates/byteorder-lite/0.1.0) | Unlicense OR MIT | 1.60 | No | — | unconditional |
| [calloop 0.13.0](https://crates.io/crates/calloop/0.13.0) | MIT | 1.63.0 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), unconditional |
| [calloop-wayland-source 0.3.0](https://crates.io/crates/calloop-wayland-source/0.3.0) | MIT | 1.65.0 | No | — | unconditional |
| [cc 1.15.0](https://crates.io/crates/cc/1.15.0) | MIT OR Apache-2.0 | 1.65.0 | No | — | unconditional |
| [cexpr 0.6.0](https://crates.io/crates/cexpr/0.6.0) | Apache-2.0/MIT | unspecified | No | — | unconditional |
| [cfg-if 1.0.5](https://crates.io/crates/cfg-if/1.0.5) | MIT OR Apache-2.0 | 1.32 | No | — | cfg(unix), unconditional |
| [cfg_aliases 0.2.2](https://crates.io/crates/cfg_aliases/0.2.2) | MIT | unspecified | No | — | unconditional |
| [clang-sys 1.9.1](https://crates.io/crates/clang-sys/1.9.1) | Apache-2.0 | unspecified | Yes | clang | unconditional |
| [cmake 0.1.58](https://crates.io/crates/cmake/0.1.58) | MIT OR Apache-2.0 | 1.65 | No | — | unconditional |
| [concurrent-queue 2.5.0](https://crates.io/crates/concurrent-queue/2.5.0) | Apache-2.0 OR MIT | 1.60 | No | — | cfg(all(target_family = "wasm", target_feature = "atomics")), cfg(windows) |
| [core-foundation 0.9.4](https://crates.io/crates/core-foundation/0.9.4) | MIT OR Apache-2.0 | unspecified | No | — | cfg(any(target_os = "ios", target_os = "macos")), unconditional |
| [core-foundation-sys 0.8.7](https://crates.io/crates/core-foundation-sys/0.8.7) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [core-graphics 0.23.2](https://crates.io/crates/core-graphics/0.23.2) | MIT OR Apache-2.0 | unspecified | No | — | cfg(target_os = "macos") |
| [core-graphics-types 0.1.3](https://crates.io/crates/core-graphics-types/0.1.3) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [cpufeatures 0.2.17](https://crates.io/crates/cpufeatures/0.2.17) | MIT OR Apache-2.0 | unspecified | No | — | cfg(any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "x86")) |
| [crc32fast 1.5.6](https://crates.io/crates/crc32fast/1.5.6) | MIT OR Apache-2.0 | 1.63 | Yes | — | unconditional |
| [crossbeam-utils 0.8.23](https://crates.io/crates/crossbeam-utils/0.8.23) | MIT OR Apache-2.0 | 1.60 | Yes | — | unconditional |
| [crypto-common 0.1.7](https://crates.io/crates/crypto-common/0.1.7) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [ctor 0.10.1](https://crates.io/crates/ctor/0.10.1) | Apache-2.0 OR MIT | 1.60 | No | — | unconditional |
| [cursor-icon 1.2.0](https://crates.io/crates/cursor-icon/1.2.0) | MIT OR Apache-2.0 OR Zlib | 1.65.0 | No | — | unconditional |
| [digest 0.10.7](https://crates.io/crates/digest/0.10.7) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [dispatch 0.2.0](https://crates.io/crates/dispatch/0.2.0) | MIT | unspecified | No | — | unconditional |
| [dispatch2 0.3.1](https://crates.io/crates/dispatch2/0.3.1) | Zlib OR Apache-2.0 OR MIT | 1.71 | No | — | unconditional |
| [dlib 0.5.3](https://crates.io/crates/dlib/0.5.3) | MIT | 1.56 | No | — | unconditional |
| [downcast-rs 1.2.1](https://crates.io/crates/downcast-rs/1.2.1) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [dpi 0.1.2](https://crates.io/crates/dpi/0.1.2) | Apache-2.0 AND MIT | 1.73 | No | — | unconditional |
| [dtor 0.8.1](https://crates.io/crates/dtor/0.8.1) | Apache-2.0 OR MIT | 1.60 | No | — | unconditional |
| [either 1.19.0](https://crates.io/crates/either/1.19.0) | MIT OR Apache-2.0 | 1.63.0 | No | — | unconditional |
| [equivalent 1.0.3](https://crates.io/crates/equivalent/1.0.3) | Apache-2.0 OR MIT | 1.6 | No | — | unconditional |
| [errno 0.3.15](https://crates.io/crates/errno/0.3.15) | MIT OR Apache-2.0 | 1.56 | No | — | cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(windows) |
| [fastrand 2.5.0](https://crates.io/crates/fastrand/2.5.0) | Apache-2.0 OR MIT | 1.63 | No | — | cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))) |
| [fdeflate 0.3.7](https://crates.io/crates/fdeflate/0.3.7) | MIT OR Apache-2.0 | 1.67.0 | No | — | unconditional |
| [find-msvc-tools 0.1.18](https://crates.io/crates/find-msvc-tools/0.1.18) | MIT OR Apache-2.0 | 1.65.0 | No | — | unconditional |
| [flate2 1.1.11](https://crates.io/crates/flate2/1.1.11) | MIT OR Apache-2.0 | 1.67.0 | No | — | unconditional |
| [foreign-types 0.5.0](https://crates.io/crates/foreign-types/0.5.0) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [foreign-types-macros 0.2.4](https://crates.io/crates/foreign-types-macros/0.2.4) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [foreign-types-shared 0.3.1](https://crates.io/crates/foreign-types-shared/0.3.1) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [futures-core 0.3.34](https://crates.io/crates/futures-core/0.3.34) | MIT OR Apache-2.0 | 1.36 | No | — | unconditional |
| [futures-task 0.3.34](https://crates.io/crates/futures-task/0.3.34) | MIT OR Apache-2.0 | 1.71 | No | — | unconditional |
| [futures-util 0.3.34](https://crates.io/crates/futures-util/0.3.34) | MIT OR Apache-2.0 | 1.71 | No | — | unconditional |
| [generic-array 0.14.7](https://crates.io/crates/generic-array/0.14.7) | MIT | unspecified | Yes | — | unconditional |
| [gethostname 1.1.0](https://crates.io/crates/gethostname/1.1.0) | Apache-2.0 | 1.71 | No | — | unconditional |
| [getrandom 0.4.4](https://crates.io/crates/getrandom/0.4.4) | MIT OR Apache-2.0 | 1.85 | Yes | — | cfg(not(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none")))), cfg(target_arch = "wasm32"), cfg(windows), unconditional |
| [glob 0.3.4](https://crates.io/crates/glob/0.3.4) | MIT OR Apache-2.0 | 1.63.0 | No | — | unconditional |
| [gltf 1.4.1](https://crates.io/crates/gltf/1.4.1) | MIT OR Apache-2.0 | 1.61 | No | — | unconditional |
| [gltf-derive 1.4.1](https://crates.io/crates/gltf-derive/1.4.1) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [gltf-json 1.4.1](https://crates.io/crates/gltf-json/1.4.1) | MIT OR Apache-2.0 | 1.61 | No | — | unconditional |
| [hashbrown 0.14.5](https://crates.io/crates/hashbrown/0.14.5) | MIT OR Apache-2.0 | 1.63.0 | No | — | unconditional |
| [hashbrown 0.17.2](https://crates.io/crates/hashbrown/0.17.2) | MIT OR Apache-2.0 | 1.85.0 | No | — | unconditional |
| [hecs 0.10.5](https://crates.io/crates/hecs/0.10.5) | MIT OR Apache-2.0 | 1.65 | No | — | unconditional |
| [hermit-abi 0.5.3](https://crates.io/crates/hermit-abi/0.5.3) | MIT OR Apache-2.0 | unspecified | No | — | cfg(target_os = "hermit") |
| [hound 3.5.1](https://crates.io/crates/hound/3.5.1) | Apache-2.0 | unspecified | No | — | unconditional |
| [image 0.25.9](https://crates.io/crates/image/0.25.9) | MIT OR Apache-2.0 | 1.85.0 | No | — | unconditional |
| [indexmap 2.15.0](https://crates.io/crates/indexmap/2.15.0) | Apache-2.0 OR MIT | 1.85 | No | — | unconditional |
| [inflections 1.1.1](https://crates.io/crates/inflections/1.1.1) | MIT | unspecified | No | — | unconditional |
| [itertools 0.13.0](https://crates.io/crates/itertools/0.13.0) | MIT OR Apache-2.0 | 1.43.1 | No | — | unconditional |
| [itoa 1.0.19](https://crates.io/crates/itoa/1.0.19) | MIT OR Apache-2.0 | 1.68 | No | — | unconditional |
| [jni 0.22.5](https://crates.io/crates/jni/0.22.5) | MIT OR Apache-2.0 | 1.85.0 | Yes | — | unconditional |
| [jni-macros 0.22.5](https://crates.io/crates/jni-macros/0.22.5) | MIT OR Apache-2.0 | unspecified | Yes | — | unconditional |
| [jni-sys 0.3.1](https://crates.io/crates/jni-sys/0.3.1) | MIT OR Apache-2.0 | 1.77.0 | Yes | — | unconditional |
| [jni-sys 0.4.1](https://crates.io/crates/jni-sys/0.4.1) | MIT OR Apache-2.0 | 1.76.0 | No | — | unconditional |
| [jni-sys-macros 0.4.1](https://crates.io/crates/jni-sys-macros/0.4.1) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [jobserver 0.1.36](https://crates.io/crates/jobserver/0.1.36) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [js-sys 0.3.107](https://crates.io/crates/js-sys/0.3.107) | MIT OR Apache-2.0 | 1.81 | No | — | cfg(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none"), target_feature = "atomics")), cfg(all(target_family = "wasm", any(target_os = "unknown", target_os = "none"), target_feature = "atomics")), cfg(all(target_family = "wasm", target_os = "unknown")), cfg(target_family = "wasm"), unconditional |
| [lazy_static 1.5.1](https://crates.io/crates/lazy_static/1.5.1) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [lewton 0.10.2](https://crates.io/crates/lewton/0.10.2) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [libc 0.2.192](https://crates.io/crates/libc/0.2.192) | MIT OR Apache-2.0 | 1.65 | Yes | — | aarch64-linux-android, cfg(all(any(target_os = "linux", target_os = "android"), not(any(all(target_os = "linux", target_env = ""), getrandom_backend = "custom", getrandom_backend = "linux_raw", getrandom_backend = "rdrand", getrandom_backend = "rndr")))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(windows), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(target_arch = "aarch64", target_os = "linux")), cfg(all(target_arch = "aarch64", target_vendor = "apple")), cfg(all(target_arch = "loongarch64", target_os = "linux")), cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(any(target_os = "dragonfly", target_os = "freebsd", target_os = "hurd", target_os = "illumos", target_os = "cygwin", target_os = "nuttx", all(target_os = "horizon", target_arch = "arm"))), cfg(any(target_os = "haiku", target_os = "nto", target_os = "aix", target_os = "qnx")), cfg(any(target_os = "macos", target_os = "ios", target_os = "visionos", target_os = "watchos", target_os = "tvos")), cfg(any(target_os = "openbsd", target_os = "vita", target_os = "emscripten")), cfg(target_os = "android"), cfg(target_os = "hermit"), cfg(target_os = "netbsd"), cfg(target_os = "redox"), cfg(target_os = "solaris"), cfg(target_os = "vxworks"), cfg(target_os = "wasi"), cfg(unix), unconditional |
| [libloading 0.8.9](https://crates.io/crates/libloading/0.8.9) | ISC | 1.71.0 | No | — | unconditional |
| [libredox 0.1.25](https://crates.io/crates/libredox/0.1.25) | MIT | unspecified | No | — | cfg(target_os = "redox") |
| [linux-raw-sys 0.12.1](https://crates.io/crates/linux-raw-sys/0.12.1) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1.63 | No | — | cfg(all(any(target_os = "linux", target_os = "android"), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", any(target_arch = "s390x", target_arch = "powerpc")), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc"), all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))) |
| [linux-raw-sys 0.4.15](https://crates.io/crates/linux-raw-sys/0.4.15) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1.63 | No | — | cfg(all(any(target_os = "android", target_os = "linux"), any(rustix_use_libc, miri, not(all(target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64"))))))), cfg(all(not(rustix_use_libc), not(miri), target_os = "linux", any(target_endian = "little", target_arch = "s390x"), any(target_arch = "arm", all(target_arch = "aarch64", target_pointer_width = "64"), target_arch = "riscv64", all(rustix_use_experimental_asm, target_arch = "powerpc64"), all(rustix_use_experimental_asm, target_arch = "s390x"), all(rustix_use_experimental_asm, target_arch = "mips"), all(rustix_use_experimental_asm, target_arch = "mips32r6"), all(rustix_use_experimental_asm, target_arch = "mips64"), all(rustix_use_experimental_asm, target_arch = "mips64r6"), target_arch = "x86", all(target_arch = "x86_64", target_pointer_width = "64")))) |
| [lock_api 0.4.14](https://crates.io/crates/lock_api/0.4.14) | MIT OR Apache-2.0 | 1.71.0 | No | — | unconditional |
| [log 0.4.35](https://crates.io/crates/log/0.4.35) | MIT OR Apache-2.0 | 1.71.0 | No | — | unconditional |
| [memchr 2.8.4](https://crates.io/crates/memchr/2.8.4) | Unlicense OR MIT | 1.61 | No | — | unconditional |
| [memmap2 0.9.12](https://crates.io/crates/memmap2/0.9.12) | MIT OR Apache-2.0 | 1.65 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), unconditional |
| [minimal-lexical 0.2.1](https://crates.io/crates/minimal-lexical/0.2.1) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [miniz_oxide 0.8.9](https://crates.io/crates/miniz_oxide/0.8.9) | MIT OR Zlib OR Apache-2.0 | unspecified | No | — | unconditional |
| [miniz_oxide 0.9.1](https://crates.io/crates/miniz_oxide/0.9.1) | MIT OR Zlib OR Apache-2.0 | unspecified | No | — | unconditional |
| [moxcms 0.7.11](https://crates.io/crates/moxcms/0.7.11) | BSD-3-Clause OR Apache-2.0 | 1.85.0 | No | — | unconditional |
| [ndk 0.9.0](https://crates.io/crates/ndk/0.9.0) | MIT OR Apache-2.0 | 1.66 | No | — | cfg(target_os = "android"), unconditional |
| [ndk-context 0.1.1](https://crates.io/crates/ndk-context/0.1.1) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [ndk-sys 0.6.0+11769913](https://crates.io/crates/ndk-sys/0.6.0+11769913) | MIT OR Apache-2.0 | 1.60 | No | — | unconditional |
| [nom 7.1.3](https://crates.io/crates/nom/7.1.3) | MIT | 1.48 | No | — | unconditional |
| [num-traits 0.2.19](https://crates.io/crates/num-traits/0.2.19) | MIT OR Apache-2.0 | 1.60 | Yes | — | unconditional |
| [num_enum 0.7.6](https://crates.io/crates/num_enum/0.7.6) | BSD-3-Clause OR MIT OR Apache-2.0 | 1.70.0 | No | — | unconditional |
| [num_enum_derive 0.7.6](https://crates.io/crates/num_enum_derive/0.7.6) | BSD-3-Clause OR MIT OR Apache-2.0 | 1.70.0 | No | — | unconditional |
| [objc-sys 0.3.5](https://crates.io/crates/objc-sys/0.3.5) | MIT | 1.60 | Yes | objc_0_3 | unconditional |
| [objc2 0.5.3](https://crates.io/crates/objc2/0.5.3) | MIT | 1.60 | No | — | cfg(any(target_os = "ios", target_os = "macos")), unconditional |
| [objc2 0.6.5](https://crates.io/crates/objc2/0.6.5) | MIT | 1.71 | Yes | — | cfg(target_vendor = "apple"), unconditional |
| [objc2-app-kit 0.2.2](https://crates.io/crates/objc2-app-kit/0.2.2) | MIT | 1.60 | No | — | cfg(target_os = "macos") |
| [objc2-cloud-kit 0.2.2](https://crates.io/crates/objc2-cloud-kit/0.2.2) | MIT | 1.60 | No | — | unconditional |
| [objc2-contacts 0.2.2](https://crates.io/crates/objc2-contacts/0.2.2) | MIT | 1.60 | No | — | cfg(not(target_os = "tvos")) |
| [objc2-core-data 0.2.2](https://crates.io/crates/objc2-core-data/0.2.2) | MIT | 1.60 | No | — | cfg(target_vendor = "apple"), unconditional |
| [objc2-core-foundation 0.3.2](https://crates.io/crates/objc2-core-foundation/0.3.2) | Zlib OR Apache-2.0 OR MIT | 1.71 | No | — | cfg(target_vendor = "apple"), unconditional |
| [objc2-core-graphics 0.3.2](https://crates.io/crates/objc2-core-graphics/0.3.2) | Zlib OR Apache-2.0 OR MIT | 1.71 | No | — | cfg(target_vendor = "apple") |
| [objc2-core-image 0.2.2](https://crates.io/crates/objc2-core-image/0.2.2) | MIT | 1.60 | No | — | cfg(not(target_os = "watchos")), cfg(target_vendor = "apple") |
| [objc2-core-location 0.2.2](https://crates.io/crates/objc2-core-location/0.2.2) | MIT | 1.60 | No | — | unconditional |
| [objc2-encode 4.1.0](https://crates.io/crates/objc2-encode/4.1.0) | MIT | 1.71 | No | — | unconditional |
| [objc2-foundation 0.2.2](https://crates.io/crates/objc2-foundation/0.2.2) | MIT | 1.60 | No | — | cfg(target_os = "ios"), cfg(target_os = "macos"), unconditional |
| [objc2-foundation 0.3.2](https://crates.io/crates/objc2-foundation/0.3.2) | MIT | 1.71 | No | — | cfg(target_vendor = "apple"), unconditional |
| [objc2-io-surface 0.3.2](https://crates.io/crates/objc2-io-surface/0.3.2) | Zlib OR Apache-2.0 OR MIT | 1.71 | No | — | cfg(not(target_os = "watchos")) |
| [objc2-link-presentation 0.2.2](https://crates.io/crates/objc2-link-presentation/0.2.2) | MIT | 1.60 | No | — | cfg(not(target_os = "watchos")) |
| [objc2-metal 0.2.2](https://crates.io/crates/objc2-metal/0.2.2) | MIT | 1.60 | No | — | unconditional |
| [objc2-quartz-core 0.2.2](https://crates.io/crates/objc2-quartz-core/0.2.2) | MIT | 1.60 | No | — | cfg(not(target_os = "watchos")), cfg(target_vendor = "apple") |
| [objc2-quartz-core 0.3.2](https://crates.io/crates/objc2-quartz-core/0.3.2) | Zlib OR Apache-2.0 OR MIT | 1.71 | No | — | cfg(target_vendor = "apple") |
| [objc2-symbols 0.2.2](https://crates.io/crates/objc2-symbols/0.2.2) | MIT | 1.60 | No | — | unconditional |
| [objc2-ui-kit 0.2.2](https://crates.io/crates/objc2-ui-kit/0.2.2) | MIT | 1.60 | No | — | cfg(target_os = "ios") |
| [objc2-uniform-type-identifiers 0.2.2](https://crates.io/crates/objc2-uniform-type-identifiers/0.2.2) | MIT | 1.60 | No | — | unconditional |
| [objc2-user-notifications 0.2.2](https://crates.io/crates/objc2-user-notifications/0.2.2) | MIT | 1.60 | No | — | unconditional |
| [ogg 0.8.0](https://crates.io/crates/ogg/0.8.0) | BSD-3-Clause | unspecified | No | — | unconditional |
| [once_cell 1.21.4](https://crates.io/crates/once_cell/1.21.4) | MIT OR Apache-2.0 | 1.65 | No | — | cfg(not(all(target_arch = "arm", target_os = "none"))), unconditional |
| [orbclient 0.3.55](https://crates.io/crates/orbclient/0.3.55) | MIT | unspecified | Yes | — | cfg(target_os = "redox") |
| [paste 1.0.15](https://crates.io/crates/paste/1.0.15) | MIT OR Apache-2.0 | 1.31 | Yes | — | unconditional |
| [percent-encoding 2.3.2](https://crates.io/crates/percent-encoding/2.3.2) | MIT OR Apache-2.0 | 1.51 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) |
| [pin-project 1.2.0](https://crates.io/crates/pin-project/1.2.0) | Apache-2.0 OR MIT | 1.71 | No | — | cfg(target_family = "wasm") |
| [pin-project-internal 1.2.0](https://crates.io/crates/pin-project-internal/1.2.0) | Apache-2.0 OR MIT | 1.71 | No | — | unconditional |
| [pin-project-lite 0.2.19](https://crates.io/crates/pin-project-lite/0.2.19) | Apache-2.0 OR MIT | 1.37 | No | — | cfg(windows), unconditional |
| [pkg-config 0.3.34](https://crates.io/crates/pkg-config/0.3.34) | MIT OR Apache-2.0 | 1.63 | No | — | unconditional |
| [plain 0.2.3](https://crates.io/crates/plain/0.2.3) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [png 0.18.1](https://crates.io/crates/png/0.18.1) | MIT OR Apache-2.0 | 1.73 | No | — | unconditional |
| [polling 3.12.0](https://crates.io/crates/polling/3.12.0) | Apache-2.0 OR MIT | 1.85 | No | — | unconditional |
| [prettyplease 0.2.37](https://crates.io/crates/prettyplease/0.2.37) | MIT OR Apache-2.0 | 1.62 | Yes | prettyplease02 | unconditional |
| [proc-macro-crate 3.5.0](https://crates.io/crates/proc-macro-crate/3.5.0) | MIT OR Apache-2.0 | 1.82.0 | No | — | unconditional |
| [proc-macro2 1.0.107](https://crates.io/crates/proc-macro2/1.0.107) | MIT OR Apache-2.0 | 1.71 | Yes | — | unconditional |
| [pxfm 0.1.30](https://crates.io/crates/pxfm/0.1.30) | BSD-3-Clause OR Apache-2.0 | 1.85 | No | — | unconditional |
| [quick-xml 0.41.0](https://crates.io/crates/quick-xml/0.41.0) | MIT | 1.79 | No | — | unconditional |
| [quote 1.0.47](https://crates.io/crates/quote/1.0.47) | MIT OR Apache-2.0 | 1.71 | Yes | — | unconditional |
| [r-efi 7.2.0](https://crates.io/crates/r-efi/7.2.0) | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 1.68 | No | — | cfg(all(target_os = "uefi", getrandom_backend = "efi_rng")) |
| [raw-window-handle 0.6.2](https://crates.io/crates/raw-window-handle/0.6.2) | MIT OR Apache-2.0 OR Zlib | 1.64 | No | — | unconditional |
| [raylib 5.5.1](https://crates.io/crates/raylib/5.5.1) | Zlib | unspecified | No | — | unconditional |
| [raylib-sys 5.5.1](https://crates.io/crates/raylib-sys/5.5.1) | Zlib | unspecified | Yes | — | unconditional |
| [redox_syscall 0.4.1](https://crates.io/crates/redox_syscall/0.4.1) | MIT | unspecified | No | — | cfg(target_os = "redox") |
| [redox_syscall 0.5.18](https://crates.io/crates/redox_syscall/0.5.18) | MIT | unspecified | No | — | cfg(target_os = "redox") |
| [redox_syscall 0.9.5](https://crates.io/crates/redox_syscall/0.9.5) | MIT | unspecified | No | — | unconditional |
| [regex 1.13.2](https://crates.io/crates/regex/1.13.2) | MIT OR Apache-2.0 | 1.65 | No | — | unconditional |
| [regex-automata 0.4.19](https://crates.io/crates/regex-automata/0.4.19) | MIT OR Apache-2.0 | 1.65 | No | — | unconditional |
| [regex-syntax 0.8.12](https://crates.io/crates/regex-syntax/0.8.12) | MIT OR Apache-2.0 | 1.65 | No | — | unconditional |
| [rustc-hash 1.1.0](https://crates.io/crates/rustc-hash/1.1.0) | Apache-2.0/MIT | unspecified | No | — | unconditional |
| [rustc_version 0.4.1](https://crates.io/crates/rustc_version/0.4.1) | MIT OR Apache-2.0 | 1.32 | No | — | unconditional |
| [rustix 0.38.44](https://crates.io/crates/rustix/0.38.44) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1.63 | Yes | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), unconditional |
| [rustix 1.1.7](https://crates.io/crates/rustix/1.1.7) | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1.65 | Yes | — | cfg(any(unix, target_os = "fuchsia", target_os = "vxworks")), cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), cfg(not(windows)), unconditional |
| [rustversion 1.0.23](https://crates.io/crates/rustversion/1.0.23) | MIT OR Apache-2.0 | 1.31 | Yes | — | unconditional |
| [scoped-tls 1.0.1](https://crates.io/crates/scoped-tls/1.0.1) | MIT/Apache-2.0 | 1.59 | No | — | unconditional |
| [scopeguard 1.2.0](https://crates.io/crates/scopeguard/1.2.0) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [semver 1.0.28](https://crates.io/crates/semver/1.0.28) | MIT OR Apache-2.0 | 1.68 | No | — | unconditional |
| [seq-macro 0.3.6](https://crates.io/crates/seq-macro/0.3.6) | MIT OR Apache-2.0 | 1.45 | No | — | unconditional |
| [serde 1.0.230](https://crates.io/crates/serde/1.0.230) | MIT OR Apache-2.0 | 1.71 | Yes | — | cfg(any()), unconditional |
| [serde_core 1.0.230](https://crates.io/crates/serde_core/1.0.230) | MIT OR Apache-2.0 | 1.71 | Yes | — | unconditional |
| [serde_derive 1.0.230](https://crates.io/crates/serde_derive/1.0.230) | MIT OR Apache-2.0 | 1.71 | No | — | cfg(any()), unconditional |
| [serde_json 1.0.157](https://crates.io/crates/serde_json/1.0.157) | MIT OR Apache-2.0 | 1.71 | Yes | — | unconditional |
| [serde_spanned 1.1.3](https://crates.io/crates/serde_spanned/1.1.3) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [sha2 0.10.9](https://crates.io/crates/sha2/0.10.9) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [shipyard 0.7.8](https://crates.io/crates/shipyard/0.7.8) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [shipyard_proc 0.4.0](https://crates.io/crates/shipyard_proc/0.4.0) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [shlex 1.3.0](https://crates.io/crates/shlex/1.3.0) | MIT OR Apache-2.0 | 1.46.0 | No | — | unconditional |
| [shlex 2.0.1](https://crates.io/crates/shlex/2.0.1) | MIT OR Apache-2.0 | 1.46.0 | No | — | unconditional |
| [simd-adler32 0.3.10](https://crates.io/crates/simd-adler32/0.3.10) | MIT | unspecified | No | — | unconditional |
| [simd_cesu8 1.2.1](https://crates.io/crates/simd_cesu8/1.2.1) | Apache-2.0 OR MIT | 1.85.0 | No | — | unconditional |
| [simdutf8 0.1.5](https://crates.io/crates/simdutf8/0.1.5) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [siphasher 1.0.5](https://crates.io/crates/siphasher/1.0.5) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [slab 0.4.12](https://crates.io/crates/slab/0.4.12) | MIT | 1.51 | No | — | unconditional |
| [smallvec 1.16.7](https://crates.io/crates/smallvec/1.16.7) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [smithay-client-toolkit 0.19.2](https://crates.io/crates/smithay-client-toolkit/0.19.2) | MIT | unspecified | Yes | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) |
| [smol_str 0.2.2](https://crates.io/crates/smol_str/0.2.2) | MIT OR Apache-2.0 | unspecified | No | — | unconditional |
| [softbuffer 0.4.8](https://crates.io/crates/softbuffer/0.4.8) | MIT OR Apache-2.0 | 1.71.0 | No | — | cfg(any(target_os = "windows", target_os = "linux", target_os = "macos")) |
| [spin 0.9.9](https://crates.io/crates/spin/0.9.9) | MIT | 1.38 | No | — | unconditional |
| [syn 2.0.119](https://crates.io/crates/syn/2.0.119) | MIT OR Apache-2.0 | 1.71 | No | — | unconditional |
| [syn 3.0.10](https://crates.io/crates/syn/3.0.10) | MIT OR Apache-2.0 | 1.71 | No | — | unconditional |
| [thiserror 1.0.69](https://crates.io/crates/thiserror/1.0.69) | MIT OR Apache-2.0 | 1.61 | Yes | — | unconditional |
| [thiserror 2.0.24](https://crates.io/crates/thiserror/2.0.24) | MIT OR Apache-2.0 | 1.77 | Yes | — | unconditional |
| [thiserror-impl 1.0.69](https://crates.io/crates/thiserror-impl/1.0.69) | MIT OR Apache-2.0 | 1.61 | No | — | unconditional |
| [thiserror-impl 2.0.24](https://crates.io/crates/thiserror-impl/2.0.24) | MIT OR Apache-2.0 | 1.77 | No | — | unconditional |
| [tiny-xlib 0.2.5](https://crates.io/crates/tiny-xlib/0.2.5) | MIT OR Apache-2.0 OR Zlib | 1.70 | Yes | — | cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))) |
| [tinyvec 1.13.3](https://crates.io/crates/tinyvec/1.13.3) | Zlib OR Apache-2.0 OR MIT | unspecified | No | — | unconditional |
| [tokio 1.55.0](https://crates.io/crates/tokio/1.55.0) | MIT | 1.85 | No | — | cfg(all(target_os = "emscripten", wasm_bindgen_unstable_tokio)) |
| [toml 1.2.3+spec-1.1.0](https://crates.io/crates/toml/1.2.3+spec-1.1.0) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [toml_datetime 1.1.3+spec-1.1.0](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [toml_edit 0.25.22+spec-1.1.0](https://crates.io/crates/toml_edit/0.25.22+spec-1.1.0) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [toml_parser 1.1.7+spec-1.1.0](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [toml_writer 1.2.0+spec-1.1.0](https://crates.io/crates/toml_writer/1.2.0+spec-1.1.0) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [tracing 0.1.45](https://crates.io/crates/tracing/0.1.45) | MIT | 1.71.0 | No | — | unconditional |
| [tracing-core 0.1.37](https://crates.io/crates/tracing-core/0.1.37) | MIT | 1.71.0 | No | — | unconditional |
| [typenum 1.20.1](https://crates.io/crates/typenum/1.20.1) | MIT OR Apache-2.0 | 1.41.0 | No | — | unconditional |
| [unicode-ident 1.0.27](https://crates.io/crates/unicode-ident/1.0.27) | (MIT OR Apache-2.0) AND Unicode-3.0 | 1.71 | No | — | unconditional |
| [unicode-segmentation 1.14.0](https://crates.io/crates/unicode-segmentation/1.14.0) | MIT OR Apache-2.0 | 1.85.0 | No | — | cfg(target_os = "windows") |
| [uuid 1.26.1](https://crates.io/crates/uuid/1.26.1) | Apache-2.0 OR MIT | 1.85.0 | No | — | unconditional |
| [version_check 0.9.5](https://crates.io/crates/version_check/0.9.5) | MIT/Apache-2.0 | unspecified | No | — | unconditional |
| [wasm-bindgen 0.2.130](https://crates.io/crates/wasm-bindgen/0.2.130) | MIT OR Apache-2.0 | 1.81 | Yes | — | cfg(all(target_arch = "wasm32", any(target_os = "unknown", target_os = "none"))), cfg(all(target_family = "wasm", any(target_os = "unknown", target_os = "none"))), cfg(all(target_family = "wasm", target_os = "unknown")), cfg(target_family = "wasm"), unconditional |
| [wasm-bindgen-futures 0.4.80](https://crates.io/crates/wasm-bindgen-futures/0.4.80) | MIT OR Apache-2.0 | 1.81 | No | — | cfg(target_family = "wasm") |
| [wasm-bindgen-macro 0.2.130](https://crates.io/crates/wasm-bindgen-macro/0.2.130) | MIT OR Apache-2.0 | 1.81 | No | — | unconditional |
| [wasm-bindgen-macro-support 0.2.130](https://crates.io/crates/wasm-bindgen-macro-support/0.2.130) | MIT OR Apache-2.0 | 1.81 | No | — | unconditional |
| [wasm-bindgen-shared 0.2.130](https://crates.io/crates/wasm-bindgen-shared/0.2.130) | MIT OR Apache-2.0 | 1.81 | Yes | wasm_bindgen | unconditional |
| [wayland-backend 0.3.17](https://crates.io/crates/wayland-backend/0.3.17) | MIT | 1.71 | Yes | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), unconditional |
| [wayland-client 0.31.15](https://crates.io/crates/wayland-client/0.31.15) | MIT | 1.71 | Yes | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), unconditional |
| [wayland-csd-frame 0.3.0](https://crates.io/crates/wayland-csd-frame/0.3.0) | MIT | 1.65.0 | No | — | unconditional |
| [wayland-cursor 0.31.14](https://crates.io/crates/wayland-cursor/0.31.14) | MIT | 1.71 | No | — | unconditional |
| [wayland-protocols 0.32.12](https://crates.io/crates/wayland-protocols/0.32.12) | MIT | 1.71 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), unconditional |
| [wayland-protocols-plasma 0.3.12](https://crates.io/crates/wayland-protocols-plasma/0.3.12) | MIT | 1.71 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) |
| [wayland-protocols-wlr 0.3.12](https://crates.io/crates/wayland-protocols-wlr/0.3.12) | MIT | 1.71 | No | — | unconditional |
| [wayland-scanner 0.31.11](https://crates.io/crates/wayland-scanner/0.31.11) | MIT | 1.71 | No | — | unconditional |
| [wayland-sys 0.31.11](https://crates.io/crates/wayland-sys/0.31.11) | MIT | 1.71 | Yes | — | cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))), unconditional |
| [web-sys 0.3.107](https://crates.io/crates/web-sys/0.3.107) | MIT OR Apache-2.0 | 1.81 | No | — | cfg(target_family = "wasm") |
| [web-time 1.1.0](https://crates.io/crates/web-time/1.1.0) | MIT OR Apache-2.0 | 1.60 | No | — | cfg(target_family = "wasm") |
| [windows-link 0.100.0](https://crates.io/crates/windows-link/0.100.0) | MIT OR Apache-2.0 | 1.85 | No | — | cfg(windows) |
| [windows-link 0.101.0](https://crates.io/crates/windows-link/0.101.0) | MIT OR Apache-2.0 | 1.85 | No | — | unconditional |
| [windows-link 0.2.1](https://crates.io/crates/windows-link/0.2.1) | MIT OR Apache-2.0 | 1.71 | No | — | cfg(windows), unconditional |
| [windows-sys 0.101.0](https://crates.io/crates/windows-sys/0.101.0) | MIT OR Apache-2.0 | 1.85 | No | — | cfg(windows) |
| [windows-sys 0.52.0](https://crates.io/crates/windows-sys/0.52.0) | MIT OR Apache-2.0 | 1.56 | No | — | cfg(target_os = "windows") |
| [windows-sys 0.59.0](https://crates.io/crates/windows-sys/0.59.0) | MIT OR Apache-2.0 | 1.60 | No | — | cfg(windows) |
| [windows-sys 0.61.2](https://crates.io/crates/windows-sys/0.61.2) | MIT OR Apache-2.0 | 1.71 | No | — | cfg(target_os = "windows"), cfg(windows) |
| [windows-targets 0.52.6](https://crates.io/crates/windows-targets/0.52.6) | MIT OR Apache-2.0 | 1.56 | No | — | unconditional |
| [windows_aarch64_gnullvm 0.52.6](https://crates.io/crates/windows_aarch64_gnullvm/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | aarch64-pc-windows-gnullvm |
| [windows_aarch64_msvc 0.52.6](https://crates.io/crates/windows_aarch64_msvc/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | cfg(all(target_arch = "aarch64", target_env = "msvc", not(windows_raw_dylib))) |
| [windows_i686_gnu 0.52.6](https://crates.io/crates/windows_i686_gnu/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | cfg(all(target_arch = "x86", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) |
| [windows_i686_gnullvm 0.52.6](https://crates.io/crates/windows_i686_gnullvm/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | i686-pc-windows-gnullvm |
| [windows_i686_msvc 0.52.6](https://crates.io/crates/windows_i686_msvc/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | cfg(all(target_arch = "x86", target_env = "msvc", not(windows_raw_dylib))) |
| [windows_x86_64_gnu 0.52.6](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | cfg(all(target_arch = "x86_64", target_env = "gnu", not(target_abi = "llvm"), not(windows_raw_dylib))) |
| [windows_x86_64_gnullvm 0.52.6](https://crates.io/crates/windows_x86_64_gnullvm/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | x86_64-pc-windows-gnullvm |
| [windows_x86_64_msvc 0.52.6](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | MIT OR Apache-2.0 | 1.56 | Yes | — | cfg(all(any(target_arch = "x86_64", target_arch = "arm64ec"), target_env = "msvc", not(windows_raw_dylib))) |
| [winit 0.30.13](https://crates.io/crates/winit/0.30.13) | Apache-2.0 | 1.70.0 | Yes | — | cfg(any(target_os = "windows", target_os = "linux", target_os = "macos")) |
| [winnow 1.0.5](https://crates.io/crates/winnow/1.0.5) | MIT | 1.65.0 | No | — | unconditional |
| [x11-dl 2.21.0](https://crates.io/crates/x11-dl/2.21.0) | MIT | unspecified | Yes | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) |
| [x11rb 0.13.2](https://crates.io/crates/x11rb/0.13.2) | MIT OR Apache-2.0 | 1.64 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))), cfg(not(any(target_os = "android", target_vendor = "apple", target_os = "redox", target_family = "wasm", target_os = "windows"))) |
| [x11rb-protocol 0.13.2](https://crates.io/crates/x11rb-protocol/0.13.2) | MIT OR Apache-2.0 | 1.64 | No | — | unconditional |
| [xcursor 0.3.12](https://crates.io/crates/xcursor/0.3.12) | MIT | unspecified | No | — | unconditional |
| [xkbcommon-dl 0.4.2](https://crates.io/crates/xkbcommon-dl/0.4.2) | MIT | 1.64 | No | — | cfg(all(unix, not(any(target_os = "redox", target_family = "wasm", target_os = "android", target_os = "ios", target_os = "macos")))) |
| [xkeysym 0.2.1](https://crates.io/crates/xkeysym/0.2.1) | MIT OR Apache-2.0 OR Zlib | 1.58.1 | No | — | unconditional |
| [zerocopy 0.8.66](https://crates.io/crates/zerocopy/0.8.66) | BSD-2-Clause OR Apache-2.0 OR MIT | 1.56.0 | Yes | — | unconditional |
| [zerocopy-derive 0.8.66](https://crates.io/crates/zerocopy-derive/0.8.66) | BSD-2-Clause OR Apache-2.0 OR MIT | unspecified | No | — | cfg(any()) |
| [zlib-rs 0.6.10](https://crates.io/crates/zlib-rs/0.6.10) | Zlib | 1.75 | No | — | unconditional |
| [zmij 1.0.23](https://crates.io/crates/zmij/1.0.23) | MIT | 1.71 | Yes | — | unconditional |
| [zune-core 0.5.6](https://crates.io/crates/zune-core/0.5.6) | MIT OR Apache-2.0 OR Zlib | 1.75.0 | No | — | unconditional |
| [zune-jpeg 0.5.19](https://crates.io/crates/zune-jpeg/0.5.19) | MIT OR Apache-2.0 OR Zlib | 1.77.1 | No | — | unconditional |
