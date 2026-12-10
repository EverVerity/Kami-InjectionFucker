# Kami-InjectionFucker

Deep forensic analysis, JVM injection detection, and bypass inspection engine for Minecraft screenshare verification on Windows.

Detects manual-mapped DLLs, dynamic Java Agent attaches, OpenGL `wglSwapBuffers` inline hooks, masqueraded system binaries in Windows Prefetch (`SCCA`/`MAM`), NTFS USN Journal tampering and recent deletions, BYOVD kernel drivers, TestSigning/DSE weakening, and anti-forensics artifacts through a multi-stage read-only inspection pipeline.

> This repository hosts official technical documentation, the open-source Rust hybrid verification/scanning crate (`kami-core`), and prebuilt standalone releases. Full inspection rules and GUI internals are maintained privately.

---

## Important Notice

Kami-InjectionFucker performs low-level read-only inspection across live JVM memory, Windows Prefetch archives, the NTFS USN Journal, loaded kernel drivers, and Windows Event Logs — operations that antivirus heuristics commonly flag.

- Antivirus software and VirusTotal may report false positives on the standalone executable.
- All inspection runs strictly locally in read-only mode; no user data or telemetry is transmitted externally.

---

## How It Works

### Phase 1 — Live JVM Memory, Thread & OpenGL Hook Inspection
- Enumerates active `java.exe` / `javaw.exe` processes and inspects `MEM_PRIVATE` and `MEM_MAPPED` regions up to a `256 MiB` execution-prioritized budget (scanning executable `PAGE_EXECUTE*` regions before `PAGE_READONLY`/RW data regions).
- Detects unbacked private executable allocations and header-erased manual maps by probing both `AllocationBase` and `BaseAddress`.
- Flags dynamic Java Agent injection (`instrument.dll` loaded without `-javaagent` across resolved command lines, `@argfile`, and case-insensitive `JAVA_TOOL_OPTIONS` / `JDK_JAVA_OPTIONS`).
- Verifies `opengl32.dll!wglSwapBuffers` entry bytes on native 64-bit JVMs (with WoW64 safety) to detect inline render hooks.
- Excludes legitimate Minecraft native libraries (`lwjgl`, `glfw`, `openal`, `jna`, `jansi`, `sqlite`) extracted to `%TEMP%` to eliminate false positives.

### Phase 2 — External Overlays, BYOVD Kernel Drivers & CodeIntegrity
- Enumerates top-level desktop windows (`WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT`) including elevated external overlay processes.
- Audits loaded kernel drivers via `EnumDeviceDrivers` against known vulnerable BYOVD drivers used by manual kernel mappers (`kdmapper`).
- Queries `ntdll!NtQuerySystemInformation(SystemCodeIntegrityInformation = 0x67)` directly for locale-independent detection of `TestSigning (0x02)` and disabled Driver Signature Enforcement (`DSE`).

### Phase 3 — Deep Windows Prefetch (`SCCA` / `MAM`) Analysis
- Decompresses Windows 10/11 `MAM` (Xpress / Xpress-Huffman) Prefetch files via `ntdll!RtlDecompressBufferEx` with full bounds validation and Windows 10 1903+/11 `SCCA v30/v31` `run_count` offset support.
- Parses Section C loaded-file lists to detect:
  - System binary masquerading (`PF_MASQUERADE_SYSTEM_PATH` / `PF_MASQUERADE_CHEAT_DEPS`, with Windows 11 Store `NOTEPAD.EXE` allowlisted).
  - Staged executables touching Minecraft/OpenGL/JVM modules from Downloads/Temp.
  - Disguised `.pdb`/`.jar` payloads loaded by `java.exe` / `javaw.exe` even after disk deletion.
  - Registry `EnablePrefetcher = 0`, read-only `.pf` locks, and bulk Prefetch clearing.

### Phase 4 — NTFS USN Journal Tail-Window & Alternate Data Streams (ADS)
- Reads the first USN chunk for boot-reset detection, then jumps directly to the recent `64 MiB` tail window (`max(FirstUsn, LastUsn - 64 MiB)`) up to `NextUsn` so cheat deletions and `.jar` replace-mod swaps executed seconds before inspection are never missed.
- Scans staging directories (including Windows 11 OneDrive `Desktop` and `Downloads`) for hidden NTFS Alternate Data Streams while skipping cloud-only placeholders (`FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`) to prevent hydration hangs or disk writes.

### Phase 5 — Anti-Forensics, DNS Cache, PE/Bytecode & Behavioral Correlation
- Correlates Windows Event Logs (`Security 1102`, `System 104`, `Application 3079`, per-event `Security 4616` supporting localized `YEREL HIZMET` / `S-1-5-19`), PowerShell Event `400`/`4104` ScriptBlocks, `PSReadLine` history, `MuiCache`, ROT-13 `UserAssist`, `RunMRU`, `BAM`, and Windows 11 `PCA`.
- Scans Windows DNS resolver cache (`ipconfig /displaydns` decoded via console OEM codepage) for known ghost-client authentication domains.
- Performs static PE structure analysis (`rva_to_off` BSS-safe), Java bytecode behavioral inspection, and case-insensitive mod config correlation across versioned `mods/` subdirectories.
- Uses absolute `System32` paths for all system utilities and `DontUseNativeDialog` file pickers to preserve zero-trace discipline.

---

## Interface

### Main Console
![Kami-InjectionFucker Main Console](assets/home.png)

### Live Scan Summary
![Kami-InjectionFucker Scan Results](assets/results.png)

### Forensic Finding Details
![Kami-InjectionFucker Finding Details](assets/details.png)

---

## System Requirements

- Windows 10 / 11 x64.
- **Administrator privileges required** (for `PROCESS_VM_READ`, `C:\Windows\Prefetch`, NTFS USN Journal, Event Logs, and kernel driver enumeration).
- Standalone executable — no Python or external runtime required.

---

## Security & Privacy

- **100% Local Execution:** All memory, registry, USN, and archive inspection runs offline on the local machine.
- **Read-Only Analysis:** Never modifies target JVM memory, game files, or system logs.
- **Zero Dialog MRU Pollution:** Uses non-native file dialogs (`DontUseNativeDialog`) to avoid writing Explorer MRU registry keys.
- **Clean Cancellation:** Cancelling or closing terminates worker threads cleanly without leaving orphan processes.

---

## Antivirus & VirusTotal False Positives

Antivirus heuristics may flag Kami-InjectionFucker due to:

1. **Low-Level Forensic APIs:** `ReadProcessMemory`, `VirtualQueryEx`, `DeviceIoControl` (USN Journal), `NtQuerySystemInformation`, and `EnumDeviceDrivers`.
2. **UAC Elevation Manifest:** Required to inspect protected system artifacts and elevated processes.
3. **Standalone Bundling & Signature Database:** Embedded cheat/injector patterns can match static AV rules.

---

## Download & SHA-256 Verification

Prebuilt standalone releases are published under [GitHub Releases](https://github.com/EverVerity/Kami-InjectionFucker/releases).

| Platform | Binary | Size | SHA-256 |
|---|---|---:|---|
| Windows x64 | `Kami-InjectionFucker.exe` | 56.8 MB | `40b0a2e18363bc47a0f0e988ecf6115c2a05b9f7b5df345129dc6f7fce742492` |

---

## Maintainer

- **Author:** EverVerity
- **GitHub:** [EverVerity](https://github.com/EverVerity)
