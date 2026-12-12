<h1 align="center">Keyscape: Keyboard Instrument Collection for Windows</h1>

<p align="center"><i>A Windows reference and setup guide for the Spectrasonics Keyscape virtual instrument collection, sound library highlights, system profile, and the first-run workflow inside your DAW.</i></p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows_10%20%7C%2011-0078D4?style=flat-square&amp;logo=windows&amp;logoColor=white&amp;labelColor=0d1117" alt="Windows 10 or 11">
  <img src="https://img.shields.io/badge/Instruments-Keyboard_Emulations-9333ea?style=flat-square&amp;labelColor=0d1117" alt="Instruments">
  <img src="https://img.shields.io/badge/Plugins-VST3_VST2_AAX-005B96?style=flat-square&amp;labelColor=0d1117" alt="Plugins">
</p>

<p align="center"><img src="./media/preview.png" alt="Keyscape virtual keyboard instrument interface on Windows" width="100%"></p>

<p align="center">
  <a href="https://bdo05.github.io/keyscape/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./media/button2.svg">
      <img src="./media/button1.svg" alt="Button1" width="320">
    </picture>
  </a>
</p>

## Introduction

Keyscape is a virtual instrument collection from Spectrasonics built around deeply sampled keyboard instruments, from acoustic pianos and electric grands to vintage electric pianos, clavs, and rare collector keyboards. Beginners use it to get believable, ready-to-play keyboard tones without owning or maintaining physical instruments, while experienced professionals reach for it when a session needs characterful, expressive keyboard parts. It runs as a plugin inside your DAW on Windows 10 and 11.

When you use Keyscape, you get a large library of individually captured instruments plus a layering engine that lets you combine two patches into hybrid sounds, split them across the keyboard, and shape them with onboard processing. The typical workflow is simple: load the plugin on an instrument track, browse the library, pick a patch or build a layer, then play and record. Because it is a playable instrument rather than a full production suite, it slots neatly into whatever DAW you already use.
​
In the world of software keyboard instruments, Keyscape is known for its sampling depth and the breadth of its keyboard catalogue, and it pairs naturally with other Spectrasonics instruments through a shared plugin ecosystem. That ecosystem, along with official tutorials and an active user community, keeps the product evolving through library updates and compatibility improvements. Whether you are sketching a first chord progression or replacing a scratch piano in a finished mix, it is designed to be a dependable part of your keyboard toolkit.

## System Requirements
​
| Requirement | Details |
|-------------|---------|
| **Supported Windows Versions** | Windows 10, Windows 11 |
| **Architecture** | x64 |
| **Processor** | Intel Core i5 or AMD equivalent, quad-core or better recommended |
| **RAM** | 8 GB minimum / 16 GB or more recommended for layered patches |
| **Storage** | Several tens of GB for the library plus room for your DAW projects and sample cache |
| **Permissions** | Administrative privileges may be required |
| **Internet Connection** | Required for activation and updates |
| **Dependencies** | VST3, VST2, or AAX compatible host, ASIO audio driver, current Visual C++ Redistributable |

To get the best performance, install the library on a fast SSD and keep your project files on the same drive or a second local drive, since streaming large sample sets benefits from quick read access. RAM matters most when you stack layered patches or run several instances of the instrument in one project, so 16 GB or more gives you breathing room. On a machine near the minimum specs you can still play single patches comfortably, but expect to raise the audio buffer size and freeze or bounce instrument tracks sooner in dense projects.

## Features
​
- **Deeply sampled keyboard library**: Keyscape captures a wide range of acoustic and electric keyboards in detail, giving you expressive, playable tones for both lead lines and accompaniment. You can audition patches quickly and find the right character for a track without digging through folders.
- **Layered hybrid patches**: The layering engine lets you combine two instruments into a single patch, blending a vintage electric piano with a grand, for example. This is useful when you want a sound that sits between two familiar instruments or adds depth to a simple part.
- **Keyboard splits and zones**: You can divide the keyboard into zones and assign different sounds to each, so bass lives under your left hand while a lead sits on top. This makes it practical to perform with one keyboard and a single plugin instance.
- **Onboard tone shaping**: Built-in processing covers the adjustments you reach for most, letting you shape brightness, body, and character before the signal leaves the plugin. That keeps your DAW session lighter and your sound consistent between projects.
- **Patch browsing and organization**: The browser is built for finding sounds fast, with categories and search that help beginners explore the library and help professionals audition options under time pressure. Favorites and recent patches keep your go-to sounds close at hand.
- **Velocity and expression response**: The instruments respond to playing dynamics and controller movement, so soft passages and hard accents sound distinctly different. If your keyboard supports modulation and expression control, you can shape sustained notes much like you would on the real instrument.
- **DAW integration via standard plugin formats**: Keyscape loads as a plugin on an instrument track in compatible hosts, so it follows your project tempo and fits into your existing mixing chain. You can automate its parameters just like any other plugin in your session.
- **Preset and sound design flexibility**: Beyond the factory patches, you can adjust and save your own variations, building a personal library of tweaked sounds. This is helpful when a project needs a specific color that is close to a factory patch but not quite there.

