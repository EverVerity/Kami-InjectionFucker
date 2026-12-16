# Kami-InjectionFucker

Deep forensic analysis, JVM injection detection, and anti-bypass inspection engine for Minecraft screenshare verification on Windows.

Kami-InjectionFucker inspects live JVM memory, rendering pipelines, Windows execution archives, NTFS metadata, kernel integrity state, and anti-forensics activity through a multi-stage read-only inspection pipeline. Includes an English default interface with live Turkish (`TR` / `EN`) switching, plus **Kami Plus** server-backed deep forensics and the interactive **Ask Agent** analyst workspace.

> This repository hosts official documentation, interface previews, and the open-source Rust verification/scanning crate (`kami-core`). Proprietary detection rules, Kami Plus server intelligence packs, and heuristics are maintained privately.

---

## Showcase



https://github.com/user-attachments/assets/1f2bb2a6-41a9-465e-a451-b5bf764be6f5




---

## Important Notice

Kami-InjectionFucker performs low-level read-only inspection across live process memory, system execution records, filesystem journals, and integrity state. Because these APIs overlap with security tooling, antivirus heuristics may generate false positives.

- All local analysis executes strictly in read-only mode.
- Standard Edition runs 100% offline with zero external transmission.
- Kami Plus authenticates via a 6-digit PIN to load RAM-only forensic intelligence packs without writing signatures to disk; Ask Agent sends bounded finding metadata only when explicitly queried.

---

## Architecture Overview

### Live Runtime & Memory Inspection
- Inspects active Java runtime instances for anomalous private/mapped executable regions, manual-mapped native modules, dynamic agent attaches, and graphics pipeline inline hooks.
- Correlates runtime arguments, environment variables, and loaded native libraries while filtering verified game dependencies.

### External Overlay & System Integrity Analysis
- Audits top-level overlay windows and elevated external rendering utilities.
- Verifies active kernel driver state and OS code-integrity configuration for known vulnerable drivers and weakened signature enforcement.

### Execution Artifact & Filesystem Forensics
- Decompresses and inspects Windows execution archives for binary masquerading, staged payloads, and deleted executable traces.
- Analyzes NTFS change journals and Alternate Data Streams while distinguishing routine OS journal rotation from manual tampering or deletion.

### Anti-Forensics & Command Correlation
- Correlates system logs, PowerShell/command histories, registry execution traces, and resolver caches for evidence-destruction, timestamp manipulation, service tampering, and obfuscated script execution.
- Inspects static PE structure, Java bytecode heuristics, and mod configuration profiles without executing target files.

### Kami Plus Deep Forensics Engine
- **Server-Delivered RAM Rule Pack:** Delivers expanded cheat/loader domains (including auth APIs), execution tokens, and deep JVM RAM budgets (up to `1024 MiB`) strictly in volatile memory after valid PIN verification — zero Plus signatures stored on disk.
- **Anti-Self-Destruct & Bypass Detection:** Flags Executed & Deleted binaries, Executed & Modified tampering, direct execution from WinRAR/7-Zip archive temp folders, Virtual/Encrypted volume launches (VHD, VeraCrypt, ImDisk, RAMDisk, SMB), and unplugged USB / unmounted drive executions.
- **Persistent Forensic Caches & Tampering Audits:** Correlates MUICache, AppCompat Store, Windows PCA logs, Recent `.lnk` shortcuts, Windows Timeline (`ActivitiesCache.db`), `RunMRU` / startup persistence, Windows Defender exclusion abuse, and Security Event `4616` system clock tampering.
- **Macro, Clicker & Disguised Binary Forensics:** Detects `JNativeHook` generic clicker libraries, AutoHotkey / hardware mouse macro scripts, hidden-attribute binaries, and PE/JAR executables disguised under image, audio, or document extensions.

### Ask Agent (Interactive Forensic Assistant)
- **Cause-and-Effect Deduction:** Connects PowerShell commands, timestamps, and correlated scan traces into concise step-by-step investigative chains explaining likely intent and exact manual verification steps.
- **Category-Wide & Single-Finding Queries:** Supports asking about an entire finding category at once (e.g., all Anti-Forensics traces in a single query) or drilling into individual findings, with instant `EN` / `TR` translation of existing answers without consuming additional quota.

---

## Interface

### Edition Launcher (Standard & Kami Plus)
![Kami-InjectionFucker Edition Launcher](assets/kami-plus-launcher.png)

### Kami Plus Main Console
![Kami Plus Main Console](assets/kami-plus-home.png)

### Kami Plus Forensic Findings
![Kami Plus Forensic Findings](assets/kami-plus-findings.png)

### Ask Agent (EN / TR Instant Switch)
| Ask Agent (English) | Ask Agent (Instant Turkish Switch) |
| :---: | :---: |
| ![Ask Agent EN](assets/kami-plus-agent-en.png) | ![Ask Agent TR](assets/kami-plus-agent-tr.png) |

### Standard Console & Forensic Details
![Kami-InjectionFucker Main Console](assets/home.png)

![Kami-InjectionFucker Scan Results](assets/results.png)

![Kami-InjectionFucker Finding Details](assets/details.png)

---

## System Requirements

- Windows 10 / 11 x64
- **Administrator privileges required** for full memory, journal, and system artifact inspection
- Standalone executable — no external runtime required

---

## Security & Privacy

- **Read-Only Analysis:** Never modifies target processes, game files, or system logs.
- **Zero-Trace Discipline:** Avoids polluting Explorer dialog MRU keys or leaving background worker processes on exit.
- **RAM-Only Plus Rules:** Kami Plus intelligence packs exist only in volatile memory during authenticated sessions and are never persisted to disk.

---

## Download & SHA-256 Verification

Official standalone releases are published under [GitHub Releases](https://github.com/EverVerity/Kami-InjectionFucker/releases).

| Platform | Binary | Size | SHA-256 |
|---|---|---:|---|
| Windows x64 | `Kami-InjectionFucker.exe` | 53.9 MB | `cf1de7e1eb16478080e7fb355422239f8f7012c527095f560e66fbb0cac6039c` |
| Linux x64 | `Kami-InjectionFucker-Linux-x64` | 101.8 MB | `0cb0e94d1c406975bedd64cb1c7a74a4eb6f6d80d1d4d7c7a4c652d00b7b05ab` |

---

## License & Notice

Proprietary software. Unauthorized reverse engineering, decompilation, or development of bypass mechanisms against this tool is prohibited.

## Maintainer

- **Author:** EverVerity
- **GitHub:** [EverVerity](https://github.com/EverVerity)
