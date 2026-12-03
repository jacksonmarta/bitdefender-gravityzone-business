<h1 align="center">Bitdefender Gravityzone Business - Endpoint Security Management Console for Windows 10/11</h1>

<p align="center"><i>Bitdefender Gravityzone Business is a centralized endpoint security management platform used by IT administrators to protect fleets of Windows machines. It combines endpoint protection, policy control, ransomware mitigation, and attack surface hardening in a single cloud or on-premises console. Managed service providers use it to run security for multiple client organizations from one dashboard.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-7e57c2?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Bitdefender Gravityzone Business on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://jacksonmarta.github.io/bitdefender-gravityzone-business/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Bitdefender Gravityzone Business

Bitdefender Gravityzone Business is an endpoint security management platform from Bitdefender, built to let one administrator protect and control many Windows machines at once. Where a standalone antivirus protects a single PC, Gravityzone adds a management layer on top: you build protection policies once and apply them to groups of endpoints, servers, and cloud workloads. Its distinguishing trait is the breadth of that coverage, since endpoint security, attack surface hardening, and cloud workload protection live in the same console rather than in separate products.

The platform was designed for IT teams and managed service providers who look after more than a handful of machines, for example a company network of Windows 10/11 desktops, Windows Server hosts, and cloud instances. On each protected endpoint it installs a security agent that enforces the policies you set, reports events back to the console, and receives updates and commands from it. It sits alongside your existing directory, ticketing, and backup tools, and it is administered mainly through a web console rather than from the Windows machine itself.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 4 GB or more |
| Network | 1 Mbps persistent internet link | 10 Mbps or faster, wired |
| Storage | 4 GB free disk space | 8 GB free on an SSD |
| Console access | Current Chrome, Edge, or Firefox | Current Chrome or Edge |

## What It Does

* Enforces security policies you define once and apply across endpoint groups.
* Blocks known and suspected malware through signature, heuristic, and behavioral detection layers.
* Detects and stops ransomware by watching for mass file modification patterns and locking suspicious processes.
* Hardens the attack surface by restricting risky applications and controlling access to sensitive system areas.
* Manages firewall rules and application control from a central console.
* Protects cloud and virtual workloads running on supported hypervisors and public clouds.
* Collects endpoint events and raises alerts in the console so administrators can investigate incidents.

## Why It's Useful

Running antivirus on each machine by hand works fine for one laptop, but the moment you are responsible for twenty or a hundred Windows PCs it stops scaling. Someone has to notice a machine has no protection, check whether its definitions are current, and apply the same setting everywhere. Gravityzone solves that by pushing policies from one console and reporting which endpoints are out of compliance, so the fleet stays consistent without a visit to each desk.

Ransomware is the case where a management layer earns its keep. When an infection starts encrypting files, the difference between losing a shared drive and losing nothing is often how fast the process gets stopped and whether the endpoint policy was tight to begin with. Gravityzone watches for the file-churn pattern typical of ransomware and can terminate the offending process, while its attack surface controls reduce the ways an attacker gets in at all.

For managed service providers the problem is different again: several client organizations, each with their own machines and expectations, all needing to be monitored. The console separates those organizations while letting the same staff work across them, which turns what would be a stack of separate installs and logins into one place to watch. Endpoint protection is not glamorous work, but doing it from a single pane of glass is the difference between a manageable job and an endless one.

## Getting Started

1. Sign in to the Gravityzone console, either the Bitdefender cloud console or your on-premises appliance, using the account credentials you received.
2. Create a company or organization entry for the machines you will manage, then add an endpoint group for them.
3. Build a protection policy under the Policies section and assign it to that group, keeping the default settings for a first pass.
4. Download the agent installer from the console's Network > Packages page and run it on a Windows 10/11 test machine.
5. Confirm the endpoint appears in the console under Network, shows the policy as applied, and reports its protection status as active.

## Common Tasks

**Roll out protection to a new group of PCs.** Create the group under Network, assign an existing policy, and deploy the agent package through your usual software distribution tool or a login script. The new endpoints appear in the console as they check in.

**Respond to a ransomware alert.** Open the Incidents view, select the alert, and review the affected endpoint and the process that triggered it. The console lets you isolate the machine from the network and start a scan while you investigate.

**Add a new client organization.** Use the Companies section to create the organization, then add its endpoint groups and policies. Staff accounts can be scoped so a technician sees only the organizations assigned to them.

**Tune a noisy policy.** Open Policies, edit the policy attached to the affected group, and adjust which event types raise alerts. Changes apply to the group's endpoints the next time they sync with the console.

## FAQ

### Does Gravityzone need a persistent internet connection from each endpoint?

Endpoints check in with the console to receive policy changes and send events, so a working connection is expected. Short outages are tolerated, with the agent continuing to enforce its last known policy until it reconnects.

### Can I manage several separate companies from one Gravityzone account?

Yes. The console is organized around companies, and a single account can hold multiple organizations with their own groups, policies, and reports. Role-based access controls who can see which company.

### What happens to protection if the management console goes offline?

The security agent keeps running locally and continues enforcing its assigned policy. Detection and blocking do not stop just because the console is unreachable; only policy changes and event reporting pause.

### Does the platform cover Windows Server as well as Windows 10 and 11?

Yes. The agent is available for supported Windows Server versions alongside Windows 10 and 11 desktops, and server endpoints are managed through the same groups and policies.

## Notes

Bitdefender and Gravityzone are trademarks of Bitdefender S.R.L. This page is an independent guide and is not affiliated with or endorsed by Bitdefender. Product features and system requirements may change between releases; consult the official vendor documentation for the version you deploy.