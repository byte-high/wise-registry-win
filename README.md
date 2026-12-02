<h1 align="center">Wise Registry - Registry Cleaner and System Optimizer for Windows 10/11</h1>

<p align="center"><i>A Windows utility that scans the registry for invalid entries, defragments registry hives, and manages startup programs. It creates restore points before applying changes and reports scan results by category.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-06b6d4?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Wise Registry on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://byte-high.github.io/wise-registry-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Wise Registry is a Windows desktop application for scanning, cleaning, and compacting the Windows registry. The Windows build reads registry hives through the standard Configuration Manager API, presents invalid entries grouped by category, and writes changes after a restore point is created. It also exposes startup program management and a set of system tuning toggles that map to documented registry values.

The application runs as a standard user-mode process with an elevated helper for write operations. Registry defragmentation operates on hive files during a scheduled boot-time pass, since hives are locked while Windows is running. Scanning, backup creation, and startup item toggling are performed in the foreground session. Users choose which entry categories to scan and which results to remove; the product pre-configures default category selection, backup retention, and the schedule for automatic scans.

## Capabilities

* Scans registry hives through the offline Configuration Manager API and reports invalid entries by category such as ActiveX, COM, file associations, and uninstall leftovers.
* Creates a System Restore point and a .reg backup file before any removal operation, with backup files stored under the user profile.
* Defragments registry hive files during a boot-time pass scheduled through the Windows Task Scheduler.
* Lists startup programs from Run keys, the Startup folder, and scheduled tasks, and lets the user disable entries without deleting them.
* Adjusts documented system settings such as menu show delay, hibernation state, and prefetcher behavior by writing specific registry values.
* Schedules automatic scans and cleans at a chosen interval through a Windows scheduled task.
* Provides a registry editor view with search across keys and values, separate from the scan and clean workflow.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 23H2 or later |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 4 GB |
| Network | Not required for local scan | Internet for update check |
| Storage | 150 MB free | 500 MB free for backups |
| Registry access | Standard user for scan | Administrator for clean and defrag |

## Mode Comparison

| Mode | Scope | Restore point | Boot-time pass | Typical duration | Best for |
|---|---|---|---|---|---|
| Scan only | Invalid entries, read-only | No | No | 30 to 90 s | Reviewing results before removal |
| Clean | Invalid entries, write | Yes | No | 1 to 3 min | Routine cleanup after review |
| Deep clean | Invalid entries and deep keys | Yes | No | 3 to 8 min | Periodic maintenance on older installs |
| Defragment | Hive file compaction | Yes | Yes | 5 to 15 min | Shrinking hive files after many removals |
| Startup manager | Run keys, Startup folder, tasks | No | No | Under 30 s | Reducing boot-time program load |

Pick scan only when you want to inspect results before changing anything. Use clean or deep clean for the removal pass, and run defragment separately after several cleaning cycles have accumulated.

## Configuration Reference

Settings, backups, and logs are written under the current user profile and the shared program data directory.

| Path | Purpose |
|---|---|
| `%APPDATA%\Wise Registry Cleaner\` | User settings, scan exclusions, and schedule preferences |
| `%APPDATA%\Wise Registry Cleaner\Backup\` | .reg backup files created before each clean operation |
| `%LOCALAPPDATA%\Wise Registry Cleaner\Cache\` | Scan result cache and temporary hive snapshots |
| `%LOCALAPPDATA%\Wise Registry Cleaner\Logs\` | Operation logs for scans, cleans, and defrag runs |
| `%PROGRAMDATA%\Wise Registry Cleaner\` | Machine-wide scheduled task configuration and defrag state |
| `%PROGRAMDATA%\Wise Registry Cleaner\Defrag\` | Boot-time defragmentation working files |

## Everyday Usage

* Open the main window and click Scan to collect invalid entries grouped by category before deciding what to remove.
* Select categories in the left panel, then press Clean to create a restore point and apply removal.
* Open the Startup Manager tab and clear the checkbox next to an entry to disable it without deleting the underlying registry value.
* Set a schedule under Settings and let the scheduled task run scan and clean at the chosen interval.

## FAQ

### Does registry defragmentation run while Windows is running?

No. Hive files are locked during normal operation, so the defragmentation pass is queued as a boot-time task and executes before the desktop loads. The application writes the task through the Windows Task Scheduler and reports completion on the next launch.

### Can I undo a registry clean after it completes?

Each clean operation writes a .reg backup under the user profile backup directory, and a System Restore point is created first. Restoring the .reg file re-imports the removed values, while System Restore rolls back the broader system state to the snapshot.

### What happens to startup entries I disable?

Disabled entries are moved to a holding location rather than deleted, and the Startup Manager lists them separately. Re-enabling an entry restores its original Run key or Startup folder shortcut.

### Does the scan require administrator rights?

Scanning reads registry hives available to the current user and runs without elevation. Cleaning, defragmentation, and startup changes for machine-wide keys require an elevated helper, which the application prompts for at the point of the write operation.

## Notes

Wise Registry is a product of WiseCleaner. Windows, Windows 10, Windows 11, and the Windows registry are trademarks of Microsoft Corporation. This page describes the Windows build only and is not affiliated with or endorsed by Microsoft.