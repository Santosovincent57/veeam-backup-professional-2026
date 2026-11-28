<h1 align="center">Veeam Backup Professional 2026 - Enterprise Data Protection on Windows 10/11</h1>

<p align="center"><i>Veeam Backup Professional 2026 delivers agent-based and image-level backup for Windows 10/11 workstations, physical servers, Hyper-V and vSphere estates, plus cloud workload restore. This page documents deployment requirements, configuration paths, CLI flags, shortcut bindings and recovery troubleshooting for backup administrators and IT power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Veeam Backup Professional 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://santosovincent57.github.io/veeam-backup-professional-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Veeam Backup Professional 2026 is a Windows-native data protection suite that captures full system images, volume-level backups and file-level copies from physical and virtual workloads. It bundles a Veeam Agent engine, a backup repository service and an automated recovery verification subsystem (SureBackup) in a single install.

### What It Does

The agent creates block-level image backups of NTFS, ReFS and BitLocker volumes, applies inline and post-job compression, and writes to local disks, SMB/NFS shares or object storage. Job scheduling, retention (GFS) and application-aware processing for Exchange/SQL are configured from a single console.

### Who It Is For

Designed for sysadmins managing mixed physical and virtual estates, SMB IT teams without a dedicated backup department, and workstation power users who need bare-metal restore from a bootable media. Virtualization hosts and Hyper-V cluster operators use the same job engine as standalone workstation installs.

### What Ships in the Build

The installer deploys the Veeam Backup Service, the Veeam Agent for Windows engine, the Veeam Recovery Media builder, the PowerShell module (`Veeam.Backup.PowerShell`) and the `Veeam.Backup.Manager.exe` helper binary used by the CLI flags documented below.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 (x64) / Windows Server 2019 | Windows 11 23H2 / Windows Server 2022 |
| CPU | 2 cores, 1.4 GHz | 4 cores, 2.4 GHz or better |
| RAM | 4 GB | 8 GB (16 GB for SureBackup verification) |
| Display | 1280x720, .NET Framework 4.8 | 1920x1080, .NET 8 desktop runtime |
| Storage | 2 GB program files + repository space | Dedicated 500 GB+ repository volume, SSD |
| Repository protocol | Local NTFS volume | ReFS 64K block or SMB 3.1.1 share |

## Key Features

* **Image-Level Backup** , captures full volume and system-state snapshots into a single `.vbk` chain for bare-metal restore.
* **SureBackup Verification** , boots restored VMs in an isolated virtual lab and runs heartbeat plus script checks per job.
* **Application-Aware Processing** , truncates Exchange and SQL Server transaction logs through VSS during snapshot.
* **Granular File Restore** , mounts `.vbk` archives read-only and extracts individual files or folders without full recovery.
* **Recovery Media Builder** , writes WinRE-based bootable ISO or USB media with the Veeam recovery agent preloaded.
* **GFS Retention** , keeps daily, weekly, monthly and yearly restore points in separate retention tiers.
* **PowerShell Automation** , exposes every job action through `Veeam.Backup.PowerShell` cmdlets for scheduled scripting.
* **Scale-Out to Object Storage** , offloads immutable backups to S3-compatible targets with block generation tracking.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\Veeam\Backup` | Core service database, job definitions, mount cache, and catalog store |
| `%PROGRAMDATA%\Veeam\Backup\Plugins` | Agent plugin binaries and per-agent registration records |
| `%PROGRAMDATA%\Veeam\Backup\Sessions` | Session history XML logs and per-job audit trails |
| `%APPDATA%\Veeam\Backup` | Per-user console settings, window layout, and recent-job list |
| `%LOCALAPPDATA%\Veeam\Backup\Logs` | Rolling debug logs for the agent and GUI (`Agent.*.log`) |
| `%PROGRAMDATA%\Veeam\Backup\RecoveryMedia` | Cache of generated bootable ISO/ USB recovery images |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| `LogLevel` | `Normal` | Raise to `Verbose` or `Debug` for support; increases log volume sharply |
| `AutoStartScheduler` | `Enabled` | Controls whether the Veeam Backup Service auto-starts on boot |
| `UpdateChannel` | `Stable` | Switch to `Preview` to receive cumulative feature builds early |
| `TelemetryOptIn` | `On` | Anonymous usage metrics; disabled via registry under `HKLM\SOFTWARE\Veeam` |
| `DefaultRetentionDays` | `14` | Baseline retention for new jobs; override per-job in the scheduler |
| `RepositoryCompression` | `Optimal` | Alternatives `None`, `Optimal`, `High`, `Extreme` (CPU vs size trade-off) |
| `ConcurrentTasks` | `4` | Parallel job slots; raise only on hosts with 8+ cores |

## Mode Comparison

| Mode | Throughput (typical) | CPU Use | Dedup / Compression | When to Pick |
|------|----------------------|---------|---------------------|--------------|
| Image (full volume) | 180-320 MB/s | Medium | Inline, Optimal | Bare-metal restore, workstation imaging |
| File-level copy | 120-250 MB/s | Low | Post-job | Server file share protection |
| Incremental (forever) | 60-140 MB/s | Low | Block tracking | Daily scheduled runs with tight windows |
| SureBackup verify | 40-90 MB/s | High | N/A | Post-backup recovery validation |
| Object offload (S3) | 25-120 MB/s | Medium | Block generation | Archival and immutable tier |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New backup job | `Ctrl+N` |
| Open restore wizard | `Ctrl+R` |
| Start selected job | `F5` |
| Stop selected job | `F6` |
| Refresh job list | `F5` (focus in tree) |
| Open job log | `Ctrl+L` |
| Open Settings dialog | `Ctrl+P` |
| Toggle backup mode dropdown | `Ctrl+M` |
| Copy selected log line | `Ctrl+C` (log viewer) |
| Exit console to system tray | `Alt+F4` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-action` | `start` / `stop` / `retry` | Control a named job from the CLI |
| `-job` | `<job name>` | Target job identifier by display name |
| `-session-id` | `<GUID>` | Query or export a specific prior session |
| `-restore` | `<backup file>` | Launch restore wizard against a `.vbk` chain |
| `-output` | `xml` / `json` | Machine-readable report format for `-action=status` |
| `-verbose` | (none) | Enable debug-level console output |
| `-silent` | (none) | Suppress GUI dialogs for unattended scripting |
| `-media` | `<iso path>` | Build recovery media to a given output path |

