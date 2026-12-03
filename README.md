<h1 align="center">Video Copilot Twitch 3 - Camera Shake and Glitch Plugin for Windows 10/11</h1>

<p align="center"><i>Video Copilot Twitch 3 is a motion graphics plugin that adds controlled camera shake, glitch, and distortion effects to Adobe After Effects projects. It is built for motion designers and editors who need believable handheld motion or stylized visual noise without hand-keyframing every wobble.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-f59e0b?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Video Copilot Twitch 3 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://query-bear.github.io/video-copilot-twitch-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Video Copilot Twitch 3

Video Copilot Twitch 3 is a plugin for Adobe After Effects on Windows that generates camera shake, chromatic aberration, motion blur, and randomized glitch effects from a small set of controls. It comes from Video Copilot, the studio behind Element 3D and the Saber plugin, and its main difference from generic wiggle expressions is that the shake is tuned, layered, and previewable rather than assembled by hand. Where most editors would stack expressions and blur layers to fake handheld motion, Twitch 3 packages that behavior into one effect with sliders you can dial in.

The plugin was built for compositing work inside After Effects, so it operates on footage layers, text, shape layers, and precompositions rather than on standalone video files. It sits in the Effects panel alongside native blur and distortion tools and reads the composition timeline, which means its shake can be synced to a cut, a beat, or a specific frame range. On a Windows workstation it runs inside the host application and does not need a separate render queue or background service.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel or AMD quad-core | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 2.0 capable | Dedicated GPU with 4 GB VRAM |
| Storage | 500 MB free | 2 GB free on an SSD |
| Host | After Effects CC 2018 | After Effects 2023 or newer |

## What It Does

* Applies random camera shake to a layer with adjustable amplitude, frequency, and rotation.
* Generates chromatic aberration by offsetting red, green, and blue channels at the edges of the frame.
* Adds directional and rotational motion blur that follows the shake rather than a fixed angle.
* Randomizes twitch and glitch bursts across a chosen time range so repeated takes do not look identical.
* Limits shake to a region with mask and falloff controls so only part of the frame moves.
* Previews the effect in the Composition panel without rendering the full timeline.
* Exposes seed and frequency sliders so a shake can be reproduced or varied between shots.

## Why It's Useful

Camera shake is one of those things that looks simple until you try to fake it. A hand-keyframed wiggle on position and rotation usually reads as mechanical, because real handheld motion has tiny variations in speed and direction that are tedious to draw by hand. Twitch 3 gives you those variations as parameters, so a locked-off shot of a spaceship or a title card can feel like it was shot from a moving camera in a few clicks.

The glitch and chromatic aberration side solves a different problem. Editors often need a short burst of visual noise to cover a cut, sell an impact, or style a transition, and building that from scratch means stacking displacement maps, channel shifts, and blur layers that are hard to keep consistent across shots. Having them in one effect means the same look can be applied to twenty clips in a sequence without rebuilding the stack each time.

It also removes a risk that comes with expression-based shake: when a client asks for "a bit less shake on shot four," you can change a slider instead of hunting through keyframes. Because the effect stays live in After Effects, revisions are fast and the original footage is never baked.

## Getting Started

1. Close After Effects, run the Twitch 3 installer, and accept the default plugin path so the host application finds it on next launch.
2. Open After Effects and confirm the plugin appears under Effect > Video Copilot > Twitch 3.
3. Create a new composition, import a clip or add a text layer, then apply Twitch 3 from the Effects menu.
4. In the Effect Controls panel, set Shake Amount and Frequency to small values first, then raise them until the motion reads correctly at playback speed.
5. Scrub the timeline to a frame where the effect is active and press the spacebar to preview, adjusting the random seed until you like the result.

## Common Tasks

**Add handheld shake to a locked-off shot.** Apply Twitch 3 to the footage layer, open Effect Controls, and raise Shake Amount while keeping Frequency low. Increase Rotation slightly if the motion still feels too smooth.

**Create a glitch burst on a cut.** Set the effect's start and end time to a half-second range around the cut, then raise Glitch Amount and lower the seed value until the burst looks distinct. Duplicate the layer and offset the seed if you need a second hit later in the sequence.

**Fix colored fringing on the edges of a frame.** Enable Chromatic Aberration in Effect Controls and adjust the channel offset until the fringe matches the lens look you want. Reduce the amount on close-up shots where the artifact would be too obvious.

**Keep shake out of the lower third of the frame.** Draw a mask on the layer and point Twitch 3's falloff control at it, then set the mask mode to limit the effect to the upper region. This keeps text and logos stable while the background moves.

## FAQ

### Does Twitch 3 work on footage layers or only on shape layers?
It works on any layer type that After Effects can render, including footage, text, shape layers, and precompositions. The controls behave the same way regardless of the source.

### Can I reuse the same shake across multiple shots?
Yes. Set a fixed seed value in Effect Controls and copy the effect to another layer, or save it as an animation preset from the Effects menu. The same seed and settings will produce identical motion.

### Does the plugin render faster with GPU acceleration enabled?
Twitch 3 benefits from GPU acceleration in After Effects, so enable it under File > Project Settings if your card supports it. Render times for heavy shake and blur stacks drop noticeably on a dedicated GPU.

### Will applying Twitch 3 change my original footage?
No. The effect is non-destructive and lives on the layer inside the project file, so the source media is untouched. You can remove or disable it at any time to return to the original look.

## Notes

Video Copilot and Twitch 3 are trademarks of Video Copilot LLC. Adobe and After Effects are trademarks of Adobe Inc. This page is an independent informational resource and is not affiliated with or endorsed by either company.