<h1 align="center">Avolites Titan - Lighting Control Console Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Avolites Titan - lighting control software, cue list playback, pixel mapping, multi-console networking</i></p>

<p align="center"><img src="./assets/cover.png" alt="Avolites Titan on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://halima4042.github.io/avolites-titan/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Avolites Titan

Avolites Titan is lighting control software from Avolites for live events, installed on Windows consoles and PCs. It handles multi-console networking, cue list playback and pixel mapping, and connects to consoles, nodes and DMX outputs through the Titan network.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5, 2.4 GHz | Intel Core i7, 3.0 GHz or faster |
| RAM | 8 GB | 16 GB |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU, 4 GB VRAM |
| Storage | 20 GB free on SSD | 50 GB free on NVMe SSD |
| Network | 1 Gb Ethernet for console link | Dedicated 1 Gb or 10 Gb NIC for TitanNet |

## Recipes

### Recipe 1: Create and record a cue list from scratch

Build a playback-ready cue list from the shows you have already programmed.

1. Press **Cue Lists** then **Add Cue List** and give it a number and legend.
2. Select the fixtures and set levels or apply a palette.
3. Press **Record**, tap the cue list's **Go** button, then confirm the cue number.
4. Set fade and delay times in the **Cue Times** pane and press **Enter**.
5. Set the list to **Tracking** or **Non-Tracking** in the cue list options.

**Gotcha:** Recording onto a tracking list copies the previous cue's values into the new cue, so clear unused channels before recording.

### Recipe 2: Connect a second console over TitanNet

Link two consoles so one can back up or take over the other's show.
​
1. Connect both consoles to the same network switch and set unique IP addresses in **System** > **Network Settings**.
2. Open **System** > **TitanNet** and confirm both consoles appear in the session list.
3. Join the session from the second console and choose **Backup** or **Takeover** role.
4. Verify the show syncs by checking the cue list and patch on the second console.

**Gotcha:** A console can only join one TitanNet session at a time, so leave any previous session before joining a new one.

### Recipe 3: Patch moving heads and set fixture addresses

Add moving head fixtures and give each one its DMX address.

1. Open **Patch** > **Fixtures** and choose **Patch Fixtures**.
2. Select the manufacturer and fixture profile from the library, then set the quantity.
3. Pick the DMX line and starting address, then press **Patch**.
4. Use **Auto Patch** to assign sequential addresses automatically.

**Gotcha:** Changing a fixture's address after patching breaks any recorded cues that reference the old address, so repatch before programming.

### Recipe 4: Build a pixel map for LED tape

Map a pixel matrix across LED tape for effects and chases.

1. Open **Pixel Mapper** from the workspace and add a new mapping layer.
2. Draw the fixture grid to match the physical layout of the LED tape.
3. Choose a pattern or shape effect and set its speed, size and position.
4. Assign the pixel map to a playback fader and record a cue.

**Gotcha:** Pixel map cell counts must match the patched pixel count, or cells will shift and effects will land on the wrong tape segments.

### Recipe 5: Save and load a show file

Back up the current show and reload an earlier version when needed.
​
1. Press **Disk** > **Save Show** and choose a destination drive and filename.
2. Add a version note in the **Show Name** field to distinguish backups.
3. To restore, press **Disk** > **Load Show** and select the show file.
4. Confirm the load and wait for the console to restart the show engine.

**Gotcha:** Loading a show replaces the entire current session, so save the running show before loading anything else.
​
### Recipe 6: Trigger cues from MIDI or timecode

Fire cue list steps from an external MIDI controller or timecode source.

1. Open **System** > **Triggers** and add a **MIDI** or **Timecode** trigger.
2. Set the incoming note, CC number or timecode frame range.
3. Assign the trigger to the target cue list and cue number.
4. Enable the trigger and test it from the external source.

**Gotcha:** MIDI triggers only fire when the console receives the exact channel and note configured, so check the controller's output channel first.

## FAQ

### How do I update the fixture library in Titan?

Download the latest library from the Avolites website and install it with Titan closed, then reopen the software and check **Patch** > **Fixtures** for the new profiles.

### Can I run Titan on a laptop without a console?

Yes. Install Titan on a Windows laptop and connect a DMX interface or Art-Net node to output to fixtures, then license the software for full output.

### What file format does Titan use for shows?

Shows are saved as Titan show files from the **Disk** menu, and the software also imports and exports fixture and palette data for transfer between consoles.

### How do I back up a show to a USB drive?

Insert a USB drive, open **Disk** > **Save Show**, select the USB drive as destination, and confirm the save completes before removing the drive.

## Notes

Avolites Titan is a product of Avolites Ltd. Windows is a trademark of Microsoft Corporation. Fixture profiles, console hardware and licensing terms are set by Avolites and may change between releases.

<!-- m:c6af4a476f -->
