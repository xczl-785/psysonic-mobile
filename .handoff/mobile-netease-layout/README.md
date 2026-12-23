# Android API35 native emulator — UI review

Screenshots are unaltered 1080×2400 `adb screencap` images from a locally compiled, installed Android release/R8 APK (isolated emulator, no real user library). System light/dark setting drives the app's default NetEase appearance; all 16 new paired screenshots use the same gesture navigation, fixture source, window size, route and track. Playback position can differ slightly. See the [engineering report](../../docs/workspace/mobile-netease-layout.md).

| Page | Light | Dark |
| --- | --- | --- |
| Library / My, live mini and bottom tab dock | [light](light-home.png) | [dark](dark-home.png) |
| Actual playlist Evening mix | [light](light-playlist.png) | [dark](dark-playlist.png) |
| Album Aurora | [light](light-album.png) | [dark](dark-album.png) |
| Liked music (two real favorites) | [light](light-liked.png) | [dark](dark-liked.png) |
| Local tracks (five actual tracks) | [light](light-local.png) | [dark](dark-local.png) |
| Independent vinyl player | [light](light-player.png) | [dark](dark-player.png) |
| Actual LRC inline lyrics, tap-to-seek | [light](light-lyrics.png) | [dark](dark-lyrics.png) |
| Upward queue drawer | [light](light-queue.png) | [dark](dark-queue.png) |

Additional isolated emulator checks: [three-button system navigation](android-threebutton.png), [real search, IME and real query result](android-search-ime.png), [back restores the dock](android-search-return.png). The system inset changed correctly from 63 to 126 physical pixels. Legacy R8 RC2 pre-change screenshots: [library](before-library.png), [tracks](before-tracks.png), [playlist](before-playlist.png), [player](before-player.png). Baseline content differs because the fixture music and playlist were expanded during review.

Real local tags, file-based cover art, a local LRC and SQLite assets were used. The existing favorite-offline setting is retained (not a new action); actual mixed remote sources and physical phones were not visually tested. Audio output is disabled in this emulator; transport and seek state were verified, not listening quality. This disposable handoff directory must be removed before merging personal on acceptance.

### Additional pagination follow-up

Same API35 AVD, 121 real local audio files (116 unique generated WAV + 5 existing). Before: [old APK stuck at row 50](pagination-before-bottom.png). After: [rows past 100](pagination-after-mid.png), [last row 121](pagination-after-bottom.png). Normal finger-like scrolling; no query limit or audio/index changes. These are additional actual R8 build comparisons; the earlier 16 visual pairs show the original five-track fixture.