Community resources around Keyscape include official walkthrough videos, user forums, and shared patch ideas, and the user base spans hobbyist players, gigging keyboardists, and studio composers. If you get stuck on a particular sound or workflow, those channels are usually the fastest route to an answer.

## How It Works

1. **Installation**: Download the installation package from the official source for Keyscape. Run the installer and follow the on-screen instructions to complete setup. Make sure you have administrative privileges and that your system meets the requirements so you avoid installation problems.

2. **Activation and plugin scan**: After the installer finishes, activate the product through the official authorization process while connected to the internet. Then open your DAW and rescan plugins so the host detects the newly installed instrument formats, adding it to your available plugin list.

3. **Track setup and patch selection**: Create an instrument track in your project and load Keyscape on it. Open the browser, audition patches by category, and pick the keyboard sound that fits the part you are working on, or start from a favorite you already know.

4. **Layering and shaping the sound**: If a single patch is not enough, add a second layer and blend the two instruments, then adjust split points if you want different sounds across the keyboard. Use the onboard controls to shape tone and dynamics until the part sits right in the arrangement.

5. **Recording, automation, and delivery**: Record your performance to the track, then automate parameters such as layer balance or brightness where the arrangement needs movement. When the mix is finished, bounce or export the track with the rest of your project so the keyboard part is captured in the final render.

## Compatibility

**Operating Systems and Architecture**
Keyscape is designed to run on 64-bit Windows 10 and Windows 11, and it expects a 64-bit plugin host. If your DAW is a current version built for x64 Windows, you should be able to load the instrument without special configuration. Keeping Windows updated helps avoid conflicts with audio drivers and plugin scanning.

**Hardware Requirements**
A modern quad-core processor, at least 8 GB of RAM, and an SSD for the library form a sensible baseline for smooth operation. If you play layered patches or run multiple instances, more RAM and a faster drive will noticeably improve responsiveness. An audio interface with a proper ASIO driver is strongly recommended over onboard audio for low-latency playing.

**Runtime Dependencies**
Your DAW needs to support one of the plugin formats Keyscape installs, and a current Visual C++ Redistributable should be present on the system. An ASIO driver from your audio interface manufacturer is the most reliable way to get stable, low-latency playback. Keeping these components up to date prevents many common loading and audio glitch issues.

**Limitations and Notes**
Performance scales with how much you ask of the plugin: a single patch on one track is light, while several layered instances in a dense project will tax both CPU and RAM. Raising your buffer size, freezing tracks, and printing layered parts to audio are practical ways to keep larger sessions stable. Behavior can also vary slightly between DAW versions, so check your host's plugin documentation if something looks unexpected.

## FAQ

### What is Keyscape used for?
Keyscape is used to play and record realistic keyboard instrument sounds inside a DAW, including acoustic pianos, electric pianos, clavs, and other vintage keyboards. It is also used for building layered hybrid patches and splitting sounds across the keyboard for performance or production.

### How do I install Keyscape on Windows?
To install Keyscape, download the installation package from the official source. Run the installer and follow the prompts to complete the setup process. Make sure your system meets the necessary requirements for optimal performance, including administrative privileges if needed.

### Is Keyscape compatible with Windows 11?
Yes, Keyscape is compatible with Windows 11. Running it on the latest Windows version generally gives you the most current driver and host compatibility, along with ongoing security and stability updates from Microsoft.
​
### Can I use Keyscape with any DAW, and does it work for live performance?
Keyscape loads in DAWs that support its plugin formats, so most modern Windows hosts will work once the plugin is scanned. For live performance, many players run it inside a host that supports setlists and low buffer sizes, using splits and layers to cover multiple sounds from one keyboard.

### What should I do if I encounter issues while using Keyscape?
If you experience issues while using Keyscape, check the software's official support documentation or community forums for troubleshooting tips. Common fixes include rescanning plugins in your DAW, updating your audio interface driver, and raising the buffer size if you hear dropouts or crackles.

## Disclaimer

Details regarding system requirements and software behavior can vary by version and system configuration. It is advisable for users to back up any important data before making significant changes to their systems or installing new software. Additionally, users should regularly save their projects to prevent data loss.

## License

The specific license details for Keyscape are not provided here. Users should consult the license distributed with the software or review the vendor's official terms for information on usage rights and restrictions. It is important to adhere to these terms to avoid any legal issues related to software usage.

<!-- m:3c4bc04fe6 -->
