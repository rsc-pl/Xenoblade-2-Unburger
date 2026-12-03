# Japanese Voice Subtitles — Xenoblade 2 UNBURGER

This pack adds English subtitles for the Japanese voices in Xenoblade Chronicles 2 and Ira through the voice overlay in [XC2 NS2 Recomp](https://github.com/weile10000/xc2-ns2-recomp).

The subtitles are translated from Japanese rather than transcribed from the English dub. They follow the [UNBURGER retranslation](https://github.com/rsc-pl/Xenoblade-2-Unburger), including its character names, terminology and Japanese honorifics. The pack covers battle dialogue, exploration, post-battle conversations, character interactions and short vocalisations.

## Download and installation

Download [unburger_en.json](unburger_en.json) (use GitHub's raw file download). XC2 NS2 Recomp v0.3.3 or later is recommended for selecting custom subtitle packs.

- In the XC2 Launcher, open **Play → In-Game Features → Voice Subtitles → Import Subtitle Pack** and select `unburger_en.json`.
- Alternatively, copy the file to the `voice_subtitles/` folder beside `xc2_boot.exe`.
- Enable voice subtitles, select `unburger_en` as the subtitle language and set the game's voice audio to Japanese.

For manual configuration, use these entries in the existing `[xc2]` section of `nxrt.ini`:

```ini
[xc2]
voice_subtitles = true
voice_lang = unburger_en
```

Keep the original `en.json` if you also use the English dub transcription. This is a separate subtitle pack; it does not replace that file or install the main UNBURGER text patch. For updates, download `unburger_en.json` from this directory again and replace only that file in your Recomp installation.

## Display and feedback

All translated events are retained, including short vocalisations. Dialogue has not been shortened to fit the overlay. Longer lines may be truncated by the current renderer, and which events are displayed depends on its subtitle density settings.

The pack has passed structural checks against the translation data but has not yet been tested in-game by the UNBURGER team. A small number of difficult Japanese recordings still have provisional readings. If you encounter a mistranslation, incorrect speaker or display issue, please report it through this repository's [Issues](https://github.com/rsc-pl/Xenoblade-2-Unburger/issues). An event ID, recording or screenshot is particularly helpful. Event logging can be enabled with `voice_debug = true` in `nxrt.ini`.

## Credits

Thanks to the author of the [Party Voice Subtitles Pack](https://gamebanana.com/mods/746745) and the XC2 NS2 Recomp project for their work on the voice subtitle interface and event metadata.

See the [voice subtitle authoring guide](https://github.com/weile10000/xc2-ns2-recomp/blob/main/docs/VOICE-SUBTITLES.md) for the runtime format. This directory contains only the text pack and this README; no game audio, textures or executable files are included.
