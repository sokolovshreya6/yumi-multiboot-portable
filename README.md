<h1 align="center">Yumi Multiboot Portable - Multi OS USB Boot Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2b8a3e?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Yumi Multiboot Portable, multi OS USB drive, UEFI boot, persistent storage, Windows boot tool</i></p>

<p align="center"><img src="./assets/cover.png" alt="Yumi Multiboot Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup on Windows 10/11</h2>
​
<p align="center">
  <a href="https://sokolovshreya6.github.io/yumi-multiboot-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A field service technician who has spent four years carrying a single USB stick between client sites, using Yumi Multiboot Portable to boot Windows installers, rescue images, and live Linux environments on whatever machine is in front of them.

## Opening question
​
> Q: What does a normal day with Yumi Multiboot Portable look like for you?

Most mornings I plug the stick into a machine that will not boot and pick an image from the menu. The multiboot list shows every ISO I have staged, so I choose the rescue environment or the Windows installer and go. No hunting for separate drives.

## On the workflow

> Q: How do you start when you add a new image to the drive?

I open the ISO collection panel and drop the file in, then let the tool unpack it to the USB. I always check the entry name it assigns, because a clear label in the boot menu saves me from picking the wrong image on a client's machine.

> Q: What does the middle of a session look like?
​
Once booted, I rely on the persistent storage area so my notes and log files survive a reboot. When I am switching between two machines, I edit the boot menu order so the image I need most sits at the top.

> Q: How do you wrap up after a job?

Before unplugging, I run the verify step on the drive to confirm the images are intact, then eject cleanly. If I added anything, I sync the boot configuration so the next machine sees the updated menu.

## Hot takes
​
| Topic | Hot take |
| --- | --- |
| Persistent storage | worth setting up early |
| UEFI vs legacy | UEFI first, legacy as fallback |
| ISO labels | clear names beat clever ones |
| Menu order | put your rescue image on top |
| Drive size | bigger than you think you need |

## Closing question

> Q: What would you tell someone starting with Yumi Multiboot Portable today?

Label every image the moment you add it, and keep one small rescue ISO permanently at the top of the menu. That habit alone has saved me more time than any other setting on the drive.

## Notes

Yumi Multiboot Portable is an independent tool; Windows is a trademark of Microsoft Corporation. ISO images and Linux distributions belong to their respective owners. Behaviour can differ between releases, so check the project notes for your version.

<!-- m:28af1ed455 -->
