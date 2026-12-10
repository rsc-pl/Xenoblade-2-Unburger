# Xenoblade 2 UNBURGER

A Japanese-to-English complete retranslation of Xenoblade 2 for Nintendo Switch and Nintendo Switch 2 Edition, including *Iira - The Golden Country*.

![Xenoblade 2 UNBURGER screenshot 1](graphics/S1.jpg)

## About the Patch

This patch restores original names and terminology, corrects mistranslated or rewritten dialogue, preserves honorifics and cultural references, and restores details of the story, lore, characterization and humor that were changed or omitted in the Western localization.

The work covers the main story, *Iira - The Golden Country*, regular and mini quests, Blade Quests, Bonding Talks, inn scenes, field and NPC dialogue, tutorials, battle and system text, character and NPC names, enemies, locations, weapons, attacks, skills, items and other parts of the game.

**This README only gives an overview of the patch and a small selection of examples to illustrate the sheer scale of the changes. The [full documentation of the changes](docs/README.md) provides detailed comparisons with the original Japanese script, covering names, lore, religious and cultural symbolism, characterization, dialogue and the story itself.**

Both editions share the same translation and terminology wherever the Japanese source is the same. Changes can be followed through the project's GitHub commits and [release changelogs](https://github.com/rsc-pl/Xenoblade-2-Unburger/releases).

![Xenoblade 2 UNBURGER screenshot 2](graphics/S2.jpg)

## Nintendo Switch and Nintendo Switch 2 Editions

The vast majority of the game's Japanese script is identical between the two editions, allowing the existing translation to be carried over. Newly added dialogue, item names, attack names and other new text in the Switch 2 Edition have been translated from the Japanese script. Changes to existing Japanese text have also been accounted for.

The technical side of the Switch 2 Edition was considerably more complicated.

The Western Switch release did not include Japanese text, leaving an unused language slot that made replacing BDAT files through LayeredFS relatively straightforward. The Switch 2 Edition includes Japanese from the start, and the game prioritizes the BDAT files stored inside its own archives. Simply placing translated files in the Japanese language folder no longer works.

Getting around this required reverse-engineering the game's file-loading routines and developing an IPS patch that redirects Japanese BDAT requests to a separate folder in LayeredFS. If a replacement file isn't present, the game falls back to its original data.

This modification is tied to the game's executable, so future game updates may require a corresponding IPS patch. Unlike the Switch version, the translation files alone aren't enough. On the other hand, the Switch 2 Edition already includes the Japanese video for the ending cutscene, which was missing from the Western Switch release. A separate video add-on is therefore unnecessary for the Switch 2 Edition.

Switch 2 emulation is still experimental. The patch has been tested within the limitations of available emulators, but not every part of the game has been tested in-game.

![Xenoblade 2 UNBURGER screenshot 3](graphics/S3.jpg)

## Core Philosophy

The purpose of this patch is to follow the **original Japanese version of Xenoblade 2**. Names, terminology, characterization, cultural references, jokes, religious material and story details are restored or corrected wherever the Western localization changed, replaced, simplified or removed them.

Natural English is equally important. The translation preserves the meaning, tone, characterization and information of the Japanese text while avoiding stiff, word-for-word renderings and Japanese sentence structures that sound unnatural in English.

Japanese cultural elements are not removed merely because they may be unfamiliar to a Western player. Honorifics are preserved, and genuine foreign-language names and words used by the Japanese script retain their identity where appropriate.

Feedback about mistakes, missed details, technical problems, better readings of the Japanese text or inconsistencies in the patch is welcome. Requests to restore localization rewrites simply because they are familiar from the official English release are outside the scope of the project.

![Xenoblade 2 UNBURGER screenshot 4](graphics/S4.jpg)

![Xenoblade 2 UNBURGER screenshot 5](graphics/S5.jpg)

![Xenoblade 2 UNBURGER screenshot 6](graphics/S6.jpg)