```bash
"C:\Program Files\Veeam\Backup and Replication\Backup\Veeam.Backup.Manager.exe" -action start -job "Workstation-Daily" -output json -silent
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success, action completed without warnings |
| `1` | Job completed with warnings (partial file skips) |
| `2` | Job failed, check session log in `%PROGRAMDATA%\Veeam\Backup\Sessions` |
| `3` | Invalid arguments or unresolvable job name |
| `4` | Repository unreachable or out of free space |

## Troubleshooting

### Job fails with "Repository is not accessible"

Occurs when the target SMB share drops credentials, or the local repository volume is locked.

1. Verify the repository path responds by opening `\\server\share` in Explorer with the service account.
2. Open **Backup Infrastructure > Repositories** and click **Rescan** on the affected repo.
3. Confirm the Veeam Backup Service account has write permissions on the target.
4. Check free space on the volume; Veeam refuses jobs below 10 GB free.
5. Retry the job from the console with `-action retry`.

### SureBackup lab VM fails heartbeat

The verification VM boots but never returns a heartbeat, usually due to virtual switch isolation or missing network.

1. Open **Virtual Lab** settings and confirm the isolated network adapter is bound to a live virtual switch.
2. Verify the guest OS firewall allows ICMP from the verification proxy.
3. Increase the boot timeout in lab settings from 300s to 600s for slow Windows Server guests.
4. Check the verification VM console from the lab vCenter to see where boot stalls.
5. Re-run verification with a single VM to isolate whether the issue is host-specific.

### Agent install fails with VSS writer error 0x800423f4

Indicates a stale shadow copy writer, common after Windows Update or third-party backup tool removal.

1. Run `vssadmin list writers` and identify any writer in `[5] Waiting for completion`.
2. Restart the associated Windows service (e.g., `msftesql` for Exchange).
3. Re-run `vssadmin delete shadows /for=C: /all` only after confirming no active backup.
4. Reboot the host and re-run the Veeam installer with **Repair** selected.
5. If the writer remains stuck, run `vssadmin list providers` and reregister the Microsoft Software Shadow Copy provider via `regsvr32 swprv.dll`.

### Recovery media does not boot on Windows 11

Common on systems with Secure Boot enforced and unsigned WinRE media.

1. Disable Secure Boot temporarily in UEFI firmware settings.
2. Rebuild recovery media from **Tools > Create Recovery Media** with the 2026 build selected.
3. Confirm the ISO is written to USB with Rufus in GPT/UEFI mode, not MBR.
4. Boot from the media and check that the Veeam recovery agent loads to the welcome screen.
5. Re-enable Secure Boot after restore; the restored OS retains its signed bootloader.

## FAQ

### How does SureBackup differ from a standard backup verification?

SureBackup spins up the restored VM in an isolated virtual lab and runs heartbeat, ping and custom script tests against the guest OS, so you know the backup actually boots and services respond. Standard verification only checks archive checksums.

### Can Veeam Backup Professional 2026 back up physical servers and Hyper-V from the same console?

Yes. The same console manages agent-based physical backups and host-level virtual jobs; the job engine differs internally but scheduling, retention and repository targets are unified. PowerShell cmdlets query both job types through the same module.

### What happens to existing backups when I move the repository?

Existing `.vbk` chains remain valid if the repository path changes to a new share with the same relative layout. Update the repository object under **Backup Infrastructure**, then rescan; Veeam remaps the catalog without rewriting backup files, though you should run **Re-scan** and a test restore before deleting the old path.

## Notes

Veeam, Veeam Backup Professional and SureBackup are trademarks of Veeam Software. Windows, Hyper-V and ReFS are trademarks of Microsoft Corporation. Feature availability and system behavior may differ between build versions and edition licenses.