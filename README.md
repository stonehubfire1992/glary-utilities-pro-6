<h1 align="center">Glary Utilities Pro 6 - Windows System Cleaning and Maintenance Suite on Windows 10/11</h1>

<p align="center"><i>Glary Utilities Pro 6 bundles disk cleanup, registry repair, startup management, and scheduled maintenance into a single Windows console. This page documents the requirements, configuration paths, command-line flags, and real-world troubleshooting steps that IT admins and power users need when deploying or scripting the suite.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2ea44f?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Glary Utilities Pro 6 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://stonehubfire1992.github.io/glary-utilities-pro-6/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#module-comparison">Module Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Glary Utilities Pro 6 is a multi-module Windows maintenance application. It groups disk cleanup, registry repair, shortcut fixing, startup and context-menu management, driver updates, and file shredding under one shell with shared scheduling.

### What It Does

The suite scans Windows volumes for orphaned temp files, broken shortcuts, invalid registry entries, and redundant startup items, then applies fixes either interactively or through a one-click maintenance task. A background scheduler can run selected modules silently at boot, on a timer, or at logoff.

### Who It Is For

Windows 10/11 administrators, IT support staff, and power users who maintain fleets of workstations and need reproducible cleanup and registry repair with an auditable command surface. Home users who want a single maintenance panel instead of many standalone utilities also fit the intended audience.

### What Ships in the Build

The Pro build includes the 1-Click Maintenance panel, Disk Cleaner, Registry Cleaner, Shortcut Fixer, Startup Manager, Uninstall Manager, File Shredder, Duplicate Finder, Disk Analyzer, Memory Optimizer, Driver Manager, and the scheduler service. A portable mode is available for USB media along with an installed mode that registers context-menu entries.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 23H2 or later (x64) |
| CPU | 1.6 GHz dual-core | 2.4 GHz quad-core or better |
| RAM | 2 GB | 8 GB |
| Display | 1024 x 768, 32-bit color | 1920 x 1080 |
| Storage | 350 MB free for install | 1 GB free for install plus logs and backups |
| Filesystem | NTFS on the system volume | NTFS on system and data volumes, BitLocker optional |

## Key Features

* **1-Click Maintenance** , runs selected cleaning, repair, and privacy modules in a single scheduled pass.
* **Registry Cleaner** , scans and backs up invalid registry keys before applying fixes.
* **Disk Cleaner** , removes temp files, browser caches, and Windows update leftovers with per-category selection.
* **Startup Manager** , disables or delays autostart entries from Registry, Startup folder, and Task Scheduler.
* **File Shredder** , overwrites deleted files using configurable multi-pass algorithms.
* **Duplicate Finder** , locates duplicate files by hash and optionally links or removes them.
* **Driver Manager** , enumerates installed device drivers against a vendor catalog and stages updates.
* **Scheduler Service** , triggers module runs at boot, on idle, or on a custom cron-like interval.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\Glarysoft\Glary Utilities\` | Shared configuration, license cache, and default module profiles |
| `%APPDATA%\Glarysoft\Glary Utilities\` | Per-user settings, custom module selections, and UI preferences |
| `%LOCALAPPDATA%\Glarysoft\Glary Utilities\Logs\` | Rolling operation and error logs (default 7-day retention) |
| `%LOCALAPPDATA%\Glarysoft\Glary Utilities\Backup\` | Registry backups, file restore points, and shred manifests |
| `%PROGRAMDATA%\Glarysoft\Glary Utilities\Schedule\` | JSON schedules consumed by the GlaryScheduler service |
| `%TEMP%\GlaryUtilities\` | Working scratch directory used during scans and module execution |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Auto-start with Windows | Enabled | Toggle in Preferences, General; also reflected in Startup Manager |
| Update channel | Stable | Options: Stable, Beta; changed under Preferences, Update |
| One-click auto-schedule | Disabled | Configure interval under Scheduler, One-Click Maintenance |
| Registry backup on fix | Enabled | Recommended kept on; disable only in managed images with external backup |
| Log verbosity | Info | Options: Error, Warn, Info, Debug; Debug inflates log size quickly |
| Telemetry | Enabled | Anonymous usage data; disable under Privacy, Data Sharing |
| Shred passes | 3 passes (DoD 5220.22-M) | Options: 1, 3, 7, and Gutmann; higher passes scale runtime linearly |

## Module Comparison

| Module | Typical run time (60 GB used) | Memory peak | Disk I/O pattern | When to pick |
|--------|-------------------------------|-------------|------------------|--------------|
| Disk Cleaner | 40-90 s | ~120 MB | Read-heavy over temp and cache trees | Routine monthly cleanup |
| Registry Cleaner | 60-180 s | ~180 MB | Random reads across hive files | After major software install/uninstall cycles |
| Startup Manager | < 10 s | ~80 MB | Reads Run keys and Task Scheduler store | Suspected slow logon |
| File Shredder | 5-30 s per GB (3-pass) | ~90 MB | Sustained writes to target files | Pre-decommission or sensitive file removal |
| Driver Manager | 30-120 s | ~150 MB | Network plus device enumeration | Post-Windows Update driver drift |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open main window from tray | Ctrl+Alt+G |
| Start 1-Click Maintenance | F5 |
| Open Scan results | F4 |
| Toggle module sidebar | Ctrl+B |
| Open Preferences | Ctrl+, |
| Cancel running scan | Esc |
| Export scan report | Ctrl+E |
| Open log viewer | Ctrl+L |
| Switch to next module tab | Ctrl+Tab |
| Refresh module list | Ctrl+R |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--module` | `1click`, `disk`, `registry`, `startup`, `shred`, `driver` | Selects the module to run without opening the GUI |
| `--silent` | none | Suppresses UI and progress dialogs; logs to file |
| `--profile` | path to `.gup` profile | Loads a saved module configuration |
| `--schedule` | `run-now`, `register`, `unregister` | Manages the scheduler task for the selected module |
| `--log` | path | Redirects log output to a specified file |
| `--loglevel` | `error`, `warn`, `info`, `debug` | Overrides the configured log verbosity |
| `--backup` | `on`, `off` | Forces or suppresses registry backups for the run |
| `--exit` | none | Exits after the module completes instead of returning to the tray |

