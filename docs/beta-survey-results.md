# Beta survey results

The Double Dash Deluxe beta survey ran from November 30th to December 9th 2026 to gather feedback, help with certain gameplay decisions and serve as a baseline for the next development steps.

## Participants

58 people participated, including 11 anonymous answers.

More than half the respondents describe themselves as online players or casual players and almost half as competitive players. Then come Time Trials players, offline VS/battle players, LAN players and content creators. Then come content creators, modders, artists, developers, CT creators and finally several unique answers.

```mermaid
---
config:
    xyChart:
        showDataLabel: true
        showDataLabelOutsideBar: true
    themeVariables:
        xyChart:
            backgroundColor: transparent
---
xychart horizontal
    title "How would you describe yourself?"
    x-axis ["An online player", "A casual player", "A competitive player", "A Time Trials player", "An offline VS/battle player", "A LAN player", "A content creator", "A modder", "An artist", "A developer", "A custom track creator", "Other"]
    y-axis 0 --> 58
    bar [40, 35, 28, 18, 14, 13, 13, 8, 8, 5, 3, 8]
```

55 have played DDD, 2 plan to play and 1 is watching a friend play.

```mermaid
pie showData title Have you played Double Dash Deluxe?
    "Yes" : 55
    "No" : 1
    "Not yet" : 2
```

## DDD strengths and weaknesses

### "What do you think DDD does better than other online mods or games?"

### "What do you think other online mods or games do better than DDD?"

* Here a recurring (10) theme is the bugs, sometimes insufficient fail-safes, and things not being as polished as other software yet (for instance the title screen). Some people have noted jankiness with the online mode and with the spectator mode. Some answers note that some of these downsides are to be expected because it's still a beta.
* Several (7) respondents have noted that other games or mods have better support for custom content like tracks, characters, skins, music and "cheats".
* There were 5 comments about the lack of specific features like MMR, in-game updater, a music volume setting, self-hosting, CT packs with cups, better communication between players, a track council or even more button presses needed to get into an online race compared to traditional netplay.
* 4 people would like to see (many) more options.
* Then, 2 answers noted the current inactive (or purposely not progressing) player handling in DDD as a weak point.
* Finally, 2 people mentioned matchmaking, notably that there is no option to select a room and the lack of activity at certain times of the day.

#### Next steps

* A lot of tickets are open to go over all known bugs. For spectator mode in particular, the whole catch-up feature might be removed since it's quite buggy. The inactivity logic will likely be reworked as well.
* Support for sound replacement and custom tracks in time trials are now higher priority tasks.
* An experimental MMR system was introduced in 1.0-beta.76.
* The in-game updater currently only works on console. Dolphin support is a long-term goal but would also need changes on Dolphin's side for proper support.
* The DDD server will eventually be packaged and documented for LAN mode usage.
* There are few more planned options (music volume notably) but it would be interesting to know if there are extra requests.
* More community feedback would be needed before considering replacing matchmaking with a room selection UI.

## Features

```mermaid
---
config:
    xyChart:
        showDataLabel: true
        showDataLabelOutsideBar: true
    themeVariables:
        xyChart:
            backgroundColor: transparent
---
xychart horizontal
    title "What planned feature(s) are you most looking forward to?"
    x-axis ["Battle mode", "MMR", "Music volume setting", "Sound effect replacement", "Other"]
    y-axis 0 --> 58
    bar [15, 12, 2, 2, 17]
```

## Z-tech

```mermaid
pie showData title Do you think Z-tech should be enabled in worldwide rooms?
    "Yes" : 3
    "No" : 43
    "I don't know what Z-tech is" : 5
    "Other" : 3
```

```mermaid
pie showData title If a setting is not possible, do you think Z-tech should be enabled in personal rooms?
    "Yes" : 28
    "No" : 21
    "I don't know what Z-tech is" : 3
    "Other" : 3
```

```mermaid
pie showData title If a setting is possible, what do you think should happen to Z-tech in personal rooms?
    "Always on" : 1
    "A setting, on by default" : 13
    "A setting, off by default" : 35
    "Always off" : 4
    "I don't know what Z-tech is" : 2
```

## Respawn shortcuts

### Waluigi Stadium

```mermaid
pie showData title Do you think [the Waluigi Stadium respawn shortcut] should be enabled in worldwide rooms?
    "Yes" : 28
    "No" : 25
    "Other" : 4
```

```mermaid
pie showData title If a setting is not possible, do you think [the Waluigi Stadium respawn shortcut] should be enabled in personal rooms?
    "Yes" : 41
    "No" : 15
    "Other" : 1
```

```mermaid
pie showData title If a setting is possible, what do you think should happen to [the Waluigi Stadium respawn shortcut] in personal rooms?
    "Always on" : 8
    "A setting, on by default" : 20
    "A setting, off by default" : 25
    "Always off" : 2
    "Other" : 2
```

### Bowser's Castle

```mermaid
pie showData title Do you think [the Bowser's Castle respawn shortcut] should be enabled in worldwide rooms?
    "Yes" : 16
    "No" : 35
    "Other" : 6
```

```mermaid
pie showData title If a setting is not possible, do you think [the Bowser's Castle respawn shortcut] should be enabled in personal rooms?
    "Yes" : 33
    "No" : 20
    "Other" : 4
```

```mermaid
pie showData title If a setting is possible, what do you think should happen to [the Bowser's Castle respawn shortcut] in personal rooms?
    "Always on" : 8
    "A setting, on by default" : 19
    "A setting, off by default" : 26
    "Always off" : 2
    "Other" : 2
```

## Item spy in team mode

```mermaid
pie showData title Do you think team mode should have item spy in worldwide rooms?
    "Yes" : 33
    "No" : 13
    "Question unclear" : 3
    "Other" : 2
```

```mermaid
pie showData title If a setting is not possible, do you think team mode should have item spy in personal rooms?
    "Yes" : 33
    "No" : 11
    "Question unclear" : 1
    "Other" : 4
```

```mermaid
pie showData title If a setting is possible, how do you think item spy should be handled for team mode in personal rooms?
    "Always on" : 4
    "A setting, on by default" : 25
    "A setting, off by default" : 18
    "Always off" : 2
    "Other" : 1
```

## Long room codes

```mermaid
pie showData title Do you think long room codes are a useful feature?
    "Yes" : 19
    "No" : 24
    "Other" : 6
```

## Custom tracks

```mermaid
pie showData title Do you think DDD should ship with a set of custom tracks?
    "Yes" : 38
    "No" : 13
    "Other" : 4
```
