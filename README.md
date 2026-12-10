# Kami-InjectionFucker

Deep forensic analysis, JVM injection detection, and anti-bypass inspection engine for Minecraft screenshare verification on Windows.

Kami-InjectionFucker inspects live JVM memory, rendering pipelines, Windows execution archives, NTFS metadata, kernel integrity state, and anti-forensics activity through a multi-stage read-only inspection pipeline. Includes an English default interface with live Turkish (`TR` / `EN`) switching.

> This repository hosts official documentation, the open-source Rust verification/scanning crate (`kami-core`), and standalone releases. Proprietary detection rules, heuristics, and scoring internals are maintained privately.

---

## Showcase

[![Kami-InjectionFucker Showcase](screenshots/showcase-thumb.png)](https://github.com/EverVerity/Kami-InjectionFucker/releases/download/v0.2.15/Kami-InjectionFucker-Showcase.mp4)

[Watch / Download Showcase Video (1080p60 MP4)](https://github.com/EverVerity/Kami-InjectionFucker/releases/download/v0.2.15/Kami-InjectionFucker-Showcase.mp4)

---

## Important Notice

Kami-InjectionFucker performs low-level read-only inspection across live process memory, system execution records, filesystem journals, and integrity state. Because these APIs overlap with security tooling, antivirus heuristics may generate false positives.

- All analysis executes strictly locally in read-only mode.
- No telemetry, user files, or personal data are transmitted externally.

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
- Correlates system logs, command histories, registry execution traces, and resolver caches for evidence-destruction, timestamp manipulation, service tampering, and obfuscated script execution.
- Inspects static PE structure, Java bytecode heuristics, and mod configuration profiles without executing target files.

---

## Interface

### Main Console
![Kami-InjectionFucker Main Console](assets/home.png)

### Scan Summary
![Kami-InjectionFucker Scan Results](assets/results.png)

### Forensic Finding Details
![Kami-InjectionFucker Finding Details](assets/details.png)

---

## System Requirements

- Windows 10 / 11 x64
- **Administrator privileges required** for full memory, journal, and system artifact inspection
- Standalone executable — no external runtime required

---

## Security & Privacy

- **100% Local Execution:** All inspection runs offline on the inspected machine.
- **Read-Only Analysis:** Never modifies target processes, game files, or system logs.
- **Zero-Trace Discipline:** Avoids polluting Explorer dialog MRU keys or leaving background worker processes on exit.

---

## Download & SHA-256 Verification

Official standalone releases are published under [GitHub Releases](https://github.com/EverVerity/Kami-InjectionFucker/releases).

| Platform | Binary | Size | SHA-256 |
|---|---|---:|---|
| Windows x64 | `Kami-InjectionFucker.exe` | 56.8 MB | `3d3ae89da8079d1cce49f0d4eb1f6d5e8889e150c6187b93ed05493d3cbc0a54` |

---

## VirusTotal Verification

Official release binary scan summary:

| Binary | Detection Ratio | Report |
|---|---:|---|
| `Kami-InjectionFucker.exe` | **1 / 61** | [View VirusTotal Report](https://www.virustotal.com/gui/file/3d3ae89da8079d1cce49f0d4eb1f6d5e8889e150c6187b93ed05493d3cbc0a54) |

- **Major Antivirus Engines (0 Detections):** Clean across Microsoft Defender, Kaspersky, Bitdefender, ESET, Malwarebytes, CrowdStrike, SentinelOne, Sophos, Avast, and TrendMicro.
- **Why 1 Generic Heuristic Flag (`APEX`) Appears:** Standalone forensic tools that invoke read-only Windows process memory APIs, filesystem journal queries, and request UAC elevation commonly trigger single-engine machine-learning heuristics on unsigned executables. All analysis runs strictly locally in read-only mode with zero network telemetry.

---

## License & Notice

Proprietary software. Unauthorized reverse engineering, decompilation, or development of bypass mechanisms against this tool is prohibited.

## Maintainer

- **Author:** EverVerity
- **GitHub:** [EverVerity](https://github.com/EverVerity)
