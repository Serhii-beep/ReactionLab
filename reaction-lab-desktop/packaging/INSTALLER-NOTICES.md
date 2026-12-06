# Installers and updates

Setup.exe, the MSI, the updater and the launcher in each package come from
[Velopack](https://github.com/velopack/velopack) 1.2.161, under the MIT License, whose text is listed with the `velopack`
crate below. The MSI is built with Velopack's fork of the [WiX Toolset](https://github.com/velopack/wix) 7, under the
Microsoft Reciprocal License (MS-RL).

The Linux AppImage starts through the [AppImage type2-runtime](https://github.com/AppImage/type2-runtime), which contains
code from these projects:

- the runtime itself, MIT: https://github.com/AppImage/type2-runtime/blob/main/LICENSE
- musl libc, MIT: https://git.musl-libc.org/cgit/musl/tree/COPYRIGHT
- libfuse, LGPL-2.1: https://github.com/libfuse/libfuse/blob/master/LGPL2.txt
- squashfuse, BSD-2-Clause: https://github.com/vasi/squashfuse/blob/master/LICENSE
- libzstd, BSD-3-Clause: https://github.com/facebook/zstd/blob/dev/LICENSE
- zlib, Zlib: https://zlib.net/zlib_license.html

The runtime's source code and how to build it are at https://github.com/AppImage/type2-runtime.