## What the Patch Changes

### Dialogue, Story and Side Content

- The game's written script, including *Iira - The Golden Country*, has been retranslated from the original Japanese.
- This includes the main story, voiced and unvoiced scenes with written dialogue, regular quests, mini quests, Blade Quests, Bonding Talks, inn scenes, field dialogue, NPC dialogue, tutorials, DLC content and other text throughout the game.
- Information omitted from the official English version has been restored, while additions and rewritten characterization without a counterpart in Japanese have been removed.
- The English is written to read naturally without mechanically copying Japanese sentence structure.
- Japanese forms of address and honorifics are preserved, together with differences in how individual characters speak to and refer to one another.

### Names, Attacks, Enemies and Terminology

- Original character and NPC names, enemy and monster names, regions, cities, landmarks, facilities, organizations, quests, weapons, items, Arts, attacks, Blade and Driver skills, and other named elements are restored throughout both the main game and *Iira - The Golden Country*.
- Japanese personal names follow their original order, and romanization is kept consistent, including long vowels where appropriate, such as **Menou**.
- Names and terms deliberately written in other languages in the Japanese version retain their identity. These include English, German, Italian, French and other foreign-language elements used throughout the game.
- The World Tree's layers retain their names drawn from Jewish cosmology: **Vilon, Rakia, Shehakim and Zebul**.
- Hana's original transformation names are restored, including **Judgment Day (JD)**.
- Core terminology is used consistently across dialogue, menus and gameplay text.

![Xenoblade 2 UNBURGER screenshot 7](graphics/S7.jpg)

### Battle, System Text and Tutorials

- Arts, attacks, Blade and Driver skills, status effects, buffs, battle mechanics, equipment effects and other gameplay descriptions follow the Japanese game.
- Mechanical descriptions preserve the conditions and effects stated in Japanese, including activation requirements, damage conditions, Recast effects, reactions, elemental orbs and Party Gauge usage.
- Tutorials have been retranslated, covering battle mechanics, progression systems, Blade mechanics, Chain Attacks, Specials, Driver Combos, Challenge Battle and other systems explained throughout the game.
- Terminology remains consistent between tutorials, menus, battle text, skill descriptions and other interface elements.
- Text is adjusted to fit the game's different interface constraints while preserving meaning.

### Nopon Dialogue and Characterization

Nopon dialogue follows the speech patterns of the Japanese script. Kinship terms and forms of address are preserved, and third-person self-reference or unusual grammar is used only where supported by the source. Characters no longer acquire invented kinship suffixes or generic forms of address simply because they are Nopon.

Their speech still retains its distinctive qualities, including characteristic sentence endings, verbal quirks, sounds and individual ways of speaking wherever these occur in Japanese. The same principle applies to characterization throughout the game: characters keep their own forms of address, honorifics, recurring expressions, nicknames and differences in register.

### Important Restored Terminology

| Original Japanese | Official Localization | UNBURGER |
| --- | --- | --- |
| 巨神獣 | Titan | Divine Beast |
| 天の聖杯 | The Aegis | Heaven's Holy Grail |
| 楽園 | Elysium | Eden |
| キズナトーク | Heart-to-Heart | Bonding Talk |
| ブレイド同調 | Create Blade | Blade Resonance |
| アシストコア | Aux Cores | Assist Cores |
| アヴァリティア | Argentum | Avaritia |
| グーラ | Gormott | Gula |
| インヴィディア | Uraya | Invidia |
| スペルビア | Mor Ardain | Superbia |
| アーケディア | Indol | Acedia |
| ルクスリア | Tantal | Luxuria |
| イーラ | Torna | Iira |
| アーケディア法王庁 | Indoline Praetorium | Holy See of Acedia |