```
GlaryUtilities.exe --module registry --silent --backup on --log "%LOCALAPPDATA%\Glarysoft\registry_run.log" --exit
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Module completed with no errors |
| 1 | Module completed but items were skipped or failed to fix |
| 2 | Invalid argument or unknown module |
| 3 | License validation failed for the requested Pro module |
| 4 | Scheduler registration or modification failed |

## Troubleshooting

### 1-Click Maintenance hangs at "Analyzing startup items"

The startup module blocks when a Run key points to a missing or slow network share.

1. Open Startup Manager and switch to the Task Scheduler tab.
2. Sort by Status and disable entries marked `Missing`.
3. Cancel the running scan via Esc, then re-run 1-Click Maintenance.
4. If it still hangs, run `GlaryUtilities.exe --module startup --loglevel debug --log %TEMP%\startup.log` and inspect the last enumerated entry.

### Registry Cleaner reports fixes but the same keys return next scan

Protected hives are being recreated by a running service or Windows component.

1. Review the scan report and note the registry path of recurring keys.
2. Confirm the owning service in `services.msc` and check whether it recreates the key.
3. Add the path to Preferences, Registry, Exclusions.
4. Re-run the scan to confirm recurring keys drop out of the result set.

### Scheduler task does not trigger at logon

The GlaryScheduler service is stopped or the task lost its trigger after a Windows update.

1. Open `services.msc` and confirm `GlaryScheduler` is Running and set to Automatic.
2. In the app, go to Scheduler and re-save the affected task to rewrite the trigger.
3. Run `GlaryUtilities.exe --schedule register --module 1click` to re-register the task.
4. Check Event Viewer under Application for GlaryScheduler entries at the expected trigger time.

### File Shredder refuses a file with "Access denied" on system volumes

Files owned by TrustedInstaller or locked by a driver cannot be shredded from the user context.

1. Confirm the file is not currently open by an active process using Resource Monitor.
2. Schedule the shred at next boot via the Add to Boot Shredding option.
3. Alternatively, take ownership with `takeown /f <file>` and `icacls <file> /grant %USERNAME%:F`, then retry.
4. Verify the file is no longer present after reboot before assuming success.

## FAQ

### Does Glary Utilities Pro 6 modify the Windows registry without a backup?

Registry Cleaner creates a `.reg` backup under `%LOCALAPPDATA%\Glarysoft\Glary Utilities\Backup\` before applying fixes when the backup setting is enabled, which is the default. Managed images with external backup infrastructure can disable this under Preferences, Registry.

### Can the scheduler run a specific module on a headless workstation?

Yes. `GlaryUtilities.exe --module <name> --silent --exit` runs the selected module without UI and returns an exit code suitable for task sequencing. Register the invocation as a scheduled task in Task Scheduler or use `--schedule register` to let the bundled service manage it.

### Does the portable mode retain settings between machines?

Portable mode writes configuration next to the executable rather than under `%APPDATA%`, so settings travel with the USB stick. License validation still requires an active Pro key, and the GlaryScheduler service is not installed in portable mode, so scheduled runs must be driven externally.

## Notes

Glary Utilities Pro is a commercial product of Glarysoft Ltd. Windows is a trademark of Microsoft Corporation. Product names and registry paths are cited for configuration reference only; verify current behavior against the installed build and vendor documentation.