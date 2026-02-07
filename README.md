# buck2 Rust no_std experiment

This is my (so far unsuccessful) attempt to build a Rust no_std binary using `buck2`. This repo is very simple but should be enough to get a setup working that we can transfer to [k23](https://github.com/JonasKruckenberg/k23).

Supported target platforms are in `/platforms` you can build them with:

- `buck2 build //kernel:kernel --target-platforms //platforms:riscv64`
- `buck2 build //kernel:kernel --target-platforms //platforms:aarch64`
- `buck2 build //kernel:kernel --target-platforms //platforms:x86_64`

I assume the `system_cxx_toolchain` needs to be configured *somehow* but I cannot figure out how. Whatever I try I get a variation of the following which I suppose is because the Rust toolchain passes invalid flags to the linker?
```
stdout:
stderr:
error: linking with `buck-out/v2/gen/root/fa160a35ea232e40/kernel/__kernel__/linker_wrapper.sh` failed: exit status: 1
  |
  = note:  "buck-out/v2/gen/root/fa160a35ea232e40/kernel/__kernel__/linker_wrapper.sh" "-flavor" "gnu" "<repo>/buck-out/v2/tmp/root/e72e94738a1ac124/rustc/_buck_c5a998e79d3a718a/rustcKJ3x3M/symbols.o" "<1 object files omitted>" "--as-needed" "-Bstatic" "<sysroot>/lib/rustlib/riscv64gc-unknown-none-elf/lib/{libcore-*,libcompiler_builtins-*}.rlib" "-L" "<repo>/buck-out/v2/tmp/root/e72e94738a1ac124/rustc/_buck_c5a998e79d3a718a/rustcKJ3x3M/raw-dylibs" "-Bdynamic" "-z" "noexecstack" "-o" "buck-out/v2/gen/root/fa160a35ea232e40/kernel/__kernel__/kernel" "--gc-sections" "@buck-out/v2/gen/root/fa160a35ea232e40/kernel/__kernel__/XIPL/__kernel-link_linker_args.txt"
  = note: some arguments are omitted. use `--verbose` to show all linker arguments
  = note: ld.lld: error: unknown argument '-platform_version'
          ld.lld: error: unknown argument '-fuse-ld=lld'
          ld.lld: error: unknown argument '-flavor'
          ld.lld: error: cannot open macos: No such file or directory
          ld.lld: error: cannot open 14.0: No such file or directory
          ld.lld: error: cannot open 14.4: No such file or directory
          ld.lld: error: cannot open gnu: No such file or directory
```