Divine Beast preserves the divine association present in 巨神獣. Eden, Heaven's Holy Grail, Pope, Holy See and the game's other religious terminology also belong to a wider set of references woven into the setting and story. The names of the major lands form a related pattern: *avaritia* (avarice), *gula* (gluttony), *invidia* (envy), *superbia* (pride), *acedia* (sloth), *luxuria* (lust) and *ira* (wrath, reflected in the name Iira) correspond to the seven deadly sins.

Other restored terminology includes **Torigo**, **Man-Eater** and the baptism terminology associated with Core Crystals. Nia's original turtle-themed nicknames for Zeke and the associated wordplay are preserved. Honorifics such as *-san*, *-sama*, *-chan* and *-kun* are retained wherever the Japanese uses them, particularly in scenes where the way characters address each other is part of the characterization or humor.

![Xenoblade 2 UNBURGER screenshot 8](graphics/S8.jpg)

### Japanese Character Voice Subtitles (Optional)

A separate English subtitle pack is being prepared for the Character Voice subtitle feature of **XC2 NS2 Recomp**. It covers Japanese voice lines from the main game and *Iira - The Golden Country* that normally have no written dialogue on screen, including battle calls, exploration remarks, tactical warnings, conversations between party members and post-battle banter.

These exchanges are a part of the game's characterization that can easily go unnoticed when playing with Japanese voices without understanding Japanese. Characters react to one another, tease their companions, discuss their relationships and sometimes refer to events or details from their own stories. The subtitles make these exchanges accessible without switching to the English dub.

The pack uses transcriptions of the original Japanese audio, with source-reading corrections, contextual translation and a separate review of the English text. Names, honorifics, terminology and character voices follow the same canon as the main patch. It also retains short spoken reactions and vocalizations rather than cutting them solely to fit an on-screen card.

The translation draft is complete and has undergone extensive review. Final source-reading checks, renderer compatibility and publication checks are still pending. The intended release is a separate, optional text-only JSON pack for compatible versions of XC2 NS2 Recomp, using the existing voice subtitle interface. It is not part of the ordinary Switch or Switch 2 LayeredFS installation. The existing English-dub transcription is a different subtitle option; the UNBURGER pack is translated from Japanese and intended for use with Japanese audio.

## Project Origins

I first experienced Xenoblade 2 through the Japanese version shortly after the Western release, so my understanding of its characters, story and lore came from the original Japanese presentation rather than the localization. Years later, revisiting the game became an opportunity to build on earlier delocalization work and take the restoration much further.

The technical side required reliable tools for Monolith Soft's BDAT format, along with a workflow for comparing, searching and editing thousands of game records. The project represents hundreds of hours of translation, research, consistency checks, tooling, testing and repeated revisions across the game.

![Xenoblade 2 UNBURGER screenshot 9](graphics/S9.jpg)

### Prior Work

This project builds on groundwork laid by earlier community projects:

