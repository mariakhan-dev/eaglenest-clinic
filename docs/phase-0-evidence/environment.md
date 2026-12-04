# Phase 0 Environment Record

Date: 2026-12-02

## Machine

- Platform: Windows (win32)
- Workspace: `M:\clinical management system`

## Tool Versions

| Tool | Version | Status |
| --- | --- | --- |
| Node.js | v24.14.1 | Installed |
| npm | 11.11.0 | Installed |
| Git | 2.53.0.windows.1 | Installed |
| rustup | 1.29.3 | Installed |
| rustc | 1.100.1 (20ddd0171 2026-11-25) | Installed (minimal profile) |
| cargo | 1.100.1 (3acc79c0c 2026-11-05) | Installed |
| Rust host | x86_64-pc-windows-msvc | Default toolchain set |
| MSVC Build Tools | Installing (`Microsoft.VisualStudio.2022.BuildTools`, VCTools workload) | Pending |
| Tauri CLI | Not installed yet | Pending |

## Notes

- Initial rustup install failed due unstable downloads and a partially installed toolchain conflict.
- Fixed by removing the broken `stable-x86_64-pc-windows-msvc` toolchain directory and reinstalling with `--profile minimal`.
- Downloads were retried with `RUSTUP_MAX_RETRIES=10`.
- MSVC Build Tools are required for Tauri linking; install is running separately.
