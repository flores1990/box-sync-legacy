<h1 align="center">Box Sync Legacy - Legacy Folder Sync Utility on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Box Sync Legacy - legacy folder sync, Box Drive alternative, local file reconciliation, Windows sync tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Box Sync Legacy on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://flores1990.github.io/box-sync-legacy/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A post-production coordinator at a small animation studio, using Box Sync Legacy for about three years to keep shared project folders synced between editors' Windows machines and the studio's Box account.

## Opening question
​
> Q: What does Box Sync Legacy look like in your day to day?

It sits in the system tray and just runs. The thing I check most is the Sync Activity panel, where I can see exactly which folders are queued, which are reconciled, and which have conflicts. When editors drop new renders into a watched folder, I confirm the sync completed before I move on to the next handoff.
​
## On the workflow

> Q: How do you start a new project in Box Sync Legacy?

I create the folder structure on the Box side first, then add it as a sync pair in Box Sync Legacy's folder settings. I pick the local destination, keep the default conflict rule, and let the initial download run overnight. Starting from Box means the local copy is a clean mirror from minute one.

> Q: What do you actually do mid-session when something looks off?

I open the Sync Activity log and filter by folder. If a file is stuck, I check the selective sync list to make sure the folder is still marked for syncing. Nine times out of ten someone excluded a subfolder by accident, and re-enabling it in the selective sync list clears the queue.

> Q: How do you wrap up and hand off work?

Before I hand off, I run a manual sync from the tray menu and watch the upload queue until it's empty. Then I check the local file count against the Box web view. If they match, I tell the editor the folder is reconciled. That final manual sync is the step I never skip.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Selective sync | worth learning early |
| Conflict files | best kept at defaults |
| Sync Activity log | check it before blaming the network |
| Manual sync | worth the habit |
| Tray notifications | turn them off, use the log instead |

## Closing question

> Q: What would you tell someone starting with Box Sync Legacy today?
​
Turn on the Sync Activity log from day one and actually read it when something stalls. Most sync problems are visible there before anyone else notices. The rest of the setup is mostly defaults, but that log is what turns guesswork into a two minute fix.

## Notes
​
Box Sync Legacy is an independent Windows utility for maintaining legacy Box folder sync. Box is a trademark of Box, Inc. This project is not affiliated with or endorsed by Box, Inc.

<!-- m:f253753857 -->