- [Name Delocalization Mod](https://gbatemp.net/threads/xenoblade-chronicles-2-name-de-localization.589353)
- [Heart-to-Hearts Uncensored Mod](https://varishangout.com/index.php?threads/xenoblade-chronicles-2-heart-to-hearts-uncensored-mod.2153/)

## Technical Notes

The patch works through normal Switch `romfs` mod folders and uses BDAT data from the Japanese version. The original Switch and Switch 2 Edition have separate patch files and installation requirements.

- The game displays the original Xenoblade 2 logo in menus.
- The control guide menu remains in Japanese. This does not affect normal gameplay.

The game has many different text-box and interface limits. A cinematic subtitle, a dialogue bubble, a quest title, a choice and a tutorial each have different amounts of available space. Some translations therefore need to be particularly concise, and the line breaks must be adjusted for the relevant interface. The patch accounts for these constraints while preserving the original meaning wherever possible.

## The Furigana / Ruby Text System

The Japanese game uses ruby or furigana for more than simple pronunciation. In some places it creates a second layer of meaning by displaying one word while instructing the player to read it as another.

For example:

```text
[System:Ruby rt=デバイス]僕[/System:Ruby]
```

The visible text uses 僕 (*I*), while the ruby reading is デバイス (*Device*). The two layers convey information about how the speaker understands his own role.

Another important example is:

```text
[System:Ruby rt=とうさま]神[/System:Ruby]
```

The displayed word is 神 (*God*), while the intended reading is とうさま (*father*, with a respectful form of address). That choice of address is itself meaningful characterization, especially when contrasted with another character's much rougher おやじ for the same person.

The patch preserves these layered readings because they can carry lore, characterization and cultural information that would disappear if the ruby layer were discarded.

![Xenoblade 2 UNBURGER screenshot 10](graphics/S10.jpg)

## Installation

Download the patch for your edition from the [GitHub Releases page](https://github.com/rsc-pl/Xenoblade-2-Unburger/releases). The two editions are not interchangeable. Follow the relevant instructions below.

### Nintendo Switch

The patch is intended for the **US version of the game, version 2.1 or later, with all DLC and add-ons installed**. It has been used on emulators and Nintendo Switch with CFW and is compatible with graphics mods.

Install it like any other Switch `romfs` mod.

**When starting a new game, select Japanese (日本語) at the language selection message: press X, then confirm with A.**

#### Required ending video add-on (Switch 1 only)

**This add-on is required only for the original Nintendo Switch version. The Switch 2 Edition already includes all the necessary video files and does not require the add-on.**

The final cutscene and credits use Japanese video files missing from the Western Switch 1 release. Without them, the game can crash during the ending. The installation is therefore split into the regular translation patch and a one-time video add-on of approximately 400 MB. The video add-on only needs to be installed once.

[Download the video add-on](https://mega.nz/file/e0IzjJ6T#mQMbUYCRzqL8EDknOeMXXn9216VBhs4phvrpJIrGer8)

The `bdat/` files come from the regular patch. The `stream/movie/` files come from the video add-on.

#### Emulator directory layout

```text
Emulator/
└── load/
    └── 0100E95004038000/
        └── Xenoblade 2 Unburger/
            └── romfs/
                ├── bdat/
                │   ├── jp/
                │   │   └── XXXX.bdat
                │   └── jp.bin
                └── stream/
                    └── movie/
                        ├── mv10480100_h.webm
                        └── mv10480100_s.webm
```

#### Nintendo Switch / Atmosphère directory layout

```text
atmosphere/
└── contents/
    └── 0100E95004038000/
        └── romfs/
            ├── bdat/
            │   ├── jp/
            │   │   └── XXXX.bdat
            │   └── jp.bin
            └── stream/
                └── movie/
                    ├── mv10480100_h.webm
                    └── mv10480100_s.webm
```

### Nintendo Switch 2 Edition

The Switch 2 Edition patch supports **the latest game version, 3.0.1**. Install the supplied LayeredFS files and the accompanying IPS executable patch. Both are required; the BDAT files alone cannot override the game's archived Japanese data.

**Before starting the game, set the game language to Japanese in the emulator's game settings.** On original hardware, selecting Japanese may require changing the console language once a compatible mod-loading method becomes available.

The separate ending video add-on is not needed for this edition. Do not copy the Switch version's BDAT files or its executable-related files into the Switch 2 Edition installation.

## Translation Comparison Examples

The following examples are actual scene titles from the game. Some official titles replace the subject or imagery of the original with a description of a different moment in the scene.

| Original Japanese | Official Localization | UNBURGER |
| --- | --- | --- |
| ヴァンダムが遺したもの | Rex Makes His Mind Up | What Vandham Left Behind |
| スザク誕生 | Roc Talks Kind Of Like Vandham | Birth of Suzaku |
| 黒鉄の城 | Birth Of A Marvelous New Blade | The Black Iron Castle |
| 聖杯大戦 | Addam Spars with Lora | Holy Grail War |
| 雷轟のジーク | Bringer of Chaos, Round Three | Thunderclap Zeke |
| 難民キャンプ | "No More Blades, No More War" | The Refugee Camp |
| 雨 | I Lived As You Wanted | Rain |
| 愚かなるものたち | The Birth of a Universe | The Foolish Ones |

A [full script comparison for the Switch version](https://unburger.dev/comparisons/xenoblade-2/) is available on the UNBURGER website. The Switch 2-specific content is not yet included in that comparison.

## Extensive Translation Documentation
What began as an effort to document restored names and terminology has grown into a comprehensive examination of the game's writing, characters, world, cultural influences and the differences between the Japanese script and its Western localization.

The documentation covers the main story, Iira - The Golden Country, Blade Quests, Bonding Talks, field dialogue and selected side quests. It includes detailed character profiles, analyses of relationships and forms of address, individual speech patterns, Japanese humor and wordplay, as well as the origins and meanings of character names, locations, organizations, weapons and attack names. Separate articles explore the game's religious and philosophical themes, its extensive use of Christian, Jewish and Buddhist symbolism, the nature of Blades, the significance of memory and identity, and the connections to earlier Xenoblade and Xenosaga games.

Throughout the documentation, the original Japanese text, official English localization and UNBURGER translation are presented side by side, accompanied by explanations of linguistic nuances, cultural references, changes in characterization, omitted information and differences in meaning. Rather than presenting a simple catalogue of translation changes, the articles examine the surrounding dialogue and narrative context, often connecting details from different parts of the game that might otherwise go unnoticed.

The research and preparation of this documentation also served as an extensive additional review of the translation itself. It helped identify and correct overlooked inconsistencies, missing nuances, terminology issues and other errors, further improving the patch.

It is intended both for players interested in understanding the reasons behind the translation choices and for anyone who wants to explore the original writing of Xenoblade 2 in greater depth. Even those already familiar with the Japanese version may find interesting connections, linguistic details and cultural references that are easy to overlook during a normal playthrough.

[Read the full translation documentation](https://github.com/rsc-pl/Xenoblade-2-Unburger/blob/master/docs/ALST_AND_ITS_NATIONS.md)

Please note that the documentation contains extensive spoilers for both the main game and Iira - The Golden Country.

## Companion Xenoblade Wiki Userscript

An optional Tampermonkey / Violentmonkey userscript is available as a separate download. It replaces localized character names, location names, terminology and other text across supported Xenoblade wikis so they match the patch. This makes those wikis easier to use while playing without having to look up which name corresponds to the one used in the Japanese game.

## Development Tools

Two Python tools were developed for the project:

- [BDAT extraction and repacking tool](https://github.com/rsc-pl/Xenoblade2-BDAT-Batch-Extract-Unpack-GUI) for managing game files.
- [Translation assistant](https://github.com/rsc-pl/Xenoblade-2-BDAT-Translation-Tool) for displaying Japanese and translated text side by side, searching and editing the game's script.

## Contributing and Bug Reports

Useful contributions include:

- Bug reports and crashes.
- Typos, missing punctuation and text-overflow problems.
- Translation errors or missing information compared with the Japanese script.
- Overlooked localized names or inconsistent terminology.
- Japanese-language research relevant to names, lore, characterization or cultural references.
- General testing and feedback from people using the patch.

When reporting a problem, please specify the game edition and patch version. A screenshot, the location or scene, and the Japanese text, if available, make translation issues easier to identify. The official English localization is not the authority for translation decisions in this project.

[Report an issue on GitHub](https://github.com/rsc-pl/Xenoblade-2-Unburger/issues).

![Xenoblade 2 UNBURGER screenshot 11](graphics/S11.jpg)

![Xenoblade 2 UNBURGER screenshot 12](graphics/S12.jpg)

![Xenoblade 2 UNBURGER screenshot 13](graphics/S13.jpg)

![Xenoblade 2 UNBURGER screenshot 14](graphics/S14.jpg)
